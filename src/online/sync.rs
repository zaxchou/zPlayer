//! Compare cue boundaries, not translated text. No audio or caption text is
//! sent off-device. A weak match is a reason to leave timing alone.
pub(crate) mod audio;
mod cuts;
mod mkv;
mod mp4;
use super::*;
use std::io::Read;

const LIMIT: u64 = 2 * 1024 * 1024;
const MAX_CUES: usize = 12000;
const SEARCH: i64 = 30_000;
const BIN: i64 = 50;

fn clock(ts: &str) -> Option<i64> {
    let (whole, frac) = ts.trim().rsplit_once([',', '.'])?;
    let mut fields = whole.rsplit(':');
    let s = fields.next()?.parse::<u32>().ok()?;
    let m = fields.next()?.parse::<u32>().ok()?;
    let h = fields.next().unwrap_or("0").parse::<u32>().ok()?;
    if fields.next().is_some()
        || h > 99
        || m >= 60
        || s >= 60
        || !(2..=4).contains(&frac.len())
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let ms = frac.parse::<u32>().ok()? * 1000 / 10_u32.pow(frac.len() as u32);
    Some((((h * 60 + m) * 60 + s) * 1000 + ms).into())
}

// A translated intro followed by a whole foreign-language track can pass both
// the language and last-cue tests. Check the translation itself over the film.
pub(super) fn translated_throughout(text: &str, seconds: f64, cues: &[i64]) -> bool {
    if !seconds.is_finite() || seconds < 180. {
        return true;
    }
    // starts() sorted and coalesced simultaneous bilingual events. Credit
    // each time once, including out-of-order ASS events.
    let mut translated = vec![false; cues.len()];
    let mut at = None;
    for line in text.lines() {
        let body = if let Some((a, _)) = line.split_once("-->") {
            at = clock(a);
            continue;
        } else if let Some(dialogue) = line.strip_prefix("Dialogue:") {
            let mut fields = dialogue.splitn(10, ',');
            at = fields.nth(1).and_then(clock);
            fields.nth(7).unwrap_or("")
        } else {
            line
        };
        if body.trim().is_empty() {
            at = None;
            continue;
        }
        if let Some(t) = at
            && index::visible_text(body).any(|c| matches!(c, '㐀'..='鿿'))
            && !index::visible_text(body).any(|c| matches!(c, 'ぁ'..='ヿ'))
        {
            let i = cues.partition_point(|&x| x <= t);
            if i > 0 && t - cues[i - 1] < 200 {
                translated[i - 1] = true;
            }
            at = None;
        }
    }
    coverage(cues, seconds, translated, 2, 20)
}

fn coverage(
    cues: &[i64],
    seconds: f64,
    translated: Vec<bool>,
    per_part: usize,
    minimum: usize,
) -> bool {
    let bin = |t: i64| (t as f64 * 3. / (1000. * seconds)) as usize;
    let mut coverage = [(0usize, 0usize); 3];
    for (&t, yes) in cues.iter().zip(translated) {
        if let Some((matched, total)) = coverage.get_mut(bin(t)) {
            *total += 1;
            *matched += usize::from(yes);
        }
    }
    coverage
        .iter()
        .all(|&(yes, total)| yes >= per_part && yes * 4 >= total)
        && coverage.iter().map(|v| v.0).sum::<usize>() >= minimum
}

// Reviewed releases include bilingual ASS tracks where the two languages
// share one Dialogue event. Count unique times, not repeated karaoke layers.
// Only a visible Chinese sentence can be evidence, never a style or tag.
fn sentence(body: &str) -> bool {
    let mut chars = index::visible_text(body).peekable();
    let (mut han, mut kana, mut word) = (0, false, false);
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'N') => {
                if han >= 4 && !kana && word {
                    return true;
                }
                chars.next();
                (han, kana, word) = (0, false, false);
            }
            '㐀'..='鿿' => {
                han += 1;
                word |= index::function_word(c);
            }
            'ぁ'..='ヿ' => kana = true,
            _ => {}
        }
    }
    han >= 4 && !kana && word
}

