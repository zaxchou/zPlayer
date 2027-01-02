//! Per-user preferences and bounded local file history. No timers or network access.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const PROFILE: &str = if cfg!(feature = "dev-preview") {
    "zPlayer-Dev"
} else {
    "zPlayer"
};

pub fn directory() -> io::Result<PathBuf> {
    let base = if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.filter(|p| p.is_absolute())
        .map(|p| p.join(PROFILE))
        .ok_or_else(|| io::Error::other("missing config directory"))
}

// Normal settings fit in 512 bytes, and 128 saved positions in 4 KiB.
// Avoid sizing allocations from file metadata, especially for redirected
// AppData. Detect overflow instead of accepting a partial final record.
pub(crate) fn read_small(path: &Path, limit: usize) -> io::Result<String> {
    use io::Read;
    let file = fs::File::open(path)?;
    let mut data = String::with_capacity(limit.min(512));
    file.take(limit as u64 + 1).read_to_string(&mut data)?;
    if data.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(data)
}

// Only consulted on the first usable home screen. Opening a media file
// directly never waits for a release check or writes to the profile here.
pub(crate) fn new_release() -> bool {
    if cfg!(feature = "dev-preview") {
        return false;
    }
    let Ok(root) = directory() else { return false };
    let marker = root.join("seen-version");
    let previous = read_small(&marker, 64).ok();
    let current = env!("CARGO_PKG_VERSION");
    if previous.as_deref() == Some(current) {
        return false;
    }
    let upgrade = match previous.as_deref() {
        Some(old) => match newer(current, old) {
            Some(false) => return false, // don't lower the watermark on rollback
            other => other.unwrap_or(false),
        },
        None => {
            // 1.4.1 did not track the installed version. Its updater removes
            // last-update when a package is ready, but leaves the cache folder.
            let existing = root.join("last-update").is_file()
                || read_small(&root.join("settings.ini"), 16 * 1024)
                    .is_ok_and(|s| s.lines().any(|l| l.starts_with("auto_restart=")));
            #[cfg(windows)]
            let existing = existing
                || std::env::var_os("LOCALAPPDATA")
                    .is_some_and(|p| std::path::PathBuf::from(p).join("zPlayer/updates").is_dir());
            existing
        }
    };
    write(&marker, current).is_ok() && upgrade
}

fn newer(current: &str, old: &str) -> Option<bool> {
    fn parts(version: &str) -> Option<[u32; 3]> {
        let mut fields = version.trim().split('.');
        let triple = [
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
        ];
        fields.next().is_none().then_some(triple)
    }
    Some(parts(current)? > parts(old)?)
}

const HISTORY_LIMIT: usize = 64 * 1024;

