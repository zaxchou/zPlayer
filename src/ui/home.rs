//! Idle screen. The header, content and quick settings share the same margins.
use super::*;

const INSET: i32 = 22;

impl Ui {
    pub(super) fn wide_home(&self) -> bool {
        self.idle && self.size.0 >= 870
    }

    // A narrow window borrows the tab strip without changing the saved
    // preference. The same five destinations serve both navigation styles.
    fn can_expand(&self) -> bool {
        // Ignore the fallback scaling for tiny sheets. Opening a page must
        // never make the sidebar reappear in a squeezed window.
        let dpi = self.painted_scale.max(1.);
        self.idle
            && self.size.0 >= 760
            && self.size.1 >= 416
            && (self.pixels == (0., 0.)
                || (self.pixels.0 >= 760. * dpi && self.pixels.1 >= 416. * dpi))
    }

    pub(super) fn sidebar(&self) -> i32 {
        if self.prefs.full_view && self.can_expand() {
            (self.size.0 / 5).clamp(168, 204)
        } else {
            0
        }
    }

    pub(super) fn page_center(&self) -> i32 {
        (self.size.0 + self.sidebar()) / 2
    }

    pub(super) fn page_width(&self) -> i32 {
        let w = self.size.0;
        if self.idle {
            (w - self.sidebar() - 2 * INSET).min(1100)
        } else {
            (w - 44).min((w * 2 / 3).clamp(616, 900))
        }
    }

    fn stacked_header(&self) -> bool {
        self.idle && self.size.0 < 660 && self.size.1 >= 590
    }

    pub(super) fn page_available(&self, overlay_margin: i32) -> i32 {
        if !self.idle {
            return self.size.1 - overlay_margin;
        }
        let space = self.size.1 - self.header_height() - 46;
        if self.scroll.drawing {
            let min = if self.prefs.compact { 392 } else { 460 };
            space.max(min)
        } else {
            space
        }
    }

    fn header_height(&self) -> i32 {
        if self.stacked_header() { 118 } else { 76 }
    }

    pub(super) fn page_top(&self, height: i32) -> i32 {
        if self.idle {
            self.header_height()
                - if self.scroll.drawing {
                    self.scroll.offset
                } else {
                    0
                }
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
            (self.sidebar() + INSET, self.size.0 - INSET)
        }
    }

