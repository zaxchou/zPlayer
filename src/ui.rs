//! A single ASS overlay. Painting registers hit targets at the same coordinates.
mod home;
mod icons;
mod language;
mod music;
pub use music::Song;
#[cfg(windows)]
mod prompt;
#[cfg(windows)]
pub use prompt::Prompt;
mod queue;
mod skin;
#[cfg(windows)]
mod updates;
use crate::mpv::Mpv;
use crate::settings::Language;
use skin::Paint::{self, *};
use std::cell::OnceCell;
use std::fmt::Write;
use std::time::Duration;

pub const SPEEDS: [f64; 12] = [
    0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0,
];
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
    Subs,
    Audio,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action<'a> {
    Key(&'a str),
    Language(crate::settings::Language),
    Seek(f64),
    Speed(f64),
    Item(usize, crate::playlist::Edit),
    Track(&'static str, i32),
}
#[derive(Clone, Copy)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn inset(self, by: i32) -> Self {
        Self(self.0 + by, self.1 + by, self.2 - 2 * by, self.3 - 2 * by)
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
    // At 1100 logical pixels use the system scale. Let window width account
    // for a third of the zoom so larger windows also gain usable space.
    let scale = ((2. * dpi + w / 1100.) / 3.)
        .min(w / 660.)
        .min(h / if idle { 464. } else { 360. });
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
        let row = h - 52;
        let widths = if compact {
            [44, 44, 44, 44, 76, 44]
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
            bar: Rect(40, h - 110, w - 80, 28),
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
    telemetry: Option<Telemetry>,
    pub list: crate::playlist::Playlist,
    pub siblings: Option<crate::folder::Pending>,
    pub menu: Menu,
    pub visible: bool,
    pub dragging: bool,
    pub borderless: bool,
    pub mini: Option<crate::window::Mini>,
    pub dragged_window: bool,
    pub remaining: bool,
    pub song: Option<Song>,
    pub seeks: crate::seek::Seeks,
    pub preview_at: Option<std::time::Instant>,
    pub preview_percent: Option<f64>,
    skin: OnceCell<skin::Skin>,
    pub prefs: crate::settings::Settings,
    pub settings: bool,
    pub language_focus: Option<crate::settings::Language>,
    pub setting_focus: Option<&'static str>,
    #[cfg(windows)]
    pub gpu_settings: bool,
    #[cfg(windows)]
    pub updater: crate::update::Updater,
    #[cfg(windows)]
    pub pressed_before_ready: bool,
    pub idle: bool,
    home_hover: u8,
    pub home_animating: bool,
    pub failure: bool,
    pub help: bool,
    pub more_keys: bool,
    #[cfg(windows)]
    dialog: Option<prompt::Dialog>,
    pub info: bool,
    #[cfg(windows)]
    pub resources: Option<(f64, f64)>,
    size: (i32, i32),
    mouse: (i32, i32),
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
        // Hover and tips replace the live time. Only the thumb advances.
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
    pub fn modal_open(&self) -> bool {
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
            && !self.modal_open()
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
        self.hover_changed(previous)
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
        #[cfg(windows)]
        let color = if self.modal_open() {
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

    fn fit_size(&self, size: i32, text: &str, width: i32) -> i32 {
        let units: i32 = text
            .chars()
            .map(|c| match c {
                'i' | 'l' | ' ' | '.' | 'I' => 3,
                'm' | 'w' | 'M' | 'W' => 8,
                '\u{0400}'..='\u{052F}' => 6,
                '\u{2E80}'..='\u{FFFF}' => {
                    if cfg!(windows) && !font().starts_with("Noto ") {
                        9
                    } else {
                        7
                    }
                }
                'a'..='z' => 4,
                _ => 5,
            })
            .sum();
        let limit = width * 10 / units.max(1);
        size.min(limit.max(14) - self.prefs.font_size.adjust(0))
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
    fn button(&mut self, r: Rect, text: &str, action: Action<'static>, selected: bool) {
        self.targets.push((r, action));
        if r.has(self.mouse) || selected {
            self.panel(r, 8, if selected { Selected } else { Hover }, 0)
        }
        self.fit_label(
            r.0 + r.2 / 2,
            r.1 + r.3 / 2,
            23,
            if selected { Accent } else { Text },
            text,
            r.2 - 12,
        );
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

    fn heading(&mut self, x: i32, y: i32, title: &str) {
        let text = self.prefs.lang.tr(title);
        self.left(x, y, 26, Text, &format!("{{\\b1}}{text}"));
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
        self.heading(panel.0 + 62, y, title);
        self.dismiss(panel.0 + panel.2 - 36, y, action);
        self.panel(Rect(panel.0 + 26, y + 27, panel.2 - 52, 1), 0, Edge, 0);
    }

    fn shortcuts(&mut self) {
        let x = self.page_center();
        let width = self.page_width();
        let half = width / 2;
        let pitch = ((self.size.1 - if self.idle { 242 } else { 136 }) / 8).clamp(
            27,
            if self.prefs.compact {
                35
            } else if self.idle {
                54
            } else {
                43
            },
        );
        let height = 120 + pitch * 8;
        let top = self.page_top(height);
        let panel = Rect(x - half, top, width, height);
        self.sheet_header(panel, icons::KEYBOARD, "键盘快捷键", "help");
        let tabs = Rect(x + half - 268, top + 10, 194, 36);
        self.preferences_row(
            tabs,
            &[
                ("常用", "keys-basic", !self.more_keys),
                ("更多", "keys-more", self.more_keys),
            ],
        );
        if width >= 700 {
            self.label(tabs.0 - 32, top + 28, 17, Muted, "Tab");
        }
        self.panel(Rect(x, top + 70, 1, height - 132), 0, Edge, 0);
        let bindings = if self.more_keys {
            [
                ("无边框", "F7", ""),
                ("迷你窗", "F8", ""),
                ("窗口置顶", "F9", ""),
                #[cfg(windows)]
                ("下一显示器", "F10", ""),
                #[cfg(not(windows))]
                ("刷新配色", "F6", ""),
                ("全屏", "F11", ""),
                ("静音切换", "M", ""),
                ("恢复原速", "Z", ""),
                ("设置", "F4", ""),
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
        for (i, (name, key, second)) in bindings.into_iter().enumerate() {
            let x = x - half + 26 + (i as i32 / 8) * (half - 12);
            let offset = half - 144;
            let y = top + 62 + pitch / 2 + (i as i32 % 8) * pitch;
            let key_height = (pitch - 5).min(27);
            self.fit_left(x, y, 21, Text, name, offset - 9);
            let mut cap = |offset, width, text: &str, size| {
                self.panel(
                    Rect(x + offset, y - key_height / 2, width, key_height),
                    6,
                    Canvas,
                    0,
                );
                self.label(x + offset + width / 2, y, size, Accent, text);
            };
            if second.is_empty() {
                cap(
                    offset,
                    104,
                    key,
                    if key.len() > 13 {
                        15
                    } else if key.len() > 10 {
                        17
                    } else {
                        19
                    },
                );
            } else {
                let size = if key == "," { 25 } else { 21 };
                cap(offset, 50, key, size);
                cap(offset + 54, 50, second, size);
            }
        }
        let y = top + height - 27;
        let row = Rect(x - half + 15, y - 21, width - 30, 42);
        self.targets.push((row, Action::Key("keyboard-toolbar")));
        self.panel(Rect(x - half + 26, y - 24, width - 52, 1), 0, Edge, 0);
        if row.has(self.mouse) {
            self.panel(row, 8, Hover, 0);
        }
        self.left(x - half + 26, y, 21, Text, "键盘操作时隐藏工具栏");
        self.left(x + half - 125, y, 20, Muted, "F3");
        self.switch(x + half - 26, y, !self.prefs.keyboard_toolbar);
    }

    fn setting_order(&self) -> &'static [&'static str] {
        #[cfg(windows)]
        if self.gpu_settings {
            return &["zero-copy", "gpu-auto", "gpu-latency", "gpu-lean"];
        }
        &[
            "language",
            "dark",
            "light",
            "text-small",
            "text-normal",
            "text-large",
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
            "reload-skin",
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

    fn preferences_row(&mut self, r: Rect, items: &[(&str, &'static str, bool)]) {
        self.panel(r, 9, Canvas, 0);
        for (i, &(name, key, active)) in items.iter().enumerate() {
            let cell = r.column(i, items.len());
            self.targets.push((cell, Action::Key(key)));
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
            self.fit_label(
                cell.0 + cell.2 / 2,
                cell.1 + cell.3 / 2,
                21,
                if active { Accent } else { Muted },
                name,
                cell.2 - 10,
            );
        }
    }

    fn preferences(&mut self) {
        use crate::settings::FontSize;
        let x = self.page_center();
        let width = self.page_width();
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
            self.left(left, y + 86, 22, Text, "D3D11 零拷贝");
            self.fit_left(
                left,
                y + 114,
                18,
                Muted,
                "直接读取解码表面，画面异常时请关闭",
                right - left - 54,
            );
            self.switch(right, y + 100, self.prefs.zero_copy);
            self.panel(Rect(left, y + 146, right - left, 1), 0, Edge, 0);
            self.left(left, y + 171, 21, Text, "硬解队列");
            let q = self.prefs.gpu_queue;
            self.preferences_row(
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
                18,
                Muted,
                "重启后生效，出现卡顿时请恢复默认队列",
                right - left,
            );
            return;
        }
        let available = self.size.1 - if self.idle { 122 } else { 24 };
        let rows = if cfg!(windows) { 9 } else { 8 };
        let max_pitch = if self.prefs.compact {
            44
        } else if self.idle {
            68
        } else {
            56
        };
        let pitch = ((available - 68) / rows).clamp(29, max_pitch);
        let cell_h = (pitch - 2).min(if self.prefs.compact { 34 } else { 38 });
        let height = 68 + pitch * rows;
        let top = self.page_top(height);
        let panel = Rect(left - 26, top, width, height);
        let header = top + 28;
        let row_y = |row: i32| top + 56 + pitch * row + pitch / 2;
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
        let skin_button = Rect(right - 266, header - 18, 140, 36);
        let reload = Rect(right - 122, header - 18, 72, 36);
        if width >= 800 {
            self.panel(Rect(skin_button.0 - 60, header - 13, 44, 26), 6, Canvas, 0);
            self.label(skin_button.0 - 38, header, 17, Muted, "Tab");
        }
        for (r, action, icon, label) in [
            (skin_button, "edit-skin", icons::COLOR, "配色文件"),
            (reload, "reload-skin", icons::ARROW_SYNC, "F6"),
        ] {
            self.targets.push((r, Action::Key(action)));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            self.icon(r.0 + 18, header, Accent, icon);
            self.fit_left(r.0 + 36, header, 19, Muted, label, r.2 - 40);
        }
        for (i, (label, icon, color)) in [
            ("界面语言", icons::TRANSLATE, Accent),
            ("主题", icons::DARK_THEME, Purple),
            ("界面字号", icons::TEXT_FONT_SIZE, Accent),
            ("布局密度", icons::TEXT_LINE_SPACING, Purple),
            ("跳转步长", icons::FAST_FORWARD, Green),
        ]
        .into_iter()
        .enumerate()
        {
            let cy = row_y(i as i32);
            if pitch >= 48 {
                self.panel(Rect(left - 4, cy - 17, 34, 34), 9, color, 225);
            }
            self.icon(left + 13, cy, color, icon);
            self.fit_left(left + 44, cy, 21, Text, label, 136);
        }
        let control = |index| {
            let span = (width - 242).min(458);
            Rect(right - span, row_y(index) - cell_h / 2, span, cell_h)
        };
        self.language_button(control(0));
        self.preferences_row(
            control(1),
            &[
                ("深色", "dark", !self.prefs.light),
                ("浅色", "light", self.prefs.light),
            ],
        );
        let font = self.prefs.font_size;
        self.preferences_row(
            control(2),
            &[
                ("小号", "text-small", font == FontSize::Small),
                ("标准", "text-normal", font == FontSize::Normal),
                ("大号", "text-large", font == FontSize::Large),
            ],
        );
        self.preferences_row(
            control(3),
            &[
                ("紧凑", "compact", self.prefs.compact),
                ("舒适", "comfortable", !self.prefs.compact),
            ],
        );
        let jump = self.prefs.jump;
        self.preferences_row(
            control(4),
            &[
                ("3 s", "s3", jump == 3),
                ("5 s", "s5", jump == 5),
                ("10 s", "s10", jump == 10),
                ("30 s", "s30", jump == 30),
            ],
        );
        let split = row_y(5) - pitch / 2;
        self.panel(Rect(left, split, right - left, 1), 0, Edge, 0);
        self.panel(Rect(x, split + 14, 1, 3 * pitch - 28), 0, Edge, 0);
        let col = |index| {
            if index == 0 {
                (left, x - 22)
            } else {
                (x + 22, right)
            }
        };
        for (i, (name, k, on, icon)) in [
            ("记住播放位置", "resume", self.prefs.resume, icons::HISTORY),
            (
                "记住音量",
                "remember-volume",
                self.prefs.remember_volume,
                icons::SPEAKER_2,
            ),
            (
                "键盘隐藏工具栏",
                "keyboard-toolbar",
                !self.prefs.keyboard_toolbar,
                icons::KEYBOARD_OFF,
            ),
            ("单片循环", "repeat", self.prefs.repeat, icons::ARROW_SYNC),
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
        ]
        .into_iter()
        .enumerate()
        {
            let (left, right) = col(i % 2);
            let row = row_y(5 + i as i32 / 2);
            let r = Rect(left - 8, row - cell_h / 2, right - left + 16, cell_h);
            self.targets.push((r, Action::Key(k)));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            let pad = if width >= 720 {
                self.icon(left + 13, row, Muted, icon);
                44
            } else {
                0
            };
            self.fit_left(left + pad, row, 21, Text, name, right - left - pad - 52);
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
                Rect(left, row_y(8) - pitch / 2, right - left, 1),
                0,
                Edge,
                0,
            );
            self.update_settings(Rect(left, row - cell_h / 2, right - left, cell_h));
        }
        self.language_dropdown(control(0));
    }

    // The sampling deadline and the diagnostic paint must agree, even
    // when a settings page or a short-window menu covers the metrics.
    pub fn invalidate_metrics(&mut self) {
        self.telemetry = None;
    }

    pub fn metrics_visible(&self) -> bool {
        self.info
            && !self.idle
            && !self.settings
            && !self.help
            && !self.list.open
            && !self.modal_open()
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
        let rect = Rect(16, h - 116, w - 32, 100);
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
            font_size = font_size.min(limit.max(14) - self.prefs.font_size.adjust(0));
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
        // Narrow windows only need the numeric label when hovering volume.
        let volume = if !compact || tools[0].has(self.mouse) {
            if muted {
                self.prefs.lang.tr("静音").to_owned()
            } else {
                format!("{:.0}%", m.controls.volume)
            }
        } else {
            String::new()
        };
        let rate = format!("{speed}×");
        let jumps = layout.jumps(duration >= 3600.).filter(|_| seekable);
        let mut tip = None;
        let mut jump_tip = None;
        if let Some([back, ahead]) = jumps {
            self.panel(Rect(back.0 - 9, row - 10, 1, 20), 0, Edge, 0);
            for (r, key, icon, sign) in [
                (back, "back", icons::REWIND, "−"),
                (ahead, "forward", icons::FAST_FORWARD, "+"),
            ] {
                let hover = r.has(self.mouse);
                self.targets.push((r, Action::Key(key)));
                if hover {
                    self.panel(r, 10, Selected, 0);
                    jump_tip = Some(format!("{sign}{} s", self.prefs.jump));
                }
                self.icon(r.0 + 22, row, if hover { Accent } else { Text }, icon);
            }
        }
        for (rect, key, icon, title, hint) in [
            (layout.settings, "settings", icons::SETTINGS, "", "设置  F4"),
            (
                layout.playlist,
                "playlist",
                icons::TEXT_BULLET_LIST_LTR,
                "",
                "播放列表",
            ),
            (
                tools[0],
                "mute",
                if muted {
                    icons::SPEAKER_MUTE
                } else {
                    icons::SPEAKER_2
                },
                volume.as_str(),
                volume.as_str(),
            ),
            (tools[1], "open", icons::FOLDER_OPEN, "打开", "打开文件"),
            (tools[2], "audio", icons::HEADPHONES, "音轨", "音轨"),
            (tools[3], "subs", icons::CLOSED_CAPTION, "字幕", "字幕"),
            (tools[4], "speed", "", rate.as_str(), "调整倍速"),
            (tools[5], "full", icons::FULL_SCREEN_MAXIMIZE, "", "全屏"),
        ] {
            let selected = matches!(
                (self.menu, key),
                (Menu::Speed, "speed") | (Menu::Subs, "subs") | (Menu::Audio, "audio")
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
            } else if compact || title.is_empty() {
                self.icon(middle, row, color, icon);
                if hovered {
                    tip = Some(hint);
                }
            } else {
                self.icon(middle - 24, row, color, icon);
                self.fit_label(middle + 16, row, 21, color, title, rect.2 - 40);
            }
        }
        // Keep hover hints inside the toolbar, out of the subtitle area.
        // On narrow windows borrow the timestamp slot until the pointer leaves.
        let mut show_time = true;
        if let Some(hint) = jump_tip.as_deref().or(tip) {
            if self.menu == Menu::Closed
                && !self.dragging
                && !self.settings
                && !self.help
                && !self.list.open
            {
                let hint_left = layout.settings.0 - 116;
                let end = jumps.map_or(if compact { 220 } else { 290 }, |pair| pair[1].0 + 52);
                show_time = hint_left >= end;
                self.fit_left(
                    if show_time { hint_left } else { cx + 44 },
                    row,
                    20,
                    Accent,
                    hint,
                    106,
                );
            }
        }
        if show_time {
            self.timestamp(&layout, pos, duration, preview);
        }
        match self.menu {
            Menu::Closed => (),
            Menu::Speed => {
                self.speed_menu(&layout, speed);
            }
            Menu::Subs | Menu::Audio => self.tracks(m, &layout),
        }
        let clock = if !show_time || preview {
            ClockMode::Static
        } else if self.remaining {
            ClockMode::Remaining
        } else {
            ClockMode::Elapsed
        };
        next_progress(pos, duration, speed, bar.2, clock)
    }
    fn speed_menu(&mut self, layout: &Layout, speed: f64) {
        let menu = layout.popup(352, 206, 4);
        self.targets.push((menu, Action::Key("close")));
        self.menu_top = Some(menu.1);
        self.floating(menu, 16);
        self.icon(menu.0 + 28, menu.1 + 25, Accent, icons::FAST_FORWARD);
        self.left(menu.0 + 50, menu.1 + 25, 21, Text, "调整倍速");
        self.label(menu.0 + 302, menu.1 + 25, 20, Accent, &format!("{speed}×"));
        self.panel(Rect(menu.0 + 16, menu.1 + 48, 320, 1), 0, Edge, 0);
        for (i, &s) in SPEEDS.iter().enumerate() {
            let i = i as i32;
            let r = Rect(menu.0 + 12 + i % 4 * 84, menu.1 + 56 + i / 4 * 48, 76, 40);
            let selected = (s - speed).abs() < 0.001;
            self.targets.push((r, Action::Speed(s)));
            self.panel(
                r,
                8,
                if selected {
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
                r.1 + 20,
                21,
                if selected { OnAccent } else { Text },
                &format!("{s}×"),
            );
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
            items.push(("关闭字幕".into(), Action::Track(prop, 0), current == 0));
        }
        let (_, h) = self.size;
        let limit = ((h - 146 - (h / 6).max(60)) / 44).max(3) as usize;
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
            rows: m.track_labels(kind, limit - items.len()),
        });
        for (id, desc) in &cached.rows {
            if items.len() == limit - 1 {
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
            let hint = match action {
                Action::Key("addsub") => Some("Ctrl+S"),
                Action::Key("second-sub") => Some("Ctrl+J"),
                Action::Key("sub-box") => Some("Ctrl+B"),
                _ => None,
            };
            self.targets.push((r, action));
            if on || r.has(self.mouse) {
                self.panel(r, 9, Hover, 0)
            }
            self.left(
                r.0 + 16,
                r.1 + 21,
                22,
                if on { Accent } else { Text },
                &label,
            );
            if let Some(hint) = hint {
                self.label(r.0 + r.2 - 80, r.1 + 21, 18, Muted, hint);
            }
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
            || self.list.open
            || self.settings
            || self.help
            || self.info
            || self.modal_open()
            || (1..100).contains(&self.sub_pos)
            || !self.last.is_empty()
    }

    // Reuse the libass renderer on frequent hide/show. Drop it for
    // exceptional overlays and on minimize, without a periodic GC timer.
    pub fn discard_overlay(&mut self, m: &Mpv) -> Result<(), String> {
        m.cmd(&["osd-overlay", "1", "none", ""])?;
        self.last.clear();
        self.track_menu = None;
        self.targets.clear();
        self.invalidate_metrics();
        self.trim_hidden_overlay();
        Ok(())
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
        self.home_animating = false;
        if !self.metrics_visible() {
            self.invalidate_metrics();
        }
        self.targets.clear();
        self.ass.clear();
        let w = m.controls.width;
        let h = m.controls.height;
        if w < 1. || h < 1. {
            return Ok(refresh);
        }
        self.menu_top = None;
        if self.pixels == (0., 0.) {
            m.watch_display_scale()?;
            self.sub_pos = 100;
        }
        let size = logical_size(w, h, m.controls.display_scale, self.idle);
        let resized = self.size != size;
        let viewport_changed = resized || self.pixels != (w, h);
        let switched = self.painted_scale != m.controls.display_scale;
        self.painted_scale = m.controls.display_scale;
        self.size = size;
        self.pixels = (w, h);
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
        if self.modal_open() {
            #[cfg(windows)]
            self.draw_prompt();
        } else if self.list.open {
            self.queue(m);
        } else if self.settings {
            self.preferences();
            self.setting_ring();
        } else if self.help {
            self.shortcuts();
        } else if self.metrics_visible() {
            self.metrics(m);
        }
        let sub_pos = if self.visible && !self.idle {
            (self.menu_top.unwrap_or(size.1 - 118) * 100 / size.1).max(14)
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
                    for key in ["keys-basic", "keys-more"] {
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
                    ui.more_keys = true;
                    ui.shortcuts();
                    for key in [
                        "Ctrl+J",
                        "Ctrl+B",
                        "Ctrl+Shift+L",
                        "Ctrl+Shift+S",
                        "F8",
                        "F9",
                    ] {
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
                    assert!(w >= 660 && h >= if idle { 464 } else { 360 });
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
        ui.mouse = (400, 24);
        assert!(ui.title_drag());
        ui.mouse = (1020, 34);
        assert!(!ui.title_drag());
        ui.mouse = (400, 500);
        assert!(!ui.title_drag());
        ui.borderless = false;
        ui.mouse = (400, 24);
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
