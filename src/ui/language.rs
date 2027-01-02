//! Two columns keep all endonyms in view, including on the smallest video overlay.
use super::*;
use crate::settings::FontSize;
const FONTS: usize = (FontSize::MAX - FontSize::MIN + 1) as usize;
const FONT_ROWS: usize = 5;

const COUNT: usize = Language::ALL.len() + 1;
const ROWS: usize = COUNT.div_ceil(2);

fn choice(index: usize) -> Option<Language> {
    index.checked_sub(1).map(|i| Language::ALL[i])
}

impl Ui {
    pub(crate) fn language_index(&self) -> usize {
        if self.prefs.follow_system {
            0
        } else {
            1 + self.prefs.lang as usize
        }
    }
    pub(super) fn font_picker(&self) -> bool {
        self.setting_focus == Some("font-size") && self.picker_focus.is_some()
    }

    pub(super) fn font_button(&mut self, r: Rect, size: i32) {
        let open = self.font_picker();
        self.targets.push((r, Action::Key("font-size")));
        let r = r.field_surface();
        self.surface(r, 9);
        if open || r.has(self.mouse) {
            self.panel(r.inset(1), 8, if open { Selected } else { Hover }, 0);
        }
        let y = r.1 + r.3 / 2;
        self.left_content(
            r.0 + 14,
            y,
            size,
            Text,
            &format!("{} px", self.prefs.font_size.px()),
        );
        self.icon(
            r.0 + r.2 - 22,
            y,
            Accent,
            if open {
                icons::CHEVRON_UP
            } else {
                icons::CHEVRON_DOWN
            },
        );
    }

    pub(super) fn language_button(&mut self, r: Rect, size: i32) {
        let open = self.picker_focus.is_some() && !self.font_picker();
        self.targets.push((r, Action::Key("language")));
        let r = r.field_surface();
        self.surface(r, 9);
        if r.has(self.mouse) || open {
            self.panel(r.inset(1), 8, if open { Selected } else { Hover }, 0);
        }
        let y = r.1 + r.3 / 2;
        let lang = self.prefs.lang;
        if self.prefs.follow_system {
            let label = format!("{}  ·  {}", lang.tr("跟随系统"), lang.name());
            self.left_content(
                r.0 + 14,
                y,
                self.fit_size(size, &label, r.2 - 54),
                Text,
                &label,
            );
        } else {
            self.left_content(r.0 + 14, y, size, Text, lang.name());
        }
        self.icon(
            r.0 + r.2 - 22,
            y,
            Accent,
            if open {
                icons::CHEVRON_UP
            } else {
                icons::CHEVRON_DOWN
            },
        );
    }

    pub(super) fn picker_dropdown(&mut self, button: Rect) {
        let Some(focus) = self.picker_focus else {
            return;
        };
        self.targets.clear();
        if self.font_picker() {
            let pitch = if self.prefs.compact { 36 } else { 42 };
            let height = pitch * FONT_ROWS as i32 + 12;
            let width = button.2.clamp(318, 420).min(self.size.0 - 16);
            let below = button.1 + button.3 + 5;
            let top = if below + height + 8 <= self.size.1 {
                below
            } else {
                (button.1 - height - 5).max(8)
            };
            let menu = Rect(
                button.0.clamp(8, self.size.0 - width - 8),
                top,
                width,
                height,
            );
            self.floating(menu, 12);
            for i in 0..FONTS {
                let col = menu.inset(6).column(i / FONT_ROWS, 3);
                let r = Rect(col.0, col.1 + (i % FONT_ROWS) as i32 * pitch, col.2, pitch);
                let px = FontSize::MIN + i as u8;
                self.targets.push((r, Action::Font(px)));
                if focus == i || r.has(self.mouse) {
                    self.panel(r.inset(2), 7, if focus == i { Selected } else { Hover }, 0);
                }
                let cy = r.1 + pitch / 2;
                let selected = self.prefs.font_size.px() == px;
                self.left_content(
                    r.0 + 10,
                    cy,
                    self.body_size().min(18),
                    if selected { Accent } else { Text },
                    &format!("{px} px"),
                );
                if selected {
                    self.icon(r.0 + r.2 - 16, cy, Accent, icons::CHECKMARK);
                }
            }
            return;
        }
        let y = (button.1 + button.3 + 4).min((self.size.1 - 216).max(8));
        let pitch =
            ((self.size.1 - y - 20) / ROWS as i32).min(if self.prefs.compact { 34 } else { 40 });
        let width = button.2.max(374);
        let menu = Rect(
            (button.0 + button.2 - width).max(8),
            y,
            width,
            pitch * ROWS as i32 + 12,
        );
        self.floating(menu, 12);
        let inner = menu.inset(6);
        let system = self.prefs.lang.tr("跟随系统");
        let name = |i| choice(i).map_or(system, Language::name);
        let size = (0..COUNT).fold(self.body_size().min(19), |size, i| {
            self.fit_size(size, name(i), inner.2 / 2 - 48)
        });
        for i in 0..COUNT {
            let lang = choice(i);
            let col = inner.column(i / ROWS, 2);
            let r = Rect(col.0, col.1 + (i % ROWS) as i32 * pitch, col.2, pitch);
            self.targets.push((r, Action::Language(lang)));
            let selected = self.language_index() == i;
            let title = name(i);
            let cy = r.1 + pitch / 2;
            if focus == i || r.has(self.mouse) {
                self.panel(r.inset(1), 7, if focus == i { Selected } else { Hover }, 0);
            }
            self.left_in(
                r.0 + 10,
                cy,
                size,
                if selected { Accent } else { Text },
                title,
                lang.unwrap_or(self.prefs.lang),
            );
            if selected {
                self.icon(r.0 + r.2 - 18, cy, Accent, icons::CHECKMARK);
            }
        }
    }

