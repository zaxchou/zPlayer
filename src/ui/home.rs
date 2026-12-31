//! Idle screen. The header, content and quick settings share the same margins.
use super::*;

const INSET: i32 = 22;

impl Ui {
    pub(super) fn wide_home(&self) -> bool {
        self.idle && self.size.0 >= 870
    }

    pub(super) fn rail_width(&self) -> i32 {
        if !self.wide_home() {
            0
        } else if self.prefs.compact {
            78
        } else {
            196
        }
    }

    pub(super) fn page_center(&self) -> i32 {
        (self.size.0 + self.rail_width()) / 2
    }

    // Align idle pages with the drop area. Keep overlays compact over video.
    pub(super) fn page_width(&self) -> i32 {
        if !self.idle {
            return 616;
        }
        (self.size.0 - self.rail_width() - 2 * INSET).min(1100)
    }

    pub(super) fn page_top(&self, height: i32) -> i32 {
        if self.idle {
            76
        } else {
            (self.size.1 - height) / 2
        }
    }

    // Keep the header flush with the current sheet, including at odd widths
    // and when an ultrawide window reaches the sheet width limit.
    fn header_bounds(&self) -> (i32, i32) {
        if self.page_open() {
            let width = self.page_width();
            let left = self.page_center() - width / 2;
            (left, left + width)
        } else {
            (self.rail_width() + INSET, self.size.0 - INSET)
        }
    }

