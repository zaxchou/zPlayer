//! Last resort for dense dialogue without a reference. Short stereo PCM windows
//! go to a memory file or local pipe. Never send audio to a service.
use super::*;
use crate::mpv::{self, Event, Mpv};
use std::time::{Duration, Instant};

const SECS: usize = 90;
const RATE: usize = 20;
const SPAN: usize = 12 * RATE;
const SIZE: usize = SECS * RATE;
const MAX_BYTES: usize = (SECS + 1) * 32000;

#[cfg(target_os = "linux")]
fn sink() -> Option<(fs::File, String)> {
    use std::os::fd::FromRawFd;
    unsafe extern "C" {
        fn memfd_create(name: *const std::ffi::c_char, flags: u32) -> i32;
    }
    // SAFETY: the name is static, the returned descriptor is newly owned.
    let fd = unsafe { memfd_create(c"zPlayer-sync".as_ptr(), 1) };
    if fd < 0 {
        return None;
    }
    Some((
        unsafe { fs::File::from_raw_fd(fd) },
        format!("/proc/self/fd/{fd}"),
    ))
}
#[cfg(windows)]
fn sink() -> Option<(fs::File, String)> {
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_INBOUND},
        System::Pipes::{CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS},
    };
    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let name = format!(r"\\.\pipe\zPlayer-sync-{}-{nonce}", std::process::id());
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: wide is terminated and valid for the call. Only one local
    // writer can attach. The resulting inbound handle belongs to File.
    let h = unsafe {
        CreateNamedPipeW(
            wide.as_ptr(),
            PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_REJECT_REMOTE_CLIENTS,
            1,
            0,
            MAX_BYTES as u32,
            0,
            std::ptr::null(),
        )
    };
    if h == INVALID_HANDLE_VALUE {
        return None;
    }
    Some((unsafe { fs::File::from_raw_handle(h) }, name))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn sink() -> Option<(fs::File, String)> {
    None
}

fn energy(path: &str, aid: &str, at: f64, stop: &AtomicBool, until: Instant) -> Option<Vec<f64>> {
    let mut m = Mpv::new(mpv::library().ok()?).ok()?;
    // The sink must close before the decoder on early returns to unblock
    // a writer if the audio backend produces unexpected output.
    let (file, dest) = sink()?;
    for (key, value) in [
        (c"config", "no"),
        (c"load-scripts", "no"),
        (c"access-references", "no"),
        (c"audio-file-auto", "no"),
        (c"sub-auto", "no"),
        (c"vid", "no"),
        (c"sid", "no"),
        (c"ao", "pcm"),
        (c"ao-pcm-file", dest.as_str()),
        (c"ao-pcm-waveheader", "no"),
        (c"untimed", "yes"),
        (c"audio-channels", "stereo"),
        (c"audio-format", "s16"),
        (c"audio-samplerate", "8000"),
        (c"aid", aid),
    ] {
        m.option_text(key, value).ok()?;
    }
    m.option_text(c"start", &format!("{at:.3}")).ok()?;
    // Resamplers can finish a fraction of a frame short, especially at
    // time zero. Decode a short tail and analyse exactly SECS whole seconds.
    m.option_text(c"length", &format!("{SECS}.25")).ok()?;
    m.initialize().ok()?;
    m.loadfile(path, false).ok()?;
    let mut loaded = false;
    loop {
        if stop.load(Ordering::Relaxed) || Instant::now() > until {
            return None;
        }
        match m.wait(0.03) {
            Event::Failed(_) | Event::Shutdown => return None,
            Event::Loaded => loaded = true,
            Event::Other if loaded && m.get(c"idle-active") == "yes" => break,
            Event::Idle if loaded && m.get(c"idle-active") == "yes" => break,
            _ => {}
        }
    }
    drop(m);
    analyse(file)
}

