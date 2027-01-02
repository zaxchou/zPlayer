use super::*;
use crate::gesture::{ACTIONS, Map};
const MOUSE: &[&str] = &[
    "single",
    "double-tap",
    "hold",
    "middle",
    "right",
    "button4",
    "button5",
    "wheel",
    "notch",
    "mouse-reset",
];
const LABELS: [&str; 10] = [
    "单击",
    "双击",
    "长按",
    "中键",
    "右键",
    "X1",
    "X2",
    "滚轮",
    "滚轮音量步长",
    "恢复默认",
];
impl Ui {
    pub(crate) fn navigate(&mut self, key: &str) {
        self.setting_focus = None;
        if self.picking.take().is_some() && key == "extra-back" {
            return;
        }
        self.extra = match key {
            "more-settings" => "more",
            "behavior-settings" => "behavior",
            _ if self.extra == "more" => "",
            _ => "more",
        };
    }
    pub(crate) fn extra_action(&mut self, key: &str) -> bool {
        if self.extra == "keys" && key == "reset-keys" {
            self.prefs.shortcuts = Default::default();
            return true;
        }
        if self.extra == "behavior" {
            return self.prefs.behavior.toggle(key);
        }
        if self.extra == "more" && key == "feedback" {
            self.prefs.feedback = (self.prefs.feedback + 1) % 3;
            return true;
        }
        if self.extra == "more" && key == "start-volume" {
            self.prefs.start_volume = if self.prefs.remember_volume {
                80
            } else {
                (self.prefs.start_volume + 20) % 120
            };
            self.prefs.remember_volume = false;
            return true;
        }
        if self.extra == "more" && key == "max-volume" {
            self.prefs.max_volume = match self.prefs.max_volume {
                100 => 125,
                125 => 150,
                150 => 200,
                _ => 100,
            };
            self.prefs.volume = self.prefs.volume.min(self.prefs.max_volume);
            return true;
        }
        if self.extra == "more" && key == "window-mode" {
            self.prefs.window_mode = (self.prefs.window_mode + 1) % 4;
            return true;
        }
        if self.extra == "mouse" && key == "mouse-reset" {
            self.prefs.mouse = Map::default();
            return true;
        }
        false
    }
    pub(crate) fn extra_order(&self) -> &'static [&'static str] {
        if let Some(n) = self.picking {
            return &CHOICES[..if self.extra == "keys" {
                24
            } else {
                Map::limit(n) as usize
            }];
        }
        match self.extra {
            "keys" => crate::shortcuts::ORDER,
            "mouse" => MOUSE,
            "behavior" => &[
                "folder_auto",
                "min_pause",
                "pin",
                "mini",
                "end_home",
                "remember_tracks",
            ],
            _ => &[
                "behavior-settings",
                "window-mode",
                "start-volume",
                "max-volume",
                "feedback",
                "reload-skin",
            ],
        }
    }
    fn extra_labels(&self, n: usize, key: &str) -> (&'static str, &'static str) {
        match key {
            "behavior-settings" => ("播放行为", "›"),
            "reset-keys" => ("恢复默认", "↻"),
            _ if self.extra == "keys" => (
                crate::shortcuts::BINDINGS[n].1,
                self.prefs.shortcuts.label(n),
            ),
            _ if self.extra == "behavior" => (
                [
                    "文件夹连播",
                    "最小化时暂停",
                    "启动时置顶",
                    "以迷你窗打开",
                    "播完返回主页",
                    "记住音轨和字幕",
                ][n],
                "",
            ),
            "feedback" => (
                "操作提示",
                ["关闭", "简短", "详细"][self.prefs.feedback as usize],
            ),
            "start-volume" => (
                "启动音量",
                if self.prefs.remember_volume {
                    "记住音量"
                } else {
                    ["0%", "20%", "40%", "60%", "80%", "100%"]
                        [self.prefs.start_volume as usize / 20]
                },
            ),
            "max-volume" => (
                "音量上限",
                match self.prefs.max_volume {
                    125 => "125%",
                    150 => "150%",
                    200 => "200%",
                    _ => "100%",
                },
            ),
            "window-mode" => (
                "窗口大小",
                ["自动", "保持大小", "记住窗口", "适应视频"][self.prefs.window_mode as usize],
            ),
            "reload-skin" => ("刷新配色", "↻"),
            "mouse-reset" => ("恢复默认", "↻"),
            _ => {
                let i = self.prefs.mouse.0[n] as usize;
                (
                    LABELS[n],
                    match n {
                        2 => ["关闭", "2×", "3×", "4×"][i],
                        7 => ["音量", "快进快退", "调整倍速", "关闭"][i],
                        8 => ["1%", "2%", "5%", "10%"][i],
                        _ => ACTIONS[i].1,
                    },
                )
            }
        }
    }
    pub(super) fn extra_sheet(&mut self) {
        if let Some(n) = self.picking {
            return self.choice_sheet(n);
        }
        let order = self.extra_order();
        let title = match self.extra {
            "mouse" => "鼠标操作",
            "behavior" => "播放行为",
            "keys" => "快捷键",
            _ => "更多",
        };
        let width = self.page_width();
        let h = self.page_available(20);
        // Pair related controls only when there is room for both values.
        let paired = width >= 810
            && (self.binding_editor() || self.extra == "behavior" || self.extra == "more");
        let columns = if paired { 2 } else { 1 };
        let lines = order.len().div_ceil(columns) as i32;
        let pitch = ((h - 64) / lines).min(if self.prefs.compact { 42 } else { 56 });
        let height = 64 + pitch * lines;
        let x = self.page_center() - width / 2;
        let y = self.page_top(height);
        let panel = Rect(x, y, width, height);
        if self.binding_editor() {
            self.shortcut_header(panel);
        } else {
            self.sheet_header(panel, icons::SETTINGS, title, "extra-back");
        }
        if paired {
            self.panel(Rect(x + width / 2, y + 66, 1, height - 82), 0, Edge, 0);
        }
        let width = width / columns as i32;
        let fs = self.group_size(
            self.prefs.font_size.fit(self.body_size(), pitch - 5),
            order.iter().enumerate().flat_map(|(n, k)| {
                let (name, value) = self.extra_labels(n, k);
                [(name, width / 2 - 44), (value, width / 2 - 64)]
            }),
        );
        for (n, &key) in order.iter().enumerate() {
            let x = x + width * (n as i32 / lines);
            let r = Rect(
                x + 14,
                y + 57 + (n as i32 % lines) * pitch,
                width - 28,
                pitch,
            );
            let cy = r.1 + r.3 / 2;
            let (name, value) = self.extra_labels(n, key);
            self.targets.push((r, Action::Key(key)));
            if n as i32 % lines != 0 {
                self.panel(
                    Rect(r.0 + 14, r.1, r.2 - 28, 1),
                    0,
                    self.blend(Surface, Edge, 66),
                    0,
                );
            }
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0)
            }

            self.fit_left(x + 30, cy, fs, Text, name, width / 2 - 44);
            if self.extra == "behavior" {
                self.switch(x + width - 32, cy, self.prefs.behavior.keys()[n].1);
                continue;
            }
            if matches!(
                key,
                "behavior-settings" | "reset-keys" | "reload-skin" | "mouse-reset"
            ) {
                self.icon(
                    x + width - 40,
                    cy,
                    Muted,
                    if key.ends_with("-settings") {
                        icons::CHEVRON_RIGHT
                    } else {
                        icons::ARROW_SYNC
                    },
                );
                continue;
            }
            let slot = Rect(x + width / 2, r.1 + 2, width / 2 - 26, pitch - 4);
            let label = self.prefs.lang.tr(value);
            let tx = slot.0 + slot.2 - 40;
            let ink = self.color(Accent);
            let size = self.prefs.font_size.adjust(fs);
            let family = Self::text_font(self.prefs.lang);
            let _ = writeln!(
                self.ass,
                r"{{\an6\pos({tx},{cy})\fn{family}\fs{size}\bord0\shad0\1c&H{ink:06X}&\q2}}{label}"
            );
            self.icon(slot.0 + slot.2 - 18, cy, Muted, icons::CHEVRON_RIGHT);
        }
    }
}
#[test]
fn both_input_editors_are_on_shortcuts_only() {
    let mut u = Ui {
        idle: true,
        settings: true,
        size: (980, 560),
        ..Default::default()
    };
    u.navigate("more-settings");
    u.preferences();
    assert!(
        !u.targets
            .iter()
            .any(|(_, a)| matches!(a, Action::Key("key-settings" | "mouse-settings")))
    );
    u.settings = false;
    u.help = true;
    for page in 0..5 {
        u.shortcut_tab(page);
        u.targets.clear();
        u.shortcuts();
        for key in ["mouse-settings", "key-settings"] {
            assert_eq!(
                u.targets.iter().filter(|t| t.1 == Action::Key(key)).count(),
                1
            );
        }
    }
}

