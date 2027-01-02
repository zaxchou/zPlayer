//! A single delayed hint piggybacks on the player event loop. No hover
//! polling, OS window, or hit target of its own.
use super::*;
use crate::{mpv::Controls, playlist::Edit};
use std::time::Instant;

const DELAY: Duration = Duration::from_millis(500);

#[derive(Default, PartialEq)]
enum Source {
    #[default]
    Off,
    Mouse,
    Focus,
}

#[derive(Default)]
pub(super) struct Hints {
    source: Source,
    target: Option<(Rect, Action<'static>)>,
    due: Option<Instant>,
}

impl Hints {
    pub(super) fn mouse_input(&mut self) -> bool {
        let changed = self.source != Source::Mouse;
        self.source = Source::Mouse;
        changed
    }

    fn ready(&mut self, target: (Rect, Action<'static>), now: Instant) -> bool {
        if self.target != Some(target) {
            self.target = Some(target);
            self.due = Some(now + DELAY);
        }
        if self.due.is_some_and(|at| at > now) {
            return false;
        }
        self.due = None;
        true
    }
}

impl Ui {
    pub(crate) fn hint_deadline(&self) -> Option<Instant> {
        self.tips.due
    }

    pub(crate) fn hint_input(&mut self, key: &str) {
        if key == "move" {
            return;
        }
        self.tips = Hints::default();
        if matches!(key, "tab" | "prev-tab") {
            self.tips.source = Source::Focus;
        }
        if key == "leave" {
            self.mouse = (-1, -1);
        }
    }

    fn hint_label(
        &self,
        r: Rect,
        action: Action<'static>,
        c: &Controls,
    ) -> Option<(&'static str, &'static str)> {
        use Action::{Item, Key};
        // A sheet's X shares the same action as its navigation button.
        if r.2 == 38
            && r.3 == 38
            && (self.settings || self.help || self.confirming() || self.list.open)
            && matches!(
                action,
                Key("settings" | "help" | "playlist" | "cancel" | "gpu-settings")
            )
        {
            return Some(("关闭", "Esc"));
        }
        Some(match action {
            Key("home") if !self.wide_home() || self.prefs.compact => ("主页", ""),
            Key("view-mode") => (
                if self.prefs.full_view {
                    "紧凑模式"
                } else {
                    "完整模式"
                },
                "",
            ),
            Key("help") => ("快捷键", "F1"),
            Key("defaults") => ("关联格式", "F2"),
            Key("keyboard-toolbar") if !self.help => ("按键时隐藏工具栏", "F3"),
            Key("settings") => ("设置", "F4"),
            Key("jump-settings") => ("设置快进快退秒数", "F4"),
            Key("reload-skin") => ("刷新配色", "F6"),
            Key("about-back") => ("返回", "Esc"),
            Key("about") => ("关于与更新", "F12"),
            Key("others" | "clear-playlist") => ("只更改列表，原文件会保留", ""),
            #[cfg(windows)]
            Key("source-auto") => ("GitHub 不可用时尝试 Gitee", ""),
            #[cfg(windows)]
            Key("source-github") => ("只使用 GitHub", ""),
            #[cfg(windows)]
            Key("source-gitee") => ("只使用 Gitee 国内镜像", ""),
            #[cfg(windows)]
            Key("auto-restart") => ("更新就绪后，在首页倒计时 10 秒再重启 zPlayer", ""),
            Key("playlist") => ("播放列表", "L"),
            Key("open") => ("打开文件", "Ctrl + O"),
            Key("append") => ("添加到列表", "Ctrl + L"),
            Key("save-list") => ("保存列表", "Ctrl + Shift + S"),
            Key("locate-current") => ("定位当前项", "Ctrl + Home"),
            Key("addsub") => ("载入字幕", "Ctrl + S"),
            Key("second-sub") => ("第二字幕", "Ctrl + J"),
            Key("sub-box") => ("字幕底色", "Ctrl + B"),
            Key("previous") => ("上一个", "PgUp"),
            Key("next") => ("下一个", "PgDn"),
            Key("play") if !self.idle && !c.paused && !c.ended => ("暂停", "Space"),
            Key("play") => ("播放", "Space"),
            Key("mute") if c.muted => ("取消静音", "M"),
            Key("mute") => ("静音切换", "M"),
            Key("time-mode") if self.remaining => ("显示已播时间", ""),
            Key("time-mode") => ("显示剩余时间", ""),
            Key("back") => ("快退", "←"),
            Key("forward") => ("快进", "→"),
            Key("full") => ("全屏", "F11"),
            Key("speed") => ("调整倍速", "[ / ]"),
            Key("audio") if r.2 < 70 => ("音轨", ""),
            Key("subs") if r.2 < 70 => ("字幕", ""),
            Key("dark") if r.2 < 70 => ("深色", ""),
            Key("light") if r.2 < 70 => ("浅色", ""),
            Item(_, Edit::Earlier) => ("上移", ""),
            Item(_, Edit::Later) => ("下移", ""),
            Item(_, Edit::Remove) => ("从列表移除", ""),
            #[cfg(windows)]
            Key("update") => {
                use crate::update::Phase;
                match self.updater.phase {
                    Phase::Ready => ("重启更新", "F5"),
                    Phase::Checking | Phase::Download(_) | Phase::Verifying => return None,
                    _ => ("检查更新", "F5"),
                }
            }
            _ => return None,
        })
    }