    // Arrow, wheel and Tab events only preview a choice. No volume or seek
    // commands reach the player until the picker has closed.
    pub(crate) fn picker_input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        let Some(current) = self.picker_focus else {
            return Ok(());
        };
        let index = current;
        let font = self.font_picker();
        let count = if font { FONTS } else { COUNT };
        let next = match key {
            "tab" | "quieter" | "wheel-down" => (index + 1) % count,
            "prev-tab" | "louder" | "wheel-up" => (index + count - 1) % count,
            "forward" if font => (index + FONT_ROWS) % count,
            "back" if font => (index + count - FONT_ROWS) % count,
            "enter" | "space" if font => {
                return self.action(m, Action::Font(FontSize::MIN + current as u8));
            }
            "forward" | "back" => {
                (index % ROWS + if index < ROWS { ROWS } else { 0 }).min(count - 1)
            }
            "enter" | "space" => return self.action(m, Action::Language(choice(current))),
            "settings" => {
                self.picker_focus = None;
                self.setting_focus = None;
                return self.action(m, Action::Key("settings"));
            }
            "move" => {
                self.pointer(m);
                return Ok(());
            }
            "press" | "leave" | "cancel-button" | "double" => return Ok(()),
            _ => {
                if key == "click" {
                    self.pointer(m);
                    if let Some(action @ (Action::Language(_) | Action::Font(_))) = self.hit() {
                        return self.action(m, action);
                    }
                }
                self.picker_focus = None;
                self.setting_focus = Some(if font { "font-size" } else { "language" });
                return Ok(());
            }
        };
        self.picker_focus = Some(next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_grid_replaces_controls_and_fits_short_windows() {
        for idle in [true, false] {
            for compact in [true, false] {
                for size in [(500, 315), (660, 360), (1100, 680)] {
                    let mut ui = Ui {
                        idle,
                        size,
                        settings: true,
                        picker_focus: Some(14),
                        setting_focus: Some("font-size"),
                        ..Default::default()
                    };
                    ui.prefs.compact = compact;
                    ui.prefs.font_size = FontSize::Large;
                    ui.draw_page();
                    assert_eq!(ui.targets.len(), FONTS);
                    for i in 0..FONTS {
                        let (r, action) = ui.targets[i];
                        assert_eq!(action, Action::Font(12 + i as u8));
                        assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= size.0 && r.1 + r.3 <= size.1);
                        ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                        assert_eq!(ui.hit(), Some(action));
                    }
                }
            }
        }
    }

    #[test]
    fn picker_replaces_settings_targets_and_fits_both_densities() {
        for idle in [true, false] {
            for compact in [true, false] {
                for (w, h) in [
                    (640., 360.),
                    (870., 480.),
                    (1100., 680.),
                    (1080., 1920.),
                    (3840., 2160.),
                ] {
                    for dpi in [1., 1.25, 1.5, 2., 2.5] {
                        let mut ui = Ui {
                            size: logical_size(w, h, dpi, idle),
                            idle,
                            settings: true,
                            picker_focus: Some(0),
                            ..Default::default()
                        };
                        ui.prefs.font_size = crate::settings::FontSize::Large;
                        ui.prefs.compact = compact;
                        ui.preferences();
                        assert_eq!(ui.targets.len(), COUNT);
                        for i in 0..COUNT {
                            let lang = choice(i);
                            let (Rect(x, y, width, height), action) = ui.targets[i];
                            assert_eq!(action, Action::Language(lang));
                            assert!(ui.ass.contains(lang.map_or("跟随系统", Language::name)));
                            assert!(
                                x >= 0
                                    && y >= 0
                                    && x + width <= ui.size.0
                                    && y + height <= ui.size.1
                            );
                            assert!(width >= 180 && height >= 28);
                            for point in [(x, y), (x + width - 1, y + height - 1)] {
                                ui.mouse = point;
                                assert_eq!(ui.hit(), Some(action));
                            }
                        }
                    }
                }
            }
        }
    }
}
