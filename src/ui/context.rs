use super::*;
impl Ui {
    pub(super) fn context(&mut self) {
        let capture = self.menu == Menu::Capture;
        let rows: &[(&str, &str)] = if capture {
            &[
                ("保存画面", "snapshot"),
                ("复制画面", "copy-frame"),
                ("保存含字幕画面", "snapshot-sub"),
                (
                    if self.prefs.jpeg {
                        "JPG ⇄ PNG"
                    } else {
                        "PNG ⇄ JPG"
                    },
                    "capture-format",
                ),
                ("打开截图目录", "capture-folder"),
                ("更改保存位置", "capture-choose"),
            ]
        } else {
            &[
                ("播放 / 暂停", "play"),
                ("调整倍速", "speed"),
                ("截图", "capture-menu"),
                ("字幕", "subs"),
                ("播放列表", "playlist"),
                ("快捷键", "help"),
                ("设置", "settings"),
            ]
        };
        let width = 330;
        let count = rows.len() as i32;
        let dy = ((self.size.1 - 150) / count).clamp(30, if self.prefs.compact { 35 } else { 42 });
        let height = dy * count + 16;
        let x = self.anchor.0.clamp(8, self.size.0 - width - 8);
        let y = self.anchor.1.clamp(8, (self.size.1 - height - 126).max(8));
        let panel = Rect(x, y, width, height);
        self.floating(panel, 13);
        self.targets.push((panel, Action::Key("close")));
        let size = self.group_size(21, rows.iter().map(|(t, _)| (*t, width - 64)));
        for (i, &(name, key)) in rows.iter().enumerate() {
            let r = Rect(x + 8, y + 8 + i as i32 * dy, width - 16, dy);
            if r.has(self.mouse) {
                self.panel(r, 8, Hover, 0)
            }
            self.targets.push((r, Action::Key(key)));
            self.left(x + 20, r.1 + dy / 2, size, Text, name);
            if matches!(key, "capture-menu" | "speed" | "subs") {
                self.icon(x + width - 26, r.1 + dy / 2, Muted, icons::CHEVRON_RIGHT);
            }
        }
    }
}
#[test]
fn menus_fit_each_corner() {
    for menu in [Menu::Context, Menu::Capture] {
        for anchor in [(0, 0), (660, 360)] {
            let mut ui = Ui {
                menu,
                anchor,
                size: (660, 360),
                ..Default::default()
            };
            ui.context();
            assert_eq!(ui.targets.len(), if menu == Menu::Context { 8 } else { 7 });
            for (r, _) in ui.targets {
                assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= 660 && r.1 + r.3 <= 360);
            }
        }
    }
}