pub(super) fn reviewed_dialogue(text: &str, seconds: f64, cues: &[i64]) -> bool {
    if !seconds.is_finite() || seconds < 900. || cues.len() < 60 {
        return false;
    }
    let mut times = vec![false; cues.len()];
    for line in text.lines() {
        let Some(dialogue) = line.strip_prefix("Dialogue:") else {
            continue;
        };
        let mut fields = dialogue.splitn(10, ',');
        let Some(t) = fields.nth(1).and_then(clock) else {
            continue;
        };
        let Some(i) = cues.partition_point(|&x| x <= t).checked_sub(1) else {
            continue;
        };
        if !times[i] && t - cues[i] < 200 && fields.nth(7).is_some_and(sentence) {
            times[i] = true;
        }
    }
    coverage(cues, seconds, times, 12, 60)
}

#[test]
fn reviewed_ass_needs_distinct_visible_chinese_dialogue_in_every_third() {
    let track = |body: &str, count: usize| {
        (0..count)
            .map(|n| {
                format!(
                    "Dialogue: 0,0:{:02}:{:02}.00,0:25:00.00,我真的知道了,,0,0,0,,{body}\n",
                    n / 3,
                    n % 3 * 20
                )
            })
            .collect::<String>()
    };
    let valid = track(r"{\i1}我已经知道了\Nわかりました", 72);
    let cues = starts(&valid);
    assert!(reviewed_dialogue(&valid, 1440., &cues));
    for body in [
        r"{\fn我已经知道了}わかりました",
        r"日本語字幕\Nわかりました",
        "わかりました我已经知道了",
    ] {
        assert!(!reviewed_dialogue(&track(body, 72), 1440., &cues));
    }
    let intro = track("我已经知道了", 20).repeat(10) + &track("わかりました", 72);
    assert!(!reviewed_dialogue(&intro, 1440., &cues));
}

pub(super) fn starts(text: &str) -> Vec<i64> {
    let mut at: Vec<_> = text
        .lines()
        .filter_map(|line| {
            if let Some(dialogue) = line.strip_prefix("Dialogue:") {
                clock(dialogue.split(',').nth(1)?)
            } else {
                clock(line.split_once("-->")?.0)
            }
        })
        .take(MAX_CUES + 1)
        .collect();
    if at.len() > MAX_CUES {
        return vec![];
    }
    at.sort_unstable();
    at.dedup_by(|a, b| *a - *b < 200);
    at
}

#[derive(Debug, Clone, Copy)]
struct Fit {
    scale: f64,
    offset: i64,
    confidence: f64,
}

fn scaled(ms: i64, scale: f64) -> i64 {
    (ms as f64 * scale).round() as i64
}

// Each third must independently support the same correction. Distinct peaks
// reject regular karaoke rhythms, repeated credits and different edits.
fn peak(cues: &[i64], reference: &[i64], scale: f64) -> Option<(i64, f64)> {
    let stride = cues.len().div_ceil(180);
    let points: Vec<_> = cues
        .iter()
        .step_by(stride)
        .map(|&t| scaled(t, scale))
        .collect();
    let mut hist = [0u16; 1201];
    for &t in &points {
        let start = reference.partition_point(|&r| r < t - SEARCH);
        for &r in &reference[start..] {
            if r > t + SEARCH {
                break;
            }
            hist[((r - t + SEARCH + BIN / 2) / BIN) as usize] += 1;
        }
    }
    let score = |chunk: &[u16]| chunk.iter().map(|&v| v as usize).sum::<usize>();
    let (best, n) = hist
        .windows(7)
        .enumerate()
        .map(|(i, c)| (i, score(c)))
        .max_by_key(|&(_, n)| n)?;
    let rival = hist
        .windows(7)
        .enumerate()
        .filter(|(i, _)| i.abs_diff(best) > 14)
        .map(|(_, c)| score(c))
        .max()?;
    if n * 100 < points.len() * 55 || (n - rival) * 100 < points.len() * 24 {
        return None;
    }
    let approx = (best as i64 + 3) * BIN - SEARCH;
    let mut residuals = vec![];
    for t in points.iter().copied() {
        let i = reference.partition_point(|&r| r < t + approx);
        if let Some(d) = reference[i.saturating_sub(1)..(i + 1).min(reference.len())]
            .iter()
            .map(|r| r - t)
            .min_by_key(|d| (d - approx).abs())
            && (d - approx).abs() <= 200
        {
            residuals.push(d);
        }
    }
    let confidence = residuals.len() as f64 / points.len() as f64;
    if confidence < 0.55 {
        return None;
    }
    residuals.sort_unstable();
    Some((residuals[residuals.len() / 2], confidence))
}

