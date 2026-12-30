//! A single ASS overlay. Painting registers hit targets at the same coordinates.
use crate::mpv::Mpv;
use std::fmt::Write;

pub const SPEEDS: [f64; 11] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0];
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
const INK: &str = "1C1510";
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
        .take(18)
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
        let w = m.number("osd-width").max(1.);
        let h = m.number("osd-height").max(1.);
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
        self.path(x - 135, y - 89, MINT, 0, "m 0 0 l 42 24 0 48 9 24");
        self.path(x - 150, y - 89, MINT, 80, "m 0 0 l 14 24 0 48 5 24");
        self.label(x + 35, y - 68, 56, WHITE, "{\\b1}SwiftPlay");
        let r = Rect(x - 100, y + 2, 200, 54);
        self.targets.push((r, Action::Key("open")));
        self.panel(r, 14, if r.has(self.mouse) { WHITE } else { MINT }, 0);
        self.label(x, y + 28, 26, INK, "{\\b1}打开视频");
        if self.failure {
            self.label(
                x,
                y + 94,
                22,
                "88A9FF",
                "无法播放此文件，请检查文件或尝试其他视频",
            )
        } else {
            self.label(x, y + 94, 22, MUTED, "拖入视频文件   /   Ctrl + O")
        }
    }
    fn controls(&mut self, m: &Mpv) {
        let (w, h) = self.size;
        let y = h - 58;
        let pos = m.number("time-pos");
        let duration = m.number("duration");
        let speed = m.number("speed");
        let paused = m.yes("pause") || m.yes("eof-reached");
        self.panel(Rect(16, h - 114, w - 32, 100), 18, INK, 16);
        let bar = Rect(40, h - 108, w - 80, 30);
        self.targets.push((bar, Action::Seek(0.)));
        let played = if duration > 0. {
            (bar.2 as f64 * (pos / duration).clamp(0., 1.)) as i32
        } else {
            0
        };
        self.panel(Rect(40, h - 96, w - 80, 6), 3, HOVER, 0);
        if played > 4 {
            self.panel(Rect(40, h - 96, played, 6), 2, MINT, 0)
        }
        self.panel(Rect(33 + played, h - 100, 14, 14), 7, MINT, 0);
        if bar.has(self.mouse) {
            let x = self.mouse.0.clamp(76, w - 76);
            self.panel(Rect(x - 58, h - 224, 116, 38), 8, INK, 0);
            self.label(
                x,
                h - 205,
                23,
                WHITE,
                &clock(duration * (self.mouse.0 - 40) as f64 / bar.2 as f64),
            );
        }
        let r = Rect(34, y - 11, 50, 50);
        self.targets.push((r, Action::Key("play")));
        self.panel(r, 25, if r.has(self.mouse) { WHITE } else { MINT }, 0);
        self.path(
            50,
            y + 3,
            INK,
            0,
            if paused {
                "m 2 0 l 21 11 2 22"
            } else {
                "m 0 1 l 6 1 6 21 0 21 m 12 1 l 18 1 18 21 12 21"
            },
        );
        self.label(
            203,
            y + 13,
            23,
            WHITE,
            &format!("{}   /   {}", clock(pos), clock(duration)),
        );
        let vol = if m.yes("mute") {
            "静音".into()
        } else {
            format!("音量 {:.0}", m.number("volume"))
        };
        for (x, width, title, key, on) in [
            (w - 488, 108, &vol[..], "mute", false),
            (w - 375, 70, "打开", "open", false),
            (w - 301, 70, "音轨", "audio", self.menu == Menu::Audio),
            (w - 227, 70, "字幕", "subs", self.menu == Menu::Subs),
            (
                w - 153,
                84,
                &format!("{speed}×"),
                "speed",
                self.menu == Menu::Speed,
            ),
            (w - 69, 44, "", "full", false),
        ] {
            self.button(Rect(x, y - 6, width, 42), title, Action::Key(key), on)
        }
        self.path(w-58,y+4,WHITE,0,"m 0 0 l 9 0 9 3 3 3 3 8 0 8 m 14 0 l 23 0 23 8 20 8 20 3 14 3 m 0 13 l 3 13 3 18 9 18 9 21 0 21 m 20 13 l 23 13 23 21 14 21 14 18 20 18");
        match self.menu {
            Menu::Closed => (),
            Menu::Speed => {
                self.panel(Rect(w - 294, h - 326, 270, 202), 16, PANEL, 0);
                for (i, s) in SPEEDS.iter().enumerate() {
                    let i = i as i32;
                    self.button(
                        Rect(w - 285 + i % 3 * 84, h - 315 + i / 3 * 46, 82, 43),
                        &format!("{s}×"),
                        Action::Speed(*s),
                        (s - speed).abs() < 0.001,
                    );
                }
            }
            Menu::Subs | Menu::Audio => self.tracks(m),
        }
    }

    fn tracks(&mut self, m: &Mpv) {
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
        let (w, h) = self.size;
        let limit = ((h - 156) / 44).max(3) as usize;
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
        self.panel(Rect(w - 398, h - 124 - height, 374, height), 16, PANEL, 0);
        for (i, (label, action, on)) in items.into_iter().enumerate() {
            self.button(
                Rect(w - 388, h - 114 - height + i as i32 * 44, 354, 42),
                &label,
                action,
                on,
            );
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
        let scale = (w / 1100.).clamp(0.75, 2.).min(w / 840.).min(h / 360.);
        let size = ((w / scale).round() as i32, (h / scale).round() as i32);
        let resized = self.size != size;
        self.size = size;
        if self.idle {
            self.home()
        } else if self.visible {
            self.controls(m)
        }
        let sub_pos = if self.visible && !self.idle {
            100 - 11400 / size.1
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