    fn navigation(&mut self) {
        let (left, right) = self.header_bounds();
        let span = right - left;
        let rail = self.sidebar();
        let about = if (span >= 752 || rail > 0)
            && matches!(self.prefs.lang, Language::Hans | Language::Hant)
        {
            "关于与更新"
        } else {
            "关于"
        };
        let items = [
            ("主页", "home", !self.page_open(), icons::VIDEO_CLIP),
            (
                "播放列表",
                "playlist",
                self.list.open,
                icons::TEXT_BULLET_LIST_LTR,
            ),
            ("快捷键", "help", self.help, icons::KEYBOARD),
            ("设置", "settings", self.settings, icons::SETTINGS),
            (about, "about", self.about_open(), ""),
        ];
        let cy = 34;
        let stack = self.stacked_header();
        let show_name = stack || span >= 850;
        let show_logo = stack || span >= 550;
        if show_logo && rail == 0 {
            self.brand(left + 16, cy, 1);
            if show_name {
                self.left(left + 44, cy, 26, Text, r"{\b1}zPlayer");
            }
        }
        let start = left
            + if show_name {
                144
            } else if show_logo {
                44
            } else {
                0
            };
        let theme = Rect(right - 40, cy - 20, 40, 40);
        let end = theme.0 - 8;
        #[cfg(windows)]
        let end = {
            let width = if stack || span >= 960 || rail > 0 {
                136
            } else {
                40
            };
            let r = Rect(end - width, cy - 20, width, 40);
            self.surface(r, 10);
            self.icon(r.0 + 20, cy, Accent, icons::DESKTOP_CHECKMARK);
            if width > 40 {
                self.fit_label(r.0 + 84, cy, 18, Text, "关联格式", width - 46);
            }
            self.targets.push((r, Action::Key("defaults")));
            r.0 - 10
        };
        self.surface(theme, 10);
        if theme.has(self.mouse) {
            self.panel(theme.inset(1), 9, Hover, 0);
        }
        self.icon(
            right - 20,
            cy,
            Accent,
            if self.prefs.light {
                icons::WEATHER_MOON
            } else {
                icons::WEATHER_SUNNY
            },
        );
        self.targets.push((
            theme,
            Action::Key(if self.prefs.light { "dark" } else { "light" }),
        ));

        let end = if self.can_expand() {
            let label = if rail > 0 {
                "紧凑模式"
            } else {
                "完整模式"
            };
            let label_w = (self.text_width(18, self.prefs.lang.tr(label)) + 48).min(158);
            let width = if rail > 0 || end - start >= label_w + 556 {
                label_w
            } else {
                40
            };
            let r = Rect(end - width, cy - 20, width, 40);
            self.surface(r, 10);
            if r.has(self.mouse) {
                self.panel(r.inset(1), 9, Hover, 0);
            }
            let x = r.0 + 10;
            self.panel(Rect(x, cy - 8, 20, 16), 4, Muted, 0);
            self.panel(Rect(x + 2, cy - 6, 16, 12), 2, Surface, 0);
            let bar = if rail > 0 {
                Rect(x + 2, cy - 6, 16, 4)
            } else {
                Rect(x + 2, cy - 6, 5, 12)
            };
            self.panel(bar, 1, Accent, 0);
            if width > 40 {
                self.fit_left(x + 28, cy, 18, Text, label, width - 44);
            }
            self.targets.push((r, Action::Key("view-mode")));
            r.0 - 8
        } else {
            end
        };

        if rail > 0 {
            self.panel(
                Rect(0, 0, rail, self.size.1),
                0,
                self.blend(Canvas, Tint, 28),
                0,
            );
            self.panel(Rect(rail, 0, 1, self.size.1), 0, Edge, 0);
            self.brand(36, cy, 1);
            self.left(
                62,
                cy,
                self.prefs.font_size.fit(26, 27),
                Text,
                r"{\b1}zPlayer",
            );
            let pitch = if self.prefs.compact { 44 } else { 50 };
            let fs = self.group_size(
                self.body_size(),
                items.iter().map(|(name, ..)| (*name, rail - 69)),
            );
            for (i, (name, key, active, icon)) in items.into_iter().enumerate() {
                let top = if i < 3 {
                    76 + i as i32 * pitch
                } else {
                    self.size.1 - 12 - (5 - i as i32) * pitch
                };
                let r = Rect(9, top, rail - 18, pitch - 5);
                let y = top + r.3 / 2;
                let color = if active { Accent } else { Muted };
                if active || r.has(self.mouse) {
                    self.panel(r, 9, if active { Selected } else { Hover }, 0);
                }
                if active {
                    self.panel(Rect(r.0, y - 11, 3, 22), 1, Accent, 0);
                    self.heading(left, cy, name, end - left - 12);
                }
                if key == "about" {
                    self.info_mark(33, y, color);
                    if self.has_update() {
                        self.circle(r.0 + r.2 - 10, y - 12, 5, Accent);
                    }
                } else {
                    self.icon(33, y, color, icon);
                }
                self.left(54, y, fs, if active { Text } else { Muted }, name);
                self.targets.push((r, Action::Key(key)));
            }
            return;
        }
        let (start, end, cy) = if stack {
            (left, right, 86)
        } else {
            (start, end, cy)
        };
        let text = items.map(|(name, ..)| self.text_units(self.prefs.lang.tr(name)));
        let sum = text.iter().sum::<i32>().max(1);
        // Keep hover and selection separate even when the labels consume all available width.
        let gutter = if end - start < 500 { 5 } else { 8 };
        let gutters = 4 * gutter;
        let room = end - start - gutters;
        let desired = self.prefs.font_size.adjust(self.body_size());
        let icons = room >= 505 && room >= 230 + sum * desired / 10;
        let inset = if icons { 44 } else { 12 };
        let size = self
            .prefs
            .font_size
            .fit(self.body_size(), ((room - 5 * inset) * 10 / sum).max(10));
        let widths = text.map(|units| (units * self.prefs.font_size.adjust(size) + 9) / 10);
        let total = widths.iter().sum::<i32>();
        let gap = ((room - total) / 5).clamp(0, if icons || stack { 58 } else { 34 });
        let mut x = (self.size.0 - (total + 5 * gap + gutters)) / 2;
        x = x.min(end - total - 5 * gap - gutters).max(start);
        let update = self.has_update();
        for (i, (name, key, active, icon)) in items.into_iter().enumerate() {
            let width = widths[i] + gap;
            let r = Rect(x, cy - 21, width, 42);
            let hot = r.has(self.mouse);
            if active || hot {
                self.panel(
                    r,
                    10,
                    if active {
                        Selected
                    } else {
                        self.blend(Hover, Tint, 12)
                    },
                    0,
                );
            }
            if active {
                self.panel(Rect(x + width / 2 - 13, cy + 18, 26, 3), 1, Accent, 0);
            }
            let color = if active {
                Accent
            } else if hot {
                Text
            } else {
                Muted
            };
            if icons {
                let cx = x + (gap - 28) / 2 + 10;
                if key == "about" {
                    self.info_mark(cx, cy, color)
                } else {
                    self.icon(cx, cy, color, icon);
                }
            }
            self.label(
                x + width / 2 + if icons { 14 } else { 0 },
                cy,
                size,
                color,
                name,
            );
            if update && key == "about" {
                self.circle(x + width - 6, cy - 15, 5, Accent);
            }
            self.targets.push((r, Action::Key(key)));
            x += width + gutter;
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
            // A partial transition already has permission. Read the Windows
            // motion preference again at the next rest point, not per frame.
            self.home_hover = if matches!(self.home_hover, 0 | 4) && !allow() {
                goal
            } else if hovered {
                self.home_hover + 1
            } else {
                self.home_hover - 1
            };
        }
        self.home_animating = self.home_hover != goal;
    }

