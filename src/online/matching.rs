//! Derive a search phrase locally. Only a deliberate title search may share it.
use std::path::Path;

// Conventional Chinese numerals in season/episode tags only.
fn number(s: &str) -> Option<(u32, &str)> {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    if n > 0 {
        return Some((s[..n].parse().ok()?, &s[n..]));
    }
    let digit = |ch| {
        "零一二三四五六七八九"
            .chars()
            .position(|d| d == ch)
            .map(|n| n as u32)
    };
    let mut tens = None;
    let mut units = None;
    let mut end = 0;
    for (i, c) in s.char_indices() {
        if c == '十' && tens.is_none() {
            tens = Some(units.take().unwrap_or(1) * 10);
        } else if let Some(n) = digit(c) {
            if units.replace(n).is_some() {
                return None;
            }
        } else {
            break;
        }
        end = i + c.len_utf8();
    }
    (end > 0).then_some((tens.unwrap_or(0) + units.unwrap_or(0), &s[end..]))
}

fn gap(s: &str) -> &str {
    s.trim_start_matches([' ', '.', '_', '-', '[', ']'])
}
fn episode_suffix(rest: &str) -> Option<u32> {
    let s = gap(rest);
    // Fansub releases frequently mix an English season with a Japanese episode.
    if let Some((n, rest)) = s.strip_prefix('第').and_then(number)
        && rest.starts_with(['話', '话', '集'])
        && (1..=999).contains(&n)
    {
        return Some(n);
    }
    let tail = s
        .strip_prefix("episode")
        .or_else(|| s.strip_prefix("ep"))
        .or_else(|| s.strip_prefix('e'))?;
    let (n, end) = number(gap(tail))?;
    (!end.starts_with(['p', 'i'])).then_some(n)
}

// Fansubs use both "2nd Season - 03" and "第2期 第3話". Never
// interpret a year, a version suffix or an unqualified ordinal as a season.
fn ordinal_marker(s: &str) -> Option<(u32, u32)> {
    let (n, rest) = number(s)?;
    if !(1..=99).contains(&n) {
        return None;
    }
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    let rest = rest.strip_prefix(suffix)?;
    let rest = gap(rest).strip_prefix("season")?;
    if let Some(ep) = episode_suffix(rest) {
        return Some((n, ep));
    }
    if !rest.trim_start().starts_with(['-', '[']) {
        return None;
    }
    let (ep, tail) = number(gap(rest))?;
    (ep > 0 && ep < 1000 && !tail.starts_with(char::is_alphanumeric)).then_some((n, ep))
}

