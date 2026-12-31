//! Windows confirmations share the existing overlay, DPI mapping and skin.
//! Only the current panel owns click targets. No nested event loop or timer.
use super::*;

pub enum Prompt {
    Types,
    Remove,
    Install,
    Error(String),
}

pub(super) struct Dialog {
    prompt: Prompt,
    focus: Option<usize>,
}

impl Prompt {
    // Visual order. Enter without explicit navigation never changes the system.
    fn actions(&self) -> &'static [&'static str] {
        match self {
            Self::Types => &["review", "associate", "cancel"],
            Self::Remove => &["unregister", "cancel"],
            Self::Install => &["install", "cancel"],
            Self::Error(_) => &["cancel"],
        }
    }
}
impl Dialog {
    fn key(&mut self, key: &str) -> Option<&'static str> {
        let actions = self.prompt.actions();
        let n = actions.len();
        match key {
            "escape" => return Some("cancel"),
            "enter" | "space" => return Some(self.focus.map_or("cancel", |i| actions[i])),
            "tab" | "forward" | "quieter" => {
                self.focus = Some(self.focus.map_or(0, |i| (i + 1) % n))
            }
            "prev-tab" | "back" | "louder" => {
                self.focus = Some(self.focus.map_or(n - 1, |i| (i + n - 1) % n))
            }
            _ => (),
        }
        None
    }
}

impl Ui {
    pub fn ask(&mut self, prompt: Prompt) {
        self.visible = false;
        self.dragging = false;
        self.menu = Menu::Closed;
        self.targets.clear();
        self.dialog = Some(Dialog {
            prompt,
            focus: None,
        });
    }

