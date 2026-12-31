//! The release summary ships with the player. Reading it never starts a
//! background check, a browser or a network request.
use super::*;

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const CHANGES: [(&str, &str, &str); 3] = [
    (
        "关于与更新",
        "直接从导航切换页面，无需关闭弹窗。",
        icons::HISTORY,
    ),
    (
        "布局密度",
        "紧凑和舒适布局的行距随窗口高度调整。",
        icons::TEXT_LINE_SPACING,
    ),
    (
        "更新日志",
        "升级后点击首页右下角的提示查看新版变化。",
        icons::ARROW_SYNC,
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Page {
    About,
    Notes,
    HomeNotes,
}

impl Page {
    fn actions(self) -> &'static [&'static str] {
        match self {
            Self::About => &[
                "notes",
                #[cfg(windows)]
                "auto-update",
                #[cfg(windows)]
                "auto-restart",
                #[cfg(windows)]
                "update",
                "project",
                "releases",
                "issues",
                "star",
            ],
            Self::Notes | Self::HomeNotes => &["about-back", "releases"],
        }
    }
}

impl Ui {
    pub(crate) fn open_about(&mut self) {
        self.show_about(Page::About);
    }

    pub(crate) fn open_notes(&mut self) {
        self.show_release_link = false;
        self.show_about(if self.about_open() {
            Page::Notes
        } else {
            Page::HomeNotes
        });
    }

    pub(crate) fn back_from_about(&mut self) {
        if self.about == Some(Page::Notes) {
            self.open_about();
        } else {
            self.close_about();
        }
    }

    fn show_about(&mut self, page: Page) {
        self.settings = false;
        self.help = false;
        self.language_focus = None;
        self.visible = false;
        self.dragging = false;
        self.menu = Menu::Closed;
        self.setting_focus = None;
        self.targets.clear();
        self.about = Some(page);
    }

    pub(crate) fn close_about(&mut self) {
        if self.about.take().is_some() {
            self.targets.clear();
            self.setting_focus = None;
        }
    }

    pub(crate) fn about_input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        let Some(page) = self.about else {
            return Ok(());
        };
        let actions = page.actions();
        if matches!(key, "enter" | "space") {
            let target = self.setting_focus.take().unwrap_or("about-back");
            return self.action(m, Action::Key(target));
        }
        let prev = matches!(key, "prev-tab" | "back" | "louder");
        let index = actions.iter().position(|a| Some(*a) == self.setting_focus);
        let n = actions.len();
        self.setting_focus = Some(
            actions[if prev {
                (index.unwrap_or(0) + n - 1) % n
            } else {
                index.map_or(0, |i| (i + 1) % n)
            }],
        );
        Ok(())
    }

    pub(super) fn info_mark(&mut self, x: i32, y: i32, color: Paint) {
        // A vector outline stays legible independently of the system font.
        self.path(
            x - 9,
            y - 9,
            color,
            0,
            "m 9 0 b 21 0 21 18 9 18  -3 18 -3 0 9 0 m 9 2 b 0 2 0 16 9 16 18 16 18 2 9 2",
        );
        self.circle(x, y - 3, 1, color);
        self.panel(Rect(x - 1, y, 2, 5), 1, color, 0);
    }

    pub(super) fn draw_about(&mut self, page: Page) {
        let width = self.page_width();
        let available = self.size.1 - if self.idle { 122 } else { 24 };
        let height = if self.idle {
            available.min(642)
        } else {
            available.min(if self.prefs.compact { 410 } else { 508 })
        };
        let x = self.page_center() - width / 2;
        let y = self.page_top(height);
        let left = x + 24;
        let right = x + width - 24;
        let bottom = y + height;
        let narrow = height < 420;
        let panel = Rect(x, y, width, height);
        if self.idle {
            self.home_surface(panel, 16);
        } else {
            self.floating(panel, 16);
        }
        self.targets.push((panel, Action::Key("close")));
        // On the wide home screen the navigation already carries the title.
        let header = page != Page::About || !self.wide_home();
        if header {
            let mut start = left;
            if page != Page::About || !self.idle {
                let back = Rect(left - 8, y + 8, 42, 40);
                self.targets.push((back, Action::Key("about-back")));
                if back.has(self.mouse) {
                    self.panel(back, 8, Hover, 0);
                }
                self.path(
                    left + 4,
                    y + 20,
                    Accent,
                    0,
                    "m 0 8 l 8 0 10 2 5 7 18 7 18 9 5 9 10 14 8 16",
                );
                start += 44;
            }
            if page != Page::About {
                let title = format!("{}  {VERSION}", self.prefs.lang.tr("更新日志"));
                self.heading(start, y + 28, &title, right - start);
            } else {
                self.heading(start, y + 28, "关于与更新", right - start);
            }
        }
        if page == Page::About {
            let card = Rect(
                left,
                y + if header { 56 } else { 20 },
                width - 48,
                if narrow { 76 } else { 102 },
            );
            self.panel(card, 12, Canvas, 0);
            let cy = card.1 + card.3 / 2;
            self.brand(left + 48, cy, 2);
            self.left(
                left + 94,
                cy - 14,
                27,
                Text,
                &format!(r"{{\b1}}zPlayer{{\b0}}   {VERSION}"),
            );
            self.fit_left(
                left + 94,
                cy + 15,
                18,
                Muted,
                "Rust  ·  libmpv  ·  AGPL-3.0",
                width - 310,
            );
            let log = Rect(right - 164, cy - 20, 150, 40);
            self.targets.push((log, Action::Key("notes")));
            self.panel(
                log,
                9,
                if log.has(self.mouse) { Hover } else { Selected },
                0,
            );
            self.icon(log.0 + 23, cy, Accent, icons::HISTORY);
            self.fit_label(log.0 + 91, cy, 21, Accent, "更新日志", 102);
            let start = card.1 + card.3 + 10;
            #[cfg(windows)]
            let start = {
                let pitch = if narrow { 42 } else { 58 };
                self.update_settings(Rect(left + 4, start + (pitch - 38) / 2, width - 56, 38));
                start + pitch + 6
            };
            let pitch = (bottom - 12 - start) / 4;
            let links = [
                ("project", "项目主页", "zaxchou/zPlayer"),
                ("releases", "版本发布", "GitHub Releases"),
                ("issues", "问题反馈", "GitHub Issues"),
            ];
            let title_size = self.group_size(
                self.body_size(),
                links.iter().map(|(_, title, _)| (*title, width - 326)),
            );
            let link_size = self.group_size(
                self.body_size(),
                links.iter().map(|(_, _, value)| (*value, 216)),
            );
            for (i, (key, title, value)) in links.into_iter().enumerate() {
                let top = start + pitch * i as i32;
                let cy = top + pitch / 2;
                let r = Rect(left, top + 1, width - 48, pitch - 2);
                self.targets.push((r, Action::Key(key)));
                if i > 0 || cfg!(windows) {
                    self.panel(Rect(left + 6, top, right - left - 12, 1), 0, Edge, 0);
                }
                if r.has(self.mouse) {
                    self.panel(r, 8, Hover, 0);
                }
                self.left(left + 14, cy, title_size, Text, title);
                self.label(right - 146, cy, link_size, Accent, value);
                self.path(
                    right - 30,
                    cy - 7,
                    Accent,
                    0,
                    "m 1 0 l 15 0 15 14 13 14 13 3 1 15 0 13 11 2 1 2",
                );
            }
            let top = start + 3 * pitch;
            let row = Rect(left, top + 1, width - 48, pitch - 2);
            self.targets.push((row, Action::Key("star")));
            self.panel(Rect(left + 6, top, right - left - 12, 1), 0, Edge, 0);
            let cy = top + pitch / 2;
            let h = (pitch - 6).min(40);
            let button = Rect(right - 212, cy - h / 2, 200, h);
            self.panel(
                button,
                9,
                if row.has(self.mouse) { Hover } else { Selected },
                0,
            );
            self.path(
                button.0 + 14,
                cy - 10,
                Accent,
                0,
                "m 10 0 l 13 7 20 8 15 13 16 20 10 16 4 20 5 13 0 8 7 7",
            );
            self.fit_label(
                button.0 + 113,
                cy,
                self.body_size(),
                Accent,
                "去 GitHub 点 Star",
                146,
            );
            let thanks = "喜欢 zPlayer？谢谢你的支持！";
            let span = button.0 - left - 26;
            let font = self.flow_size(self.body_size(), row.3, [(thanks, span)]);
            self.flow_left(Rect(left + 14, row.1, span, row.3), font, Text, thanks);
        } else {
            let top = y + 56;
            let pitch = (height - 118) / 3;
            self.panel(Rect(left, top, width - 48, 3 * pitch), 12, Canvas, 0);
            let span = width - 120;
            let body_height = (pitch - 34).min(60);
            let size = self.flow_size(
                20,
                body_height,
                CHANGES.iter().map(|(_, body, _)| (*body, span)),
            );
            let title_size = self.group_size(22, CHANGES.iter().map(|(name, ..)| (*name, span)));
            for (i, (name, body, icon)) in CHANGES.into_iter().enumerate() {
                let row = top + i as i32 * pitch;
                let cy = row + pitch / 2;
                if i != 0 {
                    self.panel(Rect(left + 18, row, width - 84, 1), 0, Edge, 0);
                }
                self.icon(left + 30, cy, Accent, icon);
                self.left(left + 56, cy - body_height / 2, title_size, Text, name);
                self.flow_left(
                    Rect(left + 56, cy + 14 - body_height / 2, span, body_height),
                    size,
                    Muted,
                    body,
                );
            }
            let cy = bottom - 31;
            let link = Rect(left, cy - 21, 208, 42);
            self.targets.push((link, Action::Key("releases")));
            if link.has(self.mouse) {
                self.panel(link, 8, Hover, 0);
            }
            self.fit_left(left + 8, cy, 20, Accent, "GitHub Releases", 174);
            self.icon(left + 188, cy, Accent, icons::CHEVRON_RIGHT);
        }
        self.setting_ring();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_link_preserves_open_file_and_returns_to_home() {
        for size in [(660, 464), (1100, 680)] {
            let mut ui = Ui {
                idle: true,
                size,
                show_release_link: true,
                ..Default::default()
            };
            ui.home();
            assert!(ui.targets.iter().any(|(_, a)| *a == Action::Key("open")));
            let r = ui
                .targets
                .iter()
                .find(|(_, a)| *a == Action::Key("notes"))
                .unwrap()
                .0;
            ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
            assert_eq!(ui.hit(), Some(Action::Key("notes")));
            ui.open_notes();
            ui.back_from_about();
            assert!(!ui.page_open() && !ui.show_release_link);
        }
    }

    #[test]
    fn release_summary_matches_this_build_and_is_translated() {
        // Update CHANGES and its translations together with each release.
        assert_eq!(
            VERSION, "v1.4.3",
            "Refresh the in-app release summary before shipping"
        );
        for lang in Language::ALL.into_iter().skip(1) {
            for (title, text, _) in CHANGES {
                assert!(!lang.tr(title).is_empty());
                assert_ne!(lang.tr(text), text);
            }
        }
    }

    #[test]
    fn about_and_notes_share_navigation_even_at_minimum_size() {
        for size in [(660, 360), (660, 464), (1100, 680), (1920, 1080)] {
            for lang in Language::ALL {
                for compact in [false, true] {
                    for page in [Page::About, Page::Notes, Page::HomeNotes] {
                        let mut ui = Ui {
                            size,
                            ..Default::default()
                        };
                        ui.prefs.lang = lang;
                        ui.prefs.compact = compact;
                        ui.prefs.font_size = crate::settings::FontSize::Large;
                        ui.idle = size.1 >= 464;
                        ui.show_about(page);
                        assert!(!ui.confirming() && ui.targets.is_empty());
                        if ui.idle {
                            ui.home();
                            for key in ["home", "settings", "help", "playlist", "about"] {
                                assert!(ui.targets.iter().any(|(_, a)| *a == Action::Key(key)));
                            }
                        }
                        ui.draw_about(page);
                        assert!(ui.ass.contains(VERSION));
                        for &key in page.actions() {
                            assert!(ui.targets.iter().any(|(_, a)| *a == Action::Key(key)));
                        }
                        for (i, &(r, action)) in ui.targets.iter().enumerate() {
                            assert!(
                                r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= size.0 && r.1 + r.3 <= size.1
                            );
                            if action == Action::Key("close") {
                                continue;
                            }
                            ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                            assert_eq!(ui.hit(), Some(action));
                            for &(b, other) in &ui.targets[i + 1..] {
                                if other == Action::Key("close") {
                                    continue;
                                }
                                assert!(
                                    r.0 + r.2 <= b.0
                                        || b.0 + b.2 <= r.0
                                        || r.1 + r.3 <= b.1
                                        || b.1 + b.3 <= r.1
                                );
                            }
                        }
                        assert!(!ui.targets.iter().any(|(_, a)| *a == Action::Key("open")));
                        #[cfg(windows)]
                        assert!(!ui.restart_home());
                        if page == Page::Notes {
                            ui.back_from_about();
                            assert_eq!(ui.about, Some(Page::About));
                        }
                        ui.back_from_about();
                        assert!(!ui.page_open());
                    }
                }
            }
        }
    }
}