// Independent episode timings only. Do not use a translation's words or
// allow a different rate or a large shift to validate an unlabelled pack.
pub(super) fn same_episode(a: &[i64], b: &[i64]) -> bool {
    if a.len().min(b.len()) < 90 || a.last().unwrap() - a[0] < 360000 {
        return false;
    }
    let n = a.len() / 3;
    [&a[..n], &a[n..2 * n], &a[2 * n..]]
        .iter()
        .all(|p| peak(p, b, 1.).is_some_and(|(shift, weight)| shift.abs() <= 350 && weight >= 0.55))
}

fn estimate(cues: &[i64], reference: &[i64]) -> Option<Fit> {
    if cues.len() < 24 || reference.len() < 24 || cues.last()? - cues[0] < 90_000 {
        return None;
    }
    let mut options = Vec::new();
    for scale in [
        1.,
        25. / 24.,
        24. / 25.,
        25. * 1001. / 24000.,
        24000. / (25. * 1001.),
        1.001,
        1. / 1.001,
    ] {
        let n = cues.len() / 3;
        let mut offsets = vec![];
        let mut confidence: f64 = 1.;
        for third in [&cues[..n], &cues[n..2 * n], &cues[2 * n..]] {
            let Some((delta, weight)) = peak(third, reference, scale) else {
                break;
            };
            confidence = confidence.min(weight);
            offsets.push(delta);
        }
        if offsets.len() != 3 {
            continue;
        }
        offsets.sort_unstable();
        if offsets[2] - offsets[0] > 250 {
            continue;
        }
        options.push(Fit {
            scale,
            offset: offsets[1],
            confidence,
        });
    }
    let best = options
        .iter()
        .copied()
        .max_by(|a, b| a.confidence.total_cmp(&b.confidence))?;
    for fit in &options {
        if fit.confidence + 0.10 >= best.confidence
            && ((fit.offset - best.offset).abs() > 300
                || (scaled(*cues.last()?, fit.scale - best.scale) + fit.offset - best.offset).abs()
                    > 350)
        {
            return None;
        }
    }
    // Prefer ordinary timing if competing rates are indistinguishable.
    options
        .iter()
        .copied()
        .find(|f| f.scale == 1. && f.confidence + 0.1 >= best.confidence)
        .or(Some(best))
}

enum Timeline {
    Whole(Fit),
    Edited(f64, Vec<cuts::Segment>),
}