    pub fn prompt_input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        let result = if key == "click" {
            self.pointer(m);
            match self.hit() {
                Some(Action::Key(k)) => Some(k),
                _ => None,
            }
        } else {
            self.dialog.as_mut().unwrap().key(key)
        };
        let Some(action) = result else { return Ok(()) };
        if !self
            .dialog
            .as_ref()
            .unwrap()
            .prompt
            .actions()
            .contains(&action)
        {
            return Ok(());
        }
        self.dialog = None;
        self.targets.clear();
        use crate::platform::associations;
        let outcome = match action {
            "review" => {
                self.ask(Prompt::Remove);
                return Ok(());
            }
            "associate" => associations::defaults(),
            "unregister" => associations::unregister().map(|()| {
                crate::toast(m, self.prefs.lang.tr("已移除关联"));
            }),
            "install" => {
                // The standalone installer may need to report a failure after
                // this process has exited. Pass the current skin, not a file path.
                let colors = [Surface, Text, Muted, Accent, OnAccent].map(|slot| self.rgb(slot));
                self.updater.install(self.prefs.lang, colors)
            }
            _ => return Ok(()),
        };
        if let Err(reason) = outcome {
            self.ask(Prompt::Error(reason));
        }
        Ok(())
    }

    pub(super) fn draw_prompt(&mut self) {
        let dialog = self.dialog.take().unwrap();
        let (w, h) = self.size;
        self.targets.clear();
        let x = (w - 504) / 2;
        let y = (h - 220) / 2;
        let panel = Rect(x, y, 504, 220);
        let lang = self.prefs.lang;
        let version;
        let details;
        let (icon, title, lines) = match &dialog.prompt {
            Prompt::Types => (
                icons::DESKTOP_CHECKMARK,
                "关联格式",
                [
                    "让 zPlayer 出现在视频和音乐播放器列表中。",
                    "添加后，请在 Windows 默认应用中选择 zPlayer。",
                ],
            ),
            Prompt::Remove => (
                icons::LINK_OFF,
                "移除关联？",
                [
                    "zPlayer 将从视频和音乐播放器列表中移除。",
                    "请先在 Windows 中选择其他默认播放器。",
                ],
            ),
            Prompt::Install => {
                version = format!(
                    "zPlayer {}    →    {}",
                    env!("CARGO_PKG_VERSION"),
                    self.updater.version().unwrap_or_default()
                );
                (
                    icons::ARROW_SYNC,
                    "更新已就绪",
                    [
                        version.as_str(),
                        "安装会中断当前播放，完成后自动重启 zPlayer。",
                    ],
                )
            }
            Prompt::Error(reason) => {
                details = wrap(lang.tr(reason));
                (
                    icons::ERROR_CIRCLE,
                    "未能完成操作",
                    [details[0].as_str(), details[1].as_str()],
                )
            }
        };
        let accent = if matches!(dialog.prompt, Prompt::Remove | Prompt::Error(_)) {
            Warning
        } else {
            Accent
        };
        if !self.idle {
            // Keep video visible around the prompt, even at 4K and 8K.
            self.panel(panel.inset(-3), 19, Fixed(0x070E20), 198);
        }
        self.floating(panel, 16);
        self.panel(
            Rect(x + 24, y + 22, 40, 40),
            11,
            self.blend(Surface, accent, 12),
            0,
        );
        self.icon(x + 44, y + 42, accent, icon);
        self.heading(x + 78, y + 42, title);
        // Keep the escape hint and the close glyph one predictable target.
        let close = Rect(x + 392, y + 23, 93, 38);
        self.targets.push((close, Action::Key("cancel")));
        let hot = close.has(self.mouse);
        if hot {
            self.panel(close, 9, Hover, 0);
        }
        self.panel(Rect(x + 399, y + 29, 42, 26), 6, Canvas, 0);
        self.label(x + 420, y + 42, 17, Muted, "Esc");
        self.icon(
            x + 466,
            y + 42,
            if hot { Text } else { Muted },
            icons::DISMISS,
        );
        self.left(
            x + 26,
            y + if lines[1].is_empty() { 105 } else { 91 },
            21,
            Text,
            lines[0],
        );
        if !lines[1].is_empty() {
            self.left(x + 26, y + 121, 20, Muted, lines[1]);
        }
        let footer = self.blend(Surface, Canvas, 70);
        self.panel(Rect(x + 1, y + 151, 502, 68), 15, footer, 0);
        self.panel(Rect(x + 1, y + 151, 502, 18), 0, footer, 0);
        self.panel(Rect(x + 1, y + 150, 502, 1), 0, Edge, 0);
        for (i, &action) in dialog.prompt.actions().iter().enumerate() {
            let (offset, width, label) = match action {
                "review" => (13, 120, "移除关联"),
                "associate" => (206, 152, "添加或修复"),
                "install" => (206, 152, "安装并重启"),
                "unregister" => (206, 152, "确认移除"),
                _ => (
                    368,
                    112,
                    match dialog.prompt {
                        Prompt::Install => "稍后",
                        Prompt::Error(_) => "关闭",
                        _ => "取消",
                    },
                ),
            };
            let r = Rect(x + offset, y + 165, width, 40);
            self.targets.push((r, Action::Key(action)));
            let hot = r.has(self.mouse);
            if dialog.focus == Some(i) {
                let outline = if action == "review" || action == "unregister" {
                    Warning
                } else {
                    Accent
                };
                self.panel(r.inset(-4), 11, outline, 0);
                self.panel(r.inset(-2), 9, footer, 0);
            }
            let fg = match action {
                "review" => {
                    if hot {
                        self.panel(r, 8, Hover, 0);
                        Warning
                    } else {
                        Muted
                    }
                }
                "cancel" => {
                    self.surface(r, 8);
                    if hot {
                        self.panel(r.inset(1), 7, Hover, 0);
                    }
                    Text
                }
                _ => {
                    self.panel(
                        r,
                        8,
                        if hot {
                            self.blend(accent, Text, 12)
                        } else {
                            accent
                        },
                        0,
                    );
                    OnAccent
                }
            };
            if action == "review" {
                self.left(x + 26, y + 185, 21, fg, label);
            } else {
                self.label(r.0 + width / 2, y + 185, 21, fg, label);
            }
        }
        self.dialog = Some(dialog);
    }
}

