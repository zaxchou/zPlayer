//! A single ASS overlay. Painting registers hit targets at the same coordinates.
use crate::mpv::Mpv;
use std::fmt::Write;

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
    Seek(f64),
    Speed(f64),
    Track(&'static str, i32),
}
#[derive(Clone, Copy)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn has(self, (x, y): (i32, i32)) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}

// libass colors are BBGGRR.
const INK: &str = "232120";
const PANEL: &str = "2C2927";
const BLUE: &str = "FFC945";
const WHITE: &str = "FCF8F6";
const MUTED: &str = "BFB4AC";
const HOVER: &str = "48413B";
const FONT: &str = if cfg!(windows) {
    "zplayer UI"
} else {
    "Noto Sans CJK SC"
};

const FOLDER: &str = "m 0 1 l 9 1 12 4 22 4 22 19 0 19 m 2 3 l 2 17 20 17 20 6 11 6 8 3";
const AUDIO: &str = "m 0 8 l 3 8 3 13 0 13 m 5 4 l 8 4 8 17 5 17 m 10 0 l 13 0 13 21 10 21 m 15 5 l 18 5 18 16 15 16 m 20 8 l 23 8 23 13 20 13";
const SUBS: &str = "m 0 1 l 23 1 23 19 0 19 m 2 3 l 2 17 21 17 21 3 m 5 8 l 10 8 10 10 5 10 m 13 8 l 18 8 18 10 13 10 m 5 12 l 18 12 18 14 5 14";
const FULL: &str = "m 0 0 l 8 0 8 3 3 3 3 8 0 8 m 14 0 l 22 0 22 8 19 8 19 3 14 3 m 0 12 l 3 12 3 17 8 17 8 20 0 20 m 19 12 l 22 12 22 20 14 20 14 17 19 17";
const VOLUME: &str = "m 0 6 l 5 6 11 1 11 19 5 14 0 14 m 14 6 b 17 8 17 12 14 14 l 16 16 b 20 12 20 8 16 4 m 18 2 b 23 6 23 14 18 18 l 20 20 b 26 15 26 5 20 0";
const MUTED_ICON: &str = "m 0 6 l 5 6 11 1 11 19 5 14 0 14 m 14 6 l 16 4 20 8 24 4 26 6 22 10 26 14 24 16 20 12 16 16 14 14 18 10";

// All controls share one center line. Keep the same rectangles for drawing and input.
struct Layout {
    size: (i32, i32),
    compact: bool,
    bar: Rect,
    play: Rect,
    row: i32,
    tools: [Rect; 6],
}
impl Layout {
    fn new((w, h): (i32, i32)) -> Self {
        let compact = w < 880;
        let row = h - 52;
        let widths = if compact {
            [44, 58, 58, 58, 76, 44]
        } else {
            [94, 94, 94, 94, 84, 44]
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
            bar: Rect(40, h - 110, w - 80, 28),
            play: Rect(36, row - 23, 46, 46),
            row,
            tools,
        }
    }

    fn popup(&self, width: i32, height: i32, index: usize) -> Rect {
        let r = self.tools[index];
        let left = (r.0 + r.2 / 2 - width / 2).clamp(16, self.size.0 - 16 - width);
        Rect(left, self.size.1 - 126 - height, width, height)
    }
}

#[derive(Default)]
pub struct Ui {
    pub menu: Menu,
    pub visible: bool,
    pub prefs: crate::settings::Settings,
    pub settings: bool,
    pub idle: bool,
    pub failure: bool,
    pub help: bool,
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
    pixels: (f64, f64),
}

pub fn clock(t: f64) -> String {
    let t = t.max(0.) as u64;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}