    fn shallow_open(&mut self, panel: Rect) {
        let cy = panel.1 + panel.3 / 2;
        let w = panel.2;
        let large = w >= 760;
        let text = self.prefs.lang.tr("打开文件");
        let button = (self.text_width(22, text) + 78).clamp(138, w / 3);
        let width = w.min(910);
        let x = self.page_center() - width / 2;
        let open = Rect(x + width - button - 26, cy - 24, button, 48);
        let zone = Rect(x + 8, cy - 54, width - 16, 108);
        let hot = zone.has(self.mouse);
        self.home_feedback(hot, crate::platform::animations);
        self.targets.push((zone, Action::Key("open")));
        let icon = x + if large { 102 } else { 54 };
        if self.failure {
            self.draw_icon(icon, cy, Warning, icons::ERROR_CIRCLE, 2);
        } else {
            self.brand(icon, cy, if large { 3 } else { 2 });
        }
        let left = icon + if large { 84 } else { 52 };
        let available = open.0 - left - 18;
        if self.failure {
            self.flow_left(
                Rect(left, cy - 42, available, 84),
                18,
                Warning,
                "无法播放此文件，请检查文件或尝试其他文件",
            );
        } else {
            let title = self.prefs.lang.tr("拖入视频或音乐");
            self.left(
                left,
                cy - if large { 18 } else { 0 },
                self.fit_size(30, title, available),
                Text,
                &format!("{{\\b1}}{title}"),
            );
            if large {
                self.fit_left(
                    left,
                    cy + 21,
                    20,
                    Muted,
                    "拖入多个文件可创建播放列表",
                    available,
                );
            }
        }
        self.panel(
            open,
            11,
            self.blend(Accent, Text, 3 * u32::from(self.home_hover)),
            0,
        );
        self.icon(open.0 + 26, cy, OnAccent, icons::FOLDER_OPEN);
        self.fit_label(
            open.0 + button / 2 + 14,
            cy,
            22,
            OnAccent,
            "打开文件",
            button - 58,
        );
    }