    pub(super) fn paint_hint(&mut self, c: &Controls) {
        if self.tips.source == Source::Off {
            return;
        }
        if self.volume_open
            || self.dragging
            || self.dragged_window
            || c.minimized
            || self.picker_focus.is_some()
        {
            self.tips = Hints::default();
            return;
        }
        let target = self
            .targets
            .iter()
            .rev()
            .copied()
            .find(|(r, a)| match self.tips.source {
                Source::Focus => matches!(a, Action::Key(k) if Some(*k)==self.setting_focus),
                Source::Mouse => r.has(self.mouse),
                Source::Off => false,
            });
        let Some(((r, a), (label, key))) =
            target.and_then(|pair| self.hint_label(pair.0, pair.1, c).map(|l| (pair, l)))
        else {
            self.tips.target = None;
            self.tips.due = None;
            return;
        };
        if !self.tips.ready((r, a), Instant::now()) {
            return;
        }
        let label = self.prefs.lang.tr(label);
        let extra = match a {
            Action::Key("back" | "forward") => Some(format!("{label}  {} s", self.prefs.jump)),
            Action::Key("mute") if !c.muted => Some(format!("{label}  ·  {:.0}%", c.volume)),
            _ => None,
        };
        let label = extra.as_deref().unwrap_or(label);
        let kw = if key.is_empty() {
            0
        } else {
            self.text_width(17, key) + 16
        };
        // Explanations can be longer than the invoking panel. Keep them
        // local to the control even at 130% in a narrow window.
        let natural = self.text_width(19, label) + kw + 32;
        if key.is_empty()
            && natural > 440
            && let Some((a, b)) = balanced_lines(label)
        {
            let width = (self.text_width(19, a).max(self.text_width(19, b)) + 32)
                .min(510)
                .min(self.size.0 - 24);
            let size = self.group_size(19, [(a, width - 32), (b, width - 32)]);
            let line = self.prefs.font_size.adjust(size);
            let tip = self.hint_bounds(r, width, 2 * line + 16);
            self.floating(tip, 8);
            let y = tip.1 + 8 + line / 2;
            self.left_content(tip.0 + 16, y, size, Text, a);
            self.left_content(tip.0 + 16, y + line, size, Text, b);
            return;
        }
        let width = natural.max(64).min(self.size.0 - 24);
        let height = self.prefs.font_size.adjust(19) + 16;
        let tip = self.hint_bounds(r, width, height);
        self.floating(tip, 8);
        let cy = tip.1 + height / 2;
        self.fit_label(
            tip.0 + (width - kw) / 2,
            cy,
            19,
            Text,
            label,
            width - kw - 20,
        );
        if !key.is_empty() {
            self.fit_label(tip.0 + width - kw / 2 - 5, cy, 17, Muted, key, kw - 8);
        }
    }