impl Timeline {
    fn find(cues: &[i64], reference: &[i64]) -> Option<Self> {
        let fit = estimate(cues, reference);
        if fit.is_none_or(|f| f.scale == 1. && f.confidence < 0.99)
            && let Some(parts) = cuts::detect(cues, reference)
        {
            return Some(Self::Edited(1., parts));
        }
        if let Some(fit) = fit {
            return Some(Self::Whole(fit));
        }
        // A PAL transfer and an edit may occur together. A few short probes
        // rule out unrelated tracks before the more expensive segmentation.
        if cues.len() < 180 || reference.len() < 120 || cues.last()? - cues[0] < 600_000 {
            return None;
        }
        let mut found = None;
        for scale in [
            25. / 24.,
            24. / 25.,
            25. * 1001. / 24000.,
            24000. / (25. * 1001.),
        ] {
            let starts = [0, (cues.len() - 40) / 2, cues.len() - 40];
            if starts
                .iter()
                .filter(|&&i| {
                    peak(&cues[i..i + 40], reference, scale).is_some_and(|(_, v)| v >= 0.70)
                })
                .count()
                < 2
            {
                continue;
            }
            let mapped: Vec<_> = cues.iter().map(|&t| scaled(t, scale)).collect();
            let Some(mut parts) = cuts::detect(&mapped, reference) else {
                continue;
            };
            if found.is_some() {
                return None;
            }
            // Segment decisions refer to the original subtitle clock.
            for part in parts.iter_mut().skip(1) {
                part.start = cues[mapped.binary_search(&part.start).ok()?];
            }
            found = Some(Self::Edited(scale, parts));
        }
        found
    }
    fn agrees(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Whole(a), Self::Whole(b)) => {
                (a.offset - b.offset).abs() <= 300 && (a.scale - b.scale).abs() <= 0.0001
            }
            (Self::Edited(x, a), Self::Edited(y, b)) if (x - y).abs() < 0.0001 => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|(x, y)| x.start == y.start && (x.delta - y.delta).abs() <= 300)
            }
            _ => false,
        }
    }
}

fn retime(text: &str, scale: f64, parts: &[cuts::Segment]) -> Option<String> {
    // SRT files can contain out-of-order lines. Validate chronological
    // segment bounds rather than trusting the physical order in the file.
    let mut bounds = vec![(i64::MAX, 0); parts.len() + 1];
    let mut out = String::with_capacity(text.len());
    let separator = if text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with("WEBVTT")
    {
        '.'
    } else {
        ','
    };
    let timestamp = |t: i64| {
        format!(
            "{:02}:{:02}:{:02}{separator}{:03}",
            t / 3600000,
            t / 60000 % 60,
            t / 1000 % 60,
            t % 1000
        )
    };
    for line in text.split_inclusive('\n') {
        if let Some((from, to)) = line.split_once("-->") {
            let (a, b) = (clock(from)?, clock(to)?);
            let part = parts.partition_point(|p| p.start <= a);
            if parts.get(part).is_some_and(|next| b > next.start) {
                // A single caption straddles the splice. Don't fabricate a split.
                return None;
            }
            let delta = if part == 0 { 0 } else { parts[part - 1].delta };
            let (a, b) = (scaled(a, scale) + delta, scaled(b, scale) + delta);
            if a < 0 || b <= a || b >= 360_000_000 {
                return None;
            }
            let (first, last) = &mut bounds[part];
            *first = (*first).min(a);
            *last = (*last).max(b);
            out.push_str(&format!("{} --> {}\n", timestamp(a), timestamp(b)));
        } else {
            out.push_str(line);
        }
    }
    if bounds.windows(2).any(|b| b[0].1 > b[1].0) {
        return None;
    }
    Some(out)
}

fn read(path: &Path) -> Option<String> {
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    let mut text = String::new();
    fs::File::open(path)
        .ok()?
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() <= LIMIT as usize).then_some(text)
}

// One cache per click. Never scan a file on startup or keep timelines after the worker exits.
#[derive(Default)]
pub(super) struct Evidence {
    embedded: Option<Vec<Vec<i64>>>,
    pub pack: Option<Vec<i64>>,
}

fn evaluate(cues: &[i64], refs: &[Vec<i64>], duration: f64) -> Result<Option<Timeline>> {
    let mut matched: Option<Timeline> = None;
    let strict = refs.iter().any(|r| full_dialogue(r, duration));
    for r in refs
        .iter()
        .filter(|r| !strict || full_dialogue(r, duration))
    {
        let Some(fit) = Timeline::find(cues, r) else {
            continue;
        };
        if matched.as_ref().is_some_and(|prev| !prev.agrees(&fit)) {
            return Err(INVALID);
        }
        matched = Some(fit);
    }
    if strict && matched.is_none() {
        return Err(INVALID);
    }
    Ok(matched)
}