// The UI has no way to specify a multi-episode edit. Refuse to silently
// reduce "S01E02E03", "1x02-03" or "第2-3集" to one ordinary episode.
pub(super) fn ambiguous_episode(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let mut marker = false;
    for token in lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty())
    {
        if matches!(token, "ova" | "oad" | "sp" | "ncop" | "nced")
            || (matches!(token, "special" | "specials") && episode(name).is_some())
            || ["sp", "ova", "oad"].iter().any(|p| {
                token
                    .strip_prefix(p)
                    .is_some_and(|s| !s.is_empty() && s.bytes().all(|x| x.is_ascii_digit()))
            })
        {
            return true;
        }
    }
    if lower.contains("特别篇") || lower.contains("特別篇") || lower.contains("番外篇") {
        return true;
    }
    for (i, ch) in lower.char_indices() {
        let tail = &lower[i + ch.len_utf8()..];
        let digits = match ch {
            'e' => gap(tail
                .strip_prefix("pisode")
                .or_else(|| tail.strip_prefix('p'))
                .unwrap_or(tail)),
            '第' | 'x' | '[' => tail,
            _ => continue,
        };
        let Some((n, rest)) = number(digits) else {
            continue;
        };
        if n > 999 || rest.starts_with(['p', 'i']) {
            continue;
        }
        if ch == '第' && rest.starts_with(['期', '季']) {
            continue;
        }
        if ch == 'e' && lower[..i].ends_with(char::is_alphabetic) {
            continue;
        }
        if ch == 'x' && !lower[..i].ends_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        // A half episode or recap must never become a regular integer episode.
        if let Some(fraction) = rest.strip_prefix(['.', '．']) {
            let end = fraction.trim_start_matches(|c: char| c.is_ascii_digit());
            let digits = fraction.len() - end.len();
            // A resolution such as .1080p is not a fraction. A second
            // unqualified one- or two-digit part is unsafe to round down.
            if digits > 0
                && (end.starts_with(['話', '话', '集', ']'])
                    || (digits <= 2 && (end.is_empty() || end.starts_with([' ', '.', '-', '_']))))
            {
                return true;
            }
        }
        let end = rest
            .strip_prefix(['集', '话', '話'])
            .unwrap_or(rest)
            .trim_start();
        let second = if let Some(rest) = end.strip_prefix(['-', '+', '&', '~', '至', '～']) {
            gap(rest)
        } else if end.starts_with(['e', 'x']) {
            end
        } else {
            ""
        };
        let second = second
            .strip_prefix("ep")
            .or_else(|| second.strip_prefix(['e', 'x', '第']))
            .unwrap_or(second);
        if let Some((m, end)) = number(second)
            && m <= 999
            && !end.starts_with(['p', 'i'])
        {
            return true;
        }
        // Two episode tags may be separated by spaces, translated labels
        // or punctuation. Never collapse a double feature to the first tag.
        if (ch == 'e' && !rest.starts_with(char::is_alphabetic))
            || (ch == '第' && rest.starts_with(['集', '話', '话']))
            || (ch == 'x'
                && !rest.starts_with(char::is_alphanumeric)
                && lower[..i]
                    .rsplit(|c: char| !c.is_alphanumeric())
                    .next()
                    .is_some_and(|s| s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit())))
        {
            if marker {
                return true;
            }
            marker = true;
        }
    }
    false
}

