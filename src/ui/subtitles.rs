use super::*;
use crate::online::SearchMode;

impl Ui {
    pub(super) fn online_menu(&mut self, layout: &Layout) {
        let mut state = self.online.take();
        let Some(session) = state.as_mut() else {
            return;
        };
        let more = session.more;
        let busy = session.busy();
        let query = session.query.as_str();
        let by_title = session.source != Some(SearchMode::Title);
        let offer = self.misses.offer_more() && session.message == Some("没有匹配的字幕");
        let options = !busy && !query.is_empty() && session.rows.is_empty();
        let message = session.message;
        let supplement =
            by_title && !busy && !query.is_empty() && !session.rows.is_empty() && message.is_none();
        let footer = if supplement { 46 } else { 0 };
        let per_page = ((self.size.1 - 236 - footer) / 44).clamp(2, 7) as usize;
        let rows = &session.rows;
        let pages = rows.len().div_ceil(per_page).max(1);
        session.page = session.page.min(pages - 1);
        let page = session.page;
        let height = if more {
            186
        } else if options {
            if offer { 208 } else { 168 }
        } else if message.is_some() {
            124
        } else {
            58 + footer + 44 * (rows.len().min(per_page) as i32) + if pages > 1 { 38 } else { 0 }
        };
        let menu = layout.popup(482, height, 3);
        let Rect(x, y, w, _) = menu;
        self.menu_top = Some(y);
        self.targets.push((menu, Action::Key("close")));
        self.floating(menu, 16);
        let title = if more {
            "试试更多方式"
        } else if rows.first().is_some_and(|row| row.local()) {
            "本地字幕"
        } else {
            "在线搜索字幕"
        };
        self.heading(x + 20, y + 26, title, w - 165);
        let back = if busy { "取消" } else { "返回" };
        self.button(
            Rect(x + w - 122, y + 6, 112, 38),
            back,
            Action::Key("online-back"),
            self.body_size(),
        );
        self.panel(Rect(x + 16, y + 50, w - 32, 1), 0, Edge, 0);
        if options {
            let body = self.body_size();
            let text = queue::row_title(
                query,
                ((w - 54) * 2 / self.prefs.font_size.adjust(body)) as usize,
            );
            let cy = if more { y + 75 } else { y + 100 };
            self.left_content(x + 22, cy, body, Muted, &text);
            if more {
                self.online_option(Rect(x + 14, y + 97, 216, 38), "ASSRT ↗", "online-web", true);
                self.online_option(
                    Rect(x + 240, y + 97, 228, 38),
                    "OpenSubtitles ↗",
                    "online-other",
                    false,
                );
                self.online_option(
                    Rect(x + 14, y + 141, w - 28, 36),
                    "＋  载入外挂字幕",
                    "addsub",
                    false,
                );
            } else {
                self.fit_left(
                    x + 22,
                    y + 72,
                    body,
                    Text,
                    message.unwrap_or("没有匹配的字幕"),
                    w - 40,
                );
                let (label, key) = if by_title {
                    ("按片名查找", "online-title")
                } else {
                    ("用片名在网页上找 ↗", "online-web")
                };
                self.online_option(Rect(x + 14, y + 120, 274, 38), label, key, true);
                self.online_option(
                    Rect(x + 296, y + 120, 172, 38),
                    "再试一次",
                    "online-retry",
                    false,
                );
                if offer {
                    self.online_option(
                        Rect(x + 14, y + 162, w - 28, 38),
                        "试试更多方式",
                        "online-more",
                        false,
                    );
                }
            }
        } else if let Some(status) = message {
            self.fit_label(x + w / 2, y + 86, 21, Muted, status, w - 36);
        } else {
            let size = self.body_size();
            let budget = ((w - 50) * 2 / self.prefs.font_size.adjust(size)) as usize;
            for (i, row) in rows.iter().enumerate().skip(page * per_page).take(per_page) {
                let r = Rect(x + 10, y + 54 + 44 * (i % per_page) as i32, w - 20, 42);
                self.targets.push((r, Action::PickSubtitle(i)));
                if r.has(self.mouse) {
                    self.panel(r, 9, Hover, 0);
                }
                let label = queue::row_title(&row.label, budget);
                self.left_content(r.0 + 10, r.1 + 21, size, Text, &label);
            }
            if supplement {
                let top = y + height - 46;
                let text = queue::row_title(
                    query,
                    ((w - 218).max(24) * 2 / self.prefs.font_size.adjust(size)) as usize,
                );
                self.left_content(x + 20, top + 19, size, Muted, &text);
                self.online_option(
                    Rect(x + w - 182, top, 170, 38),
                    "按片名查找",
                    "online-title",
                    true,
                );
            }
            if pages > 1 {
                let top = y + height - footer - 41;
                if page > 0 {
                    self.button(
                        Rect(x + 12, top, 88, 36),
                        "‹",
                        Action::Key("online-prev"),
                        23,
                    );
                }
                if page + 1 < pages {
                    self.button(
                        Rect(x + w - 100, top, 88, 36),
                        "›",
                        Action::Key("online-next"),
                        23,
                    );
                }
                self.label(
                    x + w / 2,
                    top + 18,
                    17,
                    Muted,
                    &format!("{} / {pages}", page + 1),
                );
            }
        }
        self.online = state;
    }
    fn online_option(&mut self, r: Rect, label: &str, key: &'static str, primary: bool) {
        self.targets.push((r, Action::Key(key)));
        if primary || r.has(self.mouse) {
            self.panel(r, 9, if r.has(self.mouse) { Hover } else { Selected }, 0);
        }
        self.fit_label(
            r.0 + r.2 / 2,
            r.1 + r.3 / 2,
            self.body_size(),
            if primary { Accent } else { Text },
            label,
            r.2 - 18,
        );
    }
}

#[cfg(test)]
#[test]
fn empty_search_is_simple_until_the_third_miss() {
    for lang in Language::ALL {
        for size in [(660, 360), (900, 400), (1280, 720)] {
            let mut ui = Ui {
                size,
                menu: Menu::Online,
                ..Default::default()
            };
            ui.prefs.lang = lang;
            ui.prefs.font_size = crate::settings::FontSize::Large;
            let session = ui.online.get_or_insert_with(Default::default);
            session.query = "Movie 2021".into();
            session.message = Some("没有匹配的字幕");
            let layout = Layout::new(size);
            for attempt in 1..=4 {
                ui.misses.completed(true);
                ui.online.as_mut().unwrap().more = attempt == 4;
                ui.targets.clear();
                ui.ass.clear();
                ui.online_menu(&layout);
                let has = |key| ui.targets.iter().any(|(_, a)| *a == Action::Key(key));
                assert_eq!(has("online-more"), attempt == 3);
                assert_eq!(has("online-other"), attempt == 4);
                assert_eq!(has("online-web"), attempt == 4);
                assert_eq!(has("online-title"), attempt != 4);
                assert!(!ui.ass.contains("API"));
                for (rect, action) in ui.targets.clone().into_iter().skip(1) {
                    assert!(
                        rect.0 >= 0
                            && rect.1 >= 0
                            && rect.0 + rect.2 <= size.0
                            && rect.1 + rect.3 < layout.bar.1
                    );
                    ui.mouse = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
                    assert_eq!(ui.hit(), Some(action));
                }
            }
        }
    }
}