    pub(super) fn home(&mut self) {
        let (w, h) = self.size;
        let wide = self.wide_home();
        // Give narrow portrait windows the same controls as wide screens
        // without squeezing three translated labels into a single row.
        let stacked = h >= 720 && h > w && w - self.sidebar() < 870;
        let settings_height = if stacked {
            if self.prefs.compact { 162 } else { 192 }
        } else if wide && h >= 520 && w - self.sidebar() >= 740 {
            if self.prefs.compact { 58 } else { 90 }
        } else {
            0
        };
        let left = INSET + self.sidebar();
        let width = w - left - INSET;
        let bottom = h
            - 46
            - if settings_height > 0 {
                settings_height + 14
            } else {
                0
            };
        let top = self.page_top(0);
        let panel = Rect(left, top, width, bottom - top);
        let show_open = !self.page_open() && !self.confirming();
        if !show_open {
            self.home_hover = 0;
            self.home_animating = false;
        }
        if show_open {
            // Only the margins show through around the opaque drop target.
            // Overlap the corners to avoid hairlines at fractional DPI.
            let pad = 18;
            for rect in [
                Rect(0, 0, w, panel.1 + pad),
                Rect(0, panel.1, left + pad, panel.3),
                Rect(w - INSET - pad, panel.1, INSET + pad, panel.3),
                Rect(0, bottom - pad, w, h - bottom + pad),
            ] {
                self.panel(rect, 0, Canvas, 0);
            }
        } else {
            self.panel(Rect(0, 0, w, h), 0, Canvas, 0);
        }
        if self.confirming() {
            let mouse = self.mouse;
            self.mouse = (-1, -1);
            self.navigation();
            self.mouse = mouse;
            return;
        }
        self.navigation();
        if show_open && panel.3 < 264 {
            self.home_surface(panel, 18);
            self.shallow_open(panel);
        } else if show_open {
            self.home_surface(panel, 18);
            let x = self.page_center();
            let mid = panel.1 + panel.3 / 2;
            // At the default 318-unit panel height the artwork and button
            // leave about 36 units on each side of the whole group.
            let spacious = panel.3 >= 312 && !self.failure;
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
            let r = Rect(w - 116 - chip, h - 40, chip, 34);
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
            let width = (self.text_width(18, &title) + 56).min(w - self.sidebar() - 60);
            let r = Rect(w - INSET - width, h - 40, width, 34);
            self.targets.push((r, Action::Key("notes")));
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0);
            }
            self.icon(r.0 + 18, h - 23, Accent, icons::HISTORY);
            self.fit_left(r.0 + 38, h - 23, 18, Accent, &title, width - 44);
        } else {
            self.fit_label(w - 51, h - 23, 18, Muted, about::VERSION, 66);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_tabs_leave_a_real_gutter() {
        for lang in Language::ALL {
            for px in [12, 16, 20, 26] {
                for size in [(500, 650), (660, 370), (980, 540), (1380, 780)] {
                    let mut ui = Ui {
                        idle: true,
                        size,
                        ..Default::default()
                    };
                    ui.prefs.lang = lang;
                    ui.prefs.font_size = crate::settings::FontSize::from_px(px);
                    ui.prefs.full_view = false;
                    ui.navigation();
                    let mut last = 0;
                    for key in ["home", "playlist", "help", "settings", "about"] {
                        let r = ui
                            .targets
                            .iter()
                            .find(|(_, a)| *a == Action::Key(key))
                            .unwrap()
                            .0;
                        assert!(
                            r.0 >= last + 5 && r.0 + r.2 <= size.0,
                            "{lang:?} {px} {size:?} {key}"
                        );
                        last = r.0 + r.2;
                    }
                }
            }
        }
    }

    #[test]
    fn adaptive_navigation_remains_clickable_across_breakpoints() {
        for lang in Language::ALL {
            for full_view in [false, true] {
                for (w, h) in [
                    (500, 272),
                    (520, 864),
                    (659, 590),
                    (660, 760),
                    (759, 428),
                    (760, 416),
                    (910, 542),
                    (1000, 710),
                    (1100, 680),
                    (1660, 740),
                ] {
                    let mut u = Ui {
                        idle: true,
                        size: (w, h),
                        ..Default::default()
                    };
                    u.prefs.lang = lang;
                    u.prefs.font_size = crate::settings::FontSize::Large;
                    u.prefs.full_view = full_view;
                    u.home();
                    for (i, &(r, action)) in u.targets.iter().enumerate() {
                        assert!(
                            r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= w && r.1 + r.3 <= h,
                            "{action:?} {w}×{h}"
                        );
                        for &(q, other) in &u.targets[..i] {
                            assert!(
                                r.0 + r.2 <= q.0
                                    || q.0 + q.2 <= r.0
                                    || r.1 + r.3 <= q.1
                                    || q.1 + q.3 <= r.1,
                                "{lang:?} {action:?} overlaps {other:?} at {w}×{h}"
                            );
                        }
                        u.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                        assert_eq!(u.hit(), Some(action));
                    }
                    assert_eq!(u.sidebar() > 0, full_view && w >= 760 && h >= 416);
                }
            }
        }
    }

    #[test]
    fn changing_view_preserves_editor_and_pending_choice() {
        let mut ui = Ui {
            idle: true,
            help: true,
            ..Default::default()
        };
        ui.shortcut_tab(4);
        ui.picking = Some(1);
        for (size, full) in [
            ((1100, 680), true),
            ((520, 850), true),
            ((1100, 680), true),
            ((1100, 680), false),
        ] {
            ui.size = size;
            ui.prefs.full_view = full;
            ui.targets.clear();
            ui.ass.clear();
            ui.home();
            ui.shortcuts();
            assert_eq!((ui.key_page, ui.extra, ui.picking), (4, "mouse", Some(1)));
            let r = ui
                .targets
                .iter()
                .find(|(_, a)| *a == Action::Key("choose1"))
                .unwrap()
                .0;
            ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
            assert_eq!(ui.hit(), Some(Action::Key("choose1")));
            assert!(r.0 >= ui.sidebar());
        }
    }

    #[test]
    fn about_is_reachable_on_every_top_bar() {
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
                    assert!(nav.1 < 40 && nav.0 + nav.2 < size.0);
                    ui.mouse = (nav.0 + nav.2 / 2, nav.1 + nav.3 / 2);
                    assert_eq!(ui.hit(), Some(Action::Key("about")));
                    let mut end = 0;
                    for key in ["home", "playlist", "help", "settings", "about"] {
                        let r = ui
                            .targets
                            .iter()
                            .find(|(_, a)| *a == Action::Key(key))
                            .unwrap()
                            .0;
                        assert_eq!(r.1, nav.1);
                        assert!(r.0 >= end);
                        end = r.0 + r.2;
                    }
                    assert!(ui.ass.contains("关于"));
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
                    ui.mouse = (nav.0 + nav.2 - 6, nav.1 + nav.3 / 2 - 15);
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
            ui.home_feedback(true, || {
                assert_eq!(i, 1);
                true
            });
            assert_eq!(ui.home_hover, i);
            assert_eq!(ui.home_animating, i != 4);
        }
        ui.home_feedback(true, || panic!());
        ui.home_feedback(false, || true);
        assert_eq!(ui.home_hover, 3);
        ui.home_feedback(true, || panic!());
        assert_eq!(ui.home_hover, 4);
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
