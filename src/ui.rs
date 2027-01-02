//! A single ASS overlay. Painting registers hit targets at the same coordinates.
mod about;
mod extra;
mod home;
mod icons;
mod language;
mod music;
mod scroll;
mod subtitles;
pub use music::Song;
#[cfg(windows)]
mod prompt;
#[cfg(windows)]
pub use prompt::Prompt;
mod context;
mod queue;
pub(crate) mod skin;
mod tips;
#[cfg(windows)]
mod updates;
mod volume;
use crate::mpv::Mpv;
use crate::settings::Language;
use skin::Paint::{self, *};
use std::cell::OnceCell;
use std::fmt::Write;
use std::time::Duration;

pub use crate::settings::SPEEDS;
pub fn step(speed: f64, up: bool) -> f64 {
    if up {
        SPEEDS
            .into_iter()
            .find(|s| *s > speed + 0.001)
            .unwrap_or(4.)
    } else {
        SPEEDS
            .into_iter()
            .rev()
            .find(|s| *s < speed - 0.001)
            .unwrap_or(0.25)
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Menu {
    #[default]
    Closed,
    Speed,
    Context,
    Capture,
    DefaultSpeed,
    Subs,
    Online,
    Audio,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action<'a> {
    Key(&'a str),
    Language(Option<crate::settings::Language>),
    Font(u8),
    Seek(f64),
    Speed(f64),
    DefaultSpeed(f64),
    Item(usize, crate::playlist::Edit),
    PickSubtitle(usize),
    Track(&'static str, i32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn inset(self, by: i32) -> Self {
        Self(self.0 + by, self.1 + by, self.2 - 2 * by, self.3 - 2 * by)
    }

    // Leave breathing room between consecutive rows without shrinking
    // the clickable area or shifting the label baseline.
    fn field_surface(self) -> Self {
        let dy = ((self.3 - 40) / 2).max(0);
        Self(self.0, self.1 + dy, self.2, self.3 - 2 * dy)
    }

    fn column(self, i: usize, count: usize) -> Self {
        let edge = |n: usize| self.0 + self.2 * n as i32 / count as i32;
        Self(edge(i), self.1, edge(i + 1) - edge(i), self.3)
    }

    fn has(self, (x, y): (i32, i32)) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}

pub fn font() -> &'static str {
    #[cfg(windows)]
    {
        static FONT: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
        FONT.get_or_init(|| {
            let root = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default())
                .join("Fonts");
            for (file, name) in [
                ("msyh.ttc", "Microsoft YaHei UI"),
                ("msjh.ttc", "Microsoft JhengHei UI"),
                ("NotoSansCJK-Regular.ttc", "Noto Sans CJK SC"),
                ("segoeui.ttf", "Segoe UI"),
                ("DejaVuSans.ttf", "DejaVu Sans"),
            ] {
                if root.join(file).is_file() {
                    return name;
                }
            }
            "Arial"
        })
    }
    #[cfg(not(windows))]
    "Noto Sans CJK SC"
}

// ASS uses logical coordinates. libass rasterizes the paths and glyphs at
// the actual output resolution. Keep a single isotropic scale for hit testing.
fn logical_size(w: f64, h: f64, display_scale: f64, idle: bool) -> (i32, i32) {
    // Some backends have no DPI property, including before video initialization.
    let dpi = if display_scale.is_finite() && display_scale > 0. {
        display_scale
    } else {
        1.
    };
    // Preserve DPI-sized controls while there is space. Shrink only once
    // the reflowed content reaches its minimum logical footprint.
    let (min_w, min_h) = if idle {
        ((660. - (h / w - 0.8) * 350.).clamp(520., 660.), 464.)
    } else {
        (660., 360.)
    };
    let scale = dpi.min(w / min_w).min(h / min_h);
    ((w / scale).round() as i32, (h / scale).round() as i32)
}

// At shallow aspect ratios a horizontal drop area needs much less height
// than a settings form. Keep both axes in the same units to avoid distortion.
fn idle_canvas(w: f64, h: f64, dpi: f64) -> (i32, i32) {
    let dpi = if dpi.is_finite() && dpi > 0. { dpi } else { 1. };
    let scale = dpi.min(w / 520.).min(h / 272.);
    ((w / scale).round() as i32, (h / scale).round() as i32)
}

struct Layout {
    size: (i32, i32),
    compact: bool,
    bar: Rect,
    play: Rect,
    row: i32,
    settings: Rect,
    playlist: Rect,
    tools: [Rect; 6],
}
impl Layout {
    fn new(size: (i32, i32)) -> Self {
        Self::with_density(size, false)
    }

    fn with_density((w, h): (i32, i32), dense: bool) -> Self {
        let compact = dense || w < 1000;
        let row = h - if dense { 41 } else { 52 };
        let widths = if compact {
            [if w >= 718 { 94 } else { 44 }, 44, 44, 44, 76, 44]
        } else {
            [94, 102, 102, 102, 84, 44]
        };
        let gap = if compact { 4 } else { 8 };
        let mut right = w - 32;
        let mut tools = [Rect(0, 0, 0, 0); 6];
        for (index, width) in widths.into_iter().enumerate().rev() {
            tools[index] = Rect(right - width, row - 21, width, 42);
            right -= width + gap;
        }
        Self {
            size: (w, h),
            compact,
            settings: Rect(right - 88 - gap, row - 21, 44, 42),
            playlist: Rect(right - 44, row - 21, 44, 42),
            bar: Rect(40, h - if dense { 92 } else { 110 }, w - 80, 28),
            play: Rect(36, row - 23, 46, 46),
            row,
            tools,
        }
    }

    // Keep the widest translated timestamp, both jump targets and the
    // settings group disjoint. Small windows keep their full play target.
    fn jumps(&self, long: bool) -> Option<[Rect; 2]> {
        let x = if self.compact {
            222
        } else if long {
            292
        } else {
            232
        };
        (self.settings.0 >= x + 108).then(|| {
            [
                Rect(x, self.row - 21, 44, 42),
                Rect(x + 48, self.row - 21, 44, 42),
            ]
        })
    }

    fn popup(&self, width: i32, height: i32, index: usize) -> Rect {
        let r = self.tools[index];
        let left = (r.0 + r.2 / 2 - width / 2).clamp(16, self.size.0 - 16 - width);
        Rect(left, self.size.1 - 126 - height, width, height)
    }
}
struct Telemetry {
    at: std::time::Instant,
    dimensions: String,
    decoder: String,
    fps: String,
    dropped: String,
}

impl Telemetry {
    fn read(m: &Mpv) -> Self {
        let hw = m.get(c"hwdec-current");
        #[cfg(windows)]
        let hw = match crate::playback::path(m, &hw) {
            "direct-request" => "D3D11 ZC".to_string(),
            "native" => "D3D11 GPU".to_string(),
            "converted" => "D3D11 → VO".to_string(),
            "copy-back" if hw == "d3d11va-copy" => "D3D11 CPU".to_string(),
            "unknown" => "—".to_string(),
            _ => hw,
        };
        Self {
            at: std::time::Instant::now(),
            dimensions: format!("{}×{}", m.get(c"width"), m.get(c"height")),
            decoder: if hw.is_empty() || hw == "no" {
                "软件".into()
            } else {
                plain(&hw)
            },
            fps: format!("{:.2} fps", m.read_number(c"container-fps")),
            dropped: m.get(c"frame-drop-count"),
        }
    }
}

#[derive(Default)]
pub struct Ui {
    scroll: scroll::Scroll,
    telemetry: Option<Telemetry>,
    pub list: crate::playlist::Playlist,
    pub auto_scan: bool,
    pub siblings: Option<crate::folder::Pending>,
    pub menu: Menu,
    pub anchor: (i32, i32),
    pub copying: Option<std::thread::JoinHandle<bool>>,
    pub capture: Option<crate::capture::Job>,
    pub online: Option<Box<crate::online::Session>>,
    pub misses: crate::online::Misses,
    pub audio_sync: Option<crate::online::Job>,
    pub visible: bool,
    pub dragging: bool,
    pub volume_drag: bool,
    volume_open: bool,
    pub borderless: bool,
    pub mini: Option<crate::window::Mini>,
    pub gesture: crate::gesture::Press,
    pub dragged_window: bool,
    pub remaining: bool,
    pub song: Option<Song>,
    pub seeks: crate::seek::Seeks,
    pub preview_at: Option<std::time::Instant>,
    pub preview_percent: Option<f64>,
    skin: OnceCell<skin::Skin>,
    pub prefs: crate::settings::Settings,
    pub settings: bool,
    pub extra: &'static str,
    pub picking: Option<usize>,
    about: Option<about::Page>,
    checked_version: bool,
    show_release_link: bool,
    pub picker_focus: Option<usize>,
    pub setting_focus: Option<&'static str>,
    #[cfg(windows)]
    pub gpu_settings: bool,
    #[cfg(windows)]
    pub updater: crate::update::Updater,
    #[cfg(windows)]
    pub pressed_before_ready: bool,
    pub idle: bool,
    home_hover: u8,
    tips: tips::Hints,
    pub home_animating: bool,
    pub failure: bool,
    pub help: bool,
    pub key_page: u8,
    #[cfg(windows)]
    dialog: Option<prompt::Dialog>,
    pub info: bool,
    #[cfg(windows)]
    pub resources: Option<(f64, f64)>,
    size: (i32, i32),
    pub mouse: (i32, i32),
    targets: Vec<(Rect, Action<'static>)>,
    ass: String,
    last: String,
    sub_pos: i32,
    menu_top: Option<i32>,
    track_menu: Option<TrackMenu>,
    pixels: (f64, f64),
    pointer_pixels: (f64, f64),
    painted_scale: f64,
}

fn balanced_lines(s: &str) -> Option<(&str, &str)> {
    let (i, _) = s
        .match_indices(' ')
        .min_by_key(|(i, _)| i.abs_diff(s.len() / 2))?;
    Some((&s[..i], &s[i + 1..]))
}

enum ClockMode {
    Elapsed,
    Remaining,
    Static,
}

// The time label changes once per media second. On a long film the thumb
// may stay on one pixel much longer. Never wake at the video frame rate.
fn next_progress(pos: f64, duration: f64, speed: f64, width: i32, clock: ClockMode) -> Duration {
    if !pos.is_finite() || !speed.is_finite() || speed <= 0. {
        return Duration::from_millis(250);
    }
    let pos = pos.max(0.);
    let mut delta = match clock {
        // Seeking previews a fixed time. Only the thumb advances.
        ClockMode::Static => f64::INFINITY,
        ClockMode::Remaining if duration.is_finite() && duration > pos => {
            let fraction = (duration - pos).fract();
            if fraction == 0. { 1. } else { fraction }
        }
        _ => 1. - pos.fract(),
    };
    if width > 0 && duration.is_finite() && duration > pos {
        let step = duration / f64::from(width);
        delta = delta.min(step - pos % step);
    }
    Duration::from_secs_f64((delta / speed).clamp(0.25, 4.))
}

struct TrackMenu {
    kind: &'static str,
    limit: usize,
    revision: u64,
    rows: Vec<(i32, String)>,
}

pub fn clock(t: f64) -> String {
    let t = t.max(0.) as u64;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}

// Show the requested media time during scrubbing, independent of the
// decoder's last keyframe. Do not round 59.9999 up into the next minute.
fn preview_time(t: f64, compact: bool) -> String {
    let mut result = clock(t);
    if t.is_finite() && (t < 3600. || !compact) {
        let _ = write!(result, ".{:03}", (t.max(0.) * 1000.) as u64 % 1000);
    }
    result
}

pub(crate) fn plain(s: &str) -> String {
    s.chars()
        .take(13)
        .map(|c| match c {
            '{' => '｛',
            '}' => '｝',
            '\\' => '＼',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

impl Ui {
    pub(crate) fn about_open(&self) -> bool {
        self.about.is_some()
    }
    pub(crate) fn page_open(&self) -> bool {
        self.settings || self.help || self.list.open || self.about_open()
    }
    pub(crate) fn confirming(&self) -> bool {
        #[cfg(windows)]
        {
            self.dialog.is_some()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    pub fn title_drag(&self) -> bool {
        self.borderless
            && (0..46).contains(&self.mouse.1)
            && self.hit().is_none()
            && !self.confirming()
    }
    pub fn hit(&self) -> Option<Action<'static>> {
        self.targets
            .iter()
            .rev()
            .find(|(r, _)| r.has(self.mouse))
            .map(|&(r, a)| {
                if matches!(a, Action::Seek(_)) {
                    Action::Seek(self.percent_on(r))
                } else {
                    a
                }
            })
    }
    // Retain physical pixel precision for long films at high DPI. Rounding
    // to logical coordinates first can lose several seconds per pointer step.
    fn percent_on(&self, bar: Rect) -> f64 {
        let x = if self.pixels.0 > 0. {
            self.pointer_pixels.0 * f64::from(self.size.0) / self.pixels.0
        } else {
            f64::from(self.mouse.0)
        };
        (100. * (x - f64::from(bar.0)) / f64::from(bar.2.max(1))).clamp(0., 100.)
    }

    pub fn seek_percent(&self) -> f64 {
        self.percent_on(Layout::new(self.size).bar)
    }

    pub fn drag_preview(&mut self, now: std::time::Instant) -> Option<f64> {
        if self.preview_at.is_some_and(|at| now < at) {
            return None;
        }
        let percent = self.seek_percent();
        if self.preview_percent == Some(percent) {
            return None;
        }
        self.preview_at = Some(now + self.seeks.drag_interval());
        self.preview_percent = Some(percent);
        Some(percent)
    }

    pub fn pointer(&mut self, m: &Mpv) {
        self.pointer_pixels = m.pointer();
        self.map_pointer();
    }
    fn map_pointer(&mut self) {
        let (w, h) = self.pixels;
        if w == 0. || h == 0. {
            return;
        }
        let (x, y) = self.pointer_pixels;
        self.mouse = (
            (x * self.size.0 as f64 / w).floor() as i32,
            (y * self.size.1 as f64 / h).floor() as i32,
        );
    }
    pub fn hover(&mut self, m: &Mpv) -> bool {
        let previous = self.mouse;
        let previous_x = self.pointer_pixels.0;
        self.pointer(m);
        self.tips.mouse_input()
            || self.hover_changed(previous)
            || (previous == self.mouse
                && previous_x != self.pointer_pixels.0
                && matches!(self.hit(), Some(Action::Seek(_))))
    }

    fn hover_changed(&self, previous: (i32, i32)) -> bool {
        if previous == self.mouse {
            return false;
        }
        self.targets.iter().any(|&(rect, action)| {
            let over = rect.has(self.mouse);
            over != rect.has(previous)
                || (over && matches!(action, Action::Seek(_)) && previous.0 != self.mouse.0)
        })
    }

    pub fn edit_skin(&self) -> std::io::Result<()> {
        skin::open_folder()
    }

    pub fn reload_skin(&mut self) -> std::io::Result<()> {
        self.skin = OnceCell::from(skin::Skin::load()?);
        Ok(())
    }

    fn rgb(&self, color: Paint) -> u32 {
        // Delay file access until a visible UI is requested, including direct video opens.
        self.skin
            .get_or_init(|| skin::Skin::load().unwrap_or_else(|_| skin::Skin::builtin()))
            .rgb(self.prefs.light, color)
    }

    fn color(&self, color: Paint) -> u32 {
        // libass encodes colors as BBGGRR.
        // Dim the underlying UI in place. An extra viewport-sized ASS mask
        // can expand the OSD texture by tens of MiB on high-DPI screens.
        let color = if self.confirming() {
            self.blend(
                color,
                Fixed(0x070E20),
                if self.prefs.light { 31 } else { 53 },
            )
        } else {
            color
        };
        self.rgb(color).swap_bytes() >> 8
    }

    fn blend(&self, from: Paint, to: Paint, percent: u32) -> Paint {
        let (a, b) = (self.rgb(from), self.rgb(to));
        let mix = |shift: u32| {
            ((((a >> shift) & 255) * (100 - percent) + ((b >> shift) & 255) * percent) / 100)
                << shift
        };
        Fixed(mix(16) | mix(8) | mix(0))
    }

    fn icon(&mut self, cx: i32, cy: i32, color: Paint, path: &str) {
        self.draw_icon(cx, cy, color, path, 4);
    }

    fn draw_icon(&mut self, cx: i32, cy: i32, color: Paint, path: &str, scale: u8) {
        let color = self.color(color);
        let half = 12 << (4 - scale);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({},{})\bord0\shad0\1c&H{color:06X}&\p{scale}}}{path}",
            cx - half,
            cy - half
        );
    }

    fn switch(&mut self, right: i32, cy: i32, on: bool) {
        let r = Rect(right - 42, cy - 11, 42, 22);
        if on {
            self.panel(r, 11, Accent, 0);
            self.circle(right - 11, cy, 7, OnAccent);
        } else {
            self.panel(r, 11, Muted, 0);
            self.panel(r.inset(1), 10, Surface, 0);
            self.circle(right - 31, cy, 7, Muted);
        }
    }

    fn path(&mut self, x: i32, y: i32, color: Paint, alpha: u8, path: &str) {
        let color = self.color(color);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({x},{y})\bord0\shad0\1c&H{color:06X}&\alpha&H{alpha:02X}&\p1}}{path}"
        );
    }
    fn panel(&mut self, Rect(x, y, w, h): Rect, r: i32, color: Paint, alpha: u8) {
        if w < 1 || h < 1 {
            return;
        }
        let r = r.min(w.min(h) / 2);
        let color = self.color(color);
        let (u, v) = (w - r, h - r);
        let t = (r * 45 + 50) / 100;
        let (b, c) = (w - t, h - t);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({x},{y})\bord0\shad0\1c&H{color:06X}&\alpha&H{alpha:02X}&\p1}}m {r} 0 l {u} 0 b {b} 0 {w} {t} {w} {r} l {w} {v} b {w} {c} {b} {h} {u} {h} l {r} {h} b {t} {h} 0 {c} 0 {v} l 0 {r} b 0 {t} {t} 0 {r} 0"
        );
    }
    fn circle(&mut self, x: i32, y: i32, r: i32, color: Paint) {
        self.panel(Rect(x - r, y - r, 2 * r, 2 * r), r, color, 0);
    }
    fn left(&mut self, x: i32, y: i32, size: i32, color: Paint, text: &str) {
        self.left_content(x, y, size, color, self.prefs.lang.tr(text));
    }

    // Reserve the neighbouring switch or shortcut even when translated
    // text is long. Apply this only to fixed-width controls.
    fn fit_left(&mut self, x: i32, y: i32, size: i32, color: Paint, key: &str, width: i32) {
        let text = self.prefs.lang.tr(key);
        self.left_content(x, y, self.fit_size(size, text, width), color, text);
    }

    // libass scales the complete font line box. Match the apparent body
    // height of Latin UI fonts and Noto CJK before applying the user zoom.
    // Both sides of the settings page start from the same type scale.
    fn body_size(&self) -> i32 {
        match Self::text_font(self.prefs.lang) {
            "DejaVu Sans" => 17,
            "Segoe UI" | "Arial" => 18,
            _ => 21,
        }
    }

    fn text_units(&self, text: &str) -> i32 {
        // Fallback Latin fonts have wider advances than Noto CJK at the
        // same ASS size. Leave room for switches even at 130% text.
        let family = Self::text_font(self.prefs.lang);
        let latin = match family {
            "DejaVu Sans" => 6,
            "Segoe UI" | "Arial" => 5,
            _ => 4,
        };
        let units: i32 = text
            .chars()
            .map(|c| match c {
                'i' | 'l' | ' ' | '.' | 'I' => 3,
                // Narrow stems in the DejaVu fallback otherwise force
                // whole groups down a size, especially on the navigation rail.
                'f' | 'j' | 'r' | 't' if family == "DejaVu Sans" => 4,
                'a' | 'c' | 'e' | 'k' | 'o' | 's' | 'v' | 'x' | 'y' | 'z'
                    if family == "DejaVu Sans" =>
                {
                    5
                }
                'm' | 'w' | 'M' | 'W' => 8,
                '\u{0400}'..='\u{052F}' => 6,
                // Combining marks have no advance. Joined Arabic labels
                // would otherwise be sized as a run of Latin capitals.
                '\u{064B}'..='\u{065F}' => 0,
                '\u{0621}'..='\u{064A}' => 5,
                '\u{2E80}'..='\u{FFFF}' => {
                    if cfg!(windows) && !font().starts_with("Noto ") {
                        9
                    } else {
                        7
                    }
                }
                'a'..='z' => latin,
                _ => latin + 1,
            })
            .sum();
        units.max(1)
    }

    fn text_width(&self, size: i32, text: &str) -> i32 {
        (self.text_units(text) * self.prefs.font_size.adjust(size) + 9) / 10
    }

    fn fit_size(&self, size: i32, text: &str, width: i32) -> i32 {
        let limit = width * 10 / self.text_units(text);
        self.prefs.font_size.fit(size, limit.max(14))
    }

    // A row of peers has a single typographic role. Never stretch a short
    // label, and constrain the whole group together on narrow windows.
    fn group_size<'a>(&self, base: i32, cells: impl IntoIterator<Item = (&'a str, i32)>) -> i32 {
        cells.into_iter().fold(base, |size, (key, width)| {
            self.fit_size(size, self.prefs.lang.tr(key), width)
        })
    }

    // Try two balanced lines before reducing a whole group. Only split at
    // word boundaries and never allocate a new string to wrap a label.
    fn flow_size<'a>(
        &self,
        base: i32,
        height: i32,
        cells: impl IntoIterator<Item = (&'a str, i32)>,
    ) -> i32 {
        cells.into_iter().fold(base, |size, (key, width)| {
            let text = self.prefs.lang.tr(key);
            let single = self.fit_size(size, text, width);
            if single == size || height < 34 {
                return single;
            }
            let cap = self.prefs.font_size.fit(size, (height - 4) / 2);
            if cap <= single {
                return single;
            }
            let Some((a, b)) = balanced_lines(text) else {
                return single;
            };
            single.max(self.fit_size(self.fit_size(cap, a, width), b, width))
        })
    }

    fn flow_left(&mut self, r: Rect, size: i32, color: Paint, key: &str) {
        let text = self.prefs.lang.tr(key);
        let cy = r.1 + r.3 / 2;
        let step = self.prefs.font_size.adjust(size);
        if step * 2 + 4 <= r.3
            && self.text_width(size, text) > r.2
            && let Some((a, b)) = balanced_lines(text)
        {
            self.left_content(r.0, cy - step / 2, size, color, a);
            self.left_content(r.0, cy + (step + 1) / 2, size, color, b);
        } else {
            self.left_content(r.0, cy, size, color, text);
        }
    }

    fn fit_label(&mut self, x: i32, y: i32, size: i32, color: Paint, key: &str, width: i32) {
        let size = self.fit_size(size, self.prefs.lang.tr(key), width);
        self.label(x, y, size, color, key);
    }

    // Status messages use mpv's OSD, separate from the ASS controls and subtitles.
    pub(crate) fn sync_osd_text(&self, m: &Mpv) {
        let _ = m.cmd(&["set", "osd-font", Self::text_font(self.prefs.lang)]);
        let _ = m.cmd(&[
            "set",
            "osd-font-size",
            &self.prefs.font_size.adjust(26).to_string(),
        ]);
    }

    // Choose the script of each endonym independently of the active UI.
    // Probe optional Windows language packs only once, never per frame.
    fn text_font(lang: Language) -> &'static str {
        use Language::*;
        #[cfg(windows)]
        {
            use std::sync::OnceLock;
            static FAMILIES: [OnceLock<&str>; Language::ALL.len()] =
                [const { OnceLock::new() }; Language::ALL.len()];
            if lang == Hans {
                return font();
            }
            FAMILIES[lang as usize].get_or_init(|| {
                let root = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default())
                    .join("Fonts");
                let (file, family) = match lang {
                    Hant => ("msjh.ttc", "Microsoft JhengHei UI"),
                    Japanese => ("YuGothM.ttc", "Yu Gothic UI"),
                    Korean => ("malgun.ttf", "Malgun Gothic"),
                    Arabic => ("arial.ttf", "Arial"),
                    _ => ("segoeui.ttf", "Segoe UI"),
                };
                if root.join(file).is_file() {
                    family
                } else if !matches!(lang, Hant | Japanese | Korean)
                    && root.join("DejaVuSans.ttf").is_file()
                {
                    "DejaVu Sans"
                } else {
                    font()
                }
            })
        }
        #[cfg(not(windows))]
        match lang {
            Hant => "Noto Sans CJK TC",
            Japanese => "Noto Sans CJK JP",
            Korean => "Noto Sans CJK KR",
            Arabic | Ukrainian | Russian | Turkish => "DejaVu Sans",
            _ => font(),
        }
    }
    // Sanitized filenames and tags are content, even when a title happens
    // to match the translation key of a button.
    fn left_content(&mut self, x: i32, y: i32, size: i32, color: Paint, text: &str) {
        self.left_in(x, y, size, color, text, self.prefs.lang);
    }
    fn left_in(&mut self, x: i32, y: i32, size: i32, color: Paint, text: &str, lang: Language) {
        let color = self.color(color);
        let size = self.prefs.font_size.adjust(size);
        let family = Self::text_font(lang);
        let _ = writeln!(
            self.ass,
            r"{{\an4\pos({x},{y})\fn{family}\fs{size}\bord0\shad0\1c&H{color:06X}&\q2}}{text}"
        );
    }
    fn label(&mut self, x: i32, y: i32, size: i32, color: Paint, text: &str) {
        let color = self.color(color);
        let text = self.prefs.lang.tr(text);
        let size = self.prefs.font_size.adjust(size);
        let family = Self::text_font(self.prefs.lang);
        let _ = writeln!(
            self.ass,
            r"{{\an5\pos({x},{y})\fn{family}\fs{size}\bord0\shad0\1c&H{color:06X}&\q2}}{text}"
        );
    }
    fn button(&mut self, r: Rect, text: &str, action: Action<'static>, size: i32) {
        self.targets.push((r, action));
        if r.has(self.mouse) {
            self.panel(r, 8, Hover, 0)
        }
        self.label(r.0 + r.2 / 2, r.1 + r.3 / 2, size, Text, text);
    }
    fn surface(&mut self, r: Rect, radius: i32) {
        self.panel(r, radius, Edge, 0);
        self.panel(r.inset(1), radius - 1, Surface, 0);
    }
    fn floating(&mut self, r: Rect, radius: i32) {
        // One soft lower edge and a thin outline, with no per-frame backdrop blur.
        let Rect(x, y, w, h) = r;
        self.panel(
            Rect(x, y + 3, w, h),
            radius,
            Fixed(0x071933),
            if self.idle { 244 } else { 199 },
        );
        self.surface(r, radius);
    }

    fn heading(&mut self, x: i32, y: i32, title: &str, width: i32) {
        let text = self.prefs.lang.tr(title);
        let size = self.fit_size(self.body_size() + 5, text, width);
        self.left(x, y, size, Text, &format!("{{\\b1}}{text}"));
    }
    fn dismiss(&mut self, cx: i32, cy: i32, action: &'static str) {
        let r = Rect(cx - 19, cy - 19, 38, 38);
        self.targets.push((r, Action::Key(action)));
        let hot = r.has(self.mouse);
        if hot {
            self.panel(r, 8, Hover, 0);
        }
        self.icon(cx, cy, if hot { Text } else { Muted }, icons::DISMISS);
    }
    fn sheet_header(&mut self, panel: Rect, icon: &str, title: &str, action: &'static str) {
        let y = panel.1 + 28;
        if self.idle {
            self.home_surface(panel, 16);
        } else {
            self.floating(panel, 16);
        }
        self.targets.push((panel, Action::Key("close")));
        self.icon(panel.0 + 38, y, Accent, icon);
        let title_width = match action {
            "playlist" => 98, // count chip
            "settings" => panel.2 - 136 - Self::settings_actions_width(panel.2),
            _ => panel.2 - 136,
        };
        self.heading(panel.0 + 62, y, title, title_width);
        self.dismiss(panel.0 + panel.2 - 36, y, action);
        self.panel(Rect(panel.0 + 26, y + 27, panel.2 - 52, 1), 0, Edge, 0);
    }

    pub(crate) fn shortcut_tab(&mut self, index: u8) {
        self.setting_focus = None;
        self.picking = None;
        self.key_page = index;
        self.extra = match index {
            3 => "keys",
            4 => "mouse",
            _ => "",
        };
    }

    pub(crate) fn binding_editor(&self) -> bool {
        self.help && matches!(self.extra, "keys" | "mouse")
    }

    fn shortcut_header(&mut self, panel: Rect) {
        if self.idle {
            self.home_surface(panel, 16);
        } else {
            self.floating(panel, 16);
        }
        self.targets.push((panel, Action::Key("close")));
        let y = panel.1 + 28;
        let mut left = panel.0 + 14;
        if panel.2 >= 780 && self.sidebar() == 0 {
            self.icon(left + 21, y, Accent, icons::KEYBOARD);
            self.heading(left + 44, y, "快捷键", 110);
            left += 158;
        }
        let width = (panel.0 + panel.2 - left - 58).min(720);
        // Separate the reference pages from the two input editors. Preserve
        // one type size even if the translated names differ in length.
        let short = width < 570;
        let reference = [
            ("常用", "keys-basic", self.key_page == 0),
            ("更多", "keys-more", self.key_page == 1),
            ("应用", "keys-app", self.key_page == 2),
        ];
        let edit = [
            (
                if short { "键盘" } else { "键盘设置" },
                "key-settings",
                self.key_page == 3,
            ),
            (
                if short { "鼠标" } else { "鼠标操作" },
                "mouse-settings",
                self.key_page == 4,
            ),
        ];
        let gap = if short { 10 } else { 20 };
        let a = (width - gap) * 53 / 100;
        let b = width - gap - a;
        let fs = self.group_size(
            20,
            reference
                .iter()
                .map(|(name, ..)| (*name, a / 3 - 10))
                .chain(edit.iter().map(|(name, ..)| (*name, b / 2 - 10))),
        );
        self.preferences_row(fs, Rect(left, y - 19, a, 38), &reference);
        self.preferences_row(fs, Rect(left + a + gap, y - 19, b, 38), &edit);
        self.dismiss(panel.0 + panel.2 - 28, y, "help");
        self.panel(Rect(panel.0 + 16, y + 26, panel.2 - 32, 1), 0, Edge, 0);
    }

    fn shortcuts(&mut self) {
        if self.binding_editor() {
            return self.extra_sheet();
        }
        let x = self.page_center();
        let width = self.page_width();
        let half = width / 2;
        let stacked = width < 600 && self.page_available(16) >= 566;
        let rows = if stacked { 16 } else { 8 };
        let pitch = ((self.page_available(16) - 120) / rows).clamp(
            25,
            if self.prefs.compact {
                35
            } else if self.idle {
                54
            } else {
                43
            },
        );
        let height = 120 + pitch * rows;
        let top = self.page_top(height);
        let panel = Rect(x - half, top, width, height);
        self.shortcut_header(panel);
        if !stacked {
            self.panel(Rect(x, top + 70, 1, height - 132), 0, Edge, 0);
        }
        let bindings = if self.key_page == 2 {
            [
                ("快捷键", "F1", ""),
                #[cfg(windows)]
                ("关联格式", "F2", ""),
                #[cfg(not(windows))]
                ("打开文件", "O", ""),
                ("设置", "F4", ""),
                #[cfg(windows)]
                ("检查更新", "F5", ""),
                #[cfg(not(windows))]
                ("播放 / 暂停", "Space", ""),
                ("刷新配色", "F6", ""),
                ("关于与更新", "F12", ""),
                ("切换页面", "Tab", ""),
                ("关闭", "Esc", ""),
                ("上一个", "PgUp", ""),
                ("下一个", "PgDn", ""),
                ("列表上一页", "Ctrl+PgUp", ""),
                ("列表下一页", "Ctrl+PgDn", ""),
                ("调整倍速", "X", "C"),
                ("恢复原速", "Backspace", ""),
                ("关闭当前文件", "Ctrl+W", ""),
                ("退出播放器", "Q", ""),
            ]
        } else if self.key_page == 1 {
            [
                ("无边框", "F7", ""),
                ("迷你窗", "F8", ""),
                ("窗口置顶", "F9", ""),
                #[cfg(windows)]
                ("下一显示器", "F10", ""),
                #[cfg(not(windows))]
                ("刷新配色", "F6", ""),
                ("保存画面", "S", ""),
                ("静音切换", "M", ""),
                ("复制画面", "Ctrl+C", ""),
                ("保存含字幕画面", "Shift+S", ""),
                ("字幕显隐", "V", ""),
                ("第二字幕", "Ctrl+J", ""),
                ("副字幕偏移", "Ctrl+Shift+← →", ""),
                ("字幕底色", "Ctrl+B", ""),
                ("追加文件", "Ctrl+L", ""),
                ("文件夹连播", "Ctrl+Shift+L", ""),
                ("定位当前项", "Ctrl+Home", ""),
                ("保存列表", "Ctrl+Shift+S", ""),
            ]
        } else {
            [
                ("打开文件", "Ctrl + O", ""),
                ("播放 / 暂停", "Space", ""),
                ("前后跳转", "←", "→"),
                ("逐帧后退 / 前进", ",", "."),
                ("回到开头", "Home", ""),
                ("调整倍速", "[", "]"),
                ("音量", "↑", "↓"),
                ("全屏", "F", ""),
                ("载入字幕", "Ctrl + S", ""),
                ("切换字幕", "J / Shift+J", ""),
                ("字幕大小", "Ctrl + ↑ ↓", ""),
                ("字幕偏移", "Ctrl + ← →", ""),
                ("重置字幕", "Ctrl + 0", ""),
                ("切换音轨", "A / Shift+A", ""),
                ("播放列表", "L", ""),
                ("播放信息", "I", ""),
            ]
        };
        let offset = if stacked { width - 154 } else { half - 144 };
        let label_size = self.group_size(21, bindings.iter().map(|(name, ..)| (*name, offset - 9)));
        let key_height = (pitch - 5).min(27);
        let cap_size = self.group_size(
            self.prefs.font_size.fit(19, key_height - 1),
            bindings
                .iter()
                .map(|(_, key, second)| (*key, if second.is_empty() { 98 } else { 42 })),
        );
        for (i, (name, key, second)) in bindings.into_iter().enumerate() {
            let x = x - half + 26 + (i as i32 / rows) * (half - 12);
            let y = top + 62 + pitch / 2 + (i as i32 % rows) * pitch;
            self.left(x, y, label_size, Text, name);
            let mut cap = |offset, width, text: &str| {
                self.panel(
                    Rect(x + offset, y - key_height / 2, width, key_height),
                    6,
                    Canvas,
                    0,
                );
                self.label(x + offset + width / 2, y, cap_size, Accent, text);
            };
            if second.is_empty() {
                cap(offset, 104, key);
            } else {
                cap(offset, 50, key);
                cap(offset + 54, 50, second);
            }
        }
        let y = top + height - 27;
        let row = Rect(x - half + 15, y - 21, width - 30, 42);
        self.targets.push((row, Action::Key("keyboard-toolbar")));
        self.panel(Rect(x - half + 26, y - 24, width - 52, 1), 0, Edge, 0);
        if row.has(self.mouse) {
            self.panel(row, 8, Hover, 0);
        }
        self.fit_left(
            x - half + 26,
            y,
            21,
            Text,
            "键盘操作时隐藏工具栏",
            width - 172,
        );
        self.left(x + half - 125, y, 20, Muted, "F3");
        self.switch(x + half - 26, y, !self.prefs.keyboard_toolbar);
    }

    fn setting_order(&self) -> &'static [&'static str] {
        if !self.extra.is_empty() {
            return self.extra_order();
        }
        #[cfg(windows)]
        if self.gpu_settings {
            return &["zero-copy", "gpu-auto", "gpu-latency", "gpu-lean"];
        }
        &[
            "language",
            "dark",
            "light",
            "font-size",
            "compact",
            "comfortable",
            "s3",
            "s5",
            "s10",
            "s30",
            "resume",
            "remember-volume",
            "keyboard-toolbar",
            "repeat",
            #[cfg(windows)]
            "gpu-settings",
            "clear-playlist",
            #[cfg(windows)]
            "auto-update",
            #[cfg(windows)]
            "auto-restart",
            #[cfg(windows)]
            "update",
            "edit-skin",
            "more-settings",
        ]
    }

    // Use stable actions rather than target indices. Tab can arrive before
    // the first paint or during a DPI change.
    pub fn tab_setting(&mut self, reverse: bool) {
        let order = self.setting_order();
        let n = order.len();
        let current = order.iter().position(|id| Some(*id) == self.setting_focus);
        let next = if reverse {
            (current.unwrap_or(0) + n - 1) % n
        } else {
            current.map_or(0, |i| (i + 1) % n)
        };
        self.setting_focus = Some(order[next]);
    }

    fn setting_ring(&mut self) {
        let Some(key) = self.setting_focus else {
            return;
        };
        let Some(&(target, _)) = self
            .targets
            .iter()
            .rev()
            .find(|(_, action)| *action == Action::Key(key))
        else {
            return;
        };
        // Transparent interior preserves the selected segment and hover fill.
        let Rect(x, y, w, h) = target.inset(2);
        let ink = self.color(Accent);
        let (r, b) = (w - 7, h - 7);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({x},{y})\shad0\bord2\3c&H{ink:06X}&\1a&HFF&\p1}}m 7 0 l {r} 0 b {w} 0 {w} 0 {w} 7 l {w} {b} b {w} {h} {w} {h} {r} {h} l 7 {h} b 0 {h} 0 {h} 0 {b} l 0 7 b 0 0 0 0 7 0"
        );
    }

    fn preferences_row(&mut self, base: i32, r: Rect, items: &[(&str, &'static str, bool)]) {
        self.panel(r.field_surface(), 9, Canvas, 0);
        let size = self.group_size(
            base,
            items
                .iter()
                .map(|(name, ..)| (*name, r.2 / items.len() as i32 - 10)),
        );
        for (i, &(name, key, active)) in items.iter().enumerate() {
            let cell = r.column(i, items.len());
            self.targets.push((cell, Action::Key(key)));
            let cell = cell.field_surface();
            if active {
                self.surface(cell.inset(2), 7);
                self.panel(
                    Rect(cell.0 + cell.2 / 2 - 10, cell.1 + cell.3 - 5, 20, 3),
                    2,
                    Accent,
                    0,
                );
            } else if cell.has(self.mouse) {
                self.panel(cell.inset(2), 7, Hover, 0);
            }
            self.label(
                cell.0 + cell.2 / 2,
                cell.1 + cell.3 / 2,
                size,
                if active { Accent } else { Muted },
                name,
            );
        }
    }

    // Preserve a label column for the heading on narrow video overlays.
    fn settings_actions_width(width: i32) -> i32 {
        (width - 280).clamp(220, 308)
    }

    fn settings_actions(&mut self, panel: Rect) {
        let actions = [
            ("配色目录", "edit-skin", icons::COLOR),
            ("更多", "more-settings", icons::CHEVRON_RIGHT),
        ];
        let width = Self::settings_actions_width(panel.2);
        let header = panel.1 + 28;
        let mut left = panel.0 + panel.2 - 66 - width;
        // Each action needs an icon and padding. Divide the remaining
        // space by translated advances, keeping one size for all labels.
        let units = actions.map(|(name, ..)| self.text_units(self.prefs.lang.tr(name)));
        let total = units.iter().sum::<i32>();
        // Reserve one unit per label for rounding fractional advances up.
        let space = width - actions.len() as i32 * 45;
        let size = self
            .prefs
            .font_size
            .fit(self.body_size().min(19), space * 10 / total);
        for ((name, key, icon), weight) in actions.into_iter().zip(units) {
            let r = Rect(left, header - 18, 45 + space * weight / total, 36);
            self.targets.push((r, Action::Key(key)));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            self.icon(left + 18, header, Accent, icon);
            self.left(left + 36, header, size, Muted, name);
            left += r.2;
        }
    }

    fn preferences(&mut self) {
        if !self.extra.is_empty() {
            return self.extra_sheet();
        }
        let x = self.page_center();
        let width = self.page_width();
        let body = self.body_size();
        let left = x - width / 2 + 26;
        let right = left + width - 52;
        #[cfg(windows)]
        if self.gpu_settings {
            let y = self.page_top(288);
            self.sheet_header(
                Rect(left - 26, y, width, 288),
                icons::VIDEO_CLIP,
                "D3D11",
                "gpu-settings",
            );
            let hit = Rect(left - 8, y + 68, right - left + 16, 66);
            self.targets.push((hit, Action::Key("zero-copy")));
            if hit.has(self.mouse) {
                self.panel(hit, 9, Hover, 0);
            }
            self.left(left, y + 86, body, Text, "D3D11 零拷贝");
            self.fit_left(
                left,
                y + 114,
                body - 3,
                Muted,
                "直接读取解码表面，画面异常时请关闭",
                right - left - 54,
            );
            self.switch(right, y + 100, self.prefs.zero_copy);
            self.panel(Rect(left, y + 146, right - left, 1), 0, Edge, 0);
            self.left(left, y + 171, body, Text, "硬解队列");
            let q = self.prefs.gpu_queue;
            self.preferences_row(
                body,
                Rect(left, y + 194, right - left, 40),
                &[
                    ("默认", "gpu-auto", q == 0),
                    ("低延迟", "gpu-latency", q == 1),
                    ("省显存", "gpu-lean", q == 2),
                ],
            );
            self.fit_left(
                left,
                y + 260,
                body - 3,
                Muted,
                "重启后生效，出现卡顿时请恢复默认队列",
                right - left,
            );
            return;
        }
        let available = self.page_available(24);
        let rows = if cfg!(windows) { 9 } else { 8 };
        let compact = self.prefs.compact;
        let large = self.prefs.font_size.px() >= 23;
        // Pair the four appearance controls. Reserve both caption bands
        // before dividing the space on short video overlays.
        let caption = match (self.idle, large) {
            (true, true) => 32,
            (false, false) => 26,
            _ => 30,
        };
        let (lines, extra, max_cell) = if compact {
            (rows - 2, 2 * caption, if large { 36 } else { 32 })
        } else {
            (rows, 0, 46)
        };
        // Cap row spacing on tall screens. The surface ends after its last
        // control even when the idle window is maximized.
        let max_pitch = if compact {
            // Windows includes an extra update row. Keep the compact sheet
            // below 450 logical pixels without shrinking any click targets.
            let preferred = if large { 50 } else { 46 };
            preferred.min((448 - 68 - extra) / lines)
        } else {
            56
        };
        let space = available - 68 - extra;
        let cap = if self.idle && !compact { 66 } else { max_pitch };
        let min_pitch = if self.scroll.drawing {
            if compact {
                max_pitch
            } else if large {
                58
            } else {
                54
            }
        } else {
            0
        };
        let space = space.min(cap * lines).max(min_pitch * lines);
        let pitch = space / lines;
        let cell_h = (pitch - 2).min(max_cell);
        let height = 68 + space + extra;
        let top = self.page_top(height);
        let panel = Rect(left - 26, top, width, height);
        // Divide cumulative positions so rounding never collects below the last row.
        let row_y = |row: i32| {
            let (line, offset) = match row {
                _ if !compact => (row, 0),
                0 | 1 => (0, caption),
                2 | 3 => (1, extra),
                _ => (row - 2, extra),
            };
            top + 56 + offset + space * (2 * line + 1) / (2 * lines)
        };
        let control = |index| {
            let y = row_y(index) - cell_h / 2;
            if compact && index < 4 {
                let start = if index % 2 == 0 { left } else { x + 14 };
                Rect(start, y, x - 14 - left, cell_h)
            } else {
                let span = if compact && width >= 840 {
                    right - x - 14
                } else {
                    (width - 278).clamp(265, 458)
                };
                Rect(right - span, y, span, cell_h)
            }
        };
        self.sheet_header(
            panel,
            icons::SETTINGS,
            if self.wide_home() && width >= 780 {
                "外观与播放"
            } else {
                "设置"
            },
            "settings",
        );
        self.settings_actions(panel);
        let appearance = [
            ("界面语言", icons::TRANSLATE, Accent),
            ("主题", icons::DARK_THEME, Purple),
            ("界面字号", icons::TEXT_FONT_SIZE, Accent),
            ("布局密度", icons::TEXT_LINE_SPACING, Purple),
            ("快进快退", icons::FAST_FORWARD, Green),
        ];
        let toggles = [
            ("记住播放位置", "resume", self.prefs.resume, icons::HISTORY),
            (
                "记住音量",
                "remember-volume",
                self.prefs.remember_volume,
                icons::SPEAKER_2,
            ),
            (
                "按键时隐藏工具栏",
                "keyboard-toolbar",
                !self.prefs.keyboard_toolbar,
                icons::KEYBOARD_OFF,
            ),
            (
                "循环播放当前项",
                "repeat",
                self.prefs.repeat,
                icons::ARROW_SYNC,
            ),
            #[cfg(windows)]
            (
                "D3D11 硬解",
                "gpu-settings",
                self.prefs.zero_copy,
                icons::VIDEO_CLIP,
            ),
            (
                "退出时清空列表",
                "clear-playlist",
                self.prefs.clear_playlist,
                icons::TEXT_BULLET_LIST_LTR,
            ),
        ];
        let pad = if width >= 720 { 44 } else { 0 };
        let toggle_width = x - 22 - left - pad - 52;
        let size = self.group_size(
            body,
            appearance.iter().enumerate().map(|(i, (label, ..))| {
                let r = control(i as i32);
                (
                    *label,
                    if compact && i < 4 {
                        r.2 - 38
                    } else {
                        r.0 - left - 56
                    },
                )
            }),
        );
        let size = self.flow_size(
            size,
            cell_h,
            toggles.iter().map(|(name, ..)| (*name, toggle_width)),
        );
        for (i, (label, icon, color)) in appearance.into_iter().enumerate() {
            let r = control(i as i32);
            if compact && i < 4 {
                let cy = r.1 - (pitch - cell_h).min(18) / 2 - caption / 2;
                self.icon(r.0 + 12, cy, color, icon);
                self.left(r.0 + 34, cy, size, Text, label);
            } else {
                let cy = r.1 + cell_h / 2;
                if !compact && pitch >= 48 {
                    self.panel(Rect(left - 4, cy - 17, 34, 34), 9, color, 225);
                }
                self.icon(left + 13, cy, color, icon);
                self.left(left + 44, cy, size, Text, label);
            }
        }
        self.language_button(control(0), size);
        self.preferences_row(
            size,
            control(1),
            &[
                ("深色", "dark", !self.prefs.light),
                ("浅色", "light", self.prefs.light),
            ],
        );
        self.font_button(control(2), size);
        self.preferences_row(
            size,
            control(3),
            &[
                ("紧凑", "compact", self.prefs.compact),
                ("舒适", "comfortable", !self.prefs.compact),
            ],
        );
        let jump = self.prefs.jump;
        self.preferences_row(
            size,
            control(4),
            &[
                ("3 s", "s3", jump == 3),
                ("5 s", "s5", jump == 5),
                ("10 s", "s10", jump == 10),
                ("30 s", "s30", jump == 30),
            ],
        );
        let split = (row_y(4) + row_y(5)) / 2;
        self.panel(Rect(left, split, right - left, 1), 0, Edge, 0);
        self.panel(
            Rect(x, split + 14, 1, (row_y(7) + row_y(8)) / 2 - split - 28),
            0,
            Edge,
            0,
        );
        let col = |index| {
            if index == 0 {
                (left, x - 22)
            } else {
                (x + 22, right)
            }
        };
        for (i, (name, k, on, icon)) in toggles.into_iter().enumerate() {
            let (left, right) = col(i % 2);
            let row = row_y(5 + i as i32 / 2);
            let r = Rect(left - 8, row - cell_h / 2, right - left + 16, cell_h);
            self.targets.push((r, Action::Key(k)));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            if pad > 0 {
                self.icon(left + 13, row, Muted, icon);
            }
            self.flow_left(
                Rect(left + pad, r.1, toggle_width, cell_h),
                size,
                Text,
                name,
            );
            #[cfg(windows)]
            if k == "gpu-settings" {
                self.icon(right - 12, row, Muted, icons::CHEVRON_RIGHT);
                continue;
            }
            self.switch(right, row, on);
        }
        #[cfg(windows)]
        {
            let row = row_y(8);
            self.panel(
                Rect(left, (row_y(7) + row_y(8)) / 2, right - left, 1),
                0,
                Edge,
                0,
            );
            self.update_settings(Rect(left, row - cell_h / 2, right - left, cell_h));
        }
        if !self.scroll.drawing {
            self.picker_dropdown(control(if self.font_picker() { 2 } else { 0 }));
        }
    }

    // The sampling deadline and the diagnostic paint must agree, even
    // when a settings page or a short-window menu covers the metrics.
    pub fn invalidate_metrics(&mut self) {
        self.telemetry = None;
    }

    pub fn metrics_visible(&self) -> bool {
        self.info
            && !self.idle
            && !self.page_open()
            && !self.confirming()
            && (!self.visible
                || self.menu == Menu::Closed
                || self.menu_top.is_none_or(|top| {
                    let panel = self.metrics_rect(if cfg!(windows) { 7 } else { 5 });
                    top >= panel.1 + panel.3 + 10
                }))
    }

    fn metrics_rect(&self, count: usize) -> Rect {
        let width = self.size.0 - 32;
        Rect(
            16,
            16,
            width,
            if width < count as i32 * 124 { 132 } else { 88 },
        )
    }

    fn metrics(&mut self, m: &Mpv) {
        let w = self.size.0;
        // Take the snapshot out while painting so the strings can be
        // borrowed directly, without cloning them on every hover.
        let snapshot = self
            .telemetry
            .take()
            .filter(|sample| sample.at.elapsed() < Duration::from_secs(1))
            .unwrap_or_else(|| Telemetry::read(m));
        let dpi = m.controls.display_scale;
        let window_label;
        let window = if w >= 1100 && dpi.is_finite() && dpi > 0. {
            window_label = format!("{} {:.0}%", self.prefs.lang.tr("窗口"), dpi * 100.);
            &window_label
        } else {
            "窗口"
        };
        let window_size = format!("{:.0}×{:.0}", self.pixels.0, self.pixels.1);
        #[cfg(windows)]
        let (cpu, memory) = self.resources.map_or_else(
            || ("…".into(), "…".into()),
            |(cpu, mib)| (format!("{cpu:.1}%"), format!("{mib:.0} MiB")),
        );
        let values: &[(&str, &str, Paint)] = &[
            ("片源", &snapshot.dimensions, Accent),
            (window, &window_size, Green),
            ("解码", &snapshot.decoder, Purple),
            ("源帧率", &snapshot.fps, Fixed(0xFFD580)),
            ("输出丢帧", &snapshot.dropped, Green),
            #[cfg(windows)]
            ("CPU", &cpu, Fixed(0xFF94DC)),
            #[cfg(windows)]
            ("工作集", &memory, Fixed(0xA2D3CD)),
        ];
        self.metrics_panel(values);
        self.telemetry = Some(snapshot);
    }

    fn metrics_panel(&mut self, values: &[(&str, &str, Paint)]) {
        let panel = self.metrics_rect(values.len());
        // Seven Windows metrics need two balanced rows on a narrow display.
        // The Linux panel has five cells and normally fits on a single line.
        let split = panel.3 == 132;
        let columns = if split {
            values.len().div_ceil(2)
        } else {
            values.len()
        };
        let height = if split { panel.3 / 2 } else { panel.3 };
        self.floating(panel, 16);
        self.targets.push((panel, Action::Key("info")));
        for (row, entries) in values.chunks(columns).enumerate() {
            let top = panel.1 + row as i32 * height;
            if row != 0 {
                self.panel(Rect(32, top, panel.2 - 32, 1), 0, Edge, 0);
            }
            for (i, (key, value, color)) in entries.iter().enumerate() {
                let Rect(x, _, span, _) = panel.column(i, entries.len());
                let pad = if span >= 150 { 16 } else { 10 };
                if i > 0 {
                    self.panel(Rect(x, top + 12, 1, height - 24), 0, Edge, 0);
                }
                let title = top + if split { 19 } else { 27 };
                let size = ((span - 2 * pad) / 6).clamp(16, if split { 22 } else { 27 });
                self.circle(x + pad + 4, title, 4, *color);
                self.left(
                    x + pad + 18,
                    title,
                    if split || span < 150 { 17 } else { 19 },
                    Muted,
                    key,
                );
                self.left(
                    x + pad,
                    top + if split { 44 } else { 60 },
                    size,
                    Text,
                    value,
                );
            }
        }
    }

    fn toolbar_surface(&mut self) {
        let (w, h) = self.size;
        let rect = if self.prefs.compact {
            Rect(16, h - 96, w - 32, 84)
        } else {
            Rect(16, h - 116, w - 32, 100)
        };
        // Consume clicks on the toolbar background before adding its controls.
        // Only bare video should toggle pause or fullscreen.
        self.targets.push((rect, Action::Key("close")));
        self.floating(rect, 16);
    }

    fn timestamp(&mut self, layout: &Layout, pos: f64, duration: f64, preview: bool) {
        let compact = layout.compact;
        let long = duration >= 3600.;
        let known = duration.is_finite() && duration > 0.;
        let remaining = self.remaining && known && !preview;
        let single = !known || remaining || (compact && long);
        let time = if preview && known {
            duration * self.seek_percent() / 100.
        } else {
            pos
        };
        let stamp = if preview && known {
            preview_time(time, compact)
        } else if remaining {
            format!("-{}", clock((duration - time).ceil()))
        } else if single {
            clock(time)
        } else {
            let muted = self.color(Muted);
            format!(
                "{} {{\\1c&H{muted:06X}&}}/ {}",
                clock(time),
                clock(duration)
            )
        };
        let width = match (compact, long) {
            (true, true) => 108,
            (true, false) => 116,
            (false, true) => 184,
            (false, false) => 122,
        };
        let r = Rect(
            layout.play.0 + layout.play.2 + 9,
            layout.row - 18,
            width,
            36,
        );
        if known {
            self.targets.push((r, Action::Key("time-mode")));
        }
        if preview || (known && r.has(self.mouse)) {
            self.panel(r, 8, if preview { Selected } else { Hover }, 0);
        }
        // Bound the clock independently of its inline ASS colour tag.
        // Wide numeral faces can otherwise paint over the first jump button.
        let mut font_size = if compact { 20 } else { 22 };
        if !Self::text_font(self.prefs.lang).starts_with("Noto Sans CJK") {
            let mut units = 0;
            let mut in_tag = false;
            for byte in stamp.bytes() {
                match byte {
                    b'{' => in_tag = true,
                    b'}' => in_tag = false,
                    _ if in_tag => (),
                    b'0'..=b'9' => units += 56,
                    _ => units += 32,
                }
            }
            let limit = (width - if preview { 4 } else { 12 }) * 100 / units.max(1);
            font_size = self.prefs.font_size.fit(font_size, limit.max(14));
        }
        if preview {
            self.label(r.0 + width / 2, layout.row, font_size, Accent, &stamp);
        } else {
            self.left(
                r.0 + 12,
                layout.row,
                font_size,
                if remaining { Accent } else { Text },
                &stamp,
            );
        }
    }

    fn controls(&mut self, m: &Mpv) -> Duration {
        let layout = Layout::with_density(self.size, self.prefs.compact);
        let Layout {
            bar,
            row,
            play,
            tools,
            ..
        } = layout;
        let duration = m.controls.duration;
        let pos = if self.dragging {
            duration * self.seek_percent() / 100.
        } else {
            m.time_pos()
        };
        let speed = m.controls.speed;
        let paused = m.controls.paused || m.controls.ended;
        self.toolbar_surface();
        if !layout.compact {
            self.panel(
                Rect(
                    layout.settings.0,
                    row - 21,
                    layout.playlist.0 + layout.playlist.2 - layout.settings.0,
                    42,
                ),
                9,
                Canvas,
                0,
            );
            self.panel(Rect(tools[1].0 - 4, row - 11, 1, 22), 0, Edge, 0);
        }
        let seekable = duration.is_finite() && duration > 0.;
        if seekable {
            self.targets.push((bar, Action::Seek(0.)));
        }
        let played = if duration > 0. {
            (bar.2 as f64 * (pos / duration).clamp(0., 1.)) as i32
        } else {
            0
        };
        let track_y = bar.1 + bar.3 / 2;
        let hot = seekable && (self.dragging || bar.has(self.mouse));
        let thick = if hot { 6 } else { 4 };
        self.panel(
            Rect(bar.0, track_y - thick / 2, bar.2, thick),
            thick / 2,
            Track,
            0,
        );
        if played >= thick {
            self.panel(
                Rect(bar.0, track_y - thick / 2, played, thick),
                thick / 2,
                Accent,
                0,
            )
        }
        let preview = hot && self.menu == Menu::Closed;
        let radius = if hot { 9 } else { 7 };
        let thumb = bar.0 + played;
        // Indicate the exact interval under the pointer directly on the
        // track. Keep both endpoints distinct without a popup over video.
        if preview && !self.dragging {
            let x = self.mouse.0;
            let distance = (x - thumb).abs();
            if distance > radius + 8 {
                let range_color = if x > thumb {
                    self.blend(Track, Accent, 52)
                } else {
                    self.blend(Accent, Surface, 45)
                };
                self.panel(
                    Rect(x.min(thumb), track_y - 3, distance, 6),
                    3,
                    range_color,
                    0,
                );
                self.circle(x, track_y, 7, Surface);
                self.circle(x, track_y, 5, Accent);
                self.circle(x, track_y, 3, Surface);
            }
        }
        self.circle(thumb, track_y, radius + 2, Surface);
        self.circle(thumb, track_y, radius, Accent);
        self.targets.push((play, Action::Key("play")));
        let cx = play.0 + play.2 / 2;
        self.circle(
            cx,
            row,
            23,
            if play.has(self.mouse) {
                self.blend(Accent, Text, 18)
            } else {
                Accent
            },
        );
        self.icon(
            cx,
            row,
            OnAccent,
            if paused { icons::PLAY } else { icons::PAUSE },
        );
        let compact = layout.compact;
        let muted = m.controls.muted;
        let mut digits = [0; 4];
        let volume = if tools[0].2 < 80 {
            ""
        } else if muted {
            self.prefs.lang.tr("静音")
        } else {
            volume::percent(&mut digits, m.controls.volume)
        };
        let other;
        let rate = match SPEEDS.iter().position(|&v| v == speed) {
            Some(i) => [
                "0.25×", "0.5×", "0.75×", "1×", "1.25×", "1.5×", "1.75×", "2×", "2.5×", "3×",
                "3.5×", "4×",
            ][i],
            None => {
                other = format!("{speed}×");
                &other
            }
        };
        let jumps = layout.jumps(duration >= 3600.).filter(|_| seekable);
        if let Some([back, ahead]) = jumps {
            self.panel(Rect(back.0 - 9, row - 10, 1, 20), 0, Edge, 0);
            for (r, key, icon) in [
                (back, "back", icons::REWIND),
                (ahead, "forward", icons::FAST_FORWARD),
            ] {
                let hover = r.has(self.mouse);
                self.targets.push((r, Action::Key(key)));
                if hover {
                    self.panel(r, 10, Selected, 0);
                }
                self.icon(r.0 + 22, row, if hover { Accent } else { Text }, icon);
            }
        }
        let tool_size = if compact {
            21
        } else {
            self.group_size(21, [("打开", 62), ("音轨", 62), ("字幕", 62)])
        };
        for (rect, key, icon, title) in [
            (layout.settings, "settings", icons::SETTINGS, ""),
            (layout.playlist, "playlist", icons::TEXT_BULLET_LIST_LTR, ""),
            (
                tools[0],
                "mute",
                if muted {
                    icons::SPEAKER_MUTE
                } else {
                    icons::SPEAKER_2
                },
                volume,
            ),
            (tools[1], "open", icons::FOLDER_OPEN, "打开"),
            (tools[2], "audio", icons::HEADPHONES, "音轨"),
            (tools[3], "subs", icons::CLOSED_CAPTION, "字幕"),
            (tools[4], "speed", "", rate),
            (tools[5], "full", icons::FULL_SCREEN_MAXIMIZE, ""),
        ] {
            let selected = matches!(
                (self.menu, key),
                (Menu::Speed | Menu::DefaultSpeed, "speed")
                    | (Menu::Subs | Menu::Online, "subs")
                    | (Menu::Audio, "audio")
            );
            let middle = rect.0 + rect.2 / 2;
            let hovered = rect.has(self.mouse);
            self.targets.push((rect, Action::Key(key)));
            if selected || hovered {
                self.panel(rect, 9, if selected { Selected } else { Hover }, 0);
            } else if key == "speed" {
                // A hairline keeps the neutral speed chip distinct from
                // a selected or hovered control in both palettes.
                if (speed - 1.).abs() < 0.001 {
                    self.panel(rect, 9, Edge, 0);
                    self.panel(rect.inset(1), 8, Surface, 0);
                } else {
                    self.panel(rect, 9, Selected, 0);
                }
            }
            let color = if selected || hovered || key == "speed" {
                Accent
            } else {
                Text
            };
            if key == "speed" {
                self.label(middle, row, 22, color, title);
            } else if (compact && key != "mute") || title.is_empty() {
                self.icon(middle, row, color, icon);
            } else {
                self.icon(middle - 24, row, color, icon);
                if key == "mute" {
                    self.fit_label(middle + 16, row, 21, color, title, rect.2 - 40);
                } else {
                    self.label(middle + 16, row, tool_size, color, title);
                }
            }
        }
        self.volume_slider(
            tools[0],
            m.controls.volume,
            f64::from(self.prefs.max_volume),
        );
        // Hovering controls should never replace the clock or its hit target.
        self.timestamp(&layout, pos, duration, preview);
        match self.menu {
            Menu::Closed => (),
            Menu::Speed | Menu::DefaultSpeed => {
                self.speed_menu(&layout, speed);
            }
            Menu::Context | Menu::Capture => self.context(),
            Menu::Online => self.online_menu(&layout),
            Menu::Subs | Menu::Audio => self.tracks(m, &layout),
        }
        let clock = if preview {
            ClockMode::Static
        } else if self.remaining {
            ClockMode::Remaining
        } else {
            ClockMode::Elapsed
        };
        next_progress(pos, duration, speed, bar.2, clock)
    }
    fn speed_menu(&mut self, layout: &Layout, speed: f64) {
        let editing = self.menu == Menu::DefaultSpeed;
        let saved = self.prefs.default_speed;
        let selected = if editing { saved } else { Some(speed) };
        // Keep all 12 rates and the footer above the timeline even at 660×360.
        let stride = ((layout.size.1 - 126 - 10 - 108) / 3).clamp(38, 48);
        let menu = layout.popup(352, 108 + 3 * stride, 4);
        let Rect(x, y, _, _) = menu;
        self.targets.push((menu, Action::Key("close")));
        self.menu_top = Some(y);
        self.floating(menu, 16);
        self.icon(x + 28, y + 25, Accent, icons::FAST_FORWARD);
        let title = if editing {
            "默认倍速"
        } else {
            "调整倍速"
        };
        self.fit_left(x + 50, y + 25, 21, Text, title, 208);
        if let Some(rate) = selected {
            self.fit_label(x + 299, y + 25, 20, Accent, &format!("{rate}×"), 80);
        }
        self.panel(Rect(x + 16, y + 48, 320, 1), 0, Edge, 0);
        let cell_size = self.fit_size(21, "0.25×", 70);
        for (i, &s) in SPEEDS.iter().enumerate() {
            let i = i as i32;
            let r = Rect(x + 12 + i % 4 * 84, y + 56 + i / 4 * stride, 76, stride - 6);
            let active = selected.is_some_and(|v| (s - v).abs() < 0.001);
            let action = if editing {
                Action::DefaultSpeed(s)
            } else {
                Action::Speed(s)
            };
            self.targets.push((r, action));
            self.panel(
                r,
                8,
                if active {
                    Accent
                } else if r.has(self.mouse) {
                    Hover
                } else {
                    Canvas
                },
                0,
            );
            self.label(
                r.0 + 38,
                r.1 + r.3 / 2,
                cell_size,
                if active { OnAccent } else { Text },
                &format!("{s}×"),
            );
        }
        let bottom = y + 56 + 3 * stride;
        self.panel(Rect(x + 16, bottom, 320, 1), 0, Edge, 0);
        let row = Rect(x + 10, bottom + 6, 332, 40);
        if editing {
            if saved.is_some() {
                self.button(
                    Rect(row.0, row.1, 108, 40),
                    "返回",
                    Action::Key("speed"),
                    19,
                );
                let size = self.fit_size(19, self.prefs.lang.tr("清除默认倍速"), 208);
                self.button(
                    Rect(row.0 + 112, row.1, 220, 40),
                    "清除默认倍速",
                    Action::Key("clear-speed"),
                    size,
                );
            } else {
                self.button(row, "返回", Action::Key("speed"), 19);
            }
        } else {
            self.targets.push((row, Action::Key("default-speed")));
            if row.has(self.mouse) {
                self.panel(row, 8, Hover, 0);
            }
            self.fit_left(x + 22, bottom + 26, 19, Text, "默认倍速", 212);
            if let Some(rate) = saved {
                self.fit_label(x + 275, bottom + 26, 19, Accent, &format!("{rate}×"), 75);
            }
            self.icon(x + 320, bottom + 26, Accent, icons::CHEVRON_RIGHT);
        }
    }
    fn tracks(&mut self, m: &Mpv, layout: &Layout) {
        let sub = self.menu == Menu::Subs;
        let (kind, prop) = if sub {
            ("sub", "sid")
        } else {
            ("audio", "aid")
        };
        let current = if sub && !m.controls.sub_visible {
            0
        } else {
            m.selected_track_id(sub)
        };
        let mut items = vec![];
        if sub {
            items.push(("＋  载入外挂字幕".into(), Action::Key("addsub"), false));
            items.push(("在线搜索字幕".into(), Action::Key("online"), false));
            items.push(("关闭字幕".into(), Action::Track(prop, 0), current == 0));
        }
        let (_, h) = self.size;
        let limit = ((h - 146 - (h / 6).max(60)) / 44).max(if sub { 4 } else { 3 }) as usize;
        // Only materialize the visible rows and one overflow entry. The
        // selection can change independently of the track metadata.
        let revision = m.controls.track_revision;
        if self
            .track_menu
            .as_ref()
            .is_some_and(|t| (t.kind, t.limit, t.revision) != (kind, limit, revision))
        {
            self.track_menu = None;
        }
        let cached = self.track_menu.get_or_insert_with(|| TrackMenu {
            kind,
            limit,
            revision,
            rows: m.track_labels(kind, limit - items.len() + 1),
        });
        let overflow = cached.rows.len() > limit - items.len();
        for (id, desc) in &cached.rows {
            if overflow && items.len() == limit - 1 {
                items.push((
                    "循环切换全部轨道".into(),
                    Action::Key(if sub { "nextsub" } else { "nextaudio" }),
                    false,
                ));
                break;
            }
            items.push((
                format!("{id}   {}", plain(desc)),
                Action::Track(prop, *id),
                *id == current,
            ));
        }
        if sub && !cached.rows.is_empty() {
            if cached.rows.len() > 1 && items.len() < limit {
                items.push((
                    "第二字幕".into(),
                    Action::Key("second-sub"),
                    m.read_number(c"secondary-sid") > 0.,
                ));
            }
            if items.len() < limit {
                items.push((
                    "字幕底色".into(),
                    Action::Key("sub-box"),
                    crate::subtitle_box(m),
                ));
            }
        }
        if items.is_empty() {
            items.push(("没有音轨".into(), Action::Key("close"), false))
        }
        let height = items.len() as i32 * 44 + 20;
        let menu = layout.popup(330, height, if sub { 3 } else { 2 });
        self.menu_top = Some(menu.1);
        self.targets.push((menu, Action::Key("close")));
        self.floating(menu, 16);
        for (i, (label, action, on)) in items.into_iter().enumerate() {
            let r = Rect(menu.0 + 10, menu.1 + 10 + i as i32 * 44, menu.2 - 20, 42);
            self.targets.push((r, action));
            if on || r.has(self.mouse) {
                self.panel(r, 9, Hover, 0)
            }
            self.fit_left(
                r.0 + 16,
                r.1 + 21,
                22,
                if on { Accent } else { Text },
                &label,
                r.2 - 56,
            );
            if on {
                self.icon(r.0 + r.2 - 22, r.1 + 21, Accent, icons::CHECKMARK);
            }
        }
    }

    pub fn stale_pointer_layout(&self, controls: &crate::mpv::Controls) -> bool {
        (!self.targets.is_empty() || self.dragging)
            && (self.pixels != (controls.width, controls.height)
                || self.painted_scale != controls.display_scale)
    }

    pub fn needs_paint(&self) -> bool {
        self.idle
            || self.song.is_some()
            || self.visible
            || self.page_open()
            || self.info
            || self.confirming()
            || (1..100).contains(&self.sub_pos)
            || !self.last.is_empty()
    }

    // Reuse the libass renderer on frequent hide/show. Drop it for
    // exceptional overlays and on minimize, without a periodic GC timer.
    pub fn discard_overlay(&mut self, m: &Mpv) -> Result<(), String> {
        m.cmd(&["osd-overlay", "1", "none", ""])?;
        self.release_sheet();
        Ok(())
    }

    // A minimized player can stay open for hours. Only ordinary toolbar
    // auto-hide keeps the paint buffers warm. Preserve the scroll position
    // and selected row when releasing a potentially large playlist sheet.
    fn release_sheet(&mut self) {
        self.last = String::new();
        self.ass = String::new();
        self.tips = Default::default();
        self.track_menu = None;
        self.targets = Vec::new();
        self.list.names = Vec::new();
        self.list.changed = true;
        self.invalidate_metrics();
    }

    fn trim_hidden_overlay(&mut self) {
        // Keep normal toolbar allocations for the next pointer motion, but
        // release both oversized panel buffers once video is unobstructed.
        debug_assert!(self.last.is_empty());
        self.ass.clear();
        if self.targets.capacity() > 64 {
            self.targets = Vec::new();
        }
        for buf in [&mut self.last, &mut self.ass] {
            if buf.capacity() > 32 * 1024 {
                *buf = String::new();
            }
        }
    }

    pub fn draw(&mut self, m: &mut Mpv) -> Result<Duration, String> {
        let mut refresh = Duration::from_secs(1);
        if !self.visible || !matches!(self.menu, Menu::Audio | Menu::Subs) {
            self.track_menu = None;
        }
        if !self.visible {
            self.volume_open = false;
            self.volume_drag = false;
        }
        self.home_animating = false;
        if !self.metrics_visible() {
            self.invalidate_metrics();
        }
        self.targets.clear();
        self.ass.clear();
        let w = m.controls.width;
        let h = m.controls.height;
        if w < 1. || h < 1. {
            self.tips = Default::default();
            return Ok(refresh);
        }
        self.menu_top = None;
        if self.pixels == (0., 0.) {
            m.watch_display_scale()?;
            self.sub_pos = 100;
        }
        let size = if self.idle && !self.confirming() {
            idle_canvas(w, h, m.controls.display_scale)
        } else {
            logical_size(w, h, m.controls.display_scale, self.idle)
        };
        let resized = self.size != size;
        let viewport_changed = resized || self.pixels != (w, h);
        let switched = self.painted_scale != m.controls.display_scale;
        self.painted_scale = m.controls.display_scale;
        self.size = size;
        self.pixels = (w, h);
        if self.idle
            && !self.failure
            && !self.checked_version
            && !self.confirming()
            && !self.page_open()
        {
            self.checked_version = true;
            self.show_release_link = crate::settings::new_release();
            // Auto-updates and portable upgrades skip Setup. Check only on
            // the first idle home screen, never while loading a movie.
            #[cfg(all(windows, not(feature = "dev-preview"), not(test)))]
            let _ = crate::platform::associations::refresh_icons();
        }
        if switched {
            // A DPI-only transition may have no mouse motion event. Sample
            // once on the new screen, never poll during normal playback.
            self.pointer(m);
        } else if viewport_changed {
            // Reuse the last motion sample instead of querying mpv during resize.
            self.map_pointer();
        }
        if self.idle {
            self.home()
        } else {
            self.music(m.controls.paused || m.controls.ended);
            if self.visible {
                refresh = self.controls(m);
                // Linux drop counters share the progress deadline. Windows
                // schedules its own one-second resource sample separately.
                if !cfg!(windows) && self.metrics_visible() {
                    refresh = refresh.min(Duration::from_secs(1));
                }
            }
        }
        if self.confirming() {
            #[cfg(windows)]
            self.draw_prompt();
        } else if self.list.open {
            self.queue(m);
        } else if self.settings || self.help || self.about_open() {
            self.draw_page();
        } else {
            self.reset_scroll();
            if self.metrics_visible() {
                self.metrics(m);
            }
        }
        self.paint_hint(&m.controls);
        let sub_pos = if self.visible && !self.idle {
            (self
                .menu_top
                .unwrap_or(size.1 - if self.prefs.compact { 98 } else { 118 })
                * 100
                / size.1)
                .max(14)
        } else {
            100
        };
        if self.sub_pos != sub_pos {
            m.cmd(&["set", "sub-pos", &sub_pos.to_string()])?;
            self.sub_pos = sub_pos;
        }
        if self.ass.is_empty() && self.last.len() > 32 * 1024 {
            self.discard_overlay(m)?;
        } else if (resized && !self.ass.is_empty()) || self.ass != self.last {
            m.overlay(&mut self.ass, size)?;
            std::mem::swap(&mut self.ass, &mut self.last);
            if self.last.is_empty() {
                self.trim_hidden_overlay();
            } else if self.ass.capacity() > 64 * 1024 && self.last.len() < 16 * 1024 {
                // A large sheet was replaced by a small persistent overlay
                // (e.g. music). There might never be a fully hidden paint.
                self.ass = String::new();
            }
        }
        Ok(refresh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn density_reflows_even_short_settings_and_preserves_clicks() {
        use crate::settings::FontSize::*;
        for (idle, size) in [
            (false, (660, 360)),
            (true, (660, 464)),
            (true, (797, 569)),
            (true, (1100, 680)),
            (true, (1920, 1080)),
        ] {
            for compact in [false, true] {
                for font in [Small, Smaller, Normal, Bigger, Large] {
                    let mut ui = Ui {
                        idle,
                        size,
                        settings: true,
                        ..Default::default()
                    };
                    ui.prefs.compact = compact;
                    ui.prefs.font_size = font;
                    ui.preferences();
                    for &key in ui.setting_order() {
                        let action = Action::Key(key);
                        let r = ui.targets.iter().find(|(_, a)| *a == action).unwrap().0;
                        assert!(
                            r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= size.0 && r.1 + r.3 <= size.1,
                            "{key}"
                        );
                        ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                        assert_eq!(ui.hit(), Some(action));
                    }
                    let rect = |key| {
                        ui.targets
                            .iter()
                            .find(|(_, a)| *a == Action::Key(key))
                            .unwrap()
                            .0
                    };
                    if idle {
                        let panel = rect("close");
                        assert_eq!(panel.1, 76);
                        assert!(panel.1 + panel.3 <= size.1 - 46);
                        if size.1 >= 680 && compact {
                            assert!(panel.3 < 450)
                        }
                        if size.1 >= 1080 {
                            assert!(panel.3 <= 68 + 9 * 66)
                        }
                        let last = rect(if cfg!(windows) {
                            "update"
                        } else {
                            "clear-playlist"
                        });
                        assert!(panel.1 + panel.3 - last.1 - last.3 <= panel.3 / 10);
                    }
                    let language = rect("language");
                    let dark = rect("dark");
                    assert_eq!(language.1 == dark.1, compact);
                    if compact {
                        assert!(language.0 + language.2 < dark.0);
                    } else {
                        assert!(language.1 + language.3 < dark.1);
                    }
                    if size == (1100, 680) && font == Normal {
                        assert_eq!(language.3, if compact { 32 } else { 46 });
                        let visual = language.field_surface();
                        assert_eq!(visual.3, if compact { 32 } else { 40 });
                        assert_eq!(visual.1 + visual.3 / 2, language.1 + language.3 / 2);
                        if !compact {
                            assert!(dark.field_surface().1 - (visual.1 + visual.3) >= 14);
                            ui.mouse = (language.0 + 10, language.1 + 1);
                            assert_eq!(ui.hit(), Some(Action::Key("language")));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn settings_keyboard_visits_every_visible_control_once() {
        for idle in [false, true] {
            for size in [(660, 360), (920, 520), (1920, 1080)] {
                let mut ui = Ui {
                    size,
                    idle,
                    settings: true,
                    ..Default::default()
                };
                #[cfg(windows)]
                if size.0 == 920 {
                    ui.gpu_settings = true;
                }
                ui.preferences();
                let order = ui.setting_order();
                for &key in order {
                    ui.tab_setting(false);
                    assert_eq!(ui.setting_focus, Some(key));
                    assert_eq!(
                        ui.targets
                            .iter()
                            .filter(|(_, a)| *a == Action::Key(key))
                            .count(),
                        1
                    );
                    let old = ui.ass.len();
                    ui.setting_ring();
                    assert!(ui.ass.len() > old);
                }
                ui.tab_setting(false);
                assert_eq!(ui.setting_focus, Some(order[0]));
                ui.tab_setting(true);
                assert_eq!(ui.setting_focus, order.last().copied());
            }
        }
    }

    #[test]
    fn localized_settings_actions_keep_labels_inside_their_targets() {
        use crate::settings::FontSize::*;
        let mut ui = Ui::default();
        for lang in Language::ALL {
            ui.prefs.lang = lang;
            for font in [Small, Smaller, Normal, Bigger, Large] {
                ui.prefs.font_size = font;
                for width in [616, 630, 779, 780, 860, 1100] {
                    ui.ass.clear();
                    ui.targets.clear();
                    ui.settings_actions(Rect(0, 0, width, 360));
                    let mut end = width - 66 - Ui::settings_actions_width(width);
                    assert_eq!(ui.targets.len(), 2);
                    assert!(!ui.targets.iter().any(|(_, a)| *a == Action::Key("about")));
                    for ((r, _), label) in ui.targets.iter().zip(["配色目录", "更多"]) {
                        let text = lang.tr(label);
                        let line = ui
                            .ass
                            .lines()
                            .find(|l| l.ends_with(&format!("}}{text}")))
                            .unwrap();
                        let fs: i32 = line
                            .split_once(r"\fs")
                            .unwrap()
                            .1
                            .split('\\')
                            .next()
                            .unwrap()
                            .parse()
                            .unwrap();
                        assert!(r.0 >= end && fs >= 12);
                        assert!(
                            (ui.text_units(text) * fs + 9) / 10 <= r.2 - 44,
                            "{text} {width} {font:?}"
                        );
                        end = r.0 + r.2;
                    }
                    assert!(end <= width - 66);
                }
            }
        }
    }

    #[test]
    fn english_peer_labels_share_one_font_at_every_text_scale() {
        use crate::settings::FontSize;
        // Check emitted ASS sizes, including each line of wrapped labels.
        fn same_size(ass: &str, labels: &[&str], max: i32) -> i32 {
            let mut sizes = Vec::new();
            for label in labels {
                let row = ass
                    .lines()
                    .find(|l| {
                        l.split_once('}').is_some_and(|(_, s)| {
                            s == *label || s.starts_with(&format!("{label} "))
                        })
                    })
                    .unwrap_or_else(|| panic!("missing label {label}"));
                let size: i32 = row
                    .split_once(r"\fs")
                    .unwrap()
                    .1
                    .split('\\')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap();
                sizes.push(size);
            }
            assert!(
                sizes.iter().all(|s| *s == sizes[0] && *s <= max),
                "{labels:?} {sizes:?}"
            );
            sizes[0]
        }
        for size in [(660, 464), (870, 520), (1100, 680), (1920, 1080)] {
            for font in [
                FontSize::Small,
                FontSize::Smaller,
                FontSize::Normal,
                FontSize::Bigger,
                FontSize::Large,
            ] {
                for compact in [true, false] {
                    let mut ui = Ui {
                        idle: true,
                        size,
                        ..Default::default()
                    };
                    ui.prefs.lang = Language::English;
                    ui.prefs.font_size = font;
                    ui.prefs.compact = compact;
                    ui.home();
                    for key in ["Ctrl + O", "F1", "F2", "F4", "F12"] {
                        assert!(!ui.ass.contains(&format!("}}{key}\n")));
                    }
                    if ui.wide_home() {
                        if !compact {
                            same_size(
                                &ui.ass,
                                &["Home", "Playlist", "Shortcuts", "Settings", "About"],
                                font.adjust(23),
                            );
                        }
                        same_size(&ui.ass, &["Seek", "Resume", "Hide"], font.adjust(21));
                    }
                    ui.ass.clear();
                    ui.targets.clear();
                    ui.settings = true;
                    ui.home();
                    let panel_start = ui.ass.len();
                    ui.preferences();
                    let body = same_size(
                        &ui.ass,
                        &[
                            "Language",
                            "Theme",
                            "Text size",
                            "Density",
                            "Seek",
                            "Resume",
                            "Remember",
                            "Hide",
                            "Repeat",
                            "Clear",
                        ],
                        font.adjust(21),
                    );
                    same_size(&ui.ass, &["Compact", "Comfortable"], font.adjust(21));
                    if ui.wide_home() && !compact {
                        let nav = same_size(
                            &ui.ass,
                            &["Home", "Playlist", "Shortcuts", "Settings", "About"],
                            font.adjust(21),
                        );
                        assert_eq!(nav, body, "tabs vs settings at {size:?} {font:?}");
                        assert_eq!(
                            body,
                            font.adjust(ui.body_size()),
                            "zoom at {size:?} {font:?}"
                        );
                        same_size(
                            &ui.ass[panel_start..],
                            &[
                                "Language",
                                "Dark",
                                "Light",
                                &format!("{} px", font.px()),
                                "Compact",
                                "Comfortable",
                                "30 s",
                            ],
                            body,
                        );
                    }
                    same_size(
                        &ui.ass[panel_start..],
                        &["Skin folder", "More"],
                        font.adjust(19),
                    );
                    #[cfg(windows)]
                    same_size(&ui.ass, &["Auto-download", "Restart"], font.adjust(20));
                }
            }
        }
    }

    #[test]
    fn shortcut_tabs_fit_compact_playback_and_home() {
        for idle in [false, true] {
            for w in [660, 870, 1100, 1920] {
                for lang in Language::ALL {
                    let mut ui = Ui {
                        idle,
                        help: true,
                        size: (w, if idle { 464 } else { 360 }),
                        ..Default::default()
                    };
                    ui.prefs.lang = lang;
                    ui.shortcuts();
                    assert!(ui.ass.contains("Ctrl + O"));
                    for key in [
                        "keys-basic",
                        "keys-more",
                        "keys-app",
                        "key-settings",
                        "mouse-settings",
                    ] {
                        let &(Rect(x, y, w, h), action) = ui
                            .targets
                            .iter()
                            .find(|(_, a)| *a == Action::Key(key))
                            .unwrap();
                        ui.mouse = (x + w / 2, y + h / 2);
                        assert_eq!(ui.hit(), Some(action));
                    }
                    ui.targets.clear();
                    ui.ass.clear();
                    ui.key_page = 1;
                    ui.shortcuts();
                    for key in [
                        "Shift+S",
                        "Ctrl+C",
                        "Ctrl+J",
                        "Ctrl+B",
                        "Ctrl+Shift+L",
                        "Ctrl+Shift+S",
                        "F8",
                        "F9",
                    ] {
                        assert!(ui.ass.contains(key));
                    }
                    ui.ass.clear();
                    ui.targets.clear();
                    ui.key_page = 2;
                    ui.shortcuts();
                    for key in ["F12", "Ctrl+W", "Ctrl+PgUp", "F6"] {
                        assert!(ui.ass.contains(key));
                    }
                    assert!(ui.targets.iter().all(|(r, _)| r.0 >= 0
                        && r.1 >= 0
                        && r.0 + r.2 <= ui.size.0
                        && r.1 + r.3 <= ui.size.1));
                }
            }
        }
    }
    #[test]
    fn obscured_metrics_do_not_need_a_sampling_timer() {
        let mut ui = Ui {
            info: true,
            size: (720, 480),
            ..Default::default()
        };
        assert!(ui.metrics_visible());
        ui.settings = true;
        assert!(!ui.metrics_visible());
        ui.settings = false;
        ui.help = true;
        assert!(!ui.metrics_visible());
        ui.help = false;
        ui.list.open = true;
        assert!(!ui.metrics_visible());
        ui.list.open = false;
        ui.visible = true;
        ui.menu = Menu::Audio;
        ui.menu_top = Some(40);
        assert!(!ui.metrics_visible());
        ui.menu = Menu::Closed;
        assert!(ui.metrics_visible());
    }

    #[test]
    fn released_sheet_rebuilds_the_same_queue_without_retaining_buffers() {
        let mut ui = Ui::default();
        ui.list.open = true;
        ui.list.first = 93;
        ui.list.current = Some(94);
        ui.list.names = vec!["x".repeat(60); 30];
        ui.last.reserve(24000);
        ui.ass.reserve(20000);
        ui.targets.reserve(32);
        ui.release_sheet();
        assert_eq!(
            ui.last.capacity()
                + ui.ass.capacity()
                + ui.targets.capacity()
                + ui.list.names.capacity(),
            0
        );
        assert!(ui.list.open && ui.list.changed);
        assert_eq!((ui.list.first, ui.list.current), (93, Some(94)));
    }

    #[test]
    fn hidden_overlay_keeps_small_buffers_only() {
        let mut ui = Ui {
            ass: "x".repeat(65536),
            ..Default::default()
        };
        ui.last.reserve(131072);
        ui.targets.reserve(256);
        ui.trim_hidden_overlay();
        assert_eq!(
            ui.ass.capacity() + ui.last.capacity() + ui.targets.capacity(),
            0
        );
        ui.ass.reserve(4096);
        let cap = ui.ass.capacity();
        ui.trim_hidden_overlay();
        assert_eq!(ui.ass.capacity(), cap);
    }

    #[test]
    fn hidden_video_needs_only_one_clear_after_an_overlay() {
        let mut ui = Ui::default();
        assert!(!ui.needs_paint());
        ui.help = true;
        assert!(ui.needs_paint());
        ui.help = false;
        ui.last.push_str("previous overlay");
        assert!(ui.needs_paint());
        ui.last.clear();
        assert!(!ui.needs_paint());
        ui.list.open = true;
        assert!(ui.needs_paint());
    }

    #[test]
    fn countdown_and_hover_use_the_next_visible_boundary() {
        let delay = |at, mode| next_progress(at, 7200.75, 1., 1000, mode).as_millis();
        assert_eq!(delay(0.25, ClockMode::Elapsed), 750);
        assert_eq!(delay(0.25, ClockMode::Remaining), 500);
        assert_eq!(delay(0.75, ClockMode::Remaining), 1000);
        assert_eq!(delay(0.25, ClockMode::Static), 4000);
        assert_eq!(delay(7.1, ClockMode::Static), 250);
    }

    #[test]
    fn progress_waits_for_a_visible_change() {
        let ms = |pos, duration, speed| {
            next_progress(pos, duration, speed, 1000, ClockMode::Elapsed).as_millis()
        };
        assert_eq!(ms(9., 7200., 1.), 1000);
        assert_eq!(ms(9.5, 7200., 1.), 500);
        assert_eq!(ms(9., 7200., 2.), 500);
        assert_eq!(ms(9., 7200., 0.25), 4000);
        assert_eq!(ms(9., 30., 1.), 250);
        assert_eq!(ms(1., 1500., 1.), 500);
        assert_eq!(ms(0., f64::NAN, 1.), 1000);
        assert_eq!(ms(f64::NAN, 1., 1.), 250);
    }

    #[test]
    fn stale_buttons_refresh_before_click_but_hidden_video_does_not() {
        let mut ui = Ui {
            pixels: (1280., 720.),
            painted_scale: 1.,
            ..Default::default()
        };
        let mut c = crate::mpv::Controls {
            width: 1280.,
            height: 720.,
            display_scale: 2.,
            ..Default::default()
        };
        assert!(!ui.stale_pointer_layout(&c));
        ui.targets.push((Rect(0, 0, 20, 20), Action::Key("play")));
        assert!(ui.stale_pointer_layout(&c));
        c.display_scale = 1.;
        assert!(!ui.stale_pointer_layout(&c));
        c.width = 960.;
        assert!(ui.stale_pointer_layout(&c));
        ui.targets.clear();
        ui.dragging = true;
        assert!(ui.stale_pointer_layout(&c));
    }

    #[test]
    fn pointer_tracks_monitor_changes_without_a_size_change() {
        let mut ui = Ui {
            pixels: (1920., 1080.),
            ..Default::default()
        };
        for dpi in [1., 2., 1.25, 1.75, 1.] {
            ui.size = logical_size(1920., 1080., dpi, false);
            let layout = Layout::new(ui.size);
            let Rect(x, y, w, h) = layout.play;
            ui.pointer_pixels = (
                f64::from(x + w / 2) * 1920. / f64::from(ui.size.0),
                f64::from(y + h / 2) * 1080. / f64::from(ui.size.1),
            );
            ui.map_pointer();
            assert!(layout.play.has(ui.mouse));
            ui.pointer_pixels = (-1., -1.);
            ui.map_pointer();
            assert!(ui.mouse.0 < 0 && ui.mouse.1 < 0);
        }
    }

    #[test]
    fn equivalent_dpi_scaled_windows_have_the_same_layout() {
        for idle in [false, true] {
            let layout = |factor: f64, dpi| logical_size(1280. * factor, 720. * factor, dpi, idle);
            for scale in [1., 1.25, 1.5, 1.75, 2., 2.5, 3., 4.] {
                assert_eq!(layout(scale, scale), layout(1., 1.));
            }
            for unavailable in [0., -1., f64::NAN, f64::INFINITY] {
                assert_eq!(layout(1., unavailable), layout(1., 1.));
            }
            // A DPI change alone must enlarge controls, even above 200%.
            assert!(layout(3., 2.5).0 < layout(3., 2.).0);
            assert!(layout(3., 2.).0 < layout(3., 1.).0);
        }
    }

    #[test]
    fn resized_panels_and_hit_targets_fit_portrait_ultrawide_and_small_windows() {
        for (width, height) in [
            (450, 800),
            (640, 360),
            (1280, 720),
            (1366, 768),
            (1080, 1920),
            (1920, 1080),
            (2560, 1440),
            (3440, 1440),
            (3840, 2160),
            (7680, 4320),
        ] {
            for dpi in [1., 1.25, 1.5, 2., 2.5, 3., 4.] {
                for idle in [false, true] {
                    let size = logical_size(width.into(), height.into(), dpi, idle);
                    let (w, h) = size;
                    assert!(w >= if idle { 520 } else { 660 } && h >= if idle { 464 } else { 360 });
                    let mut ui = Ui {
                        size,
                        idle,
                        ..Default::default()
                    };
                    if idle {
                        ui.home();
                    }
                    ui.preferences();
                    #[cfg(windows)]
                    {
                        ui.gpu_settings = true;
                        ui.preferences();
                    }
                    ui.shortcuts();
                    for (Rect(x, y, a, b), action) in ui.targets {
                        assert!(
                            x >= 0 && y >= 0 && x + a <= w && y + b <= h,
                            "{action:?} outside {size:?} at {width}x{height} {dpi}x"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn layout_keeps_buttons_aligned_and_popups_inside_window() {
        for w in 660..=1920 {
            for h in [360, 480, 620, 1400] {
                let layout = Layout::new((w, h));
                assert_eq!(layout.play.1 + layout.play.3 / 2, layout.row);
                let mut right = if layout.compact { 214 } else { 290 };
                for r in [layout.settings, layout.playlist]
                    .into_iter()
                    .chain(layout.tools)
                {
                    assert!(r.0 >= right && r.0 + r.2 < w);
                    assert_eq!(r.1 + r.3 / 2, layout.row);
                    right = r.0 + r.2;
                }
                for index in 2..=4 {
                    let Rect(x, y, width, height) = layout.popup(352, 206, index);
                    assert!(x >= 16 && x + width <= w - 16 && y >= 0 && y + height < layout.bar.1);
                }
            }
        }
    }
    #[test]
    fn borderless_drag_never_steals_toolbar_or_navigation_clicks() {
        let mut ui = Ui {
            borderless: true,
            idle: true,
            size: (1100, 680),
            ..Default::default()
        };
        ui.home();
        ui.mouse = (120, 24);
        assert!(ui.title_drag());
        ui.mouse = (1057, 34);
        assert!(!ui.title_drag());
        ui.mouse = (400, 500);
        assert!(!ui.title_drag());
        ui.borderless = false;
        ui.mouse = (120, 24);
        assert!(!ui.title_drag());
    }
    #[test]
    fn toolbar_jumps_have_full_height_and_never_overlap_clock_or_settings() {
        for w in 660..=2200 {
            let l = Layout::new((w, 600));
            for long in [true, false] {
                if let Some([a, b]) = l.jumps(long) {
                    let clock_end = if l.compact {
                        207
                    } else if long {
                        275
                    } else {
                        213
                    };
                    assert!(a.0 >= clock_end + 10 && a.0 + a.2 < b.0 && b.0 + b.2 < l.settings.0);
                    for r in [a, b] {
                        assert!(r.2 >= 42 && r.3 >= 42 && r.1 + r.3 / 2 == l.row);
                    }
                }
            }
        }
    }
    #[test]
    fn preview_badge_tracks_the_same_row_and_hit_box_at_every_dpi() {
        for light in [true, false] {
            for (width, height) in [
                (640, 360),
                (1280, 720),
                (1920, 1080),
                (3840, 2160),
                (7680, 4320),
            ] {
                for dpi in [1., 1.25, 1.5, 1.75, 2., 2.5, 3.] {
                    let size = logical_size(width as f64, height as f64, dpi, false);
                    let l = Layout::new(size);
                    let mut ui = Ui {
                        size,
                        pixels: (width as f64, height as f64),
                        ..Default::default()
                    };
                    ui.prefs.light = light;
                    ui.pointer_pixels = (width as f64 / 2., 0.);
                    ui.timestamp(&l, 0., 7200., true);
                    let r = ui.targets[0].0;
                    assert!(r.0 + r.2 < l.settings.0 && r.1 + r.3 / 2 == l.row);
                    assert!(
                        ui.ass
                            .contains(&format!(r"\an5\pos({},{})", r.0 + r.2 / 2, l.row))
                    );
                    assert!(ui.ass.contains("1:00:00"));
                }
            }
        }
    }

    #[test]
    fn toolbar_space_and_remaining_time_do_not_toggle_video() {
        for size in [(660, 360), (999, 500), (1000, 510), (1366, 768)] {
            let mut ui = Ui {
                size,
                remaining: true,
                ..Default::default()
            };
            let layout = Layout::new(size);
            ui.toolbar_surface();
            ui.mouse = (112, layout.row);
            assert_eq!(ui.hit(), Some(Action::Key("close")));
            ui.timestamp(&layout, 12.3, 3712., false);
            assert_eq!(ui.hit(), Some(Action::Key("time-mode")));
            assert!(ui.ass.contains("-1:01:40"));
            let r = ui.targets.last().unwrap().0;
            assert!(r.0 + r.2 <= layout.settings.0);
            ui.mouse = (112, layout.row - 120);
            assert_eq!(ui.hit(), None);
            ui.ass.clear();
            ui.timestamp(&layout, 12.3, 0., false);
            assert!(ui.ass.contains("00:12"));
            assert!(!ui.ass.contains("-00:00"));
        }
    }

    #[test]
    fn windows_metrics_wrap_without_covering_menus() {
        let values = [
            ("片源", "7680×4320", Accent),
            ("窗口", "3840×2160", Green),
            ("解码", "d3d11va-copy", Purple),
            ("源帧率", "120.00 fps", Accent),
            ("输出丢帧", "10000", Green),
            ("CPU", "100.0%", Purple),
            ("工作集", "12345 MiB", Accent),
        ];
        for width in [660, 899, 900, 1100, 1920] {
            let mut ui = Ui {
                size: (width, 360),
                ..Default::default()
            };
            ui.metrics_panel(&values);
            let panel = ui.targets[0].0;
            assert_eq!(panel.3, if width < 900 { 132 } else { 88 });
            assert!(panel.1 + panel.3 < Layout::new(ui.size).bar.1);
            assert!(ui.ass.contains("d3d11va-copy"));
            assert!(ui.ass.contains("12345 MiB"));
        }
    }

    #[test]
    fn speed_choices_hit_the_rendered_cells_and_leave_space_for_controls() {
        for size in [(660, 360), (999, 400), (1000, 480), (1920, 1080)] {
            let mut ui = Ui {
                size,
                ..Default::default()
            };
            let layout = Layout::new(size);
            ui.speed_menu(&layout, 1.25);
            let mut rates = Vec::new();
            for &(Rect(x, y, w, h), action) in &ui.targets {
                assert!(x >= 0 && y >= 0 && x + w <= size.0 && y + h < layout.bar.1);
                if let Action::Speed(rate) = action {
                    rates.push(rate);
                    ui.mouse = (x + w / 2, y + h / 2);
                    assert_eq!(ui.hit(), Some(action));
                }
            }
            assert_eq!(rates, SPEEDS);
        }
    }
    #[test]
    fn default_speed_menu_has_independent_targets_at_large_text_size() {
        for lang in Language::ALL {
            for saved in [None, Some(1.5)] {
                let mut ui = Ui {
                    menu: Menu::DefaultSpeed,
                    size: (660, 360),
                    ..Default::default()
                };
                ui.prefs.lang = lang;
                ui.prefs.default_speed = saved;
                ui.prefs.font_size = crate::settings::FontSize::Large;
                let layout = Layout::new(ui.size);
                ui.speed_menu(&layout, 1.25);
                let mut rates = Vec::new();
                let mut clear = false;
                let mut back = false;
                for &(Rect(x, y, w, h), action) in ui.targets.iter().skip(1) {
                    assert!(x >= 0 && y >= 0 && x + w <= ui.size.0 && y + h < layout.bar.1);
                    ui.mouse = (x + w / 2, y + h / 2);
                    assert_eq!(ui.hit(), Some(action));
                    match action {
                        Action::DefaultSpeed(rate) => rates.push(rate),
                        Action::Key("clear-speed") => clear = true,
                        Action::Key("speed") => back = true,
                        other => panic!("unexpected speed action {other:?}"),
                    }
                }
                assert_eq!(rates, SPEEDS);
                assert!(back);
                assert_eq!(clear, saved.is_some());
            }
        }
    }

    #[test]
    fn home_actions_fit_and_share_the_content_center() {
        for w in [660, 869, 870, 871, 1099, 1100, 1920] {
            for h in [464, 519, 520, 619, 1080] {
                let mut ui = Ui {
                    size: (w, h),
                    idle: true,
                    ..Default::default()
                };
                ui.home();
                let mut opens = 0;
                for (i, &(Rect(x, y, width, height), action)) in ui.targets.iter().enumerate() {
                    assert!(x >= 0 && y >= 0 && x + width <= w && y + height <= h);
                    if action == Action::Key("open") {
                        opens += 1;
                        assert_eq!(x + width / 2, ui.page_center());
                    }
                    for &(Rect(a, b, c, d), _) in &ui.targets[..i] {
                        assert!(x + width <= a || a + c <= x || y + height <= b || b + d <= y);
                    }
                }
                assert_eq!(opens, 1); // The hero and button form one continuous target.
            }
        }
    }

    #[test]
    fn hover_time_does_not_round_to_the_next_minute() {
        assert_eq!(preview_time(59.9999, true), "00:59.999");
        assert_eq!(preview_time(3600.125, true), "1:00:00");
        assert_eq!(preview_time(3600.125, false), "1:00:00.125");
        assert_eq!(preview_time(0., false), "00:00.000");
    }

    #[test]
    fn pointer_only_repaints_when_hover_or_preview_changes() {
        let mut ui = Ui::default();
        ui.targets.push((Rect(10, 10, 40, 40), Action::Key("open")));
        ui.targets.push((Rect(60, 10, 40, 40), Action::Key("open")));
        ui.targets.push((Rect(0, 80, 200, 24), Action::Seek(0.)));
        ui.mouse = (15, 20);
        assert!(!ui.hover_changed((12, 19)));
        assert!(ui.hover_changed((70, 20)));
        assert!(ui.hover_changed((5, 20)));
        ui.mouse = (150, 20);
        assert!(!ui.hover_changed((140, 21)));
        ui.mouse = (110, 85);
        assert!(ui.hover_changed((109, 85)));
        assert!(!ui.hover_changed((110, 86)));
        assert!(ui.hover_changed((110, 79)));
    }

    #[test]
    fn home_reuses_the_fluent_open_outline_without_blur() {
        let mut ui = Ui {
            size: (1100, 620),
            idle: true,
            ..Default::default()
        };
        ui.home();
        assert!(ui.ass.contains(icons::FOLDER_OPEN));
        assert!(!ui.ass.contains(r"\blur"));
        assert!(!ui.ass.contains(r"\clip"));
    }

    #[test]
    fn segmented_controls_cover_every_pixel_once() {
        for width in 206..=390 {
            for count in 2..=4 {
                let panel = Rect(11, 23, width, 38);
                let mut right = panel.0;
                for i in 0..count {
                    let cell = panel.column(i, count);
                    assert_eq!(cell.0, right);
                    assert!((cell.2 - width / count as i32).abs() <= 1);
                    right += cell.2;
                }
                assert_eq!(right, panel.0 + width);
            }
        }
    }

    #[test]
    fn metadata_cannot_inject_ass_events() {
        let title = plain("{\\an2}Title\n\\N");
        assert!(!title.contains(['{', '}', '\n', '\\']));
    }

    #[test]
    fn drag_keeps_subpixel_precision_and_skips_duplicate_keyframes() {
        let mut ui = Ui {
            size: (1100, 620),
            pixels: (3300., 1860.),
            pointer_pixels: (1650., 1572.),
            ..Default::default()
        };
        let bar = Layout::new(ui.size).bar;
        ui.targets.push((bar, Action::Seek(0.)));
        ui.map_pointer();
        let now = std::time::Instant::now();
        assert_eq!(ui.drag_preview(now), Some(50.));
        let next = now + ui.seeks.drag_interval();
        ui.pointer_pixels.1 += 1.;
        ui.map_pointer();
        assert_eq!(ui.drag_preview(next), None);
        ui.pointer_pixels.0 += 1.;
        ui.map_pointer();
        assert_eq!(ui.mouse.0, 550);
        assert_eq!(ui.drag_preview(now), None);
        let precise = ui.seek_percent();
        assert!((precise - (50. + 100. / 3060.)).abs() < 1e-9);
        assert_eq!(ui.hit(), Some(Action::Seek(precise)));
        assert_eq!(ui.drag_preview(next), Some(precise));
        for (x, expected) in [(-1., 0.), (3300., 100.)] {
            ui.pointer_pixels.0 = x;
            assert_eq!(ui.seek_percent(), expected);
        }
    }

    #[test]
    fn progress_uses_relative_mouse_position_and_topmost_target() {
        let mut ui = Ui::default();
        ui.targets.push((Rect(40, 400, 800, 30), Action::Seek(0.)));
        ui.mouse = (440, 415);
        assert_eq!(ui.hit(), Some(Action::Seek(50.)));
        ui.targets.push((Rect(440, 400, 50, 30), Action::Speed(2.)));
        assert_eq!(ui.hit(), Some(Action::Speed(2.)));
        ui.mouse = (840, 415);
        assert_eq!(ui.hit(), None);
    }
}