    fn hint_bounds(&self, r: Rect, w: i32, h: i32) -> Rect {
        let (width, height) = self.size;
        // An intermediate resize can be narrower than the wrapped hint.
        let w = w.min((width - 16).max(1));
        let h = h.min((height - 16).max(1));
        let x = (r.0 + (r.2 - w) / 2).clamp(8, (width - w - 8).max(8));
        // Keep the clock, seek bar and the hovered control visible.
        let top = if self.visible && !self.idle && r.1 >= height - 80 {
            height - if self.prefs.compact { 96 } else { 116 }
        } else {
            r.1
        };
        let above = top - h - 4;
        let below = r.1 + r.3 + 4;
        let y = if (r.3 > 100 || above < 8) && below + h <= height - 8 {
            below
        } else {
            above
        };
        Rect(x, y.clamp(8, (height - h - 8).max(8)), w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_hints_stay_on_screen_through_narrow_resizes() {
        for size in [(320, 180), (480, 272), (520, 272), (760, 416)] {
            let ui = Ui {
                size,
                ..Default::default()
            };
            for r in [Rect(0, 0, 40, 40), Rect(size.0 - 40, size.1 - 40, 40, 40)] {
                let Rect(x, y, w, h) = ui.hint_bounds(r, 510, 72);
                assert!(x >= 8 && y >= 8 && x + w <= size.0 - 8 && y + h <= size.1 - 8);
            }
        }
    }

    #[test]
    fn hovering_schedules_one_deadline_and_moving_to_another_restarts_it() {
        let now = Instant::now();
        let mut tips = Hints::default();
        let a = (Rect(10, 10, 40, 40), Action::Key("settings"));
        let b = (Rect(10, 60, 40, 40), Action::Key("about"));
        assert!(!tips.ready(a, now));
        assert!(!tips.ready(a, now + DELAY - Duration::from_millis(1)));
        assert_eq!(tips.due, Some(now + DELAY));
        assert!(!tips.ready(b, now + DELAY));
        assert!(tips.ready(b, now + DELAY * 2));
        assert!(tips.ready(b, now + DELAY * 3));
        assert!(tips.due.is_none());
    }

    #[test]
    fn hints_are_transient_and_do_not_capture_clicks() {
        for size in [(660, 464), (1100, 680)] {
            for compact in [false, true] {
                let mut ui = Ui {
                    idle: true,
                    size,
                    ..Default::default()
                };
                ui.prefs.compact = compact;
                ui.home();
                let &(r, action) = ui
                    .targets
                    .iter()
                    .find(|(_, a)| *a == Action::Key("settings"))
                    .unwrap();
                ui.mouse = (r.0 + 10, r.1 + 10);
                let c = Controls::default();
                let initial = ui.ass.len();
                ui.tips.mouse_input();
                ui.paint_hint(&c);
                assert_eq!(ui.ass.len(), initial);
                assert!(ui.hint_deadline().is_some());
                ui.tips.due = Some(Instant::now());
                ui.paint_hint(&c);
                assert!(ui.ass[initial..].contains("F4"));
                assert!(ui.hint_deadline().is_none());
                assert_eq!(ui.hit(), Some(action));
                if ui.wide_home() {
                    assert!(ui.hint_bounds(r, 160, 40).1 >= r.1 + r.3);
                }
                ui.hint_input("leave");
                assert!(ui.tips.target.is_none());
                ui.targets.clear();
                ui.ass.clear();
                ui.settings = true;
                ui.navigate("more-settings");
                ui.preferences();
                assert!(!ui.ass.contains("}F6"));
                ui.setting_focus = Some("reload-skin");
                ui.hint_input("tab");
                ui.paint_hint(&c);
                assert!(ui.hint_deadline().is_some());
                ui.hint_input("enter");
                assert!(ui.hint_deadline().is_none());
            }
        }
    }

    #[test]
    fn transport_hints_describe_the_next_action_and_clear_the_timeline() {
        let mut ui = Ui {
            size: (660, 360),
            visible: true,
            ..Default::default()
        };
        let mut c = Controls::default();
        let play = Rect(36, 285, 46, 46);
        assert_eq!(
            ui.hint_label(play, Action::Key("play"), &c),
            Some(("暂停", "Space"))
        );
        c.paused = true;
        assert_eq!(
            ui.hint_label(play, Action::Key("play"), &c),
            Some(("播放", "Space"))
        );
        for dense in [true, false] {
            ui.prefs.compact = dense;
            let layout = Layout::with_density(ui.size, dense);
            for r in layout.tools {
                let tip = ui.hint_bounds(r, 180, 42);
                assert!(tip.0 >= 8 && tip.0 + tip.2 <= 652);
                assert!(tip.1 + tip.3 < layout.bar.1);
            }
        }
    }
}