#[cfg(test)]
pub(super) fn align(video: &Path, sub: &mut Subtitle) -> Option<()> {
    align_checked(video, sub, &mut Evidence::default())
        .ok()?
        .then_some(())
}

pub(super) fn align_checked(
    video: &Path,
    sub: &mut Subtitle,
    evidence: &mut Evidence,
) -> Result<bool> {
    if sub.delay_ms != 0 || video.as_os_str().is_empty() {
        return Ok(false);
    }
    let Some(text) = read(&sub.path) else {
        return Ok(false);
    };
    let cues = starts(&text);
    align_parsed(video, sub, 0., evidence, &text, &cues)
}

pub(super) fn align_parsed(
    video: &Path,
    sub: &mut Subtitle,
    duration: f64,
    evidence: &mut Evidence,
    text: &str,
    cues: &[i64],
) -> Result<bool> {
    if sub.delay_ms != 0 || video.as_os_str().is_empty() {
        return Ok(false);
    }
    let refs = evidence.embedded.get_or_insert_with(|| {
        if video
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mkv"))
        {
            mkv::references(video, duration)
        } else {
            mp4::references(video)
        }
    });
    let strict = duration > 0. && refs.iter().any(|r| full_dialogue(r, duration));
    let mut matched = match evaluate(cues, refs, duration) {
        Err(_) if !strict => {
            sub.check_audio = false;
            return Ok(false);
        }
        result => result?,
    };
    if cues.len() < 24 {
        return Ok(false);
    }
    for ext in ["srt", "en.srt", "eng.srt", "vtt", "en.vtt", "ass", "en.ass"] {
        let Some(other) = read(&video.with_extension(ext)) else {
            continue;
        };
        let Some(fit) = Timeline::find(cues, &starts(&other)) else {
            continue;
        };
        if let Some(prev) = &matched {
            sub.check_audio = false;
            if !prev.agrees(&fit) {
                return if strict { Err(INVALID) } else { Ok(false) };
            }
        }
        matched = Some(fit);
    }
    let Some(timeline) = matched else {
        return Ok(false);
    };
    sub.check_audio = false;
    if matches!(&timeline,Timeline::Whole(fit) if fit.scale==1. && fit.offset.abs()<400) {
        return Ok(false);
    }
    let changed = apply(text, sub, timeline).is_some();
    if !changed && strict {
        return Err(INVALID);
    }
    Ok(changed)
}