// Speech is usually centred in a stereo mix. Compare rapid changes in the
// centre signal with those in the side signal to discount wide music and
// sustained bass. Dual-mono releases retain the original energy estimator.
fn analyse(file: impl Read) -> Option<Vec<f64>> {
    let mut input = std::io::BufReader::new(file.take(MAX_BYTES as u64));
    let mut levels = Vec::with_capacity(SIZE);
    let mut contrast = Vec::with_capacity(SIZE);
    let (mut centre, mut sides) = (0., 0.);
    let (mut prev_mid, mut prev_side) = (0., 0.);
    let mut block = [0u8; 1600];
    for _ in 0..SIZE {
        input.read_exact(&mut block).ok()?;
        let (mut power, mut spread, mut rise, mut wide) = (0., 0., 0., 0.);
        for pair in block.as_chunks::<4>().0 {
            let l = i16::from_le_bytes([pair[0], pair[1]]) as f64;
            let r = i16::from_le_bytes([pair[2], pair[3]]) as f64;
            let mid = (l + r) * 0.5;
            let side = (l - r) * 0.5;
            power += mid * mid;
            spread += side * side;
            rise += (mid - prev_mid) * (mid - prev_mid);
            wide += (side - prev_side) * (side - prev_side);
            (prev_mid, prev_side) = (mid, side);
        }
        centre += power;
        sides += spread;
        levels.push(power.ln_1p());
        contrast.push((rise / 400.).ln_1p() - 0.8 * (wide / 400.).ln_1p());
    }
    if std::io::copy(&mut input, &mut std::io::sink()).ok()? >= 32000 {
        return None;
    }
    if sides > centre * 0.015 {
        Some(contrast)
    } else {
        Some(levels)
    }
}
// Compare the subtitle activity mask against clipped log energy, and require
// a clear peak relative to plausible competing offsets.
fn peak(mut levels: Vec<f64>, mask: &[bool]) -> Option<(i64, f64, bool)> {
    let mut sorted = levels.clone();
    sorted.sort_unstable_by(f64::total_cmp);
    let lo = sorted[SIZE * 12 / 100];
    let hi = sorted[SIZE * 93 / 100];
    if hi - lo < 0.6 {
        return None;
    }
    for p in &mut levels {
        *p = p.clamp(lo, hi);
    }
    let mean = levels.iter().sum::<f64>() / SIZE as f64;
    let norm = levels
        .iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f64>()
        .sqrt();
    let mut scores = Vec::new();
    for frame in mask.windows(SIZE) {
        let mut n = 0;
        let mut signal = 0.;
        for (&active, p) in frame.iter().zip(&levels) {
            if active {
                n += 1;
                signal += p - mean;
            }
        }
        let frac = n as f64 / SIZE as f64;
        let score = if (0.08..0.96).contains(&frac) {
            signal / (norm * (n as f64 * (1. - frac)).sqrt())
        } else {
            0.
        };
        scores.push(score);
    }
    let (index, &highest) = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))?;
    let rival = scores
        .iter()
        .enumerate()
        .filter(|(k, _)| k.abs_diff(index) > 18)
        .map(|(_, s)| *s)
        .fold(0., f64::max);

    #[cfg(test)]
    eprintln!(
        "peak={} strength={highest:.3} margin={:.3}",
        (SPAN as i64 - index as i64) * 50,
        highest - rival
    );
    if highest < 0.10 || highest - rival < 0.02 || index == 0 || index == SPAN * 2 {
        return None;
    }
    Some((
        (SPAN as i64 - index as i64) * 50,
        highest,
        highest >= 0.20 && highest - rival >= 0.065,
    ))
}

