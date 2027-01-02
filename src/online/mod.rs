//! Opt-in, per-file subtitle lookup. No network setup on player startup.
mod archive;
mod catalog;
mod edition;
mod fansub;
#[cfg(test)]
mod fixtures;
mod http;
mod index;
mod index_db;
mod matching;
mod preference;
mod providers;
mod rosetta;
mod sync;
pub(crate) use sync::audio::Job;

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::SystemTime,
};

type Result<T> = std::result::Result<T, &'static str>;
const LOCAL: &str = "请打开本地视频";
const FAILED: &str = "字幕服务不可用";
const AUTH: &str = "请检查密钥或配额";
const INVALID: &str = "无法载入字幕";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SearchMode {
    Fingerprint,
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    Shooter,
    Open,
    Assrt,
}

#[derive(Default)]
pub struct Misses(u8);

impl Misses {
    pub fn offer_more(&self) -> bool {
        self.0 >= 3
    }
    pub(crate) fn completed(&mut self, empty: bool) {
        self.0 = if empty { self.0.saturating_add(1) } else { 0 };
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Target {
    Chinese(String),
    Local(PathBuf),
    LocalAlias(PathBuf),
    Url(String, i64),
    Open(u64),
    Assrt(u64),
}

#[derive(Debug)]
pub struct Candidate {
    pub label: String,
    target: Target,
    priority: Option<u8>,
    corroborate: Option<Box<Candidate>>,
    edition: edition::Edition,
    hint: Option<preference::Hint>,
}

impl Candidate {
    pub fn local(&self) -> bool {
        matches!(self.target, Target::Local(_) | Target::LocalAlias(_))
    }
    fn new(raw: String, target: Target) -> Self {
        // Never pass network text to the ASS overlay as formatting.
        let label = raw
            .chars()
            .take(160)
            .map(|ch| match ch {
                '{' | '}' | '\\' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => ' ',
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        Self {
            label,
            target,
            priority: None,
            hint: None,
            corroborate: None,
            edition: Default::default(),
        }
    }
}

fn format_of(bytes: &[u8]) -> Result<&'static str> {
    if bytes.contains(&0) {
        return Err(INVALID);
    }
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with("WEBVTT") && text.contains(" --> ") {
        return Ok("vtt");
    }
    if text.starts_with("[Script Info]") && text.contains("[Events]") && text.contains("Dialogue:")
    {
        return Ok("ass");
    }
    let mut lines = text.lines();
    let first = lines.next().ok_or(INVALID)?;
    let cue = if first.trim().parse::<u32>().is_ok() {
        lines.next().ok_or(INVALID)?
    } else {
        first
    };
    if let Some((a, b)) = cue.split_once("-->") {
        let timestamp = |s: &str| {
            let s = s.trim();
            s.len() == 12
                && s.bytes().enumerate().all(|(i, c)| match i {
                    2 | 5 => c == b':',
                    8 => matches!(c, b',' | b'.'),
                    _ => c.is_ascii_digit(),
                })
        };
        if timestamp(a) && timestamp(b) && lines.any(|line| !line.trim().is_empty()) {
            return Ok("srt");
        }
    }
    Err(INVALID)
}

pub struct Subtitle {
    pub path: PathBuf,
    pub title: String,
    pub delay_ms: i64,
    check_audio: bool,
    pub corrected: bool,
}

fn decode_bom(bytes: &[u8]) -> Result<std::borrow::Cow<'_, [u8]>> {
    // Some bilingual ASS releases are UTF-16. Decode only explicit BOMs,
    // then apply the same content checks as for ordinary text files.
    match bytes {
        [0xff, 0xfe, rest @ ..] | [0xfe, 0xff, rest @ ..] => {
            if rest.len() % 2 != 0 {
                return Err(INVALID);
            }
            let word = if bytes[0] == 0xff {
                u16::from_le_bytes
            } else {
                u16::from_be_bytes
            };
            let units = rest.chunks_exact(2).map(|pair| word([pair[0], pair[1]]));
            let decoded = char::decode_utf16(units)
                .collect::<std::result::Result<String, _>>()
                .map_err(|_| INVALID)?;
            Ok(std::borrow::Cow::Owned(decoded.into_bytes()))
        }
        _ => Ok(std::borrow::Cow::Borrowed(bytes)),
    }
}
impl Subtitle {
    fn save(bytes: &[u8], delay_ms: i64) -> Result<Self> {
        let decoded = decode_bom(bytes)?;
        let bytes = decoded.as_ref();
        let ext = format_of(bytes)?;
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|_| INVALID)?
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("zPlayer-{}-{stamp}.{ext}", std::process::id()));
        let mut options = OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut f = options
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| INVALID)?;
        let sub = Self {
            path,
            delay_ms,
            title: String::new(),
            check_audio: false,
            corrected: false,
        };
        let written = f.write_all(bytes);
        drop(f);
        written.map_err(|_| INVALID)?;
        Ok(sub)
    }
}