fn apply(text: &str, sub: &mut Subtitle, timeline: Timeline) -> Option<()> {
    let (scale, offset, parts) = match &timeline {
        Timeline::Whole(fit) if fit.scale == 1. => {
            if fit.offset.abs() < 400 {
                return None;
            }
            sub.delay_ms = fit.offset;
            return Some(());
        }
        Timeline::Whole(fit) => (fit.scale, fit.offset, &[][..]),
        Timeline::Edited(rate, parts) => (*rate, 0, parts.as_slice()),
    };
    if !matches!(sub.path.extension()?.to_str()?, "srt" | "vtt") {
        return None;
    }
    #[cfg(test)]
    eprintln!("segments {parts:?}");
    let corrected = retime(text, scale, parts)?;
    let mut replacement = Subtitle::save(corrected.as_bytes(), offset).ok()?;
    replacement.title = std::mem::take(&mut sub.title);
    *sub = replacement;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn untranslated_tail_and_repeated_credits_do_not_pass() {
        let track = |limit| {
            (0..60)
                .map(|i| {
                    let body = if i < limit || i == 58 {
                        "你好吗，我很好。"
                    } else {
                        "only English"
                    };
                    format!("{i}\n00:{i:02}:00,000 --> 00:{i:02}:02,000\n{body}\n\n")
                })
                .collect::<String>()
        };
        let partial = track(26);
        let cues = starts(&partial);
        assert!(super::super::fits_duration(&cues, 3600.));
        assert!(super::super::index::chinese(partial.as_bytes()));
        assert!(!translated_throughout(&partial, 3600., &cues));
        assert!(translated_throughout(&track(60), 3600., &cues));
        let duplicate = "00:00:00,000 --> 00:00:03,000\n测试字幕\n\n".repeat(100);
        assert!(!translated_throughout(
            &(partial + &duplicate),
            3600.,
            &cues
        ));
        let ass = (0..60)
            .map(|i| {
                format!("Dialogue: 0,0:{i:02}:00.00,0:{i:02}:02.00,Default,,0,0,0,,你好吗？\n")
            })
            .collect::<String>();
        assert!(translated_throughout(&ass, 3600., &starts(&ass)));
    }

    fn timeline() -> Vec<i64> {
        let mut start = 9000;
        (1..=380)
            .map(|i| {
                start += 1200 + i * i * 1237 % 11201;
                start
            })
            .collect()
    }
    #[test]
    #[ignore = "Uses real subtitle files and a remux with an embedded reference"]
    fn live_timing() {
        let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
        for file in ["ed", "sintel", "hgf"] {
            let video = root.join(format!("{file}.mp4"));
            let reference = mp4::reference(&video).expect("embedded text track");
            let text = read(&root.join(format!("{file}.srt"))).unwrap();
            let cues = starts(&text);
            eprintln!(
                "{file} cues={} ref={} original={:?}",
                cues.len(),
                reference.len(),
                estimate(&cues, &reference)
            );
            for delta in [-3500, 2400] {
                let shifted: Vec<_> = cues.iter().map(|x| x + delta).collect();
                let fit = estimate(&shifted, &reference).expect("recover clock");
                eprintln!(
                    "shift={delta} corrected={} residual={}",
                    fit.offset,
                    fit.offset + delta
                );
                assert!((fit.offset + delta).abs() < 400);
            }
        }
    }
    #[test]
    fn retiming_keeps_subtitle_format_and_skips_unknown_vtt_settings() {
        let fit = Fit {
            scale: 25. / 24.,
            offset: 120,
            confidence: 1.,
        };
        let text = "WEBVTT\n\n00:00:24.000 --> 00:00:26.400\nTest\n";
        assert_eq!(
            retime(text, fit.scale, &[]).unwrap(),
            "WEBVTT\n\n00:00:25.000 --> 00:00:27.500\nTest\n"
        );
        assert!(retime(&text.replace("26.400", "26.400 align:end"), fit.scale, &[]).is_none());
        assert_eq!(
            retime("00:00:24,000 --> 00:00:26,400", fit.scale, &[]).unwrap(),
            "00:00:25,000 --> 00:00:27,500\n"
        );
    }
    #[test]
    fn two_edits_missing_lines_and_conflicting_tracks() {
        let mut raw = timeline();
        for t in &mut raw[245..] {
            *t += 9000
        }
        let reference: Vec<_> = raw
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 11 != 1)
            .map(|(i, t)| {
                t + match i {
                    0..120 => -1400,
                    120..245 => 6300,
                    _ => 2100,
                }
            })
            .collect();
        let fit = Timeline::find(&raw, &reference).unwrap();
        let Timeline::Edited(1., parts) = &fit else {
            panic!("expected three sections")
        };
        assert_eq!(
            parts.iter().map(|p| (p.start, p.delta)).collect::<Vec<_>>(),
            [(0, -1400), (raw[120], 6300), (raw[245], 2100)]
        );
        assert!(!fit.agrees(&Timeline::find(&raw, &raw).unwrap()));
        assert!(fit.agrees(&fit));
        assert!(cuts::detect(&raw, &raw).is_none());
        assert!(cuts::detect(&raw[..100], &reference).is_none());
        let rhythm: Vec<_> = (0..300).map(|i| i * 2500).collect();
        assert!(cuts::detect(&rhythm, &rhythm).is_none());
        let unreliable: Vec<_> = raw
            .iter()
            .enumerate()
            .map(|(i, t)| t + (i / 30) as i64 * 1300)
            .collect();
        assert!(cuts::detect(&raw, &unreliable).is_none());
    }
    #[test]
    fn pal_and_inserted_scenes_preserve_original_split_points() {
        let source = timeline();
        for rate in [
            24. / 25.,
            25. / 24.,
            24000. / (25. * 1001.),
            25. * 1001. / 24000.,
        ] {
            let adjusted = source
                .iter()
                .enumerate()
                .map(|(i, &t)| scaled(t, rate) + if i < 180 { 1200 } else { 6700 })
                .collect::<Vec<_>>();
            let Some(Timeline::Edited(actual, parts)) = Timeline::find(&source, &adjusted) else {
                panic!("missed {rate}")
            };
            assert_eq!(rate, actual);
            assert_eq!(parts.len(), 2);
            assert_eq!(parts[1].start, source[180]);
            assert_eq!(parts[1].delta, 6700);
        }
    }
    #[test]
    fn preserve_cue_lengths_and_reject_crossing_edits() {
        let mut parts = [
            cuts::Segment { start: 0, delta: 0 },
            cuts::Segment {
                start: 11000,
                delta: 1700,
            },
        ];
        let text = "WEBVTT\n\n00:00:09.000 --> 00:00:10.500\nFirst\n\n00:00:11.000 --> 00:00:12.000\nSecond\n";
        assert!(
            retime(text, 1., &parts)
                .unwrap()
                .ends_with("00:00:12.700 --> 00:00:13.700\nSecond\n")
        );
        assert!(retime(&text.replace("10.500", "11.100"), 1., &parts).is_none());
        parts[1].delta = -900;
        assert!(retime(text, 1., &parts).is_none());
        parts[0].delta = -9200;
        assert!(retime(text, 1., &parts).is_none());
    }
    #[test]
    fn same_length_cannot_prove_episode_identity() {
        let cues = timeline();
        assert!(same_episode(&cues, &cues));
        let mut other = cues.clone();
        for t in &mut other[130..250] {
            *t += 2000;
        }
        assert!(!same_episode(&cues, &other));
        assert!(!same_episode(&cues[..60], &other));
    }
    #[test]
    fn offsets_rates_and_missing_cues() {
        let raw = timeline();
        for scale in [
            1.,
            25. / 24.,
            24. / 25.,
            25. * 1001. / 24000.,
            24000. / (25. * 1001.),
            1.001,
            1. / 1.001,
        ] {
            let other = raw
                .iter()
                .enumerate()
                .filter(|(i, _)| i % 7 != 0)
                .map(|(_, t)| scaled(*t, scale) - 2300)
                .collect::<Vec<_>>();
            let fit = estimate(&raw, &other).unwrap();
            assert_eq!(fit.scale, scale);
            assert_eq!(fit.offset, -2300);
        }
    }
    #[test]
    fn reject_wrong_cuts_too_few_cues_and_repeated_pulses() {
        let raw = timeline();
        let mut cut = raw.clone();
        for t in &mut cut[200..] {
            *t += 4200;
        }
        assert!(estimate(&raw, &cut).is_none());
        assert!(estimate(&raw[..18], &raw).is_none());
        let periodic = (0..150).map(|i| i * 4000).collect::<Vec<_>>();
        assert!(estimate(&periodic, &periodic).is_none());
        assert_eq!(clock("00:00:60,000"), None);
        assert_eq!(clock("01:02.050"), Some(62050));
        assert_eq!(clock("00:50:37,8800"), Some(3037880));
        assert_eq!(starts("Dialogue: 0,0:01:02.05,0:01:03.36,x"), vec![62050]);
    }
}