fn compute(path: &str, aid: &str, track: &str, stop: &AtomicBool) -> Option<i64> {
    let mut cues: Vec<_> = track
        .lines()
        .filter_map(|line| {
            let (a, b) = line.split_once("-->")?;
            let (a, b) = (clock(a)?, clock(b)?);
            (b > a && b - a <= 15000).then_some((a, b))
        })
        .take(MAX_CUES + 1)
        .collect();
    cues.sort_unstable();
    if !(60..=MAX_CUES).contains(&cues.len()) || cues.last()?.0 - cues.first()?.0 < 450000 {
        return None;
    }
    let until = Instant::now() + Duration::from_secs(6);
    let mut offsets = vec![];
    let mut sum = 0.;
    let mut clear = 0;
    let mut previous = None;
    for percent in [3, 50, 94] {
        let at = (cues[cues.len() * percent / 100].0 / 1000 - 45).max(0);
        if previous.is_some_and(|p| at - p < SECS as i64) {
            return None;
        }
        previous = Some(at);
        let mut mask = vec![false; SIZE + 2 * SPAN];
        let pos = |ms: i64| {
            ((ms + 25) / 50 - at * 20 + SPAN as i64).clamp(0, (SIZE + 2 * SPAN) as i64) as usize
        };
        for &(a, b) in &cues {
            mask[pos(a)..pos(b)].fill(true);
        }
        #[cfg(test)]
        eprintln!("window {at}");
        let levels = energy(path, aid, at as f64, stop, until)?;
        let (delta, score, strong) = peak(levels, &mask)?;
        clear += usize::from(strong);
        if offsets.iter().any(|&prev| i64::abs_diff(prev, delta) > 350) {
            return None;
        }
        offsets.push(delta);
        sum += score;
    }
    offsets.sort_unstable();
    (clear >= 2 && sum > 0.70).then_some(offsets[1])
}

pub(crate) struct Job {
    worker: Option<JoinHandle<Option<i64>>>,
    stop: Arc<AtomicBool>,
    path: String,
    sid: String,
    aid: String,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
impl Job {
    pub(crate) fn start(m: &Mpv, sub: &Subtitle) -> Option<Self> {
        if !sub.check_audio || sub.delay_ms != 0 {
            return None;
        }
        let sid = m.get(c"sid");
        let aid = m.get(c"aid");
        if sid.parse::<u32>().is_err() || aid.parse::<u32>().is_err() {
            return None;
        }
        let path = m.get(c"path");
        if !matches!(
            Path::new(&path)
                .extension()?
                .to_str()?
                .to_ascii_lowercase()
                .as_str(),
            "mp4" | "mkv" | "avi" | "mov" | "webm"
        ) {
            return None;
        }
        let track = sub.path.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let audio = aid.clone();
        let file = path.clone();
        let worker = thread::Builder::new()
            .spawn(move || compute(&file, &audio, &read(&track)?, &signal))
            .ok()?;
        Some(Self {
            worker: Some(worker),
            stop,
            sid,
            aid,
            path,
        })
    }
    pub(crate) fn finished(&self) -> bool {
        self.worker.as_ref().is_some_and(|w| w.is_finished())
    }
    pub(crate) fn apply(mut self, m: &Mpv) -> bool {
        if self.path != m.get(c"path")
            || self.sid != m.get(c"sid")
            || self.aid != m.get(c"aid")
            || m.read_number(c"sub-delay").abs() > 0.001
        {
            return false;
        }
        let Some(ms) = self.worker.take().and_then(|w| w.join().ok()).flatten() else {
            return false;
        };
        ms.abs() >= 500
            && m.cmd(&[
                "set",
                "file-local-options/sub-delay",
                &(ms as f64 / 1000.).to_string(),
            ])
            .is_ok()
    }
}

#[cfg(test)]
#[test]
fn silence_and_repetitive_pulses_have_no_unique_alignment() {
    let mask: Vec<_> = (0..SIZE + 2 * SPAN).map(|i| i % 100 < 50).collect();
    assert!(peak(vec![1.; SIZE], &mask).is_none());
    let levels: Vec<_> = (0..SIZE)
        .map(|i| if i % 100 < 50 { 3. } else { 1. })
        .collect();
    assert!(peak(levels, &mask).is_none());
}

#[cfg(test)]
#[test]
#[ignore = "Open movie audio, repeated in-memory samples"]
fn live_audio() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
    let path = root.join("../videos/MoviePowderPresentsHisGirlFriday_512kb.mp4");
    let text = read(&root.join("hgf.srt")).unwrap();
    exercise_audio(&path, &text);
}