impl Drop for Subtitle {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

enum Reply {
    Search(Vec<Candidate>),
    List(Vec<Candidate>),
    Loaded(Subtitle),
}

#[cfg(test)]
fn download(target: Target, title: String, path: &Path) -> Result<Reply> {
    load(target, title, path, 0.)
}

// A catalog may mislabel a feature or double episode. Allow for credits,
// intros and common frame rates, but reject clearly different durations.
fn fits_duration(cues: &[i64], seconds: f64) -> bool {
    if cues.len() < 3 {
        return false;
    }
    if !seconds.is_finite() || seconds < 180. {
        return true;
    }
    let last = *cues.last().unwrap() as f64 / 1000.;
    // Avoid mistaking a shorter TV edit for a longer cut. Allow for
    // end credits and the usual 24/25 fps variation, particularly in shorts.
    if seconds >= 2400. {
        last >= seconds * 0.80 && last <= seconds * 1.05 + 15.
    } else {
        last >= seconds * 0.60 && last <= seconds * 1.10 + 20.
    }
}
#[cfg(test)]
fn load(target: Target, title: String, path: &Path, duration: f64) -> Result<Reply> {
    checked_load(
        target,
        title,
        path,
        duration,
        &mut sync::Evidence::default(),
    )
}
fn checked_load(
    target: Target,
    title: String,
    path: &Path,
    duration: f64,
    reference: &mut sync::Evidence,
) -> Result<Reply> {
    let alias = matches!(target, Target::LocalAlias(_));
    let chinese = matches!(target, Target::Chinese(_));
    let (url, delay) = match target {
        Target::Chinese(url) => (url, 0),
        Target::Local(file) | Target::LocalAlias(file) => {
            // Subtitle owns and deletes only its own temporary copy.
            use std::io::Read;
            let mut data = Vec::new();
            let limit = 2 * 1024 * 1024;
            let meta = file.symlink_metadata().map_err(|_| INVALID)?;
            if !meta.is_file() || meta.len() > limit {
                return Err(INVALID);
            }
            fs::File::open(file)
                .and_then(|f| f.take(limit + 1).read_to_end(&mut data))
                .map_err(|_| INVALID)?;
            if data.len() as u64 > limit {
                return Err(INVALID);
            }
            // A translated filename is weaker evidence than an exact match.
            // Check locally without sending any path or subtitle to a server.
            if alias {
                let bytes = decode_bom(&data)?;
                let text = std::str::from_utf8(&bytes).map_err(|_| INVALID)?;
                let cues = sync::starts(text);
                if !duration.is_finite()
                    || duration < 900.
                    || !fits_duration(&cues, duration)
                    || !index::chinese(&bytes)
                    || !sync::translated_throughout(text, duration, &cues)
                {
                    return Err(INVALID);
                }
                let mut sub = Subtitle::save(&bytes, 0)?;
                sub.check_audio = true;
                sub.corrected =
                    sync::align_parsed(path, &mut sub, duration, reference, text, &cues)?;
                sub.title = title;
                return Ok(Reply::Loaded(sub));
            }
            let mut sub = Subtitle::save(&data, 0)?;
            sub.title = title;
            return Ok(Reply::Loaded(sub));
        }
        Target::Assrt(id) => return providers::files(path, id).map(Reply::List),
        Target::Open(id) => (providers::open_link(id)?, 0),
        Target::Url(url, ms) => (url, ms),
    };
    let bytes = http::fetch(&url, "", None)?;
    let reviewed = url.starts_with(fansub::RAW);
    if reviewed && (!chinese || !fansub::verified(&url, &bytes)) {
        return Err(INVALID);
    }
    let bytes = decode_bom(&bytes)?;
    let parsed = if chinese {
        let text = std::str::from_utf8(&bytes).map_err(|_| INVALID)?;
        let cues = sync::starts(text);
        if !fits_duration(&cues, duration) {
            return Err(INVALID);
        }
        let translated = if reviewed {
            sync::reviewed_dialogue(text, duration, &cues)
        } else {
            index::chinese(&bytes) && sync::translated_throughout(text, duration, &cues)
        };
        if !translated {
            if url.starts_with("https://api.thesubtitledb.org/")
                && cues.len() >= 90
                && format_of(&bytes).is_ok()
            {
                reference.pack = Some(cues);
            }
            return Err(INVALID);
        }
        if rosetta::needs_reference(&url)
            && !reference
                .pack
                .as_ref()
                .is_some_and(|r| sync::same_episode(&cues, r))
        {
            return Err(INVALID);
        }
        Some((text, cues))
    } else {
        None
    };
    let mut sub = Subtitle::save(&bytes, delay)?;
    sub.check_audio = chinese;
    // Reuse the exact track that passed validation, including its cue index.
    sub.corrected = match parsed {
        Some((text, cues)) => sync::align_parsed(path, &mut sub, duration, reference, text, &cues)?,
        None => sync::align_checked(path, &mut sub, reference)?,
    };
    sub.title = title;
    Ok(Reply::Loaded(sub))
}

type Choice = (Target, String);
fn alternatives(rows: &[Candidate], index: usize) -> Vec<Choice> {
    if index != 0
        || rows.is_empty()
        || !matches!(rows[index].target, Target::Chinese(_))
        || rows[index].priority == Some(3)
    {
        return vec![];
    }
    let mut eligible = rows[1..]
        .iter()
        .filter(|r| matches!(r.target, Target::Chinese(_)) && r.priority.is_some_and(|n| n < 3))
        .filter(|r| rows[0].edition.same_cut(r.edition))
        // Keep alternate premiere years available for an explicit click.
        .filter(|r| {
            rows[0].edition.year != edition::YearHint::Same
                || r.edition.year != edition::YearHint::Different
        });
    // Reserve one slot for an independent host within the same cut.
    let mut backups: Vec<_> = eligible.clone().take(2).collect();
    // All numbered OpenSubtitles mirrors share a catalog. Treat Rosetta
    // and Commons as distinct from each other and from that catalog.
    let source = |r: &Candidate| match &r.target {
        Target::Chinese(u) if u.starts_with("https://api.thesubtitledb.org/") => 1,
        Target::Chinese(u) if u.starts_with("https://rosettasubs.mwatney.com/") => 2,
        Target::Chinese(u) if u.starts_with("https://commons.wikimedia.org/") => 3,
        Target::Chinese(u) if u.starts_with("https://raw.githubusercontent.com/") => 4,
        _ => 0,
    };
    if backups.len() == 2
        && backups.iter().all(|r| source(r) == source(&rows[0]))
        && let Some(other) = eligible
            .clone()
            .skip(2)
            .find(|r| source(r) != source(&rows[0]))
    {
        backups[1] = other;
    } else if backups.len() == 2
        && backups.iter().all(|r| source(r) == source(&rows[0]))
        && let Some(last) = eligible.next_back()
    {
        // Adjacent uploads often share one cut. Sample the other end of
        // the catalog only after the first three choices failed.
        if !backups.iter().any(|r| r.target == last.target) {
            backups.push(last);
        }
    }
    let mut result: Vec<_> = backups
        .into_iter()
        .map(|r| (r.target.clone(), r.label.clone()))
        .collect();
    if result.len() < 3
        && let Some(other) = &rows[0].corroborate
        && rows[0].edition.same_cut(other.edition)
    {
        result.push((other.target.clone(), other.label.clone()));
    }
    result
}
fn try_load(
    first: Choice,
    others: Vec<Choice>,
    path: &Path,
    duration: f64,
    cancelled: &AtomicBool,
) -> Result<Reply> {
    // An episode title does not distinguish a combined broadcast cut from
    // a shorter streaming cut. Do not download blind before mpv knows duration.
    if matches!(first.0, Target::Chinese(_)) && (!duration.is_finite() || duration <= 0.) {
        return Err(INVALID);
    }
    let mut reference = sync::Evidence::default();
    try_choices(
        std::iter::once(first).chain(others),
        cancelled,
        |target, title| checked_load(target, title, path, duration, &mut reference),
    )
}

fn try_choices<T>(
    choices: impl Iterator<Item = Choice>,
    cancelled: &AtomicBool,
    mut attempt: impl FnMut(Target, String) -> Result<T>,
) -> Result<T> {
    let mut error = INVALID;
    let mut denied = Vec::new();
    for (target, title) in choices {
        if cancelled.load(Ordering::Relaxed) {
            return Err(FAILED);
        }
        let host = match &target {
            Target::Chinese(url) => url
                .strip_prefix("https://")
                .and_then(|s| s.split_once('/'))
                .map(|(h, _)| h.to_owned()),
            _ => None,
        };
        if host.as_ref().is_some_and(|h| denied.contains(h)) {
            continue;
        }
        match attempt(target, title) {
            Err(AUTH) => {
                if let Some(h) = host {
                    denied.push(h)
                } else {
                    return Err(AUTH);
                }
                error = AUTH;
            }
            Err(FAILED) if error != AUTH => error = FAILED,
            Err(INVALID | FAILED) => {}
            result => return result,
        }
    }
    Err(error)
}

#[cfg(test)]
#[test]
fn restricted_host_does_not_block_independent_backup() {
    let choices = || {
        ["one", "one", "two", "two", "three"]
            .into_iter()
            .map(|h| (Target::Chinese(format!("https://{h}/sub")), h.to_owned()))
    };
    let mut seen = vec![];
    let cancelled = AtomicBool::new(false);
    let got = try_choices(choices(), &cancelled, |_, h| {
        seen.push(h.clone());
        if h == "one" {
            Err(AUTH)
        } else if h == "two" {
            Err(INVALID)
        } else {
            Ok(h)
        }
    });
    assert_eq!(got.as_deref(), Ok("three"));
    assert_eq!(seen, ["one", "two", "two", "three"]);
    cancelled.store(true, Ordering::Relaxed);
    assert_eq!(
        try_choices::<()>(choices(), &cancelled, |_, _| unreachable!()),
        Err(FAILED)
    );
}

#[cfg(test)]
#[test]
fn mismatched_cuts_and_manual_choices() {
    assert!(!fits_duration(&[0, 900, 2810000], 1440.));
    assert!(fits_duration(&[0, 900, 1350000], 1440.));
    assert!(!fits_duration(&[0, 900, 450000], 1440.));
    assert!(!fits_duration(&[], 0.));
    assert!(!fits_duration(&[0, 900, 2833000], 4500.));
    assert!(!fits_duration(&[0, 900, 7450000], 6900.));
    let local = Candidate::new("本地".into(), Target::Local("movie.srt".into()));
    let mut sub = Candidate::new("中文".into(), Target::Chinese("url".into()));
    sub.priority = Some(1);
    assert!(alternatives(&[local, sub], 0).is_empty());
    let rows: Vec<_> = ["a", "b", "c", "https://api.thesubtitledb.org/other"]
        .iter()
        .map(|s| Candidate {
            label: s.to_string(),
            target: Target::Chinese(s.to_string()),
            priority: Some(1),
            hint: None,
            corroborate: None,
            edition: Default::default(),
        })
        .collect();
    let choices = alternatives(&rows, 0);
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[1].0, rows[3].target);
    assert!(alternatives(&rows, 2).is_empty());
    let mut rows = rows;
    rows[3].target = Target::Chinese("https://rosettasubs.mwatney.com/sub/xyz.srt".into());
    assert_eq!(alternatives(&rows, 0)[1].0, rows[3].target);
}
#[derive(Default)]
pub struct Session {
    pub remember_groups: bool,
    path: String,
    pub source: Option<SearchMode>,
    pub more: bool,
    pub query: String,
    language: &'static str,
    cancelled: Option<Arc<AtomicBool>>,
    pub rows: Vec<Candidate>,
    pub page: usize,
    pub message: Option<&'static str>,
    pending: Option<JoinHandle<Result<Reply>>>,
    // Keep files alive for mpv re-selection. Dropped on unload.
    loaded: Vec<Subtitle>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl Session {
    fn cancel(&mut self) {
        if let Some(cancelled) = self.cancelled.take() {
            cancelled.store(true, Ordering::Relaxed);
        }
        self.pending = None;
    }

    pub fn web_search(&self, alternate: bool) -> Option<String> {
        if self.query.is_empty() {
            return None;
        }
        let key = providers::encode(&self.query);
        Some(if alternate {
            format!("https://www.opensubtitles.org/en/search2/sublanguageid-all/moviename-{key}")
        } else {
            format!("https://assrt.net/sub/?searchword={key}")
        })
    }

    pub fn dismiss(&mut self) {
        if self.more {
            self.more = false;
        } else {
            self.cancel();
            self.message = None;
        }
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub fn back(&mut self) {
        self.cancel();
        self.more = false;
        self.query.clear();
        self.source = None;
        self.rows.clear();
        self.page = 0;
        self.message = None;
    }

    pub fn search(
        &mut self,
        path: String,
        source: SearchMode,
        language: &'static str,
        tag: &str,
        date: &str,
    ) {
        if self.busy() {
            return;
        }
        // Freeze exactly the phrase shown on the preceding screen.
        let query = if source == SearchMode::Title {
            if self.path != path || self.query.is_empty() {
                self.back();
                return;
            }
            std::mem::take(&mut self.query)
        } else {
            Path::new(&path)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|stem| matching::with_date(stem, tag, date))
                .unwrap_or_default()
        };
        self.back();
        self.source = Some(source);
        if path.is_empty()
            || path.contains("://")
            || path.starts_with(r"\\")
            || path.starts_with("//")
        {
            self.message = Some(LOCAL);
            return;
        }
        self.path = path.clone();
        self.language = language;
        self.query = query;
        let remember = self.remember_groups;
        let title = (source == SearchMode::Title).then(|| self.query.clone());
        let flag = Arc::new(AtomicBool::new(false));
        self.cancelled = Some(flag.clone());
        self.start("正在找字幕…", move || {
            let mut rows = providers::find(Path::new(&path), title.as_deref(), language, || {
                flag.load(Ordering::Relaxed)
            })?;
            if source == SearchMode::Title {
                let stem = Path::new(&path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                providers::rank_release(&mut rows, language, stem);
                if remember && rows.len() > 1 && rows.iter().any(|r| r.hint.is_some()) {
                    preference::prefer(&mut rows, &preference::Hint::load());
                }
            } else {
                providers::rank(&mut rows, language);
            }
            // Distinguish unnamed Shooter files in final display order.
            if source == SearchMode::Fingerprint {
                for (i, row) in rows.iter_mut().enumerate() {
                    if matches!(row.target, Target::Url(..)) {
                        row.label = format!("{}   {}", i + 1, row.label);
                    }
                }
            }
            Ok(Reply::Search(rows))
        });
    }

    pub fn pick(&mut self, index: usize, duration: f64) {
        if self.busy() {
            return;
        }
        let Some(row) = self.rows.get(index) else {
            return;
        };
        let title = row.label.clone();
        let target = row.target.clone();
        let path = self.path.clone();
        let language = self.language;
        let flag = Arc::new(AtomicBool::new(false));
        self.cancelled = Some(flag.clone());
        let alternatives = alternatives(&self.rows, index);
        let status = if row.local() {
            "载入字幕"
        } else {
            "下载中"
        };
        self.start(status, move || {
            let mut result = try_load(
                (target, title),
                alternatives,
                Path::new(&path),
                duration,
                &flag,
            )?;
            if let Reply::List(rows) = &mut result {
                providers::rank(rows, language);
            }
            Ok(result)
        });
    }

    fn start(
        &mut self,
        status: &'static str,
        job: impl FnOnce() -> Result<Reply> + Send + 'static,
    ) {
        self.message = Some(status);
        match thread::Builder::new().spawn(job) {
            Ok(worker) => self.pending = Some(worker),
            Err(_) => self.message = Some(FAILED),
        }
    }

    // Dropping a session disconnects its worker. A late reply cannot attach to
    // another video, even if the same playlist entry is opened again.
    pub fn poll(
        &mut self,
        misses: &mut Misses,
        path: impl FnOnce() -> String,
        attach: impl FnOnce(&Subtitle) -> bool,
    ) -> bool {
        if !self.pending.as_ref().is_some_and(|t| t.is_finished()) {
            return false;
        }
        let reply = self.pending.take().unwrap().join().unwrap_or(Err(FAILED));
        if self.path != path() {
            self.back();
            return true;
        }
        if let Ok(Reply::Search(list)) = &reply {
            misses.completed(list.is_empty());
        }
        match reply {
            Ok(Reply::List(mut list)) | Ok(Reply::Search(mut list)) => {
                list.truncate(48);
                self.rows = list;
                self.page = 0;
                self.message = self.rows.is_empty().then_some("没有匹配的字幕");
            }
            Ok(Reply::Loaded(sub)) => {
                if attach(&sub) {
                    // Resolve the *loaded* label. A failed first candidate must
                    // not inherit credit for its backup. Ambiguous labels skip.
                    if self.remember_groups
                        && self.source == Some(SearchMode::Title)
                        && let Some(hint) = preference::selected(&self.rows, &sub.title)
                    {
                        hint.save();
                    }
                    self.back();
                    self.loaded.push(sub);
                } else {
                    self.message = Some(INVALID);
                }
            }
            Err(e) => self.message = Some(if e == AUTH { FAILED } else { e }),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &[u8] = b"1\r\n00:00:00,000 --> 00:00:03,100\r\nTest\r\n";

    #[test]
    fn only_completed_current_searches_change_the_streak() {
        let mut session = Session::default();
        session.path = "movie".into();
        let mut misses = Misses::default();
        let mut check = |reply: Result<Reply>, current: &'static str, expected| {
            session.start("正在找字幕…", move || reply);
            // A second click while busy must not start another lookup.
            session.search(String::new(), SearchMode::Fingerprint, "en", "", "");
            while !session.pending.as_ref().unwrap().is_finished() {
                thread::yield_now();
            }
            assert!(session.poll(&mut misses, || current.into(), |_| panic!()));
            assert_eq!(misses.0, expected);
            assert_eq!(misses.offer_more(), expected >= 3);
        };
        check(Ok(Reply::Search(vec![])), "movie", 1);
        check(Err(FAILED), "movie", 1);
        check(Ok(Reply::List(vec![])), "movie", 1);
        check(Ok(Reply::Search(vec![])), "other", 1);
        check(Ok(Reply::Search(vec![])), "movie", 2);
        check(Ok(Reply::Search(vec![])), "movie", 3);
        check(
            Ok(Reply::Search(vec![Candidate::new(
                "sub".into(),
                Target::Open(1),
            )])),
            "movie",
            0,
        );
    }

    #[test]
    fn web_search_uses_only_the_cleaned_phrase() {
        let mut session = Session::default();
        assert!(session.web_search(false).is_none());
        session.path = "private/Sample.S01E04.1080p.mkv".into();
        session.query = matching::title("Sample.S01E04.1080p");
        for other in [false, true] {
            let url = session.web_search(other).unwrap();
            assert!(url.ends_with("Sample%20S01E04"));
            assert!(!url.contains("private"));
        }
    }

    #[test]
    fn utf16_is_normalized_and_still_requires_a_real_subtitle() {
        let text = "[Script Info]\n[Events]\nDialogue: 双语 🎥";
        for big in [false, true] {
            let data: Vec<_> = std::iter::once(0xfeff)
                .chain(text.encode_utf16())
                .flat_map(|u| {
                    if big {
                        u.to_be_bytes()
                    } else {
                        u.to_le_bytes()
                    }
                })
                .collect();
            let sub = Subtitle::save(&data, -500).unwrap();
            assert_eq!(sub.delay_ms, -500);
            assert_eq!(sub.path.extension().unwrap(), "ass");
            assert_eq!(fs::read_to_string(sub.path.as_path()).unwrap(), text);
            assert!(Subtitle::save(&data[..data.len() - 1], 0).is_err());
        }
        assert!(Subtitle::save(&[255, 254, b'<', 0, b'>', 0], 0).is_err());
        assert!(Subtitle::save(&[255, 254, 0, 216], 0).is_err());
    }

    #[test]
    fn temporary_subtitles_are_private_and_removed() {
        let first = Subtitle::save(EXAMPLE, 0).unwrap();
        let path = first.path.clone();
        assert_eq!(fs::read(&path).unwrap(), EXAMPLE);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
        }
        drop(first);
        assert!(!path.exists());
        for invalid in [
            b"PK\x03\x04" as &[u8],
            b"#EXTM3U\nhttps://invalid",
            b"<html>\n --> \n",
            b"\0",
            b"1\n1 --> 2\n",
        ] {
            assert!(format_of(invalid).is_err());
        }
        assert_eq!(
            format_of(b"WEBVTT\n\n00:00.000 --> 00:01.000\nTest"),
            Ok("vtt")
        );
        assert_eq!(
            format_of(b"[Script Info]\n[Events]\nDialogue: ..."),
            Ok("ass")
        );
    }

    #[test]
    fn network_paths_never_spawn_a_worker() {
        for path in [
            "https://example.org/movie.mkv",
            r"\\server\file",
            "//server/share",
            "",
        ] {
            let mut request = Session::default();
            request.search(path.into(), SearchMode::Fingerprint, "en", "", "");
            assert!(!request.busy());
            assert_eq!(request.message, Some(LOCAL));
        }
    }

    #[test]
    fn cancel_and_file_changes_discard_late_results() {
        for cancel in [false, true] {
            let mut request = Session::default();
            request.path = "movie1".into();
            let sub = Subtitle::save(EXAMPLE, 0).unwrap();
            let path = sub.path.clone();
            request.start("下载中", move || Ok(Reply::Loaded(sub)));
            while !request.pending.as_ref().unwrap().is_finished() {
                thread::yield_now();
            }
            if cancel {
                request.back();
            }
            assert_eq!(
                request.poll(
                    &mut Misses::default(),
                    || "movie2".into(),
                    |_| panic!("stale subtitle")
                ),
                !cancel
            );
            assert!(!path.exists());
            assert!(!request.busy());
        }
    }
}

#[test]
fn missing_duration_does_not_select_a_cut_or_start_io() {
    for duration in [0., -1., f64::NAN, f64::INFINITY] {
        let first = (Target::Chinese("bad-url".into()), "example".into());
        assert!(matches!(
            try_load(
                first,
                vec![],
                Path::new(""),
                duration,
                &AtomicBool::new(false)
            ),
            Err(INVALID)
        ));
    }
    assert!(alternatives(&[], 0).is_empty());
}