// Ignore forced-only tracks, trailers and sampled title cards for identity checks.
fn full_dialogue(track: &[i64], seconds: f64) -> bool {
    if track.len() < 90 || !(360.0..=360000.0).contains(&seconds) {
        return false;
    }
    let ms = (seconds * 1000.) as i64;
    track[0] < ms / 4
        && track[track.len() - 1] >= ms * 3 / 4
        && track[track.len() - 1] <= ms + 15000
        && (0..3).all(|i| {
            track.partition_point(|&t| t < (i + 1) * ms / 3)
                - track.partition_point(|&t| t < i * ms / 3)
                >= 15
        })
}
#[test]
fn ignore_signs_and_truncated_reference() {
    let track = (0..180).map(|i| i * 5000).collect::<Vec<i64>>();
    assert!(full_dialogue(&track, 900.));
    assert!(!full_dialogue(&track[..100], 900.));
    assert!(!full_dialogue(&track, 0.));
    assert!(!full_dialogue(&track, 610.));
}

#[test]
fn check_candidate_against_dialogue_before_loading() {
    let track = |n: i64| {
        (0..240i64)
            .map(|i| i * 4000 + (i * i * n) % 2903)
            .collect::<Vec<_>>()
    };
    let a = track(163);
    let b = track(73);
    let shifted = a.iter().map(|t| t + 2100).collect::<Vec<_>>();
    assert!(
        evaluate(&a, &[a[..30].to_vec(), shifted.clone()], 960.)
            .unwrap()
            .is_some()
    );
    assert!(evaluate(&b, std::slice::from_ref(&a), 960.).is_err());
    assert!(evaluate(&a, &[a.clone(), shifted], 960.).is_err());
    assert!(evaluate(&a, &[b[..28].to_vec()], 960.).is_ok());
}