fn plain(s: &str) -> String {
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
    pub fn hit(&self) -> Option<Action<'static>> {
        self.targets
            .iter()
            .rev()
            .find(|(r, _)| r.has(self.mouse))
            .map(|&(r, a)| {
                if matches!(a, Action::Seek(_)) {
                    Action::Seek(100. * (self.mouse.0 - r.0) as f64 / r.2 as f64)
                } else {
                    a
                }
            })
    }
    pub fn pointer(&mut self, m: &Mpv) {
        let (w, h) = self.pixels;
        if w == 0. || h == 0. {
            return;
        }
        let (x, y) = m.pointer();
        self.mouse = (
            (x * self.size.0 as f64 / w) as i32,
            (y * self.size.1 as f64 / h) as i32,
        );
    }
    fn color<'a>(&self, c: &'a str) -> &'a str {
        if !self.prefs.light {
            return c;
        }
        match c {
            INK => "FCF9F6",
            PANEL => "FFFFFF",
            WHITE => "2D2118",
            MUTED => "735F50",
            HOVER => "F3EAE3",
            BLUE => "B96A00",
            "543D25" => "FFEAD5",
            "696058" => "D9CFC6",
            "88A9FF" => "3B38A5",
            _ => c,
        }
    }
    fn path(&mut self, x: i32, y: i32, color: &str, alpha: u8, path: &str) {
        let color = self.color(color);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({x},{y})\bord0\shad0\1c&H{color}&\alpha&H{alpha:02X}&\p1}}{path}"
        );
    }
    fn panel(&mut self, Rect(x, y, w, h): Rect, r: i32, color: &str, a: u8) {
        let (u, v) = (w - r, h - r);
        let path = format!(
            "m {r} 0 l {u} 0 b {w} 0 {w} 0 {w} {r} l {w} {v} b {w} {h} {w} {h} {u} {h} l {r} {h} b 0 {h} 0 {h} 0 {v} l 0 {r} b 0 0 0 0 {r} 0"
        );
        self.path(x, y, color, a, &path);
    }
    fn circle(&mut self, x: i32, y: i32, r: i32, color: &str) {
        let d = r * 2;
        let a = (r * 45 + 50) / 100;
        let b = d - a;
        self.path(x-r,y-r,color,0,&format!("m {r} 0 b {b} 0 {d} {a} {d} {r} b {d} {b} {b} {d} {r} {d} b {a} {d} 0 {b} 0 {r} b 0 {a} {a} 0 {r} 0"));
    }
    fn left(&mut self, x: i32, y: i32, size: i32, color: &str, text: &str) {
        let color = self.color(color);
        let text = self.prefs.lang.tr(text);
        let _ = writeln!(
            self.ass,
            r"{{\an4\pos({x},{y})\fn{FONT}\fs{size}\bord0\shad0\1c&H{color}&\q2}}{text}"
        );
    }
    fn label(&mut self, x: i32, y: i32, size: i32, color: &str, text: &str) {
        let color = self.color(color);
        let text = self.prefs.lang.tr(text);
        let _ = writeln!(
            self.ass,
            r"{{\an5\pos({x},{y})\fn{FONT}\fs{size}\bord0\shad0\1c&H{color}&\q2}}{text}"
        );
    }
    fn button(&mut self, r: Rect, text: &str, action: Action<'static>, selected: bool) {
        self.targets.push((r, action));
        if r.has(self.mouse) || selected {
            self.panel(r, 8, HOVER, 0)
        }
        self.label(
            r.0 + r.2 / 2,
            r.1 + r.3 / 2,
            23,
            if selected { BLUE } else { WHITE },
            text,
        );
    }
    fn home(&mut self) {
        let (w, h) = self.size;
        let (x, y) = (w / 2, h / 2);
        self.panel(Rect(0, 0, w, h), 0, INK, 0);
        self.panel(Rect(0, 0, w, 62), 0, PANEL, 0);
        self.panel(Rect(0, 62, w, 1), 0, HOVER, 0);
        self.path(
            25,
            16,
            BLUE,
            0,
            "m 2 0 l 27 0 13 21 5 21 15 6 2 6 m 4 24 l 27 24 27 30 0 30",
        );
        self.path(47, 26, WHITE, 0, "m 0 0 l 12 6 0 12");
        self.left(71, 30, 30, WHITE, "{\\b1}zPlayer");
        for (x, name, active, action) in [
            (205, "播放", !self.help && !self.settings, "home"),
            (301, "快捷键", self.help, "help"),
            (397, "设置", self.settings, "settings"),
        ] {
            let r = Rect(x - 48, 4, 96, 56);
            if active {
                self.panel(Rect(x - 29, 59, 58, 3), 1, BLUE, 0);
            }
            self.label(
                x,
                31,
                22,
                if active {
                    BLUE
                } else if r.has(self.mouse) {
                    WHITE
                } else {
                    MUTED
                },
                name,
            );
            self.targets
                .push((r, Action::Key(if active { "close" } else { action })));
        }
        if cfg!(windows) {
            self.button(
                Rect(w - 211, 10, 194, 42),
                "默认播放器   F2",
                Action::Key("defaults"),
                false,
            );
        }
        if !self.help && !self.settings {
            self.path(
                x - 39,
                y - 105,
                BLUE,
                0,
                "m 4 0 l 66 0 32 53 12 53 35 16 4 16 m 10 59 l 67 59 67 75 0 75",
            );
            self.path(x + 17, y - 80, WHITE, 0, "m 0 0 l 28 16 0 32");
            let open = Rect(x - 126, y + 8, 252, 56);
            self.targets.push((open, Action::Key("open")));
            self.panel(open, 10, if open.has(self.mouse) { WHITE } else { BLUE }, 0);
            self.path(x - 100, y + 26, INK, 0, FOLDER);
            self.left(x - 62, y + 36, 26, INK, "{\\b1}打开视频");
            self.panel(Rect(x + 33, y + 20, 80, 32), 6, INK, 222);
            self.label(x + 73, y + 36, 19, INK, "Ctrl + O");
            if self.failure {
                self.label(
                    x,
                    y + 96,
                    21,
                    "88A9FF",
                    "无法播放此文件，请检查文件或尝试其他视频",
                );
            } else {
                self.label(x, y + 96, 21, MUTED, "或将视频拖到此处");
            }
        }
        self.panel(Rect(0, h - 40, w, 40), 0, PANEL, 0);
        self.circle(30, h - 20, 5, "ACC963");
        self.left(45, h - 20, 18, MUTED, "就绪");
        self.left(
            w - 98,
            h - 20,
            18,
            MUTED,
            concat!("v", env!("CARGO_PKG_VERSION")),
        );
    }

    fn shortcuts(&mut self) {
        let x = self.size.0 / 2;
        let y = self.size.1 / 2 + if self.idle { 11 } else { 0 } - 20;
        let panel = Rect(x - 308, y - 122, 616, 284);
        self.panel(panel, 12, PANEL, 0);
        self.targets.push((panel, Action::Key("close")));
        self.left(x - 282, y - 94, 24, WHITE, "{\\b1}快捷键与设置");
        self.button(
            Rect(x + 174, y - 115, 120, 42),
            "关闭  F1",
            Action::Key("help"),
            false,
        );
        self.panel(Rect(x - 282, y - 70, 564, 1), 0, HOVER, 0);
        for (i, (name, key)) in [
            ("打开视频", "Ctrl + O"),
            ("播放 / 暂停", "Space"),
            ("前后跳转", "←  →"),
            ("音量", "↑  ↓"),
            ("全屏", "F"),
            ("载入字幕", "Ctrl + S"),
            ("切换字幕", "J"),
            ("切换音轨", "A"),
            ("调整倍速", "[   ]"),
            ("播放信息", "I"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = x - 282 + (i as i32 / 5) * 296;
            let y = y - 48 + (i as i32 % 5) * 35;
            self.left(x, y, 21, MUTED, name);
            self.label(x + 207, y, 20, BLUE, key);
        }
        let row = Rect(x - 293, y + 113, 586, 42);
        self.targets.push((row, Action::Key("keyboard-toolbar")));
        self.panel(Rect(x - 282, y + 111, 564, 1), 0, HOVER, 0);
        if row.has(self.mouse) {
            self.panel(row, 8, HOVER, 0);
        }
        self.left(x - 282, y + 134, 21, WHITE, "键盘操作时隐藏工具栏");
        self.left(x + 183, y + 134, 20, MUTED, "F3");
        let on = !self.prefs.keyboard_toolbar;
        self.panel(
            Rect(x + 236, y + 122, 46, 24),
            12,
            if on { BLUE } else { MUTED },
            0,
        );
        self.circle(x + if on { 270 } else { 248 }, y + 134, 9, INK);
    }

    fn preferences(&mut self) {
        use crate::settings::Language::*;
        let x = self.size.0 / 2;
        let y = self.size.1 / 2 + if self.idle { 11 } else { 0 };
        let panel = Rect(x - 308, y - 138, 616, 276);
        self.panel(panel, 12, PANEL, 0);
        self.targets.push((panel, Action::Key("close")));
        self.left(x - 282, y - 112, 25, WHITE, "设置");
        self.button(
            Rect(x + 176, y - 133, 120, 42),
            "关闭  F4",
            Action::Key("settings"),
            false,
        );
        self.panel(Rect(x - 282, y - 91, 564, 1), 0, HOVER, 0);
        for (i, label) in ["界面语言", "主题", "跳转步长"].into_iter().enumerate() {
            self.left(x - 282, y - 67 + i as i32 * 43, 21, MUTED, label);
        }
        for (i, (name, k, l)) in [
            ("简体中文", "hans", Hans),
            ("繁體中文", "hant", Hant),
            ("English", "en", English),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                Rect(x - 91 + i as i32 * 126, y - 86, 122, 38),
                name,
                Action::Key(k),
                self.prefs.lang == l,
            );
        }
        for (i, (name, k)) in [("深色", "dark"), ("浅色", "light")]
            .into_iter()
            .enumerate()
        {
            self.button(
                Rect(x - 91 + i as i32 * 189, y - 43, 185, 38),
                name,
                Action::Key(k),
                self.prefs.light == (i == 1),
            );
        }
        for (i, (n, k)) in [(3, "s3"), (5, "s5"), (10, "s10"), (30, "s30")]
            .into_iter()
            .enumerate()
        {
            self.button(
                Rect(x - 91 + i as i32 * 94, y, 90, 38),
                &format!("{n} s"),
                Action::Key(k),
                self.prefs.jump == n,
            );
        }
        self.panel(Rect(x - 282, y + 43, 564, 1), 0, HOVER, 0);
        for (i, (name, k, on)) in [
            ("记住播放位置", "resume", self.prefs.resume),
            ("记住音量", "remember-volume", self.prefs.remember_volume),
            (
                "键盘隐藏工具栏",
                "keyboard-toolbar",
                !self.prefs.keyboard_toolbar,
            ),
            ("单片循环", "repeat", self.prefs.repeat),
        ]
        .into_iter()
        .enumerate()
        {
            let left = x - 282 + i as i32 % 2 * 300;
            let row = y + 68 + i as i32 / 2 * 42;
            let r = Rect(left - 8, row - 19, 280, 38);
            self.targets.push((r, Action::Key(k)));
            if r.has(self.mouse) {
                self.panel(r, 8, HOVER, 0);
            }
            self.left(left, row, 21, WHITE, name);
            self.panel(
                Rect(left + 222, row - 11, 42, 22),
                11,
                if on { BLUE } else { MUTED },
                0,
            );
            self.circle(left + if on { 253 } else { 233 }, row, 8, INK);
        }
    }

    fn metrics(&mut self, m: &Mpv) {
        let w = self.size.0;
        let hw = m.get("hwdec-current");
        let values = [
            (
                "分辨率",
                format!("{} × {}", m.get("width"), m.get("height")),
                BLUE,
            ),
            (
                "解码",
                if hw.is_empty() || hw == "no" {
                    "软件".into()
                } else {
                    plain(&hw)
                },
                "FFC7BA",
            ),
            (
                "源帧率",
                format!("{:.2} fps", m.number("container-fps")),
                "80D5FF",
            ),
            ("输出丢帧", m.get("frame-drop-count"), "A7DB67"),
            #[cfg(windows)]
            (
                "CPU",
                self.resources
                    .map_or_else(|| "…".into(), |(v, _)| format!("{v:.1}%")),
                "DC94FF",
            ),
            #[cfg(windows)]
            (
                "工作集",
                self.resources
                    .map_or_else(|| "…".into(), |(_, v)| format!("{v:.0} MiB")),
                "CDD3A2",
            ),
        ];
        let n = values.len() as i32;
        let panel = Rect(16, 16, w - 32, 88);
        self.panel(panel, 12, INK, 8);
        self.targets.push((panel, Action::Key("info")));
        for (i, (key, value, color)) in values.iter().enumerate() {
            let x = 16 + i as i32 * (w - 32) / n;
            if i > 0 {
                self.panel(Rect(x, 32, 1, 56), 0, HOVER, 0);
            }
            let x = x + if w < 880 { 9 } else { 20 };
            self.circle(x + 4, 43, 4, color);
            self.left(x + 18, 43, if w < 880 { 16 } else { 19 }, MUTED, key);
            self.left(x, 76, ((w - 32) / n / 6).clamp(15, 27), WHITE, value);
        }
    }
    fn controls(&mut self, m: &Mpv) {
        let layout = Layout::new(self.size);
        let Layout {
            bar,
            row,
            play,
            tools,
            ..
        } = layout;
        let (w, h) = self.size;
        let pos = m.number("time-pos");
        let duration = m.controls.duration;
        let speed = m.controls.speed;
        let paused = m.controls.paused || m.controls.ended;
        self.panel(Rect(16, h - 116, w - 32, 100), 12, INK, 6);
        self.targets.push((bar, Action::Seek(0.)));
        let played = if duration > 0. {
            (bar.2 as f64 * (pos / duration).clamp(0., 1.)) as i32
        } else {
            0
        };
        let track_y = bar.1 + bar.3 / 2;
        let thick = if bar.has(self.mouse) { 6 } else { 4 };
        self.panel(
            Rect(bar.0, track_y - thick / 2, bar.2, thick),
            thick / 2,
            "696058",
            0,
        );
        if played >= thick {
            self.panel(
                Rect(bar.0, track_y - thick / 2, played, thick),
                thick / 2,
                BLUE,
                0,
            )
        }
        let radius = if bar.has(self.mouse) { 8 } else { 6 };
        self.circle(bar.0 + played, track_y, radius, BLUE);
        if bar.has(self.mouse) && self.menu == Menu::Closed {
            let x = self.mouse.0.clamp(76, w - 76);
            self.panel(Rect(x - 58, h - 224, 116, 38), 10, INK, 0);
            self.label(
                x,
                h - 205,
                22,
                WHITE,
                &clock(duration * (self.mouse.0 - bar.0) as f64 / bar.2 as f64),
            );
        }
        self.targets.push((play, Action::Key("play")));
        let cx = play.0 + play.2 / 2;
        self.circle(cx, row, 23, if play.has(self.mouse) { WHITE } else { BLUE });
        if paused {
            self.path(cx - 6, row - 10, INK, 0, "m 0 0 l 17 10 0 20")
        } else {
            self.path(
                cx - 8,
                row - 9,
                INK,
                0,
                "m 0 0 l 6 0 6 18 0 18 m 10 0 l 16 0 16 18 10 18",
            )
        }
        let compact = layout.compact;
        let muted_color = self.color(MUTED);
        let stamp = if compact && duration >= 3600. {
            clock(pos)
        } else {
            format!(
                "{}  {{\\1c&H{muted_color}&}}/  {}",
                clock(pos),
                clock(duration)
            )
        };
        self.left(cx + 44, row, if compact { 20 } else { 22 }, WHITE, &stamp);

        if w >= 975 {
            self.button(
                Rect(tools[0].0 - 145, row - 21, 134, 42),
                "设置  F4",
                Action::Key("settings"),
                self.settings,
            );
        }
        let muted = m.controls.muted;
        let names = ["mute", "open", "audio", "subs", "speed", "full"];
        let volume = format!("{:.0}", m.controls.volume);
        let rate = format!("{speed}×");
        let titles = [volume.as_str(), "打开", "音轨", "字幕", &rate, ""];
        let icons = [
            if muted { MUTED_ICON } else { VOLUME },
            FOLDER,
            AUDIO,
            SUBS,
            "",
            FULL,
        ];
        for (i, r) in tools.into_iter().enumerate() {
            let key = names[i];
            let selected = matches!(
                (self.menu, key),
                (Menu::Speed, "speed") | (Menu::Subs, "subs") | (Menu::Audio, "audio")
            );
            self.targets.push((r, Action::Key(key)));
            let middle = r.0 + r.2 / 2;
            if selected || r.has(self.mouse) || key == "speed" {
                let fill = if selected {
                    "543D25"
                } else if r.has(self.mouse) {
                    HOVER
                } else {
                    PANEL
                };
                self.panel(r, 8, fill, 0)
            }
            let color = if selected || key == "speed" {
                BLUE
            } else {
                WHITE
            };
            let show_icon = !icons[i].is_empty()
                && ((!compact && self.prefs.lang != crate::settings::Language::English)
                    || i == 0
                    || i == 5);
            let show_title = !titles[i].is_empty() && (!compact || i != 0);
            if show_icon {
                let icon_x = if show_title { middle - 34 } else { middle - 11 };
                self.path(icon_x, row - 10, color, 0, icons[i])
            }
            if show_title {
                self.label(
                    middle + if show_icon { 14 } else { 0 },
                    row,
                    if compact { 18 } else { 22 },
                    color,
                    titles[i],
                )
            }
        }
        match self.menu {
            Menu::Closed => (),
            Menu::Speed => {
                let menu = layout.popup(352, 166, 4);
                self.menu_top = Some(menu.1);
                self.panel(menu, 16, PANEL, 0);
                for (i, s) in SPEEDS.iter().enumerate() {
                    let i = i as i32;
                    self.button(
                        Rect(menu.0 + 10 + i % 4 * 84, menu.1 + 11 + i / 4 * 50, 80, 44),
                        &format!("{s}×"),
                        Action::Speed(*s),
                        (s - speed).abs() < 0.001,
                    );
                }
            }
            Menu::Subs | Menu::Audio => self.tracks(m, &layout),
        }
    }
    fn tracks(&mut self, m: &Mpv, layout: &Layout) {
        let sub = self.menu == Menu::Subs;
        let (kind, prop) = if sub {
            ("sub", "sid")
        } else {
            ("audio", "aid")
        };
        let current = m.number(prop) as i32;
        let mut items = vec![];
        if sub {
            items.push(("＋  载入外挂字幕".into(), Action::Key("addsub"), false));
            items.push((
                "关闭字幕".into(),
                Action::Track(prop, 0),
                current == 0 || !m.yes("sub-visibility"),
            ));
        }
        let (_, h) = self.size;
        let limit = ((h - 146 - (h / 6).max(60)) / 44).max(3) as usize;
        for i in 0..m.number("track-list/count") as usize {
            let key = format!("track-list/{i}");
            if m.get(&format!("{key}/type")) != kind {
                continue;
            }
            if items.len() == limit - 1 {
                items.push((
                    "循环切换全部轨道".into(),
                    Action::Key(if sub { "nextsub" } else { "nextaudio" }),
                    false,
                ));
                break;
            }
            let id = m.number(&format!("{key}/id")) as i32;
            let title = m.get(&format!("{key}/title"));
            let lang = m.get(&format!("{key}/lang"));
            let desc = if !title.is_empty() {
                title
            } else if !lang.is_empty() {
                lang
            } else {
                m.get(&format!("{key}/codec"))
            };
            items.push((
                format!("{id}   {}", plain(&desc)),
                Action::Track(prop, id),
                id == current && (!sub || m.yes("sub-visibility")),
            ));
        }
        if items.is_empty() {
            items.push(("没有音轨".into(), Action::Key("close"), false))
        }
        let height = items.len() as i32 * 44 + 20;
        let menu = layout.popup(330, height, if sub { 3 } else { 2 });
        self.menu_top = Some(menu.1);
        self.panel(menu, 16, PANEL, 0);
        for (i, (label, action, on)) in items.into_iter().enumerate() {
            let r = Rect(menu.0 + 10, menu.1 + 10 + i as i32 * 44, menu.2 - 20, 42);
            self.targets.push((r, action));
            if on || r.has(self.mouse) {
                self.panel(r, 9, HOVER, 0)
            }
            self.left(
                r.0 + 16,
                r.1 + 21,
                22,
                if on { BLUE } else { WHITE },
                &label,
            );
            if on {
                self.path(
                    r.0 + r.2 - 32,
                    r.1 + 14,
                    BLUE,
                    0,
                    "m 0 7 l 2 5 8 10 17 0 20 2 8 15",
                )
            }
        }
    }

    pub fn draw(&mut self, m: &Mpv) -> Result<(), String> {
        self.targets.clear();
        self.ass.clear();
        let w = m.controls.width;
        let h = m.controls.height;
        if w < 1. || h < 1. {
            return Ok(());
        }
        self.pixels = (w, h);
        self.menu_top = None;
        let scale = (w / 1100.).clamp(0.75, 2.).min(w / 660.).min(h / 360.);
        let size = ((w / scale).round() as i32, (h / scale).round() as i32);
        let resized = self.size != size;
        self.size = size;
        if self.idle {
            self.home()
        } else if self.visible {
            self.controls(m)
        }
        if self.settings {
            self.preferences();
        } else if self.help {
            self.shortcuts();
        } else if self.info && !self.idle && self.menu_top.is_none_or(|top| top >= 115) {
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
        if resized || self.ass != self.last {
            m.cmd(&[
                "osd-overlay",
                "1",
                "ass-events",
                &self.ass,
                &size.0.to_string(),
                &size.1.to_string(),
                "200",
            ])?;
            std::mem::swap(&mut self.ass, &mut self.last);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_keeps_buttons_aligned_and_popups_inside_window() {
        for w in [660, 800, 879, 880, 1100, 1920] {
            for h in [360, 480, 620, 1400] {
                let layout = Layout::new((w, h));
                assert_eq!(layout.play.1 + layout.play.3 / 2, layout.row);
                let mut right = 245;
                for r in layout.tools {
                    assert!(r.0 >= right && r.0 + r.2 < w);
                    assert_eq!(r.1 + r.3 / 2, layout.row);
                    right = r.0 + r.2;
                }
                for index in 2..=4 {
                    let Rect(x, y, width, height) = layout.popup(352, 166, index);
                    assert!(x >= 16 && x + width <= w - 16 && y >= 0 && y + height < layout.bar.1);
                }
            }
        }
    }
    #[test]
    fn metadata_cannot_inject_ass_events() {
        let title = plain("{\\an2}Title\n\\N");
        assert!(!title.contains(['{', '}', '\n', '\\']));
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
