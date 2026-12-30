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
const INK: &str = "1B1410";
const PANEL: &str = "2D231B";
const MINT: &str = "C7F256";
const WHITE: &str = "FFF9F4";
const MUTED: &str = "C5B2A0";
const HOVER: &str = "46382D";
const FONT: &str = if cfg!(windows) {
    "SwiftPlay UI"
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
    pub idle: bool,
    pub failure: bool,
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
    fn path(&mut self, x: i32, y: i32, color: &str, alpha: u8, path: &str) {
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
        let _ = writeln!(
            self.ass,
            r"{{\an4\pos({x},{y})\fn{FONT}\fs{size}\bord0\shad0\1c&H{color}&\q2}}{text}"
        );
    }
    fn label(&mut self, x: i32, y: i32, size: i32, color: &str, text: &str) {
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
            if selected { MINT } else { WHITE },
            text,
        );
    }
    fn home(&mut self) {
        let (x, y) = (self.size.0 / 2, self.size.1 / 2);
        self.panel(Rect(0, 0, x * 2 + 1, y * 2 + 1), 0, INK, 0);
        self.path(x - 136, y - 112, "7F952C", 0, "m 0 4 l 23 34 0 64 10 34");
        self.path(
            x - 118,
            y - 112,
            MINT,
            0,
            "m 0 0 l 56 30 b 62 33 62 35 56 38 l 0 68 13 34",
        );
        self.label(x + 42, y - 82, 56, WHITE, "{\\b1}SwiftPlay");
        let buttons = if cfg!(windows) { 2 } else { 1 };
        let start = x - (buttons * 196 - 12) / 2;
        let open = Rect(start, y + 4, 184, 54);
        self.targets.push((open, Action::Key("open")));
        self.panel(open, 14, if open.has(self.mouse) { WHITE } else { MINT }, 0);
        self.path(start + 35, y + 22, INK, 0, FOLDER);
        self.label(start + 109, y + 30, 25, INK, "{\\b1}打开视频");
        if cfg!(windows) {
            let settings = Rect(start + 196, y + 4, 184, 54);
            self.targets.push((settings, Action::Key("defaults")));
            self.panel(
                settings,
                14,
                if settings.has(self.mouse) {
                    HOVER
                } else {
                    PANEL
                },
                0,
            );
            self.label(settings.0 + 92, y + 30, 24, WHITE, "默认播放器");
        }
        if self.failure {
            self.label(
                x,
                y + 100,
                22,
                "88A9FF",
                "无法播放此文件，请检查文件或尝试其他视频",
            )
        } else {
            self.label(x, y + 100, 21, MUTED, "拖入视频文件    /    Ctrl + O")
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
        let duration = m.number("duration");
        let speed = m.number("speed");
        let paused = m.yes("pause") || m.yes("eof-reached");
        self.panel(Rect(16, h - 116, w - 32, 100), 20, INK, 12);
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
            "615144",
            0,
        );
        if played >= thick {
            self.panel(
                Rect(bar.0, track_y - thick / 2, played, thick),
                thick / 2,
                MINT,
                0,
            )
        }
        let radius = if bar.has(self.mouse) { 8 } else { 6 };
        self.circle(bar.0 + played, track_y, radius, MINT);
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
        self.circle(cx, row, 23, if play.has(self.mouse) { WHITE } else { MINT });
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
        let stamp = if compact && duration >= 3600. {
            clock(pos)
        } else {
            format!("{}  {{\\1c&H{MUTED}&}}/  {}", clock(pos), clock(duration))
        };
        self.left(cx + 44, row, if compact { 20 } else { 22 }, WHITE, &stamp);

        let muted = m.yes("mute");
        let names = ["mute", "open", "audio", "subs", "speed", "full"];
        let volume = format!("{:.0}", m.number("volume"));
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
                    "493923"
                } else if r.has(self.mouse) {
                    HOVER
                } else {
                    PANEL
                };
                self.panel(r, 11, fill, 0)
            }
            let color = if selected || key == "speed" {
                MINT
            } else {
                WHITE
            };
            let show_icon = !icons[i].is_empty() && (!compact || i == 0 || i == 5);
            let show_title = !titles[i].is_empty() && (!compact || i != 0);
            if show_icon {
                let icon_x = if show_title { middle - 34 } else { middle - 11 };
                self.path(icon_x, row - 10, color, 0, icons[i])
            }
            if show_title {
                self.label(
                    middle + if show_icon { 14 } else { 0 },
                    row,
                    22,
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
                if on { MINT } else { WHITE },
                &label,
            );
            if on {
                self.path(
                    r.0 + r.2 - 32,
                    r.1 + 14,
                    MINT,
                    0,
                    "m 0 7 l 2 5 8 10 17 0 20 2 8 15",
                )
            }
        }
    }

    pub fn draw(&mut self, m: &Mpv) -> Result<(), String> {
        self.targets.clear();
        self.ass.clear();
        let w = m.number("osd-width");
        let h = m.number("osd-height");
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