#[test]
fn mouse_settings_round_trip_and_fit() {
    let mut u = Ui {
        size: (660, 360),
        help: true,
        ..Default::default()
    };
    u.shortcut_tab(4);
    for key in &MOUSE[..9] {
        assert!(u.pick_action(key).unwrap().is_some());
        assert_eq!(u.pick_action(CHOICES[2]), Ok(Some(true)));
    }
    assert!(u.extra_action("mouse-reset"));
    assert_eq!(u.prefs.mouse, Map::default());
    u.extra_sheet();
    assert!(u.targets.iter().all(|(r, _)| r.1 >= 0 && r.1 + r.3 <= 360));
}
#[test]
fn all_locales_keep_sheet_hit_targets_in_bounds() {
    use crate::settings::FontSize::*;
    for &lang in Language::ALL.iter() {
        for font in [Small, Smaller, Normal, Bigger, Large] {
            for compact in [false, true] {
                for extra in ["mouse", "behavior", "keys", "more"] {
                    for (idle, size) in [
                        (false, (660, 360)),
                        (true, (520, 864)),
                        (true, (660, 464)),
                        (true, (1440, 900)),
                    ] {
                        let mut u = Ui {
                            idle,
                            size,
                            settings: true,
                            extra,
                            ..Default::default()
                        };
                        u.prefs.lang = lang;
                        u.prefs.compact = compact;
                        u.prefs.font_size = font;
                        if matches!(extra, "mouse" | "keys") {
                            u.settings = false;
                            u.help = true;
                            u.shortcut_tab(if extra == "keys" { 3 } else { 4 });
                            u.shortcuts();
                        } else {
                            u.preferences();
                        }

                        for &key in u.setting_order() {
                            let r = u
                                .targets
                                .iter()
                                .find(|t| t.1 == Action::Key(key))
                                .unwrap()
                                .0;
                            assert!(
                                r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= size.0 && r.1 + r.3 <= size.1
                            );
                            u.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                            assert_eq!(u.hit(), Some(Action::Key(key)));
                        }
                    }
                }
            }
        }
    }
}