// Return the byte offset too, so a title touching its episode marker survives.
// Without an explicit season, keep the number unqualified until catalog lookup.
pub(super) fn episode(name: &str) -> Option<(usize, Option<u32>, u32)> {
    let lower = name.to_ascii_lowercase();
    for (i, c) in lower.char_indices() {
        let tail = &lower[i + c.len_utf8()..];
        match c {
            '0'..='9' if !lower[..i].ends_with(char::is_alphanumeric) => {
                if let Some((season, ep)) = ordinal_marker(&lower[i..]) {
                    return Some((i, Some(season), ep));
                }
            }
            's' => {
                if let Some((season, rest)) =
                    number(gap(tail.strip_prefix("eason").unwrap_or(tail)))
                    && season <= 99
                {
                    if let Some(ep) = episode_suffix(rest) {
                        return Some((i, Some(season), ep));
                    }
                    if let Some((ep, end)) = number(gap(rest))
                        && rest.trim_start().starts_with(['-', '['])
                        && ep < 1000
                        && !end.starts_with(char::is_alphanumeric)
                    {
                        return Some((i, Some(season), ep));
                    }
                }
            }
            'e' if !lower[..i].ends_with(char::is_alphanumeric) && tail.starts_with('p') => {
                if let Some(ep) = episode_suffix(&lower[i..]) {
                    return Some((i, None, ep));
                }
            }
            '第' => {
                let Some((n, rest)) = number(tail) else {
                    continue;
                };
                if rest.starts_with(['集', '话', '話']) {
                    return Some((i, None, n));
                }
                if let Some(rest) = rest.strip_prefix(['季', '期']).map(gap) {
                    if let Some(ep) = episode_suffix(rest) {
                        return Some((i, Some(n), ep));
                    }
                    if let Some((ep, end)) = number(rest.strip_prefix('第').unwrap_or(rest))
                        && end.starts_with(['集', '话', '話'])
                    {
                        return Some((i, Some(n), ep));
                    }
                }
            }
            'x' => {
                let prefix = &lower[..i];
                let season = prefix.rsplit(|c: char| !c.is_alphanumeric()).next()?;
                if (1..=2).contains(&season.len())
                    && let Ok(n) = season.parse()
                    && let Some((ep, end)) = number(tail)
                    && (1..=3).contains(&(tail.len() - end.len()))
                    && !end.starts_with(char::is_alphanumeric)
                {
                    return Some((i - season.len(), Some(n), ep));
                }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn year(word: &str) -> bool {
    word.len() == 4
        && word
            .parse::<u16>()
            .is_ok_and(|y| (1888..=2099).contains(&y))
}

pub(super) fn technical(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "480p"
            | "512kb"
            | "576p"
            | "720p"
            | "1080p"
            | "1080i"
            | "1440p"
            | "2160p"
            | "4320p"
            | "4k"
            | "8k"
            | "bluray"
            | "bdrip"
            | "webrip"
            | "webdl"
            | "remux"
            | "hdtv"
            | "x264"
            | "x265"
            | "hevc"
            | "av1"
            | "hdr10"
    )
}

// Old TV archives often use a short series code, absolute episode number,
// air date and finally the full episode title. Only strip this unambiguous
// prefix, not arbitrary numbers that might be part of a movie title.
fn dated_episode(stem: &str) -> Option<&str> {
    let mut parts = stem.splitn(4, '_');
    let series = parts.next()?;
    let episode = parts.next()?.to_ascii_lowercase();
    let mut date = parts.next()?.split('-');
    let name = parts.next()?;
    if series.is_empty()
        || episode.strip_prefix("ep")?.parse::<u16>().is_err()
        || !name.chars().any(char::is_alphabetic)
    {
        return None;
    }
    for max in [12, 31, 99] {
        let v = date.next()?;
        if v.len() != 2 || v.parse::<u8>().ok()? > max {
            return None;
        }
    }
    date.next().is_none().then_some(name)
}

// Fansub names like "Title [07v2] [1080p]". Never treat years, hash
// suffixes, aspect ratios or a bare number in a film title as an episode.
fn bracketed_number(stem: &str) -> Option<(usize, Option<u32>, u32)> {
    for (pos, _) in stem.match_indices('[') {
        let Some((tag, after)) = stem[pos + 1..].split_once(']') else {
            continue;
        };
        if !stem[..pos].chars().any(char::is_alphabetic) || !after.trim_start().starts_with('[') {
            continue;
        }
        let digits = match tag.split_once(['v', 'V']) {
            Some((d, v)) if v.len() == 1 && v.as_bytes()[0].is_ascii_digit() => d,
            _ => tag,
        };
        if (2..=3).contains(&digits.len())
            && let Ok(n @ 1..=999) = digits.parse::<u32>()
            && after.split(|c: char| !c.is_alphanumeric()).any(technical)
        {
            return Some((pos, None, n));
        }
    }
    None
}

fn release_title(stem: &str) -> String {
    // Normalize only release punctuation, latin letters and digits. Keep
    // the original path untouched and use the folded form solely for labels.
    let folded: String = stem
        .chars()
        .map(|c| match c {
            '！'..='～' => char::from_u32(c as u32 - 0xfee0).unwrap(),
            '【' => '[',
            '】' => ']',
            '　' => ' ',
            _ => c,
        })
        .collect();
    let stem = dated_episode(&folded).unwrap_or(&folded);
    // Keep bracketed titles unless the file also has an episode/release marker.
    let stem = if let Some((_, tail)) = stem.strip_prefix('[').and_then(|s| s.split_once(']'))
        && (episode(tail).is_some()
            || tail.contains(" - ") && tail.contains('[')
            || bracketed_number(tail).is_some())
        && tail.chars().any(char::is_alphabetic)
    {
        tail.trim()
    } else {
        stem
    };
    let mut result = String::new();
    let mut prev = None;
    for ch in stem.chars() {
        if ch.is_ascii_uppercase() && prev.is_some_and(|p: char| p.is_ascii_lowercase()) {
            result.push(' ');
        }
        result.push(ch);
        prev = Some(ch);
    }
    result
}

pub(super) fn title(stem: &str) -> String {
    let normalized = release_title(stem);
    let stem = normalized.as_str();
    if ambiguous_episode(stem) {
        return String::new();
    }
    let episode = episode(stem).or_else(|| bracketed_number(stem));
    let words = episode
        .map_or(stem, |(start, _, _)| &stem[..start])
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let mut keep = Vec::new();
    for (i, word) in words.iter().copied().enumerate() {
        if !keep.is_empty() {
            if technical(word)
                || matches!(word, "1024" | "1280" | "1920" | "2048" | "3840" | "4096")
                    && words.get(i + 1).is_some_and(|w| {
                        matches!(
                            w.to_ascii_lowercase().as_str(),
                            "stereo" | "surround" | "mono"
                        )
                    })
                || word.eq_ignore_ascii_case("web")
                    && words
                        .get(i + 1)
                        .is_some_and(|next| next.eq_ignore_ascii_case("dl"))
            {
                break;
            }
            if year(word) && !words.get(i + 1).is_some_and(|w| year(w)) {
                keep.push(word);
                break;
            }
        }
        if !keep.is_empty()
            && word.len() >= 2
            && word.len() <= 3
            && let Ok(n) = word.parse::<u16>()
            && stem.contains(&format!(" - {word} ["))
        {
            return format!("{} 第{n}集", keep.join(" "));
        }
        keep.push(word);
    }
    if let Some((_, season, ep)) = episode {
        let tag = match season {
            Some(season) => format!("S{season:02}E{ep:02}"),
            None => format!("第{ep}集"),
        };
        return format!("{} {tag}", keep.join(" ")).trim().to_owned();
    }
    if let Some(i) = keep
        .iter()
        .position(|word| word.eq_ignore_ascii_case("presents"))
        && i >= 1
        && keep.len() >= i + 3
    {
        return keep[i + 1..].join(" ");
    }
    keep.join(" ")
}

// A short code and resolution are poor search terms. Only use the local
// title tag when the file name gives little information. Never send a URL.
pub(super) fn phrase(stem: &str, tag: &str) -> String {
    let fallback = title(stem);
    if fallback.is_empty() || episode(&fallback).is_some() {
        return fallback;
    }
    let clean = tag.split(" - http").next().unwrap_or_default().trim();
    if clean.len() > 96
        || clean.contains(['/', '\\', ':', '@', '?', '#'])
        || clean.chars().any(char::is_control)
        || !clean.chars().any(char::is_alphabetic)
        || !compatible(stem, clean)
    {
        return fallback;
    }
    if fallback.chars().filter(|c| c.is_alphabetic()).count() > 2 {
        // Restore word boundaries only when the letters already agree.
        let short = clean.rsplit(" - ").next().unwrap_or("");
        let norm = |s: &str| {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        };
        // Restore an abbreviated first word only when the rest matches,
        // e.g. an archive uses "bb" in place of "Betty Boop".
        if let Some((abbr, rest)) = fallback.split_once(' ')
            && (2..=4).contains(&abbr.len())
            && abbr.chars().all(|c| c.is_ascii_alphabetic())
            && rest.chars().filter(|c| c.is_alphabetic()).count() >= 5
        {
            let mut words = short.split_whitespace();
            let initials: String = words
                .by_ref()
                .take(abbr.len())
                .filter_map(|s| s.chars().next())
                .collect();
            if initials.eq_ignore_ascii_case(abbr) && norm(rest) == norm(&words.collect::<String>())
            {
                return title(short);
            }
        }
        if norm(&fallback) == norm(short)
            && short.split_whitespace().count() > fallback.split_whitespace().count()
        {
            return title(short);
        }
        return fallback;
    }
    title(clean)
}

pub(super) fn with_date(stem: &str, tag: &str, date: &str) -> String {
    let mut query = phrase(stem, tag);
    let date = date.trim();
    if !query.is_empty()
        && year(date)
        && episode(&query).is_none()
        && !query.split_whitespace().any(year)
    {
        query.push(' ');
        query.push_str(date);
    }
    query
}

pub(super) fn compatible(stem: &str, other: &str) -> bool {
    if ambiguous_episode(stem) || ambiguous_episode(other) {
        return false;
    }
    let ep = episode(stem);
    let candidate = episode(other);
    if let (Some((_, sa, a)), Some((_, sb, b))) = (ep, candidate)
        && (a != b || sa.zip(sb).is_some_and(|(a, b)| a != b))
    {
        return false;
    }
    if ep.is_none() && candidate.is_some() {
        return false;
    }
    let date = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .skip(1)
            .find(|w| year(w))
            .and_then(|y| y.parse::<u16>().ok())
    };
    date(stem).zip(date(other)).is_none_or(|(a, b)| a == b)
}

pub(super) fn language_rank(label: &str, lang: &str) -> u8 {
    let lower = label.to_lowercase();
    let mut tags = lower.split(|c: char| !c.is_alphanumeric());
    let zh = lang.starts_with("zh");
    let simplified =
        lower.contains("简") || tags.clone().any(|x| matches!(x, "chs" | "hans" | "sc"));
    let traditional =
        lower.contains('繁') || tags.clone().any(|x| matches!(x, "cht" | "hant" | "tc"));
    let en = lower.contains("英文") || tags.clone().any(|x| matches!(x, "en" | "eng" | "english"));
    if zh
        && (lang == "zh-CN" && simplified
            || lang == "zh-TW" && traditional
            || lower.contains("双语"))
    {
        0
    } else if zh
        && (simplified
            || traditional
            || lower.contains("中文")
            || tags.clone().any(|t| matches!(t, "zh" | "chi" | "zho")))
    {
        1
    } else if lang == "en" && en || !zh && tags.any(|t| lang.split('-').next() == Some(t)) {
        0
    } else if zh && en || !zh && (simplified || traditional) {
        3
    } else {
        2
    }
}

// A matching file may be present but not share the entire release filename.
// Only scan after an explicit fingerprint miss. Never descend past known subtitle folders.
pub(super) fn nearby(path: &Path, lang: &str) -> Vec<super::Candidate> {
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        return vec![];
    };
    let query = title(stem).to_lowercase();
    let identity = |s: &str| {
        s.split_whitespace()
            .filter(|s| {
                !matches!(
                    *s,
                    "chs"
                        | "cht"
                        | "en"
                        | "eng"
                        | "zh"
                        | "cn"
                        | "hans"
                        | "hant"
                        | "简体"
                        | "繁体"
                        | "双语"
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    if query.chars().count() < 2 || !query.chars().any(char::is_alphabetic) {
        return vec![];
    }
    let Some(parent) = path.parent() else {
        return vec![];
    };
    let Ok(dir) = std::fs::read_dir(if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    }) else {
        return vec![];
    };
    let reviewed = super::index::local_key(&query);
    let edition = super::edition::Edition::parse(stem);
    if !edition.safe() || ambiguous_episode(stem) {
        return vec![];
    }
    let mut found = Vec::new();
    let mut folders = Vec::new();
    let mut inspect = |file: std::fs::DirEntry, folder: Option<&str>| {
        let Ok(name) = file.file_name().into_string() else {
            return;
        };
        let Some((base, ext)) = name.rsplit_once('.') else {
            return;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "srt" | "vtt" | "ass" | "ssa"
        ) || base.eq_ignore_ascii_case(stem)
            || !file.file_type().is_ok_and(|t| t.is_file())
        {
            return;
        }
        if !edition.same_cut(super::edition::Edition::parse(base)) {
            return;
        }
        let other = title(base).to_lowercase();
        let target = if compatible(stem, base) && identity(&other) == query {
            super::Target::Local(file.path())
        } else if lang.starts_with("zh")
            && reviewed.is_some_and(|key| super::index::local_key(&other) == Some(key))
            && !ambiguous_episode(base)
            && compatible(&query, &other)
        {
            super::Target::LocalAlias(file.path())
        } else {
            return;
        };
        let label = if let Some(subdir) = folder {
            format!("{subdir}/{name}")
        } else {
            name
        };
        found.push(super::Candidate::new(label, target));
    };
    for file in dir.take(512).flatten() {
        if folders.len() < 4
            && let Ok(name) = file.file_name().into_string()
            && (name.eq_ignore_ascii_case("subs")
                || name.eq_ignore_ascii_case("subtitles")
                || name == "字幕")
            && file
                .file_type()
                .is_ok_and(|kind| kind.is_dir() && !kind.is_symlink())
        {
            // Reject junctions and other Windows reparse points as well.
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if !file
                    .metadata()
                    .is_ok_and(|meta| meta.file_attributes() & 0x400 == 0)
                {
                    continue;
                }
            }
            folders.push((name, file.path()));
        } else {
            inspect(file, None);
        }
    }
    for (name, dir) in folders {
        if let Ok(files) = std::fs::read_dir(dir) {
            for file in files.take(128).flatten() {
                inspect(file, Some(&name));
            }
        }
    }
    found.sort_by_key(|row| language_rank(&row.label, lang));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_terms_keep_identifiers_but_not_release_noise() {
        assert_eq!(title("Sintel.2010.1080p.BluRay.x264-GROUP"), "Sintel 2010");
        assert_eq!(
            title("Forever.2014.S01E01.Pilot.1080p"),
            "Forever 2014 S01E01"
        );
        assert_eq!(title("三体.S1E9.WEB-DL"), "三体 S01E09");
        assert_eq!(title("1917.2019.2160p"), "1917 2019");
        assert_eq!(title("千与千寻 (2001) [1080p]"), "千与千寻 2001");
        assert!(!compatible("Dune.2021", "Dune.1984"));
        assert!(!compatible("Show.S01E10", "Show.S01E01"));
    }
    #[test]
    fn only_an_unambiguous_year_is_added_to_movies() {
        assert_eq!(with_date("Film", "", "1968"), "Film 1968");
        assert_eq!(with_date("Film.2015", "", "1968"), "Film 2015");
        assert_eq!(with_date("Film", "", "2020-05-01"), "Film");
        assert_eq!(with_date("Series S03E02", "", "2020"), "Series S03E02");
    }
    #[test]
    fn local_initials_are_expanded_only_with_a_matching_suffix() {
        assert_eq!(
            phrase(
                "bb_and_grampy_512kb",
                "Betty Boop And Grampy - http://example.com"
            ),
            "Betty Boop And Grampy"
        );
        assert_eq!(
            phrase("bb_and_grampy_512kb", "Betty Boop And Company"),
            "bb and grampy"
        );
    }
    #[test]
    fn tags_help_with_short_codes_without_sharing_urls() {
        assert_eq!(
            phrase(
                "ed_1024",
                "Elephants Dream - https://archive.org/details/ElephantsDream"
            ),
            "Elephants Dream"
        );
        assert_eq!(phrase("ed_1024", "https://example.org/private"), "ed 1024");
        assert_eq!(phrase("Show.S01E02", "Other title"), "Show S01E02");
        assert_eq!(phrase("42", "C:\\Users\\Private"), "42");
    }

    #[test]
    fn handles_release_names_without_guessing_acronyms() {
        assert_eq!(
            title("drag_ep018_11-06-52_The_Big_Seventeen_512kb"),
            "The Big Seventeen"
        );
        assert_eq!(title("Dragnet-theBigWill"), "Dragnet the Big Will");
        assert_eq!(title("sintel-2048-stereo_512kb"), "sintel");
        assert_eq!(title("Blade.Runner.2049.2017"), "Blade Runner 2049 2017");
        assert_eq!(
            title("[Group] Frieren - 03 [1080p] [A15B6A01]"),
            "Frieren 第3集"
        );
        assert_eq!(title("[Group] 日本語 S01E04 [1080p]"), "日本語 S01E04");
        assert_eq!(title("ed_1024"), "ed 1024");
        assert_eq!(
            title("MoviePowderPresentsHisGirlFriday_512kb"),
            "His Girl Friday"
        );
        assert_eq!(
            title("Sherlock.Holmes.1954.S01E01"),
            "Sherlock Holmes 1954 S01E01"
        );
    }

    #[test]
    fn qualified_seasons_win_over_absolute_numbers() {
        for name in [
            "[Group] Show 2nd Season - 03 [1080p]",
            "Show 第2期 第3話",
            "Show 2nd Season EP03",
        ] {
            assert_eq!(title(name), "Show S02E03", "{name}");
        }
        assert_eq!(title("Show 11th Season - 01 [720p]"), "Show S11E01");
        assert!(episode("Show 2th Season - 01").is_none());
        assert_eq!(title("Show S01E02-720p"), "Show S01E02");
        assert_eq!(title("Show 第25集"), "Show 第25集");
        for name in [
            "Show.S01E02E03",
            "Show 1x02-03",
            "Show S02E01-S02E02",
            "Show 第2-3集",
            "Show OVA [03] [1080p]",
            "Show SP02 第2话",
            "Show 特别篇 第1集",
        ] {
            assert_eq!(with_date(name, "Show", "2001"), "", "{name}");
            assert!(!compatible("Show S01E02", name));
        }
    }
    #[test]
    fn fansub_tags_and_unicode() {
        assert_eq!(title("【字幕组】作品名 [０７v2] [1080p]"), "作品名 第7集");
        assert_eq!(title("Title.Ｓ０２Ｅ０８.1080p"), "Title S02E08");
        assert_eq!(title("Movie [1995] [720p]"), "Movie 1995");
        assert_eq!(title("Movie 42"), "Movie 42");
    }
    #[test]
    fn seasons_and_absolute_numbers() {
        for input in [
            "三体 第二季第三集",
            "三体.S02.E03",
            "三体 Season 2 Episode 3",
            "三体 S2 - 03 [BD]",
            "三体第二季 EP03",
            "三体 S02EP03",
        ] {
            assert_eq!(title(input), "三体 S02E03", "{input}");
        }
        assert_eq!(title("作品第十二話"), "作品 第12集");
        assert_eq!(title("作品 EP105"), "作品 第105集");
        assert_eq!(title("作品 1920x1080"), "作品 1920x1080");
        assert!(!compatible("三体 第二季第三集", "三体 S1E03"));
    }
    #[test]
    fn episodes_share_one_query_across_release_formats() {
        for stem in [
            "三体S1E9",
            "三体.1x09.HD",
            "三体第1季第09集",
            "三体 第1季 第9話",
        ] {
            assert_eq!(title(stem), "三体 S01E09");
            assert!(compatible(stem, "三体.S01E09.chs"));
            assert!(!compatible(stem, "三体.S02E09"));
            assert!(!compatible(stem, "三体第10集"));
        }
        assert_eq!(title("三体第09集.1080p"), "三体 第9集");
        assert_eq!(title("Movie.1920x1080.x264"), "Movie 1920x1080");
        assert!(!compatible("Show.2014.S01E01", "Show.2020.S01E01"));
    }

    #[test]
    fn nearby_skips_other_cuts_and_ranks_languages() {
        let dir = std::env::temp_dir().join(format!("zplayer-near-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let names = [
            "Show.S01E02.cht.srt",
            "Show.S01E02.chs.ass",
            "Show.S01E20.srt",
            "Other.S01E02.srt",
            "Show.S01E02.zip",
        ];
        for n in names {
            std::fs::write(dir.join(n), "").unwrap();
        }
        let rows = nearby(&dir.join("Show.S01E02.WEB-DL.1080p.mkv"), "zh-CN");
        for n in names {
            std::fs::remove_file(dir.join(n)).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0].label.contains("chs"));
    }
}

#[test]
fn fansub_mixed_markers_and_half_episodes() {
    for file in [
        "[Group] Example S02 第03話 [1080p]",
        "Example Season 2 第三集",
        "Example 2nd Season 第３話",
    ] {
        assert_eq!(title(file), "Example S02E03", "{file}");
    }
    for file in [
        "Example S02 第03.5話",
        "Example S02E03.5 [1080p]",
        "Example 第２期 第３話～４話",
        "Example [03.5]",
    ] {
        assert_eq!(title(file), "", "{file}");
    }
    assert_eq!(title("Example.S01E02.1080p"), "Example S01E02");
}

#[test]
fn separate_and_fractional_episode_markers_never_select_the_first_episode() {
    for filename in [
        "Demo S02E03 第4話",
        "Demo 第三集 第四集",
        "Demo S02E03.25",
        "Demo 1x02 1x03",
        "Demo 第２話 第３話",
        "Demo S01E03.75.1080p",
    ] {
        assert_eq!(title(filename), "", "{filename}");
    }
    for filename in [
        "Demo.S02E03.1080p",
        "Demo S02 第3話 1920x1080",
        "Demo 2x03 [720p]",
        "Demo.S02E03.4K",
    ] {
        assert_eq!(title(filename), "Demo S02E03", "{filename}");
    }
}

#[test]
fn local_chinese_sidecars_respect_remake_season_and_episode() {
    let dir = std::env::temp_dir().join(format!("zp-classic-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let names = [
        "奇诺之旅 2003 S01E07.chs.ass",
        "奇諾之旅 2017 S01E07.chs.ass",
        "キノの旅 S01E07.ass",
        "奇诺之旅 2003 S01E06.ass",
        "奇诺之旅 2003 S01E07 OVA.ass",
        "蟲師 S01E07.ass",
    ];
    for n in names {
        std::fs::write(dir.join(n), b"").unwrap();
    }
    let rows = nearby(&dir.join("Kino no Tabi 2003 S01E07.mkv"), "zh-CN");
    let file = dir.join(names[0]);
    let try_alias = |data: &str| {
        std::fs::write(&file, data).unwrap();
        super::load(
            rows[0].target.clone(),
            rows[0].label.clone(),
            &dir.join("sample.mkv"),
            1440.,
        )
    };
    assert!(try_alias("1\n00:00:01,000 --> 00:00:03,000\n只有一句。").is_err());
    let full = (0..24)
        .map(|m| format!("{m}\n00:{m:02}:05,000 --> 00:{m:02}:10,000\n我今天在这里。\n\n"))
        .collect::<String>();
    assert!(try_alias(&full.replace("我今天在这里。", "English only")).is_err());
    assert!(matches!(try_alias(&full), Ok(super::Reply::Loaded(_))));
    assert!(nearby(&dir.join("Kino no Tabi 2003 S01E07 Extended.mkv"), "zh-CN").is_empty());
    let missing = nearby(&dir.join("Kino no Tabi S01E07.mkv"), "zh-CN");
    for n in names {
        std::fs::remove_file(dir.join(n)).unwrap();
    }
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, names[0]);
    assert!(missing.is_empty());
}