#[cfg(test)]
#[test]
#[ignore = "Requires the mixed stereo Elephants Dream release"]
fn live_audio_music() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
    let open = PathBuf::from(std::env::var_os("ZPLAYER_SUBTITLE_FIXTURES").unwrap());
    let text = read(&root.join("ed.srt")).unwrap();
    exercise_audio(&open.join("ed_1024.mp4"), &text);
    // Same duration class, unrelated stereo mix. Never apply an accidental peak.
    let unrelated = open.join("tears_of_steel_720p.mp4");
    let wrong = compute(
        unrelated.to_str().unwrap(),
        "1",
        &text,
        &AtomicBool::new(false),
    );
    assert!(wrong.is_none(), "unrelated audio accepted: {wrong:?}");
}

#[cfg(test)]
fn exercise_audio(path: &Path, text: &str) {
    let delta = compute(path.to_str().unwrap(), "1", text, &AtomicBool::new(false));
    eprintln!("audio delta={delta:?}");
    assert!(delta.is_some_and(|d| d.abs() < 400));
    for seconds in [-3, 2] {
        let ts = |n: i64| {
            let t = n + seconds * 1000;
            format!(
                "{:02}:{:02}:{:02},{:03}",
                t / 3600000,
                t / 60000 % 60,
                t / 1000 % 60,
                t % 1000
            )
        };
        let shifted = text
            .lines()
            .filter_map(|line| {
                let (a, b) = line.split_once("-->")?;
                Some(format!("{} --> {}\n", ts(clock(a)?), ts(clock(b)?)))
            })
            .collect::<String>();
        let d = compute(
            path.to_str().unwrap(),
            "1",
            &shifted,
            &AtomicBool::new(false),
        );
        eprintln!("shift {seconds}s audio result {d:?}");
        assert!(d.is_some_and(|t| (t + seconds * 1000).abs() < 400));
    }
}

#[cfg(test)]
#[test]
#[ignore = "Requires public His Girl Friday release, real SRT and libmpv"]
fn live_audio_player_applies_offset_and_respects_manual_delay() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
    let path = root.join("../videos/MoviePowderPresentsHisGirlFriday_512kb.mp4");
    let text = read(&root.join("hgf.srt")).unwrap();
    let mut shifted = String::new();
    for line in text.lines() {
        if let Some((a, b)) = line.split_once("-->") {
            let ts = |n: i64| {
                let t = n + 2000;
                format!(
                    "{:02}:{:02}:{:02},{:03}",
                    t / 3600000,
                    t / 60000 % 60,
                    t / 1000 % 60,
                    t % 1000
                )
            };
            shifted.push_str(&format!(
                "{} --> {}",
                ts(clock(a).unwrap()),
                ts(clock(b).unwrap())
            ));
        } else {
            shifted.push_str(line);
        }
        shifted.push('\n');
    }
    let mut sub = Subtitle::save(shifted.as_bytes(), 0).unwrap();
    sub.check_audio = true;
    let mut m = Mpv::new(mpv::library().unwrap()).unwrap();
    for (k, v) in [
        (c"vo", c"null"),
        (c"ao", c"null"),
        (c"pause", c"yes"),
        (c"sub-auto", c"no"),
        (c"config", c"no"),
    ] {
        m.option(k, v).unwrap();
    }
    m.initialize().unwrap();
    m.loadfile(path.to_str().unwrap(), false).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    while !matches!(m.wait(0.05), Event::Restart) {
        assert!(Instant::now() < until);
    }
    m.cmd(&["sub-add", sub.path.to_str().unwrap(), "select", "Chinese"])
        .unwrap();
    for manual in [true, false] {
        m.cmd(&["set", "file-local-options/sub-delay", "0"])
            .unwrap();
        let job = Job::start(&m, &sub).expect("new subtitle must be active");
        if manual {
            m.cmd(&["set", "file-local-options/sub-delay", "0.1"])
                .unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while !job.finished() {
            assert!(Instant::now() < deadline);
            m.wait(0.05);
        }
        assert_eq!(job.apply(&m), !manual);
        let delay = m.read_number(c"sub-delay");
        eprintln!("player delay={delay}, manual={manual}");
        assert!((delay - if manual { 0.1 } else { -2. }).abs() < if manual { 0.001 } else { 0.4 });
    }
}