// Put an original SRT alongside a remux with the same track as mov_text.
// Verify acceptance, a known delay, and rejection of a same-span wrong track.
#[cfg(test)]
#[test]
#[ignore]
fn embedded_evidence_fixture() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_REFERENCE_FIXTURE").unwrap());
    let refs = mp4::references(&root.join("real.mp4"));
    let original = starts(&read(&root.join("real.srt")).unwrap());
    let dur = (*original.last().unwrap() as f64) / 1000. + 10.;
    assert!(refs.iter().any(|r| full_dialogue(r, dur)));
    eprintln!(
        "embedded={} original={} end={dur}",
        refs[0].len(),
        original.len()
    );
    for shift in [0, 1700, -2600] {
        let shifted = original.iter().map(|t| t + shift).collect::<Vec<_>>();
        let Timeline::Whole(fit) = evaluate(&shifted, &refs, dur).unwrap().unwrap() else {
            panic!()
        };
        eprintln!(
            "shift={shift} residual={} strength={:.3}",
            fit.offset + shift,
            fit.confidence
        );
        assert!((fit.offset + shift).abs() <= 100);
    }
    let mut wrong = original
        .iter()
        .map(|t| original[original.len() - 1] - t)
        .collect::<Vec<_>>();
    wrong.reverse();
    assert!(evaluate(&wrong, &refs, dur).is_err());
}

#[cfg(test)]
#[test]
#[ignore]
fn edited_rate_fixture() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
    let reference = mp4::reference(&root.join("cut.mp4")).unwrap();
    let text = read(&root.join("hgf.srt")).unwrap();
    let pal = retime(&text, 24. / 25., &[]).unwrap();
    let input = starts(&pal);
    let Some(Timeline::Edited(rate, parts)) = Timeline::find(&input, &reference) else {
        panic!("could not identify cut with rate change")
    };
    let result = retime(&pal, rate, &parts).unwrap();
    let target = starts(&text);
    let adjusted = starts(&result);
    assert_eq!(target.len(), adjusted.len());
    let errors = target
        .iter()
        .zip(&adjusted)
        .filter(|&(&t, &u)| {
            let offset = match t {
                0..1862000 => 0,
                1862000..3404000 => 7000,
                _ => 3000,
            };
            (u - t - offset).abs() > 350
        })
        .count();
    eprintln!(
        "PAL + two edits: cues={} errors>350ms={errors} rate={rate} {parts:?}",
        target.len()
    );
    assert_eq!(errors, 0);
}
