//! Playlist sheet. All row hit areas use the same logical coordinates as ASS.
use super::*;
use crate::playlist::Edit;

const PLAYING: &str = "m 0 7 l 3 7 3 18 0 18 m 6 1 l 9 1 9 18 6 18 m 12 5 l 15 5 15 18 12 18";

impl Ui {
    pub(super) fn queue(&mut self, m: &Mpv) {
        let (w, h) = self.size;
        let height = if self.idle { h - 128 } else { h - 40 };
        let page = ((height - 126) / 47).clamp(4, 12);
        let height = 126 + page * 47;
        let x = if self.idle {
            self.page_center() - 308
        } else {
            w - 636
        };
        let y = (h - height) / 2 + if self.idle { 18 } else { 0 };
        let sheet = Rect(x, y, 616, height);
        self.floating(sheet, 16);
        self.targets.push((sheet, Action::Key("close")));
        self.list.refresh(m, page as usize);
        let n = self.list.count;
        let current = self.list.current;
        self.icon(x + 34, y + 32, Accent, icons::TEXT_BULLET_LIST_LTR);
        self.left(x + 60, y + 32, 25, Text, "播放列表");
        let label = if let Some(i) = current {
            format!("{} / {n}", i + 1)
        } else {
            n.to_string()
        };
        self.panel(Rect(x + 150, y + 18, 104, 28), 14, Canvas, 0);
        self.label(x + 202, y + 32, 18, Muted, &label);
        if n > 0 {
            self.button(
                Rect(x + 286, y + 12, 117, 40),
                "保存列表",
                Action::Key("save-list"),
                false,
            );
        }
        let add = Rect(x + 411, y + 12, 96, 40);
        self.targets.push((add, Action::Key("append")));
        self.panel(
            add,
            8,
            if add.has(self.mouse) {
                self.blend(Accent, Text, 15)
            } else {
                Accent
            },
            0,
        );
        self.icon(x + 434, y + 32, OnAccent, icons::ADD);
        self.label(x + 472, y + 32, 22, OnAccent, "添加");
        self.button(
            Rect(x + 514, y + 12, 94, 40),
            "关闭  L",
            Action::Key("playlist"),
            false,
        );
        self.panel(Rect(x + 16, y + 61, 584, 1), 0, Edge, 0);
        if n == 0 {
            let mid = y + height / 2;
            self.panel(Rect(x + 282, mid - 65, 52, 52), 16, Selected, 0);
            self.icon(x + 308, mid - 39, Accent, icons::VIDEO_CLIP_MULTIPLE);
            self.label(x + 308, mid + 16, 26, Text, "列表为空");
            self.label(x + 308, mid + 50, 21, Muted, "拖入文件或点击添加");
        }
        // Borrow cached titles separately from the mutable painter.
        let names = std::mem::take(&mut self.list.names);
        for (row, name) in names.iter().enumerate() {
            let i = self.list.first + row;
            let playing = current == Some(i);
            let top = y + 66 + row as i32 * 47;
            let rect = Rect(x + 12, top, 586, 43);
            if playing || rect.has(self.mouse) {
                self.panel(rect, 8, if playing { Selected } else { Hover }, 0);
            }
            if playing {
                self.panel(Rect(rect.0, top + 10, 4, 23), 2, Accent, 0);
                self.path(x + 31, top + 12, Accent, 0, PLAYING);
            } else {
                self.label(x + 38, top + 21, 18, Muted, &format!("{:02}", i + 1));
            }

            self.left(
                x + 66,
                top + 21,
                21,
                if playing { Accent } else { Text },
                name,
            );
            self.targets
                .push((Rect(x + 12, top, 466, 43), Action::Item(i, Edit::Play)));
            for (j, (op, icon, visible)) in [
                (Edit::Earlier, icons::CHEVRON_UP, i > 0),
                (Edit::Later, icons::CHEVRON_DOWN, i + 1 < n),
                (Edit::Remove, icons::DISMISS, !playing),
            ]
            .into_iter()
            .enumerate()
            {
                if !visible {
                    continue;
                }
                let r = Rect(x + 481 + j as i32 * 39, top + 4, 36, 35);
                self.targets.push((r, Action::Item(i, op)));
                if !rect.has(self.mouse) {
                    continue;
                }
                let over = r.has(self.mouse);
                if over {
                    self.panel(r, 7, Surface, 0);
                }
                self.icon(r.0 + 18, top + 21, if over { Accent } else { Muted }, icon);
            }
        }
        self.list.names = names;
        if n > page as usize {
            let track = page * 47 - 4;
            let thumb = (track * page / (n as i32)).max(16);
            let offset = (track - thumb) * self.list.first as i32 / (n as i32 - page);
            self.panel(Rect(x + 604, y + 66, 4, track), 2, Edge, 0);
            self.panel(Rect(x + 604, y + 66 + offset, 4, thumb), 2, Muted, 0);
        }
        let bottom = y + height - 52;
        self.panel(Rect(x + 16, bottom - 8, 584, 1), 0, Edge, 0);
        for (left, width, title, key, enabled) in [
            (12, 108, "上一个", "previous", n > 1),
            (121, 94, "下一个", "next", n > 1),
            (220, 96, "打乱", "shuffle", n > 1),
            (321, 125, "列表循环", "loop-all", true),
            (450, 154, "清除其他", "others", n > 1),
        ] {
            let r = Rect(x + left, bottom, width, 40);
            if enabled {
                self.button(
                    r,
                    title,
                    Action::Key(key),
                    key == "loop-all" && self.list.looping,
                );
            } else {
                self.label(r.0 + width / 2, bottom + 20, 22, Muted, title);
            }
        }
    }
}
