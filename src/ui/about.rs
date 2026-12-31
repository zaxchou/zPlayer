//! The release summary ships with the player. Reading it never starts a
//! background check, a browser or a network request.
use super::*;

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const CHANGES: [(&str, &str, &str); 3] = [
    (
        "界面语言",
        "默认跟随系统语言。按 F4 选择语言和 80%、100% 或 130% 字号。",
        icons::TEXT_FONT_SIZE,
    ),
    (
        "布局密度",
        "舒适布局加大行距，紧凑布局收起侧栏文字，一屏显示更多文件。",
        icons::TEXT_LINE_SPACING,
    ),
    (
        "关于与更新",
        "按 F12 重看更新日志、查看 GitHub 发布页或反馈问题。",
        icons::HISTORY,
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Page {
    About,
    Notes,
    Updated,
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
                "dismiss-about",
            ],
            _ => &["dismiss-about", "releases"],
        }
    }
}

impl Ui {
    pub(crate) fn open_about(&mut self) {
        self.show_about(Page::About);
    }

    pub(super) fn show_about(&mut self, page: Page) {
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
        let action = match key {
            "click" => {
                self.pointer(m);
                let Some(Action::Key(hit)) = self.hit() else {
                    return Ok(());
                };
                hit
            }
            "tab" | "prev-tab" | "back" | "forward" | "louder" | "quieter" => {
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
                return Ok(());
            }
            "enter" | "space" => self.setting_focus.unwrap_or("dismiss-about"),
            "escape" | "about" => "dismiss-about",
            #[cfg(windows)]
            "update" if page == Page::About => "update",
            #[cfg(windows)]
            "press" => {
                self.pressed_before_ready = !self.updater.ready();
                return Ok(());
            }
            _ => return Ok(()),
        };
        if !actions.contains(&action) {
            return Ok(());
        }
        match action {
            "notes" => self.show_about(Page::Notes),
            "dismiss-about" if page == Page::Notes => self.open_about(),
            "dismiss-about" => self.close_about(),
            "project" | "issues" | "releases" => {
                if !crate::platform::project_page(action) {
                    crate::toast(m, self.prefs.lang.tr("无法打开浏览器"));
                }
            }
            #[cfg(windows)]
            "update" if key == "click" && self.pressed_before_ready && self.updater.ready() => (),
            #[cfg(windows)]
            "update" | "auto-update" | "auto-restart" => {
                self.setting_focus = None;
                self.action(m, Action::Key(action))?;
                if self.confirming() {
                    self.close_about();
                }
            }
            _ => (),
        }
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
        let (w, h) = self.size;
        let width = (w - 44).min(692);
        let compact = self.prefs.compact
            && (page == Page::About || self.prefs.font_size != crate::settings::FontSize::Large);
        let height = (h - 24).min(if compact { 360 } else { 426 });
        let x = (w - width) / 2;
        let y = (h - height) / 2;
        let left = x + 24;
        let right = x + width - 24;
        let bottom = y + height;
        let narrow = height < 386;
        self.floating(Rect(x, y, width, height), 18);
        self.dismiss(right - 10, y + 32, "dismiss-about");
        let caption = match page {
            Page::About => self.prefs.lang.tr("关于与更新").to_owned(),
            _ => format!(
                "{}  {VERSION}",
                self.prefs.lang.tr(if page == Page::Updated {
                    "已更新至"
                } else {
                    "更新日志"
                })
            ),
        };
        self.heading(left + 4, y + 32, &caption, width - 102);
        if page == Page::About {
            let card = Rect(left, y + 62, width - 48, if narrow { 80 } else { 102 });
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
                let pitch = if narrow { 46 } else { 58 };
                self.update_settings(Rect(left + 4, start + (pitch - 38) / 2, width - 56, 38));
                start + pitch + 6
            };
            let pitch = (bottom - 16 - start) / 3;
            let links = [
                ("project", "项目主页", "zaxchou/zPlayer"),
                ("releases", "版本发布", "GitHub Releases"),
                ("issues", "问题反馈", "GitHub Issues"),
            ];
            let title_size =
                self.group_size(22, links.iter().map(|(_, title, _)| (*title, width - 370)));
            let link_size = self.group_size(21, links.iter().map(|(_, _, value)| (*value, 216)));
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
        } else {
            let top = y + 62;
            let pitch = (height - 142) / 3;
            self.panel(Rect(left, top, width - 48, 3 * pitch), 12, Canvas, 0);
            let span = width - 120;
            let body_height = pitch - 34;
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
                self.left(left + 56, row + 18, title_size, Text, name);
                self.flow_left(
                    Rect(left + 56, row + 31, span, body_height),
                    size,
                    Muted,
                    body,
                );
            }
            let cy = bottom - 40;
            let link = Rect(left, cy - 21, 208, 42);
            self.targets.push((link, Action::Key("releases")));
            if link.has(self.mouse) {
                self.panel(link, 8, Hover, 0);
            }
            self.fit_left(left + 8, cy, 20, Accent, "GitHub Releases", 174);
            self.icon(left + 188, cy, Accent, icons::CHEVRON_RIGHT);
            let ok = Rect(right - 138, cy - 21, 138, 42);
            self.targets.push((ok, Action::Key("dismiss-about")));
            self.panel(
                ok,
                9,
                if ok.has(self.mouse) {
                    self.blend(Accent, Text, 15)
                } else {
                    Accent
                },
                0,
            );
            self.fit_label(right - 69, cy, 22, OnAccent, "知道了", 120);
        }
        self.setting_ring();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_summary_matches_this_build_and_is_translated() {
        // Update CHANGES and its translations together with each release.
        assert_eq!(
            VERSION, "v1.4.2",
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
    fn about_and_notes_own_all_targets_even_at_minimum_size() {
        for size in [(660, 360), (660, 464), (1100, 680), (1920, 1080)] {
            for lang in Language::ALL {
                for compact in [false, true] {
                    for page in [Page::About, Page::Notes, Page::Updated] {
                        let mut ui = Ui {
                            size,
                            ..Default::default()
                        };
                        ui.prefs.lang = lang;
                        ui.prefs.compact = compact;
                        ui.prefs.font_size = crate::settings::FontSize::Large;
                        ui.draw_about(page);
                        assert!(ui.ass.contains(VERSION));
                        for &key in page.actions() {
                            assert!(ui.targets.iter().any(|(_, a)| *a == Action::Key(key)));
                        }
                        for (i, &(r, action)) in ui.targets.iter().enumerate() {
                            assert!(
                                r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= size.0 && r.1 + r.3 <= size.1
                            );
                            ui.mouse = (r.0 + r.2 / 2, r.1 + r.3 / 2);
                            assert_eq!(ui.hit(), Some(action));
                            for &(b, _) in &ui.targets[i + 1..] {
                                assert!(
                                    r.0 + r.2 <= b.0
                                        || b.0 + b.2 <= r.0
                                        || r.1 + r.3 <= b.1
                                        || b.1 + b.3 <= r.1
                                );
                            }
                        }
                        ui.show_about(page);
                        assert!(ui.modal_open() && ui.targets.is_empty());
                        #[cfg(windows)]
                        assert!(!ui.restart_home());
                        ui.close_about();
                        assert!(!ui.modal_open());
                    }
                }
            }
        }
    }
}
