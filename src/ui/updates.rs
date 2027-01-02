//! Windows update controls. The home chip and About page share a single state.
use super::*;
use crate::update::Phase;

impl Ui {
    pub(crate) fn update_ready(&mut self) {
        // Never reinterpret an old check button as a restart.
        self.targets.retain(|(_, a)| *a != Action::Key("update"));
        if self.setting_focus == Some("update") {
            self.setting_focus = None;
        }
    }

    pub(crate) fn start_install(&mut self) -> Result<(), String> {
        let colors = [Surface, Text, Muted, Accent, OnAccent].map(|slot| self.rgb(slot));
        self.updater.install(self.prefs.lang, colors)
    }

    pub(crate) fn restart_home(&self) -> bool {
        self.idle
            && !self.page_open()
            && !self.confirming()
            && !self.failure
            && self.siblings.is_none()
            && !self.dragging
            && !self.dragged_window
            && !(self.prefs.clear_playlist && self.list.pending.is_some())
            && self.mini.is_none()
    }

    pub(super) fn update_width(&self) -> i32 {
        match self.prefs.lang {
            Language::Hans | Language::Hant => 182,
            _ => 232,
        }
    }

    pub(super) fn update_sources(&mut self, row: Rect) {
        use crate::settings::UpdateSource;
        let base = self.body_size().min(20);
        let span = (row.2 * 3 / 5).min(450);
        let selected = self.prefs.update_source;
        self.fit_left(
            row.0,
            row.1 + row.3 / 2,
            base,
            Text,
            "更新来源",
            row.2 - span - 14,
        );
        self.preferences_row(
            base,
            Rect(row.0 + row.2 - span, row.1, span, row.3),
            &[
                ("自动", "source-auto", selected == UpdateSource::Auto),
                ("GitHub", "source-github", selected == UpdateSource::GitHub),
                ("Gitee", "source-gitee", selected == UpdateSource::Gitee),
            ],
        );
    }

    pub(super) fn update_settings(&mut self, row: Rect) {
        let width = (row.2 / 3 - 10).min(self.update_width());
        let toggles = Rect(row.0, row.1, row.2 - width - 10, row.3);
        let options = [
            ("自动下载更新", "auto-update", self.prefs.auto_update),
            (
                "空闲时重启 zPlayer",
                "auto-restart",
                self.prefs.auto_restart,
            ),
        ];
        // Share the available width with the text instead of reserving
        // the second column's leading gap in both cells.
        let label_width = |i| toggles.column(i, 2).2 - 56 - if i == 0 { 0 } else { 10 };
        let labels = [
            (options[0].0, label_width(0)),
            (options[1].0, label_width(1)),
        ];
        let base = self.body_size().min(20);
        let single = self.group_size(base, labels);
        // Keep short update labels on one line when a small shared step
        // suffices. On tighter layouts use the two available lines.
        let size = if single >= base - 2 {
            single
        } else {
            self.flow_size(base, row.3, labels)
        };
        for (i, (label, action, checked)) in options.into_iter().enumerate() {
            let cell = toggles.column(i, 2);
            let y = cell.1 + cell.3 / 2;
            self.targets.push((cell, Action::Key(action)));
            if cell.has(self.mouse) {
                self.panel(cell, 8, Hover, 0);
            }
            let left = cell.0 + if i == 0 { 0 } else { 10 };
            let right = cell.0 + cell.2 - 6;
            self.flow_left(
                Rect(left, cell.1, label_width(i), cell.3),
                size,
                Text,
                label,
            );
            self.switch(right, y, checked);
        }
        self.update_button(Rect(row.0 + row.2 - width, row.1, width, row.3), size);
    }

    pub(super) fn update_chip(&mut self, r: Rect) {
        self.update_button(r, 19);
    }