    fn navigation(&mut self) {
        let h = self.size.1;
        let (left, right) = self.header_bounds();
        let wide = self.wide_home();
        let rail = self.rail_width();
        let folded = wide && self.prefs.compact;
        let step = if folded { 44 } else { 54 };
        let bottom = h - 8 - step * 3;
        if wide {
            self.panel(Rect(0, 0, rail, h), 0, self.blend(Canvas, Tint, 28), 0);
            self.panel(Rect(rail, 0, 1, h), 0, Edge, 70);
            self.panel(Rect(INSET, bottom - 16, rail - 2 * INSET, 1), 0, Edge, 0);
        }
        self.ass.push_str(include_str!("../../assets/brand.ass"));
        if !folded {
            let size = if wide {
                self.prefs.font_size.fit(30, 32)
            } else {
                self.prefs.font_size.fit(26, 24)
            };
            self.left(68, 34, size, Text, r"{\b1}zPlayer");
        }

        let nav = [
            ("主页", "home", !self.page_open(), icons::VIDEO_CLIP),
            (
                "播放列表",
                "playlist",
                self.list.open,
                icons::TEXT_BULLET_LIST_LTR,
            ),
            ("快捷键", "help", self.help, icons::KEYBOARD),
            ("设置", "settings", self.settings, icons::SETTINGS),
        ];
        let body = self.body_size();
        let nav_width = rail - 83;
        let nav_size = if wide && !folded {
            let about = if matches!(self.prefs.lang, Language::Hans | Language::Hant) {
                "关于与更新"
            } else {
                "关于"
            };
            self.group_size(
                body,
                nav.iter()
                    .map(|(name, ..)| (*name, nav_width))
                    .chain([(about, nav_width)]),
            )
        } else {
            body
        };
        for (i, (name, key, active, icon)) in nav.into_iter().enumerate() {
            let r = if wide {
                Rect(
                    10,
                    if i < 2 {
                        76 + i as i32 * step
                    } else {
                        bottom + (i as i32 - 2) * step
                    },
                    rail - 20,
                    step - 6,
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
            if wide && active {
                self.panel(Rect(r.0, cy - 12, 4, 24), 2, Accent, 0);
                let title = self.prefs.lang.tr(name);
                self.left(left, 34, body + 10, Text, &format!("{{\\b1}}{title}"));
            }
            if wide && !folded {
                self.left(61, cy, nav_size, color, name);
            }
            self.targets.push((r, Action::Key(key)));
        }

        // Keep a labelled entry in the footer when the window has no rail.
        let about = if wide {
            Rect(10, bottom + 2 * step, rail - 20, step - 6)
        } else {
            Rect(16, h - 40, 180, 34)
        };
        self.about_navigation(about, folded, nav_size);
        let light = self.prefs.light;
        let theme = Rect(
            right - if wide { 106 } else { 44 },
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
        let header_size = if wide {
            self.group_size(body, [("深色", 56), ("浅色", 56)])
        } else {
            body
        };
        #[cfg(windows)]
        let header_size = self.fit_size(header_size, self.prefs.lang.tr("关联格式"), 98);
        if wide {
            self.label(
                theme.0 + 68,
                34,
                header_size,
                Text,
                if light { "深色" } else { "浅色" },
            );
        }
        self.targets
            .push((theme, Action::Key(if light { "dark" } else { "light" })));
        #[cfg(windows)]
        {
            let r = Rect(theme.0 - 158, 14, 148, 40);
            self.surface(r, 9);
            let c = if r.has(self.mouse) { Accent } else { Text };
            self.icon(r.0 + 25, 34, c, icons::DESKTOP_CHECKMARK);
            self.label(r.0 + 88, 34, header_size, c, "关联格式");
            self.targets.push((r, Action::Key("defaults")));
        }
    }

    fn about_navigation(&mut self, r: Rect, folded: bool, nav_size: i32) {
        let hot = r.has(self.mouse);
        let cy = r.1 + r.3 / 2;
        let update = self.has_update();
        self.targets.push((r, Action::Key("about")));
        let active = self.about_open();
        if active || hot {
            self.panel(r, 10, if active { Selected } else { Hover }, 0);
        }
        if active && self.wide_home() {
            self.panel(Rect(r.0, cy - 12, 4, 24), 2, Accent, 0);
            let (left, right) = self.header_bounds();
            let title = self.prefs.lang.tr("关于与更新");
            let size = self.fit_size(self.body_size() + 10, title, right - left - 282);
            self.left(left, 34, size, Text, &format!("{{\\b1}}{title}"));
        }
        self.info_mark(
            39,
            cy,
            if active || hot || update {
                Accent
            } else {
                Muted
            },
        );
        if update {
            // One target only. The badge opens About and never installs an update.
            self.circle(50, cy - 9, 8, Accent);
            self.path(
                46,
                cy - 13,
                OnAccent,
                0,
                "m 0 4 l 4 0 8 4 7 5 5 3 5 8 3 8 3 3 1 5",
            );
        }
        if !folded {
            let width = r.0 + r.2 - 73;
            let name = if matches!(self.prefs.lang, Language::Hans | Language::Hant)
                || self.text_width(nav_size, self.prefs.lang.tr("关于与更新")) <= width
            {
                "关于与更新"
            } else {
                "关于"
            };
            self.fit_left(
                61,
                cy,
                nav_size,
                if active || hot { Text } else { Muted },
                name,
                width,
            );
        }
    }

    fn has_update(&self) -> bool {
        #[cfg(windows)]
        {
            use crate::update::Phase;
            matches!(
                self.updater.phase,
                Phase::Download(_) | Phase::Verifying | Phase::Ready
            )
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    fn quick_settings(&mut self, panel: Rect, stacked: bool) {
        self.home_surface(panel, 14);
        let inner = panel.inset(6);
        let items = [
            (
                "快进快退",
                "jump-settings",
                icons::FAST_FORWARD,
                Accent,
                None,
            ),
            (
                "记住播放位置",
                "resume",
                icons::HISTORY,
                Purple,
                Some(self.prefs.resume),
            ),
            (
                "按键时隐藏工具栏",
                "keyboard-toolbar",
                icons::KEYBOARD_OFF,
                Green,
                Some(!self.prefs.keyboard_toolbar),
            ),
        ];
        let cell_w = if stacked { inner.2 } else { inner.2 / 3 };
        let cell_h = if stacked { inner.3 / 3 } else { inner.3 };
        let pad = if cell_w < 254 { 12 } else { 16 };
        let small = cell_w < 234
            || self.prefs.compact
            || (cell_w < 320 && self.prefs.font_size == crate::settings::FontSize::Large);
        let indent = if small { 0 } else { 50 };
        let label_width = |toggle| cell_w - 2 * pad - indent - if toggle { 50 } else { 76 };
        let size = self.flow_size(
            self.body_size(),
            cell_h,
            items
                .iter()
                .map(|(title, _, _, _, on)| (*title, label_width(on.is_some()))),
        );
        for (i, (title, key, icon, color, on)) in items.into_iter().enumerate() {
            let cell = if stacked {
                Rect(inner.0, inner.1 + cell_h * i as i32, inner.2, cell_h)
            } else {
                inner.column(i, 3)
            };
            let y = cell.1 + cell.3 / 2;
            self.targets.push((cell, Action::Key(key)));
            if i > 0 {
                let rule = if stacked {
                    Rect(cell.0 + 16, cell.1, cell.2 - 32, 1)
                } else {
                    Rect(cell.0, y - 18, 1, 36)
                };
                self.panel(rule, 0, Edge, 0);
            }
            if cell.has(self.mouse) {
                self.panel(cell.inset(2), 9, Hover, 0);
            }
            let left = cell.0 + pad;
            let right = cell.0 + cell.2 - pad;
            if !small {
                self.panel(Rect(left, y - 19, 38, 38), 10, color, 224);
                self.icon(left + 19, y, color, icon);
            }
            self.flow_left(
                Rect(left + indent, cell.1, label_width(on.is_some()), cell_h),
                size,
                Text,
                title,
            );
            if let Some(on) = on {
                self.switch(right, y, on);
            } else {
                self.label(
                    right - 46,
                    y,
                    size,
                    Accent,
                    &format!("{} s", self.prefs.jump),
                );
                self.icon(right - 10, y, Muted, icons::CHEVRON_RIGHT);
            }
        }
    }

    // Keep the shadow and outline out of the opaque center. At 4K two
    // full-size masks behind this panel otherwise consume millions of pixels.
    pub(super) fn home_surface(&mut self, panel: Rect, radius: i32) {
        let Rect(x, y, w, h) = panel;
        let top = Rect(x, y, w, 2 * radius);
        let bottom = Rect(x, y + h - top.3, w, top.3);
        self.panel(
            Rect(x, bottom.1 + 3, w, bottom.3),
            radius,
            Fixed(0x071933),
            244,
        );
        self.panel(top, radius, Edge, 0);
        self.panel(bottom, radius, Edge, 0);
        for side in [x, x + w - 2] {
            self.panel(Rect(side, y + radius, 2, h - 2 * radius), 0, Edge, 0);
        }
        self.panel(panel.inset(1), radius - 1, Surface, 0);
    }

    // A small film frame drawn directly at output DPI. Derive the landscape
    // from skin colors so high-contrast and custom palettes carry through.
    pub(super) fn film_frame(&mut self, x: i32, y: i32, color: Paint) {
        let sky = self.blend(Surface, color, 26);
        self.panel(
            Rect(x - 45, y - 46, 90, 28),
            10,
            self.blend(Surface, Purple, 24),
            0,
        );
        self.panel(
            Rect(x - 54, y - 39, 108, 28),
            11,
            self.blend(Surface, Purple, 48),
            0,
        );
        self.panel(Rect(x - 64, y - 32, 128, 80), 14, Surface, 0);
        self.panel(Rect(x - 62, y - 30, 124, 76), 12, sky, 0);
        self.circle(x + 37, y - 11, 8, Surface);
        self.path(
            x - 62,
            y - 2,
            self.blend(color, Purple, 57),
            0,
            "m 0 0 b 31 0 61 37 124 34 l 124 36 b 124 43 119 48 112 48 l 12 48 b 5 48 0 43 0 36",
        );
        self.path(
            x - 62,
            y - 1,
            color,
            0,
            "m 0 34 b 64 34 78 0 124 0 l 124 35 b 124 42 119 47 112 47 l 12 47 b 5 47 0 42 0 35",
        );
        self.circle(x, y + 8, 21, Surface);
        self.icon(x + 1, y + 8, color, icons::PLAY);
    }

    // One continuous target covers the mark, instructions and button.
    // Leave the surrounding whitespace free for window dragging.
    fn open_zone(x: i32, icon_y: i32, open: Rect) -> Rect {
        Rect(x - 174, icon_y - 48, 348, open.1 + open.3 - icon_y + 48)
    }

    // Reuse the small vector paths of the window mark. Keep the symmetric
    // audio channels inside a 304 x 96 box independently of display scale.
    fn media_mark(&mut self, x: i32, y: i32) {
        for (i, height) in [6, 10, 20, 14, 28, 48, 32, 68, 44, 24, 36, 14]
            .into_iter()
            .enumerate()
        {
            let offset = 146 - i as i32 * 8;
            let phase = i32::from(self.home_hover);
            let height = height + phase * [0, 1, 2, 1][i % 4] * 2;
            let strength = 12 + 3 * i as u32 + u32::from(self.home_hover) * 6;
            for (dir, paint) in [(-1, Purple), (1, Folder)] {
                self.panel(
                    Rect(x + dir * offset - 2, y - height / 2, 4, height),
                    2,
                    self.blend(Surface, paint, strength),
                    0,
                );
            }
        }
        self.brand(x, y, 3);
    }

    pub(super) fn brand(&mut self, x: i32, y: i32, scale: i32) {
        let (left, top) = (x - 16 * scale, y - 16 * scale);
        let percent = scale * 100;
        for line in include_str!("../../assets/brand.ass").lines() {
            if let Some((_, path)) = line.split_once(r"\pos(23,18)") {
                let _ = writeln!(
                    self.ass,
                    r"{{\an7\pos({left},{top})\fscx{percent}\fscy{percent}{path}"
                );
            }
        }
    }

    // Four short steps on pointer transitions. At rest, on other pages and
    // during playback there is no timer or animation polling.
    fn home_feedback(&mut self, hovered: bool, allow: impl FnOnce() -> bool) {
        let goal = if hovered { 4 } else { 0 };
        if self.home_hover != goal {
            self.home_hover = if !allow() {
                goal
            } else if hovered {
                self.home_hover + 1
            } else {
                self.home_hover - 1
            };
        }
        self.home_animating = self.home_hover != goal;
    }

    pub(super) fn home(&mut self) {
        let (w, h) = self.size;
        let wide = self.wide_home();
        // Give narrow portrait windows the same controls as wide screens
        // without squeezing three translated labels into a single row.
        let stacked = !wide && h >= 720 && h > w;
        let settings_height = if stacked {
            if self.prefs.compact { 162 } else { 192 }
        } else if wide && h >= 520 {
            if self.prefs.compact { 58 } else { 90 }
        } else {
            0
        };
        let left = self.rail_width() + INSET;
        let width = w - left - INSET;
        let bottom = h
            - 46
            - if settings_height > 0 {
                settings_height + 14
            } else {
                0
            };
        let panel = Rect(left, 76, width, bottom - 76);
        let show_open = !self.page_open() && !self.confirming();
        if !show_open {
            self.home_hover = 0;
            self.home_animating = false;
        }
        let start = (self.rail_width() - 1).max(0);
        if show_open {
            // Only the margins show through around the opaque drop target.
            // Overlap the corners to avoid hairlines at fractional DPI.
            let pad = 18;
            for rect in [
                Rect(start, 0, w - start, panel.1 + pad),
                Rect(start, panel.1, left + pad - start, panel.3),
                Rect(w - INSET - pad, panel.1, INSET + pad, panel.3),
                Rect(start, bottom - pad, w - start, h - bottom + pad),
            ] {
                self.panel(rect, 0, Canvas, 0);
            }
        } else {
            self.panel(Rect(start, 0, w - start, h), 0, Canvas, 0);
        }
        if self.confirming() {
            let mouse = self.mouse;
            self.mouse = (-1, -1);
            self.navigation();
            self.mouse = mouse;
            return;
        }
        self.navigation();
        if show_open {
            self.home_surface(panel, 18);
            let x = self.page_center();
            let mid = panel.1 + panel.3 / 2;
            let spacious = panel.3 >= 336 && !self.failure;
            let icon_y = mid - if spacious { 78 } else { 59 };
            let label = self.prefs.lang.tr("打开文件");
            let text_width = self.text_width(23, label).clamp(64, 214);
            let half = (text_width + 84) / 2;
            let open = Rect(
                x - half,
                mid + if spacious { 66 } else { 49 },
                half * 2,
                if self.prefs.compact { 40 } else { 52 },
            );
            let zone = Self::open_zone(x, icon_y, open);
            let hovered = zone.has(self.mouse);
            self.home_feedback(hovered, crate::platform::animations);
            let fill = self.blend(Accent, Text, 3 * u32::from(self.home_hover));
            if self.failure {
                self.draw_icon(x, icon_y, Warning, icons::ERROR_CIRCLE, 2);
            } else {
                self.media_mark(x, icon_y);
            }
            self.targets.push((zone, Action::Key("open")));
            if self.failure {
                self.label(
                    x,
                    mid + 12,
                    21,
                    Warning,
                    "无法播放此文件，请检查文件或尝试其他文件",
                );
            } else {
                let title = self.prefs.lang.tr("拖入视频或音乐");
                let size = self.fit_size(32, title, panel.2 - 60);
                self.label(x, icon_y + 78, size, Text, &format!("{{\\b1}}{title}"));
                if spacious {
                    self.fit_label(
                        x,
                        icon_y + 114,
                        21,
                        Muted,
                        "拖入多个文件可创建播放列表",
                        panel.2 - 48,
                    );
                }
            }
            let cy = open.1 + open.3 / 2;
            self.panel(
                Rect(open.0, open.1 + 2, open.2, open.3),
                11,
                self.blend(Surface, Accent, 26),
                0,
            );
            self.panel(open, 11, fill, 0);
            self.icon(x - text_width / 2 - 3, cy, OnAccent, icons::FOLDER_OPEN);
            self.fit_label(x + 16, cy, 23, OnAccent, "打开文件", text_width);
            if settings_height > 0 {
                self.quick_settings(Rect(left, bottom + 14, width, settings_height), stacked);
            }
        }
        #[cfg(windows)]
        if show_open && self.updater.show_on_home() {
            // Short windows use the footer, clear of navigation and file types.
            let chip = self.update_width();
            let r = if wide && width >= 760 {
                Rect(w - INSET - 310 - chip, 14, chip, 40)
            } else {
                Rect(w - 116 - chip, h - 40, chip, 34)
            };
            self.update_chip(r);
        }
        // Only the navigation item opens About. A one-time release link
        // leaves the file drop zone and every other action available.
        let show_link = show_open && self.show_release_link;
        #[cfg(windows)]
        let show_link = show_link && !self.updater.show_on_home();
        if show_link {
            let lang = self.prefs.lang;
            let title = format!(
                "{} v{}  ·  {}",
                lang.tr("已更新至"),
                env!("CARGO_PKG_VERSION"),
                lang.tr("更新日志")
            );
            let width = (self.text_width(18, &title) + 56).min(w - 230);
            let r = Rect(w - INSET - width, h - 40, width, 34);
            self.targets.push((r, Action::Key("notes")));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            self.icon(r.0 + 18, h - 23, Accent, icons::HISTORY);
            self.fit_left(r.0 + 38, h - 23, 18, Accent, &title, width - 44);
        } else {
            self.fit_label(
                w - 51,
                h - 23,
                18,
                Muted,
                concat!("v", env!("CARGO_PKG_VERSION")),
                66,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_is_reachable_on_the_rail_and_in_the_footer() {
        use crate::settings::FontSize;
        for size in [
            (660, 464),
            (869, 520),
            (870, 464),
            (1100, 680),
            (1920, 1080),
        ] {
            for compact in [true, false] {
                for font in [FontSize::Small, FontSize::Normal, FontSize::Large] {
                    let mut ui = Ui {
                        idle: true,
                        size,
                        ..Default::default()
                    };
                    ui.prefs.compact = compact;
                    ui.prefs.font_size = font;
                    ui.prefs.lang = Language::Hans;
                    ui.home();
                    let mut buttons = ui
                        .targets
                        .iter()
                        .filter(|(_, a)| *a == Action::Key("about"))
                        .map(|(r, _)| *r);
                    let nav = buttons.next().unwrap();
                    assert!(buttons.next().is_none());
                    assert!(nav.0 < 40 && nav.1 >= size.1 - 70);
                    ui.mouse = (nav.0 + nav.2 / 2, nav.1 + nav.3 / 2);
                    assert_eq!(ui.hit(), Some(Action::Key("about")));
                    if ui.wide_home() {
                        let row = |key| {
                            ui.targets
                                .iter()
                                .find(|(_, a)| *a == Action::Key(key))
                                .unwrap()
                                .0
                        };
                        let (help, settings) = (row("help"), row("settings"));
                        assert_eq!(settings.1 - help.1, nav.1 - settings.1);
                        assert_eq!((nav.0, nav.2, nav.3), (settings.0, settings.2, settings.3));
                    }
                    if compact && ui.wide_home() {
                        ui.mouse = (nav.0 + nav.2 / 2, nav.1 + nav.3 / 2);
                        ui.ass.clear();
                        ui.targets.clear();
                        ui.home();
                    }
                    if !compact || !ui.wide_home() {
                        assert!(ui.ass.contains("关于与更新"));
                    }
                    assert!(!ui.ass.contains("F12"));
                    assert!(!ui.ass.contains("就绪"));
                }
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn update_badge_never_becomes_an_install_button() {
        use crate::update::Phase;
        for size in [(660, 464), (870, 520), (1100, 680)] {
            for compact in [false, true] {
                let mut ui = Ui {
                    idle: true,
                    size,
                    ..Default::default()
                };
                ui.prefs.compact = compact;
                for phase in [Phase::Idle, Phase::Checking, Phase::Failed, Phase::Current] {
                    ui.updater.phase = phase;
                    assert!(!ui.has_update());
                }
                for phase in [Phase::Download(20), Phase::Verifying, Phase::Ready] {
                    ui.updater.phase = phase;
                    assert!(ui.has_update());
                    ui.targets.clear();
                    ui.ass.clear();
                    ui.home();
                    let nav = ui
                        .targets
                        .iter()
                        .find(|(_, a)| *a == Action::Key("about"))
                        .unwrap()
                        .0;
                    ui.mouse = (50, nav.1 + nav.3 / 2 - 9);
                    assert_eq!(ui.hit(), Some(Action::Key("about")));
                }
            }
        }
    }

    #[test]
    fn home_instructions_and_button_form_one_target() {
        for size in [
            (660, 464),
            (660, 900),
            (870, 520),
            (1280, 720),
            (2048, 1080),
        ] {
            let mut ui = Ui {
                idle: true,
                size,
                ..Default::default()
            };
            ui.home();
            let mut targets = ui
                .targets
                .iter()
                .filter(|(_, key)| matches!(key, Action::Key("open")));
            let &(r, _) = targets.next().unwrap();
            assert!(targets.next().is_none());
            let x = ui.page_center();
            assert!(r.has((x, r.1 + 126)) && r.has((x + 117, r.1 + r.3 - 1)));
            assert!(!r.has((x - 190, r.1 + 64)) && r.1 >= 76 && r.1 + r.3 < size.1 - 46);
        }
    }

    #[test]
    fn hover_finishes_without_a_background_timer() {
        let mut ui = Ui::default();
        for i in 1..=4 {
            ui.home_feedback(true, || true);
            assert_eq!(ui.home_hover, i);
            assert_eq!(ui.home_animating, i != 4);
        }
        ui.home_feedback(true, || panic!());
        ui.home_feedback(false, || false);
        assert_eq!(ui.home_hover, 0);
        assert!(!ui.home_animating);
    }

    #[test]
    fn portrait_shortcuts_stack_between_drop_zone_and_footer() {
        for scale in [1., 1.25, 1.5, 1.75, 2., 3., 4.] {
            let size = logical_size(660. * scale, 980. * scale, scale, true);
            let mut ui = Ui {
                size,
                idle: true,
                ..Default::default()
            };
            ui.home();
            let rows: Vec<_> = ui
                .targets
                .iter()
                .filter(|(r, _)| r.3 == 60 && r.2 > 500)
                .copied()
                .collect();
            assert_eq!(rows.len(), 3);
            for (index, (r, key)) in rows.into_iter().enumerate() {
                assert_eq!(
                    key,
                    Action::Key(["jump-settings", "resume", "keyboard-toolbar"][index])
                );
                assert!(r.1 > size.1 - 252 && r.1 + r.3 <= size.1 - 46);
                ui.mouse = (r.0 + r.2 - 30, r.1 + 30);
                assert_eq!(ui.hit(), Some(key));
            }
        }
    }

    #[test]
    fn header_tracks_both_edges_of_every_sheet() {
        for w in [660, 869, 870, 871, 1100, 1437, 1920, 2560] {
            let mut ui = Ui {
                idle: true,
                size: (w, 620),
                ..Default::default()
            };
            for action in ["settings", "help", "playlist"] {
                ui.settings = action == "settings";
                ui.help = action == "help";
                ui.list.open = action == "playlist";
                ui.targets.clear();
                ui.navigation();
                let (left, right) = ui.header_bounds();
                assert_eq!(right - left, ui.page_width());
                assert_eq!(left + (right - left) / 2, ui.page_center());
                let theme = ui
                    .targets
                    .iter()
                    .find(|(_, a)| matches!(a, Action::Key("light" | "dark")))
                    .unwrap()
                    .0;
                assert_eq!(theme.0 + theme.2, right);
                assert!(left >= INSET && right <= w - INSET);
            }
        }
    }
}
