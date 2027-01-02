//! Two columns keep all endonyms in view, including on the smallest video overlay.
use super::*;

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
    pub(super) fn language_button(&mut self, r: Rect, size: i32) {
        let open = self.language_focus.is_some();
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

    pub(super) fn language_dropdown(&mut self, button: Rect) {
        let Some(focus) = self.language_focus else {
            return;
        };
        self.targets.clear();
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
    pub(crate) fn language_input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        let Some(current) = self.language_focus else {
            return Ok(());
        };
        let index = current;
        let count = COUNT;
        let next = match key {
            "tab" | "quieter" | "wheel-down" => (index + 1) % count,
            "prev-tab" | "louder" | "wheel-up" => (index + count - 1) % count,
            "forward" | "back" => {
                (index % ROWS + if index < ROWS { ROWS } else { 0 }).min(count - 1)
            }
            "enter" | "space" => return self.action(m, Action::Language(choice(current))),
            "settings" => {
                self.language_focus = None;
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
                    if let Some(action @ Action::Language(_)) = self.hit() {
                        return self.action(m, action);
                    }
                }
                self.language_focus = None;
                self.setting_focus = Some("language");
                return Ok(());
            }
        };
        self.language_focus = Some(next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                            language_focus: Some(0),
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