pub(crate) fn write(path: &Path, data: &str) -> io::Result<()> {
    use std::io::Write;
    // Work beside the destination so the final rename stays on one volume.
    // Never open an existing path for writing, including a stale temp file.
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    for suffix in 0..16 {
        let tmp = parent.join(format!(".zplayer-{}-{suffix}.tmp", std::process::id()));
        let mut file = match fs::File::create_new(&tmp) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            other => other?,
        };
        let result = file.write_all(data.as_bytes());
        drop(file);
        let result = result.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        return result;
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

pub use crate::i18n::Language;

pub const SPEEDS: [f64; 12] = [
    0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0,
];

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum FontSize {
    Small,
    Smaller,
    #[default]
    Normal,
    Bigger,
    Large,
    Pixels(u8),
}

impl FontSize {
    pub const MIN: u8 = 12;
    pub const MAX: u8 = 26;

    // Preserve the five original settings on disk, including explicit 100%.
    pub fn from_px(px: u8) -> Self {
        match px {
            16 => Self::Small,
            18 => Self::Smaller,
            20 => Self::Normal,
            23 => Self::Bigger,
            26 => Self::Large,
            Self::MIN..=Self::MAX => Self::Pixels(px),
            _ => Self::Small,
        }
    }

    pub fn px(self) -> u8 {
        match self {
            Self::Small => 16,
            Self::Smaller => 18,
            Self::Normal => 20,
            Self::Bigger => 23,
            Self::Large => 26,
            Self::Pixels(px) => px,
        }
    }

    fn percent(self) -> i32 {
        i32::from(self.px()) * 5
    }

    pub fn adjust(self, size: i32) -> i32 {
        (size * self.percent() + 50) / 100
    }

    // Largest input whose rounded, scaled size still fits the available space.
    pub fn fit(self, size: i32, limit: i32) -> i32 {
        size.min((limit * 100 + 49) / self.percent())
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Behavior {
    pub folder: bool,
    pub min_pause: bool,
    pub pin: bool,
    pub mini: bool,
    pub end_home: bool,
    pub tracks: bool,
}
impl Behavior {
    pub fn keys(&self) -> [(&'static str, bool); 6] {
        [
            ("folder_auto", self.folder),
            ("min_pause", self.min_pause),
            ("pin", self.pin),
            ("mini", self.mini),
            ("end_home", self.end_home),
            ("remember_tracks", self.tracks),
        ]
    }
    pub fn toggle(&mut self, key: &str) -> bool {
        let target = match key {
            "folder_auto" => &mut self.folder,
            "min_pause" => &mut self.min_pause,
            "pin" => &mut self.pin,
            "mini" => &mut self.mini,
            "end_home" => &mut self.end_home,
            "remember_tracks" => &mut self.tracks,
            _ => return false,
        };
        *target = !*target;
        true
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UpdateSource {
    #[default]
    Auto,
    GitHub,
    Gitee,
}

impl UpdateSource {
    pub fn code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::GitHub => "github",
            Self::Gitee => "gitee",
        }
    }
    pub fn parse(value: &str) -> Self {
        match value {
            "github" => Self::GitHub,
            "gitee" => Self::Gitee,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub lang: Language,
    pub follow_system: bool,
    pub font_size: FontSize,
    pub compact: bool,
    pub full_view: bool,
    pub light: bool,
    pub keyboard_toolbar: bool,
    pub resume: bool,
    pub repeat: bool,
    pub clear_playlist: bool,
    pub update_source: UpdateSource,
    pub auto_update: bool,
    pub auto_restart: bool,
    pub gpu_queue: u8,
    pub zero_copy: bool,
    pub remember_volume: bool,
    pub volume: u8,
    pub start_volume: u8,
    pub max_volume: u8,
    pub feedback: u8,
    pub behavior: Behavior,
    pub shortcuts: crate::shortcuts::Keys,
    pub window_mode: u8,
    pub mouse: crate::gesture::Map,
    pub jpeg: bool,
    pub screenshot_dir: Option<PathBuf>,
    pub jump: u8,
    // None keeps mpv's live speed across files, as in older profiles.
    pub default_speed: Option<f64>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Language::Hans,
            follow_system: true,
            font_size: FontSize::Small,
            compact: false,
            full_view: false,
            light: false,
            keyboard_toolbar: false,
            resume: true,
            repeat: false,
            clear_playlist: true,
            update_source: UpdateSource::Auto,
            auto_update: !cfg!(feature = "dev-preview"),
            auto_restart: false,
            gpu_queue: 0,
            zero_copy: false,
            remember_volume: true,
            volume: 100,
            start_volume: 100,
            max_volume: 100,
            feedback: 1,
            shortcuts: Default::default(),
            behavior: Behavior::default(),
            window_mode: 0,
            mouse: Default::default(),
            jpeg: false,
            screenshot_dir: None,
            jump: 5,
            default_speed: None,
        }
    }
}
impl Settings {
    pub fn initial_volume(&self) -> u8 {
        if self.remember_volume {
            self.volume.min(self.max_volume)
        } else {
            self.start_volume
        }
    }
    pub fn set_language(&mut self, choice: Option<Language>) {
        self.follow_system = choice.is_none();
        self.lang = choice.unwrap_or_else(Language::system);
    }
    fn parse(data: &str) -> Self {
        let mut s = Self::default();
        let mut language = None;
        for (key, v) in data.lines().filter_map(|l| l.split_once('=')) {
            match (key, v) {
                ("screenshot_format", "jpg") => s.jpeg = true,
                ("screenshot_dir", path) if Path::new(path).is_absolute() => {
                    s.screenshot_dir = Some(path.into())
                }
                ("window_mode", "1" | "2" | "3") => s.window_mode = v.parse().unwrap_or(0),
                ("mouse", value) => s.mouse.read(value),
                ("shortcuts", skeys) => s.shortcuts = crate::shortcuts::Keys::read(skeys),
                ("language", code) => language = Language::parse(code),
                ("font_size", "90") => s.font_size = FontSize::Smaller,
                ("font_size", "115") => s.font_size = FontSize::Bigger,
                ("font_size", "small") => s.font_size = FontSize::Small,
                ("font_size", "large") => s.font_size = FontSize::Large,
                ("font_size", "normal") => s.font_size = FontSize::Normal,
                ("font_size", value) => {
                    if let Some(px) = value.strip_suffix("px").and_then(|v| v.parse().ok()) {
                        s.font_size = FontSize::from_px(px)
                    }
                }
                ("full_view", "true") => s.full_view = true,
                ("density", "compact") => s.compact = true,
                ("theme", "light") => s.light = true,
                ("keyboard_toolbar", "true") => s.keyboard_toolbar = true,
                ("resume", "false") => s.resume = false,
                ("gpu_queue", "1") => s.gpu_queue = 1,
                ("gpu_queue", "2") => s.gpu_queue = 2,
                ("zero_copy", "true") => s.zero_copy = true,
                ("update_source", value) => s.update_source = UpdateSource::parse(value),
                ("auto_update", "false") => s.auto_update = false,
                ("auto_update", "true") => s.auto_update = true,
                ("auto_restart", "true") => s.auto_restart = true,
                ("clear_playlist", "false") => s.clear_playlist = false,
                ("repeat", "true") => s.repeat = true,
                ("remember_volume", "false") => s.remember_volume = false,
                ("default_speed", n) => {
                    s.default_speed = n.parse().ok().filter(|rate| SPEEDS.contains(rate));
                }
                ("folder_auto", "true") => s.behavior.folder = true,
                ("min_pause", "true") => s.behavior.min_pause = true,
                ("pin", "true") => s.behavior.pin = true,
                ("mini", "true") => s.behavior.mini = true,
                ("remember_tracks", "true") => s.behavior.tracks = true,
                ("end_home", "true") => s.behavior.end_home = true,
                ("feedback", "0" | "2") => s.feedback = v.parse().unwrap_or(1),
                ("volume", n) => s.volume = n.parse::<u8>().unwrap_or(100),
                ("max_volume", "125" | "150" | "200") => s.max_volume = v.parse().unwrap_or(100),
                ("start_volume", "0" | "20" | "40" | "60" | "80") => {
                    s.start_volume = v.parse().unwrap_or(100)
                }
                ("jump", "3" | "5" | "10" | "30") => s.jump = v.parse().unwrap_or(5),
                _ => (),
            }
        }
        s.volume = s.volume.min(s.max_volume);
        s.set_language(language);
        s
    }
    pub fn load() -> Self {
        let Ok(root) = directory() else {
            return Self::parse("");
        };
        if let Ok(data) = read_small(&root.join("settings.ini"), 16 * 1024) {
            return Self::parse(&data);
        }
        Self {
            lang: Language::system(),
            keyboard_toolbar: read_small(&root.join("keyboard-toolbar"), 1).is_ok_and(|v| v == "1"),
            ..Self::default()
        }
    }
    fn encode(&self) -> String {
        let custom;
        let font = match self.font_size {
            FontSize::Small => "small",
            FontSize::Smaller => "90",
            FontSize::Normal => "normal",
            FontSize::Bigger => "115",
            FontSize::Large => "large",
            FontSize::Pixels(px) => {
                custom = format!("{px}px");
                &custom
            }
        };
        let density = if self.compact {
            "compact"
        } else {
            "comfortable"
        };
        let mut data = format!(
            "language={}\nfont_size={font}\ndensity={density}\ntheme={}\nkeyboard_toolbar={}\nresume={}\nrepeat={}\nclear_playlist={}\nremember_volume={}\nvolume={}\njump={}\nupdate_source={}\nauto_update={}\nauto_restart={}\nzero_copy={}\ngpu_queue={}\n",
            if self.follow_system {
                "system"
            } else {
                self.lang.code()
            },
            if self.light { "light" } else { "dark" },
            self.keyboard_toolbar,
            self.resume,
            self.repeat,
            self.clear_playlist,
            self.remember_volume,
            self.volume,
            self.jump,
            self.update_source.code(),
            self.auto_update,
            self.auto_restart,
            self.zero_copy,
            self.gpu_queue
        );
        data.push_str(&format!(
            "max_volume={}\nstart_volume={}\n",
            self.max_volume, self.start_volume
        ));
        data.push_str(&format!("feedback={}\n", self.feedback));
        for (key, on) in self.behavior.keys() {
            if on {
                data.push_str(&format!("{key}=true\n"));
            }
        }
        if self.shortcuts != Default::default() {
            data.push_str(&format!("shortcuts={}\n", self.shortcuts.encode()))
        }
        if self.full_view {
            data.push_str("full_view=true\n");
        }
        if self.window_mode != 0 {
            data.push_str(&format!("window_mode={}\n", self.window_mode))
        }
        if self.mouse != Default::default() {
            data.push_str(&format!("mouse={}\n", self.mouse.encode()))
        }
        if self.jpeg {
            data.push_str("screenshot_format=jpg\n");
        }
        if let Some(dir) = self
            .screenshot_dir
            .as_ref()
            .and_then(|d| d.to_str())
            .filter(|s| !s.contains(['\n', '\r']) && s.len() < 8192)
        {
            data.push_str(&format!("screenshot_dir={dir}\n"));
        }
        if let Some(rate) = self.default_speed {
            use std::fmt::Write;
            let _ = writeln!(data, "default_speed={rate}");
        }
        data
    }
    pub fn save(&self) -> io::Result<()> {
        write(&directory()?.join("settings.ini"), &self.encode())
    }
}

// Stable file identifier for local lookup only. No path strings in the history.
pub fn video_id(file: &str) -> Option<u64> {
    if file.contains("://") {
        return None;
    }
    #[cfg(windows)]
    let path = std::path::absolute(file).ok()?;
    #[cfg(not(windows))]
    let path = fs::canonicalize(file).ok()?;
    let meta = path.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let name = path.to_string_lossy();
    let modified = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some(
        name.bytes()
            .map(|b| {
                if cfg!(windows) {
                    b.to_ascii_lowercase()
                } else {
                    b
                }
            })
            .chain(meta.len().to_le_bytes())
            .chain(modified.to_le_bytes())
            .fold(0xcbf29ce484222325_u64, |acc, b| {
                (acc ^ u64::from(b)).wrapping_mul(0x100000001b3)
            }),
    )
}

fn records(data: &str) -> impl Iterator<Item = (u64, f64)> + '_ {
    data.lines()
        .filter_map(|l| {
            let (key, pos) = l.split_once(' ')?;
            let t = pos.parse::<f64>().ok()?;
            if !t.is_finite() || t < 3. {
                return None;
            }
            Some((u64::from_str_radix(key, 16).ok()?, t))
        })
        .take(128)
}
pub fn history() -> String {
    directory()
        .and_then(|dir| read_small(&dir.join("positions"), HISTORY_LIMIT))
        .unwrap_or_default()
}

pub fn resume_point(path: &str, data: &str) -> (Option<u64>, Option<f64>) {
    // When history is empty, defer file identity until unload. This avoids a
    // second file open during startup, particularly on a sleeping network drive.
    let mut entries = records(data).peekable();
    if entries.peek().is_none() {
        return (None, None);
    }
    let id = video_id(path);
    let pos = id.and_then(|key| entries.find(|r| r.0 == key).map(|r| r.1));
    (id, pos)
}
fn resumable(pos: f64, duration: f64) -> bool {
    pos.is_finite()
        && duration.is_finite()
        && pos >= 3.
        && pos < duration - (duration * 0.05).min(10.)
}
pub fn remember(
    known_id: Option<u64>,
    resolve: impl FnOnce() -> Option<u64>,
    pos: f64,
    duration: f64,
) -> io::Result<()> {
    let path = directory()?.join("positions");
    let data = match read_small(&path, HISTORY_LIMIT) {
        Ok(data) => data,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    if let Some(next) = update_history(&data, known_id, resolve, pos, duration) {
        write(&path, &next)?;
    }
    Ok(())
}

fn update_history(
    data: &str,
    known_id: Option<u64>,
    resolve: impl FnOnce() -> Option<u64>,
    pos: f64,
    duration: f64,
) -> Option<String> {
    use std::fmt::Write;
    let save = resumable(pos, duration);
    // A quick preview with no previous history cannot add or remove a row.
    // Don't reopen the media file just to calculate a key we won't use.
    if !save && data.is_empty() {
        return None;
    }
    let id = known_id.or_else(resolve)?;
    if !save && !records(data).any(|(key, _)| key == id) {
        return None;
    }
    let mut text = String::with_capacity(data.len().min(4096) + 32);
    if save {
        let _ = writeln!(text, "{id:016x} {pos:.3}");
    }
    // Stream the retained rows instead of allocating and reshuffling a Vec.
    for (key, time) in records(data)
        .filter(|r| r.0 != id)
        .take(128 - usize::from(save))
    {
        let _ = writeln!(text, "{key:016x} {time:.3}");
    }
    (data != text).then_some(text)
}

#[test]
fn rapid_switches_skip_identity_but_still_clear_finished_history() {
    assert_eq!(update_history("", None, || unreachable!(), 1., 90.), None);
    let data = "0000000000000007 42.000\n";
    assert_eq!(
        update_history(data, None, || Some(7), 0., 90.).as_deref(),
        Some("")
    );
    assert_eq!(
        update_history(data, Some(7), || unreachable!(), 42., 90.),
        None
    );
    let full: String = (0..128).map(|i| format!("{i:016x} 4.000\n")).collect();
    let next = update_history(&full, None, || Some(500), 55., 90.).unwrap();
    assert_eq!(records(&next).count(), 128);
    assert_eq!(records(&next).next(), Some((500, 55.)));
    assert_eq!(records(&next).last(), Some((126, 4.)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_read_rejects_partial_records_and_corrupt_history() {
        let path = std::env::temp_dir().join(format!("zplayer-bound-{}", std::process::id()));
        fs::File::create_new(&path)
            .unwrap()
            .set_len(8 << 20)
            .unwrap();
        assert_eq!(
            read_small(&path, HISTORY_LIMIT).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let full = "0123456789abcdef 102345.125\n".repeat(128);
        fs::write(&path, &full).unwrap();
        assert_eq!(read_small(&path, full.len()).unwrap(), full);
        assert_eq!(
            records(&read_small(&path, HISTORY_LIMIT).unwrap()).count(),
            128
        );
        assert!(read_small(&path, full.len() - 1).is_err());
        assert_eq!(
            resume_point(path.to_str().unwrap(), "invalid"),
            (None, None)
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn replace_without_overwriting_stale_temp_files() {
        let pid = std::process::id();
        let dir = std::env::temp_dir().join(format!("zplayer-save-{pid}"));
        fs::create_dir(&dir).unwrap();
        let stale = dir.join(format!(".zplayer-{pid}-0.tmp"));
        let path = dir.join("列表.m3u8");
        fs::write(&stale, "other").unwrap();
        write(&path, "old").unwrap();
        write(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_to_string(&stale).unwrap(), "other");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_file(path).unwrap();
        fs::remove_file(stale).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn empty_history_defers_identity_until_unload() {
        // Standalone Windows test binaries may run outside the source tree.
        let exe = std::env::current_exe().unwrap();
        let path = exe.to_str().unwrap();
        assert_eq!(resume_point(path, ""), (None, None));
        let id = video_id(path).unwrap();
        assert_eq!(
            resume_point(path, &format!("{id:016x} 25.5\n")),
            (Some(id), Some(25.5))
        );
    }
    #[test]
    fn history_lookup_skips_bad_records_and_stops_at_limit() {
        let data = format!(
            "1 NaN\n2 1.0\nbad\nff 17.25\n{}ff 90.0\n",
            "1 5.0\n".repeat(127)
        );
        assert_eq!(records(&data).count(), 128);
        assert_eq!(records(&data).find(|r| r.0 == 255), Some((255, 17.25)));
        assert_eq!(records(&data).last(), Some((1, 5.0)));
    }

    #[test]
    fn preview_has_a_private_profile_and_requires_update_opt_in() {
        let preview = cfg!(feature = "dev-preview");
        assert_eq!(PROFILE, if preview { "zPlayer-Dev" } else { "zPlayer" });
        assert_eq!(Settings::default().auto_update, !preview);
        assert!(Settings::parse("auto_update=true").auto_update);
        assert!(!Settings::parse("auto_update=false").auto_update);
    }

    #[test]
    fn version_watermark_uses_numeric_components_and_ignores_rollback() {
        assert_eq!(newer("1.4.10", "1.4.9"), Some(true));
        assert_eq!(newer("1.4.2", "1.4.2\n"), Some(false));
        assert_eq!(newer("1.4.2", "1.5.0"), Some(false));
        for invalid in ["", "1.4", "invalid", "1.2.3.4"] {
            assert_eq!(newer("1.4.2", invalid), None);
        }
    }

    #[test]
    fn text_scale_is_proportional_and_rounded_once() {
        for px in 12..=26 {
            let prefs = Settings {
                font_size: FontSize::from_px(px),
                ..Default::default()
            };
            assert_eq!(Settings::parse(&prefs.encode()).font_size.px(), px);
            assert_eq!(prefs.font_size.adjust(20), i32::from(px));
        }
        use FontSize::*;
        assert_eq!([Small, Normal, Large].map(|f| f.adjust(21)), [17, 21, 27]);
        for font in [Small, Smaller, Normal, Bigger, Large] {
            for base in 14..=32 {
                for limit in 14..=42 {
                    let fit = font.fit(base, limit);
                    assert!(fit <= base && font.adjust(fit) <= limit);
                    assert!(fit == base || font.adjust(fit + 1) > limit);
                }
            }
        }
    }

    #[test]
    fn appearance_preserves_existing_defaults_and_all_choices() {
        let old = Settings::parse("language=en\ntheme=light");
        assert_eq!(old.lang, Language::English);
        assert!(!old.follow_system);
        for data in ["", "language=system", "language=unknown"] {
            let auto = Settings::parse(data);
            assert!(auto.follow_system);
            assert_eq!(auto.lang, Language::system());
            assert!(auto.encode().starts_with("language=system\n"));
        }
        assert_eq!(old.font_size.px(), 16);
        assert!(!old.compact);
        assert!(!old.auto_restart);
        for lang in Language::ALL {
            for font_size in [
                FontSize::Small,
                FontSize::Smaller,
                FontSize::Normal,
                FontSize::Bigger,
                FontSize::Large,
            ] {
                for compact in [false, true] {
                    let prefs = Settings {
                        lang,
                        follow_system: false,
                        font_size,
                        compact,
                        ..Settings::default()
                    };
                    assert_eq!(Settings::parse(&prefs.encode()), prefs);
                }
            }
        }
    }

    #[test]
    fn round_trip_and_invalid_input() {
        let s = Settings {
            lang: Language::Japanese,
            follow_system: false,
            font_size: FontSize::Large,
            compact: true,
            full_view: true,
            light: true,
            resume: false,
            window_mode: 2,
            mouse: crate::gesture::Map([0, 1, 2, 3, 4, 5, 2, 1, 3]),
            jpeg: true,
            screenshot_dir: Some(std::env::temp_dir()),
            volume: 42,
            start_volume: 60,
            max_volume: 150,
            feedback: 2,
            shortcuts: crate::shortcuts::Keys::read("1d----3---"),
            behavior: Behavior {
                folder: true,
                min_pause: true,
                pin: true,
                mini: true,
                end_home: true,
                tracks: true,
            },
            jump: 10,
            default_speed: Some(1.5),
            repeat: true,
            clear_playlist: false,
            update_source: UpdateSource::Gitee,
            auto_update: false,
            auto_restart: true,
            gpu_queue: 2,
            zero_copy: true,
            keyboard_toolbar: true,
            remember_volume: false,
        };
        assert_eq!(Settings::parse(&s.encode()), s);
        assert_eq!(
            Settings::parse("jump=0\nvolume=255\nlanguage=bad\nfont_size=999\ndensity=bad"),
            Settings::parse("")
        );
    }
    #[test]
    fn update_source_migrates_and_is_allowlisted() {
        for old in ["", "auto_update=false", "update_source=https://example.org"] {
            assert_eq!(Settings::parse(old).update_source, UpdateSource::Auto);
        }
        for v in ["auto", "github", "gitee"] {
            let s = Settings::parse(&format!("update_source={v}\nauto_update=false"));
            assert_eq!(s.update_source.code(), v);
            assert!(!s.auto_update);
            assert_eq!(Settings::parse(&s.encode()), s);
        }
    }

    #[test]
    fn default_speed_is_optional_and_limited_to_menu_choices() {
        for rate in SPEEDS {
            let mut prefs = Settings::parse(&format!("default_speed={rate}"));
            assert_eq!(prefs.default_speed, Some(rate));
            assert_eq!(Settings::parse(&prefs.encode()), prefs);
            prefs.default_speed = None;
            assert!(!prefs.encode().contains("default_speed"));
        }
        for value in ["", "0", "-1", "NaN", "inf", "4.01", "1.35", "x"] {
            assert_eq!(
                Settings::parse(&format!("default_speed={value}")).default_speed,
                None
            );
        }
        assert_eq!(Settings::parse("volume=50").default_speed, None);
    }

    #[test]
    fn skip_opening_and_end() {
        assert!(!resumable(2., 120.));
        assert!(resumable(15., 60.));
        assert!(!resumable(58., 60.));
        assert!(resumable(3580., 3600.));
        assert!(!resumable(3595., 3600.));
        assert!(!resumable(f64::NAN, 60.));
    }
}
