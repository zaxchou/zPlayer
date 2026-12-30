//! Idle screen. The header, content and quick settings share the same margins.
use super::*;

const RAIL: i32 = 196;
const INSET: i32 = 22;

impl Ui {
    fn wide_home(&self) -> bool {
        self.idle && self.size.0 >= 870
    }

    pub(super) fn page_center(&self) -> i32 {
        (self.size.0 + if self.wide_home() { RAIL } else { 0 }) / 2
    }

    fn navigation(&mut self) {
        let (w, h) = self.size;
        let wide = self.wide_home();
        self.panel(Rect(0, 0, w, h), 0, Canvas, 0);
        // A soft wash behind the chrome, independent of the video plane.
        for i in 0..32 {
            let a = i * h / 32;
            self.panel(
                Rect(0, a, w, (i + 1) * h / 32 - a),
                0,
                Tint,
                (86 + 5 * i) as u8,
            );
        }
        if wide {
            self.panel(Rect(RAIL, 0, w - RAIL, h), 0, Canvas, 80);
            self.panel(Rect(RAIL, 0, 1, h), 0, Edge, 70);
            self.panel(Rect(INSET, h - 176, RAIL - 2 * INSET, 1), 0, Edge, 0);
        }
        self.ass.push_str(include_str!("../../assets/brand.ass"));
        self.left(68, 34, 30, Text, r"{\b1}zPlayer");
        let mut status = "就绪";
        for (i, (name, key, active, icon, shortcut)) in [
            (
                "播放",
                "home",
                !self.help && !self.settings && !self.list.open,
                icons::VIDEO_CLIP,
                "",
            ),
            (
                "播放列表",
                "playlist",
                self.list.open,
                icons::TEXT_BULLET_LIST_LTR,
                "L",
            ),
            ("快捷键", "help", self.help, icons::KEYBOARD, "F1"),
            ("设置", "settings", self.settings, icons::SETTINGS, "F4"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = if wide {
                Rect(
                    10,
                    if i < 2 {
                        76 + i as i32 * 54
                    } else {
                        h - 160 + (i as i32 - 2) * 54
                    },
                    RAIL - 20,
                    48,
                )
            } else {
                Rect(158 + i as i32 * 58, 13, 52, 42)
            };
            let cy = r.1 + r.3 / 2;
            if active || r.has(self.mouse) {
                self.panel(r, 10, if active { Selected } else { Hover }, 0);
            }
            let color = if active || r.has(self.mouse) {
                Text
            } else {
                Muted
            };
            self.icon(
                if wide { 39 } else { r.0 + r.2 / 2 },
                cy,
                if active { Accent } else { color },
                icon,
            );
            if wide {
                if active {
                    self.panel(Rect(r.0, cy - 12, 4, 24), 2, Accent, 0);
                    let title = self.prefs.lang.tr(name);
                    self.left(RAIL + INSET, 34, 31, Text, &format!("{{\\b1}}{title}"));
                }
                self.left(68, cy, 23, color, name);
                if !shortcut.is_empty() {
                    self.label(RAIL - 32, cy, 17, Muted, shortcut);
                }
            } else if r.has(self.mouse) {
                status = name;
            }
            self.targets
                .push((r, Action::Key(if active { "close" } else { key })));
        }

        self.circle(39, h - 23, 5, Green);
        self.left(55, h - 23, 19, Muted, status);
        let light = self.prefs.light;
        let theme = Rect(
            w - INSET - if wide { 106 } else { 44 },
            14,
            if wide { 106 } else { 44 },
            40,
        );
        self.surface(theme, 9);
        if theme.has(self.mouse) {
            self.panel(theme.inset(1), 8, Hover, 0);
        }
        self.icon(
            theme.0 + if wide { 26 } else { 22 },
            34,
            Accent,
            if light {
                icons::WEATHER_MOON
            } else {
                icons::WEATHER_SUNNY
            },
        );
        if wide {
            self.label(
                theme.0 + 66,
                34,
                21,
                Text,
                if light { "深色" } else { "浅色" },
            );
        }
        self.targets
            .push((theme, Action::Key(if light { "dark" } else { "light" })));
        #[cfg(windows)]
        {
            let r = Rect(theme.0 - 194, 14, 184, 40);
            self.surface(r, 9);
            let c = if r.has(self.mouse) { Accent } else { Text };
            self.icon(r.0 + 25, 34, c, icons::DESKTOP_CHECKMARK);
            self.label(r.0 + 87, 34, 21, c, "默认播放器");
            self.panel(Rect(r.0 + 139, 22, 32, 24), 6, Canvas, 0);
            self.label(r.0 + 155, 34, 17, Muted, "F2");
            self.targets.push((r, Action::Key("defaults")));
        }
    }

    // A film card tucked into an open folder. Only the idle screen draws this
    // illustration. Overlap the bands to avoid seams at fractional DPI.
    fn folder(&mut self, cx: i32, y: i32) {
        let x = cx - 60;
        let paper = Fixed(0xFFFFFF);
        let shadow = self.color(FolderBottom);
        let film = self.blend(FolderBottom, paper, 56);
        let _ = writeln!(
            self.ass,
            r"{{\an7\pos({},{})\bord0\shad0\blur8\1c&H{shadow:06X}&\alpha&HAB&\p1}}m 0 6 b 0 -2 96 -2 96 6 96 14 0 14 0 6",
            x + 12,
            y + 86
        );
        self.path(x + 5, y - 3, self.blend(FolderBottom,Fixed(0),10), 0, "m 0 12 b 0 5 5 0 12 0 l 36 0 b 41 0 43 1 46 4 l 54 12 99 12 b 106 12 110 16 110 23 l 108 62 2 62");
        self.path(
            x + 12,
            y,
            film,
            0,
            "m 0 21 b -1 16 2 12 7 11 l 84 0 b 89 -1 93 2 94 7 l 101 59 7 70",
        );
        self.path(
            x + 13,
            y + 3,
            Fixed(0xF6FAFF),
            0,
            "m 0 21 b -1 16 2 12 7 11 l 82 0 b 87 -1 91 2 92 7 l 99 59 7 70",
        );
        for i in 0..7 {
            self.panel(Rect(x + 20 + 12 * i, y + 20 - 2 * i, 7, 5), 2, film, 0);
        }
        self.path(
            x + 21,
            y + 18,
            self.blend(FolderBottom, paper, 72),
            0,
            "m 0 12 l 80 0 85 34 5 46",
        );
        const FACE: &str = "m 0 11 b -1 4 3 0 10 0 l 110 0 b 117 0 121 4 120 11 l 112 53 b 111 60 106 64 99 64 l 21 64 b 14 64 9 60 8 53";
        self.path(x, y + 29, self.blend(FolderTop, paper, 60), 0, FACE);
        for i in 0..32 {
            let color = self.color(self.blend(FolderTop, FolderBottom, (i * 100 / 31) as u32));
            let top = y + 31 + i * 2;
            let _ = writeln!(
                self.ass,
                r"{{\an7\pos({x},{})\clip({x},{top},{},{})\bord0\shad0\1c&H{color:06X}&\p1}}{FACE}",
                y + 31,
                x + 120,
                top + 4
            );
        }
        self.path(
            cx - 10,
            y + 46,
            Fixed(0xFFFFFF),
            0,
            "m 0 4 b 0 1 3 -1 6 1 l 26 13 b 29 15 29 18 26 20 l 6 32 b 3 34 0 32 0 29",
        );
    }

    fn quick_settings(&mut self, panel: Rect) {
        let y = panel.1 + panel.3 / 2;
        for (i, (title, key, icon, color, on)) in [
            ("跳转步长", "settings", icons::FAST_FORWARD, Accent, None),
            (
                "记住播放位置",
                "resume",
                icons::HISTORY,
                Purple,
                Some(self.prefs.resume),
            ),
            (
                "键盘隐藏工具栏",
                "keyboard-toolbar",
                icons::KEYBOARD_OFF,
                Green,
                Some(!self.prefs.keyboard_toolbar),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let slot = Rect(panel.0, panel.1, panel.2 + 12, panel.3).column(i, 3);
            let cell = Rect(slot.0, slot.1, slot.2 - 12, slot.3);
            self.targets.push((cell, Action::Key(key)));
            self.floating(cell, 14);
            if cell.has(self.mouse) {
                self.panel(cell.inset(1), 13, Hover, 0);
            }
            let small = cell.2 < 259;
            let pad = if small { 12 } else { 15 };
            let left = cell.0 + pad;
            let right = cell.0 + cell.2 - pad;
            if !small {
                self.panel(Rect(left, y - 19, 38, 38), 10, color, 224);
                self.icon(left + 19, y, color, icon);
            }
            self.left(left + if small { 0 } else { 50 }, y, 21, Text, title);
            if let Some(on) = on {
                self.switch(right, y, on);
            } else {
                self.label(right - 46, y, 22, Accent, &format!("{} s", self.prefs.jump));
                self.icon(right - 10, y, Muted, icons::CHEVRON_RIGHT);
            }
        }
    }

    pub(super) fn home(&mut self) {
        self.navigation();
        let (w, h) = self.size;
        let wide = self.wide_home();
        if !self.help && !self.settings && !self.list.open {
            let cards = wide && h >= 520;
            let left = if wide { RAIL } else { 0 } + INSET;
            let width = w - left - INSET;
            let bottom = if cards { h - 142 } else { h - 46 };
            let panel = Rect(left, 76, width, bottom - 76);
            self.floating(panel, 18);
            let x = self.page_center();
            let mid = panel.1 + panel.3 / 2;
            let spacious = panel.3 >= 336 && !self.failure;
            let y = mid - if spacious { 129 } else { 111 };
            let open = Rect(x - 122, mid + if spacious { 81 } else { 60 }, 244, 48);
            let illustration = Rect(x - 62, y - 3, 124, 100);
            // Accent glow confined to the illustration, never blurred over footage.
            let glow = self.color(Accent);
            let _ = writeln!(
                self.ass,
                r"{{\an7\pos({},{})\bord0\shad0\blur33\1c&H{glow:06X}&\alpha&HE6&\p1}}m 0 46 b 0 -15 154 -15 154 46 154 107 0 107 0 46",
                x - 77,
                y
            );
            self.folder(x, y);
            self.targets.push((illustration, Action::Key("open")));
            if self.failure {
                self.label(
                    x,
                    mid + 22,
                    21,
                    Warning,
                    "无法播放此文件，请检查文件或尝试其他视频",
                );
            } else {
                let title = self.prefs.lang.tr("将视频拖放到这里");
                self.label(x, y + 131, 30, Text, &format!("{{\\b1}}{title}"));
                if spacious {
                    self.label(x, y + 166, 20, Muted, "拖入多个视频可创建播放列表");
                }
            }
            self.targets.push((open, Action::Key("open")));
            let cy = open.1 + open.3 / 2;
            let hovered = open.has(self.mouse) || illustration.has(self.mouse);
            let fill = if hovered {
                self.blend(Accent, Text, 12)
            } else {
                Accent
            };
            self.panel(Rect(open.0, open.1 + 2, open.2, open.3), 11, Accent, 199);
            self.panel(open, 11, fill, 0);
            self.icon(x - 94, cy, OnAccent, icons::FOLDER_OPEN);
            self.label(x - 26, cy, 23, OnAccent, "打开视频");
            self.panel(Rect(x + 38, cy - 13, 70, 26), 6, OnAccent, 218);
            self.label(x + 73, cy, 18, OnAccent, "Ctrl + O");
            if cards {
                self.quick_settings(Rect(left, bottom + 14, width, 82));
            }
        }
        #[cfg(windows)]
        if self.updater.ready() {
            self.button(
                Rect(w - 330, h - 41, 210, 36),
                self.updater.button(),
                Action::Key("update"),
                true,
            );
        }
        self.label(
            w - 51,
            h - 23,
            18,
            Muted,
            concat!("v", env!("CARGO_PKG_VERSION")),
        );
    }
}