// Registry paths and OS errors are data, never ASS markup. Keep the error
// message in preference to the path when Windows returns a very long key.
fn wrap(reason: &str) -> [String; 2] {
    let mut lines = [String::new(), String::new()];
    let mut line = 0;
    let mut used = 0;
    let msg = reason
        .rsplit_once(" — ")
        .map_or(reason, |(_, reason)| reason);
    for c in msg.chars() {
        let cost = if c.is_ascii() { 1 } else { 2 };
        if used + cost > 44 {
            if line == 1 {
                lines[1].push('…');
                break;
            }
            line = 1;
            used = 0;
        }
        used += cost;
        lines[line].push(match c {
            '{' => '｛',
            '}' => '｝',
            '\\' => '＼',
            c if c.is_control() => ' ',
            c => c,
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language::*;

    #[test]
    fn confirm_requires_a_deliberate_choice() {
        for prompt in [Prompt::Types, Prompt::Remove, Prompt::Install] {
            let mut d = Dialog {
                prompt,
                focus: None,
            };
            for key in ["enter", "space", "escape"] {
                assert_eq!(d.key(key), Some("cancel"));
            }
            for key in [
                "open",
                "settings",
                "full",
                "double",
                "play",
                "update",
                "defaults",
                "install",
                "unregister",
            ] {
                assert_eq!(d.key(key), None);
            }
            d.key("prev-tab");
            assert_eq!(d.key("enter"), Some("cancel"));
            for &action in d.prompt.actions() {
                d.key("tab");
                assert_eq!(d.key("space"), Some(action));
            }
            d.key("forward");
            d.key("back");
            assert_eq!(d.key("enter"), Some("cancel"));
        }
    }

    #[test]
    fn dialog_replaces_older_targets_and_keeps_controls_on_screen() {
        let mut ui = Ui::default();
        for (w, h) in [(640., 360.), (1080., 1920.), (1280., 720.), (3840., 2160.)] {
            for scale in [1., 1.25, 1.5, 2., 2.5] {
                for lang in [Hans, Hant, English] {
                    ui.prefs.lang = lang;
                    for light in [true, false] {
                        ui.prefs.light = light;
                        ui.size = logical_size(w, h, scale, false);
                        for prompt in [
                            Prompt::Types,
                            Prompt::Remove,
                            Prompt::Install,
                            Prompt::Error("error".into()),
                        ] {
                            let actions = prompt.actions();
                            ui.targets.push((Rect(0, 0, 100, 100), Action::Key("open")));
                            ui.ask(prompt);
                            assert!(ui.targets.is_empty());
                            assert!(!ui.visible);
                            ui.ass.clear();
                            ui.draw_prompt();
                            ui.mouse = (1, 1);
                            assert_eq!(ui.hit(), None);
                            assert_eq!(ui.targets.len(), actions.len() + 1);
                            assert!(ui.ass.contains("Esc"));
                            let close = ui.targets[0].0;
                            for offset in [28, 74] {
                                ui.mouse = (close.0 + offset, close.1 + 19);
                                assert_eq!(ui.hit(), Some(Action::Key("cancel")));
                            }
                            for i in 0..ui.targets.len() {
                                let (Rect(x, y, width, height), a) = ui.targets[i];
                                assert!(
                                    x >= 0
                                        && y >= 0
                                        && x + width <= ui.size.0
                                        && y + height <= ui.size.1
                                );
                                assert!(matches!(a,Action::Key(key) if actions.contains(&key)));
                                ui.mouse = (x + width / 2, y + height / 2);
                                assert_eq!(ui.hit(), Some(a));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn error_detail_cannot_inject_overlay_commands() {
        let lines = wrap(&format!("key — {{\\pos(0,0)}}\n{}", "文".repeat(160)));
        assert!(!lines.join("").contains(['{', '}', '\\', '\n']));
        assert!(lines[1].ends_with('…'));
    }
}