// Stable IDs keep keyboard focus on the same cell after a DPI or font change.
const CHOICES: [&str; 24] = [
    "choose0", "choose1", "choose2", "choose3", "choose4", "choose5", "choose6", "choose7",
    "choose8", "choose9", "choose10", "choose11", "choose12", "choose13", "choose14", "choose15",
    "choose16", "choose17", "choose18", "choose19", "choose20", "choose21", "choose22", "choose23",
];
impl Ui {
    pub(crate) fn pick_input(&mut self, m: &Mpv, k: &str) -> bool {
        match self.pick_action(k) {
            Ok(None) => return false,
            Ok(Some(true)) => {
                self.save(m);
            }
            Ok(Some(false)) => (),
            Err(()) => crate::toast(m, self.prefs.lang.tr("快捷键已占用")),
        }
        true
    }
    fn pick_action(&mut self, k: &str) -> Result<Option<bool>, ()> {
        let keys = self.extra == "keys";
        if let Some(n) = self.picking {
            let Some(i) = self.extra_order().iter().position(|&v| v == k) else {
                return Ok(None);
            };
            if keys {
                if !self.prefs.shortcuts.assign(n, crate::shortcuts::POOL[i]) {
                    return Err(());
                }
            } else {
                self.prefs.mouse.0[n] = i as u8;
            }
            self.navigate("extra-back");
            self.setting_focus = Some(self.extra_order()[n]);
            return Ok(Some(true));
        }
        if (keys || self.extra == "mouse")
            && let Some(n) = self.extra_order()[..9].iter().position(|&v| v == k)
        {
            self.picking = Some(n);
            self.setting_focus = None;
            return Ok(Some(false));
        }
        Ok(None)
    }
    fn choice_sheet(&mut self, n: usize) {
        let keys = self.extra == "keys";
        let order = self.extra_order();
        let columns = if keys { 6 } else { 2 };
        let lines = order.len().div_ceil(columns);
        let pitch = ((self.page_available(20) - 70) / lines as i32).min(if self.prefs.compact {
            43
        } else {
            54
        });
        let height = 70 + pitch * lines as i32;
        let width = self.page_width();
        let x = self.page_center() - width / 2;
        let y = self.page_top(height);
        let title = if keys {
            crate::shortcuts::BINDINGS[n].1
        } else {
            LABELS[n]
        };
        self.sheet_header(
            Rect(x, y, width, height),
            icons::KEYBOARD,
            title,
            "extra-back",
        );
        let label = |i: usize| {
            if keys {
                if i == 0 {
                    "关闭"
                } else {
                    crate::shortcuts::POOL[i]
                }
            } else {
                match n {
                    2 => ["关闭", "2×", "3×", "4×"][i],
                    7 => ["音量", "快进快退", "调整倍速", "关闭"][i],
                    8 => ["1%", "2%", "5%", "10%"][i],
                    _ => ACTIONS[i].1,
                }
            }
        };
        let size = self.group_size(
            self.body_size(),
            (0..order.len()).map(|i| (label(i), (width - 36) / columns as i32 - 22)),
        );
        for (i, &key) in order.iter().enumerate() {
            let selected = if keys {
                crate::shortcuts::POOL[i] == self.prefs.shortcuts.label(n)
            } else {
                i == self.prefs.mouse.0[n] as usize
            };
            let taken = keys
                && !selected
                && self
                    .prefs
                    .shortcuts
                    .lookup(crate::shortcuts::POOL[i])
                    .is_some();
            let row = Rect(
                x + 18,
                y + 62 + pitch * (i / columns) as i32,
                width - 36,
                pitch,
            );
            let r = row.column(i % columns, columns).inset(3);
            self.targets.push((r, Action::Key(key)));
            self.panel(
                r,
                8,
                if selected {
                    Selected
                } else if r.has(self.mouse) {
                    Hover
                } else {
                    Canvas
                },
                0,
            );
            self.label(
                r.0 + r.2 / 2,
                r.1 + r.3 / 2,
                size,
                if selected {
                    Accent
                } else if taken {
                    Muted
                } else {
                    Text
                },
                label(i),
            );
        }
    }
}
#[test]
fn binding_grid_is_cancelable_and_rejects_occupied_keys() {
    let mut u = Ui {
        size: (660, 360),
        help: true,
        ..Default::default()
    };
    u.shortcut_tab(3);
    u.pick_action("key-mute").unwrap();
    u.extra_sheet();
    for &key in &CHOICES {
        let r = u
            .targets
            .iter()
            .find(|t| t.1 == Action::Key(key))
            .unwrap()
            .0;
        u.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
        assert_eq!(u.hit(), Some(Action::Key(key)));
    }
    u.navigate("extra-back");
    assert_eq!(u.prefs.shortcuts.encode(), "---------");
    u.pick_action("key-mute").unwrap();
    u.pick_action("choose1").unwrap();
    u.pick_action("key-play").unwrap();
    assert_eq!(u.pick_action("choose1"), Err(()));
    assert_eq!(u.prefs.shortcuts.lookup("1"), Some("mute"));
}