    fn update_button(&mut self, r: Rect, base: i32) {
        let phase = self.updater.phase;
        let tr = |s: &'static str| self.prefs.lang.tr(s);
        let (x, y) = (r.0 + r.2 / 2, r.1 + r.3 / 2);
        let (title, icon) = match phase {
            Phase::Idle => (tr("检查更新").into(), icons::ARROW_SYNC),
            Phase::Checking => (tr("检查中").into(), icons::ARROW_SYNC),
            Phase::Verifying => (tr("校验中").into(), icons::ARROW_SYNC),
            Phase::Download(0) => (tr("下载中").into(), icons::CHEVRON_DOWN),
            Phase::Download(n) => (format!("{}  {n}%", tr("下载中")), icons::CHEVRON_DOWN),
            Phase::MirrorUnavailable => (tr("镜像不可用，重试").into(), icons::ARROW_SYNC),
            Phase::Failed => (tr("更新失败，重试").into(), icons::ARROW_SYNC),
            Phase::Current => (tr("已是最新版").into(), icons::CHECKMARK),
            Phase::Ready => {
                if let Some(sec) = self.updater.seconds {
                    (
                        format!(
                            "{}  ·  {}",
                            tr("%s 秒后重启").replace("%s", &sec.to_string()),
                            tr("稍后")
                        ),
                        icons::DISMISS,
                    )
                } else {
                    (
                        format!(
                            "{}  v{}",
                            tr("重启更新"),
                            self.updater.version().unwrap_or_default()
                        ),
                        icons::ARROW_SYNC,
                    )
                }
            }
        };
        let action = if self.updater.seconds.is_some() {
            "update-later"
        } else {
            "update"
        };
        self.targets.push((r, Action::Key(action)));
        let radius = r.3 / 2;
        let hot = r.has(self.mouse);
        let color = match phase {
            Phase::Failed | Phase::MirrorUnavailable => Warning,
            Phase::Current => Green,
            _ => Accent,
        };
        self.panel(
            r,
            radius,
            color,
            if hot || phase == Phase::Ready {
                122
            } else {
                195
            },
        );
        self.panel(
            r.inset(1),
            radius - 1,
            self.blend(Surface, color, if hot { 22 } else { 9 }),
            0,
        );
        if let Phase::Download(percent) = phase {
            let w = (r.2 - 32) * i32::from(percent) / 100;
            if w > 1 {
                self.panel(Rect(r.0 + 16, r.1 + r.3 - 4, w, 2), 1, color, 0);
            }
        }
        self.icon(r.0 + 21, y, color, icon);
        let size = self.fit_size(base, &title, r.2 - 52);
        self.label(x + 12, y, size, color, &title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_have_no_update_controls_or_keyboard_stops() {
        for idle in [true, false] {
            for compact in [true, false] {
                let mut ui = Ui {
                    idle,
                    settings: true,
                    size: (870, 520),
                    ..Default::default()
                };
                ui.prefs.compact = compact;
                ui.updater.phase = Phase::Download(72);
                ui.draw_page();
                assert!(!ui.ass.contains("72%"));
                for key in [
                    "source-auto",
                    "source-github",
                    "source-gitee",
                    "auto-update",
                    "auto-restart",
                    "update",
                ] {
                    assert!(!ui.setting_order().contains(&key));
                    assert!(!ui.targets.iter().any(|(_, a)| *a == Action::Key(key)));
                }
            }
        }
    }

    #[test]
    fn about_update_row_and_countdown_use_separate_targets() {
        for (w, h) in [(660, 464), (870, 520), (1100, 680), (1920, 1080)] {
            for lang in Language::ALL {
                let mut ui = Ui {
                    idle: true,
                    size: (w, h),
                    ..Default::default()
                };
                ui.prefs.lang = lang;
                ui.prefs.font_size = crate::settings::FontSize::Large;
                ui.prefs.compact = true;
                ui.open_about();
                ui.updater.phase = Phase::Download(72);
                ui.draw_page();
                assert!(ui.ass.contains("72%"));
                for key in [
                    "source-auto",
                    "source-github",
                    "source-gitee",
                    "auto-update",
                    "auto-restart",
                    "update",
                ] {
                    let action = Action::Key(key);
                    let (Rect(x, y, width, height), _) =
                        *ui.targets.iter().find(|(_, a)| *a == action).unwrap();
                    assert!(x >= 0 && y >= 0 && x + width <= w && y + height <= h);
                    ui.mouse = (x + width / 2, y + height / 2);
                    assert_eq!(ui.hit(), Some(action));
                }
                ui.setting_focus = Some("update");
                ui.update_ready();
                assert_eq!(ui.setting_focus, None);
                assert_eq!(ui.hit(), Some(Action::Key("close"))); // inert sheet background
                ui.close_about();
                ui.updater.phase = Phase::Ready;
                ui.updater.seconds = Some(9);
                ui.update_chip(Rect(200, 20, 244, 40));
                ui.mouse = (315, 40);
                assert_eq!(ui.hit(), Some(Action::Key("update-later")));
            }
        }
    }

    #[test]
    fn active_playback_and_open_panels_block_automatic_restart() {
        let mut ui = Ui::default();
        assert!(!ui.restart_home());
        ui.idle = true;
        assert!(ui.restart_home());
        ui.settings = true;
        assert!(!ui.restart_home());
        ui.settings = false;
        ui.list.open = true;
        assert!(!ui.restart_home());
        ui.list.open = false;
        ui.ask(Prompt::Types);
        assert!(!ui.restart_home());
    }
}
