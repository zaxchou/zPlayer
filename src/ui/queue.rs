//! Playlist sheet. All row hit areas use the same logical coordinates as ASS.
use super::*;
use crate::playlist::Edit;

const PLAYING: &str = "m 0 7 l 3 7 3 18 0 18 m 6 1 l 9 1 9 18 6 18 m 12 5 l 15 5 15 18 12 18";

// Use the already sanitized row, without rescanning the original path.
pub(super) fn row_title(title: &str, budget: usize) -> std::borrow::Cow<'_, str> {
    let mut units = 0;
    let mut prefix = 0;
    for (i, c) in title.char_indices() {
        units += if (c.is_ascii_lowercase() && !matches!(c, 'm' | 'w')) || c.is_ascii_digit() {
            1
        } else {
            2
        };
        // Reserve the ellipsis and up to five wide trailing characters.
        if units + 12 <= budget {
            prefix = i + c.len_utf8();
        }
        if units > budget {
            let tail = title.char_indices().rev().nth(4).unwrap().0;
            let suffix = title[tail..].rsplit('…').next().unwrap_or_default();
            return format!("{}…{suffix}", &title[..prefix]).into();
        }
    }
    title.into()
}

impl Ui {
    fn row_pitch(&self) -> i32 {
        if self.idle && !self.prefs.compact {
            let space = self.page_available(118) - 126;
            if space < 224 {
                // A one-row queue is still usable at minimum window height.
                return (space / (space / 44).clamp(1, 4)).clamp(32, 56);
            }
        }
        if self.prefs.compact {
            if self.idle && self.page_available(118) < 166 {
                return (self.page_available(118) - 126).clamp(32, 36);
            }
            if self.prefs.font_size == crate::settings::FontSize::Large {
                40
            } else {
                36
            }
        } else if self.idle {
            56
        } else {
            // Keep four reachable rows above the footer on the shortest videos.
            ((self.size.1 - 152) / 4).clamp(52, 56)
        }
    }

    fn page_rows(&self) -> i32 {
        // Reserve room below the floating list for subtitles when possible.
        if self.idle {
            return ((self.page_available(118) - 126) / self.row_pitch()).clamp(1, 16);
        }
        ((self.page_available(118) - 126) / self.row_pitch()).clamp(4, 16)
    }

    pub(super) fn queue(&mut self, m: &Mpv) {
        let page = self.page_rows();
        self.list.refresh(m, page as usize);
        self.queue_sheet(page, m.controls.paused || m.controls.ended);
    }

    fn queue_sheet(&mut self, page: i32, paused: bool) {
        let n = self.list.count;
        // Keep space for the empty illustration and the idle drop area,
        // but never put empty rows over a playing video's subtitles.
        let rows = if self.idle || n == 0 {
            page
        } else {
            n.min(page as usize) as i32
        };
        let pitch = self.row_pitch();
        let height = 126 + rows * pitch;
        let width = self.page_width();
        let x = if self.idle {
            self.page_center() - width / 2
        } else {
            self.size.0 - width - 20
        };
        let right = x + width;
        let mid_x = x + width / 2;
        let y = if self.idle { self.page_top(height) } else { 20 };
        let sheet = Rect(x, y, width, height);
        self.sheet_header(
            sheet,
            icons::VIDEO_CLIP_MULTIPLE,
            if self.wide_home() {
                "媒体文件"
            } else {
                "播放列表"
            },
            "playlist",
        );

        let current = self.list.current;
        let save_width = if width < 610 { 84 } else { 117 };
        // On the shortest header, keep the index readable and the save
        // action explicit. The + button still has its tooltip and shortcut.
        let small = width < 552 && n > 0;
        let add_width = if small { 40 } else { 96 };
        let save_x = right - 90 - add_width - save_width;
        if n > 0 {
            let count_width = (save_x - x - 176).clamp(28, 132);
            let label = match current {
                Some(i) if count_width < 105 => format!("{}/{n}", i + 1),
                Some(i) => format!("{} / {n}", i + 1),
                None => n.to_string(),
            };
            let count = Rect(x + 168, y + 11, count_width, 34);
            let hot = current.is_some() && count.has(self.mouse);
            if current.is_some() {
                self.targets.push((count, Action::Key("locate-current")));
            }
            self.panel(count, 9, if hot { Selected } else { Canvas }, 0);
            self.fit_label(
                count.0 + count.2 / 2,
                y + 28,
                18,
                if hot { Accent } else { Muted },
                &label,
                count.2 - 8,
            );
        }
        let header_size = self.group_size(22, [("保存列表", save_width - 12), ("添加", 62)]);
        if n > 0 {
            self.button(
                Rect(save_x, y + 10, save_width, 36),
                "保存列表",
                Action::Key("save-list"),
                header_size,
            );
        }
        let add = Rect(right - 78 - add_width, y + 10, add_width, 36);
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
        if small {
            self.icon(add.0 + add_width / 2, y + 28, OnAccent, icons::ADD);
        } else {
            self.icon(right - 151, y + 28, OnAccent, icons::ADD);
            self.label(right - 113, y + 28, header_size, OnAccent, "添加");
        }
        if n == 0 {
            self.reset_scroll();
            if height < 268 {
                let mid = y + (height + 56) / 2;
                self.icon(mid_x, mid - 30, Accent, icons::VIDEO_CLIP_MULTIPLE);
                self.fit_label(mid_x, mid + 1, 23, Text, "列表为空", width - 40);
                self.fit_label(mid_x, mid + 30, 19, Muted, "拖入文件或点击添加", width - 40);
                return;
            }
            let mid = y + (height + 56) / 2;
            self.film_frame(mid_x, mid - 36, Folder);
            self.label(mid_x, mid + 44, 26, Text, "列表为空");
            self.label(mid_x, mid + 76, 21, Muted, "拖入文件或点击添加");
            return;
        }
        // Borrow cached titles separately from the mutable painter.
        let names = std::mem::take(&mut self.list.names);
        for (row, name) in names.iter().enumerate() {
            let i = self.list.first + row;
            let selected = current == Some(i);
            let playing = selected && !self.idle;
            let top = y + 66 + row as i32 * pitch;
            let cy = top + (pitch - 4) / 2;
            let rect = Rect(x + 12, top, width - 30, pitch - 4);
            // Register the whole row, including gaps between edit buttons,
            // so hover only invalidates when crossing an actual boundary.
            self.targets.push((rect, Action::Key("close")));
            if selected || rect.has(self.mouse) {
                self.panel(rect, 8, if selected { Selected } else { Hover }, 0);
            }
            if selected {
                self.panel(Rect(rect.0, cy - 11, 4, 23), 2, Accent, 0);
                if playing && paused {
                    self.icon(x + 38, cy, Accent, icons::PAUSE);
                } else if playing {
                    self.path(x + 31, cy - 9, Accent, 0, PLAYING);
                } else {
                    self.icon(x + 38, cy, Accent, icons::PLAY);
                }
            } else {
                self.label(x + 38, cy, 18, Muted, &format!("{:02}", i + 1));
            }

            // Use the cached name. The format column gives way to the row
            // controls on hover, without moving the title or querying mpv.
            let format = name.rsplit_once('.').filter(|(base, ext)| {
                !base.is_empty()
                    && (1..=5).contains(&ext.len())
                    && ext.bytes().all(|c| c.is_ascii_alphanumeric())
            });
            let title = if let Some((stem, ext)) = format {
                if !rect.has(self.mouse) {
                    self.panel(
                        Rect(right - 99, cy - 12, 66, 25),
                        7,
                        if selected { Surface } else { Canvas },
                        0,
                    );
                    self.label(
                        right - 66,
                        cy,
                        17,
                        if selected { Accent } else { Muted },
                        &ext.to_ascii_uppercase(),
                    );
                }
                stem
            } else {
                name
            };
            let can_queue = !self.idle && current.is_some_and(|index| i != index && i != index + 1);
            // Reserve the same width before hover so the episode suffix
            // stays put when the badge gives way to row controls.
            let available = width - 66 - if can_queue { 250 } else { 147 };
            let title = row_title(
                title,
                (available / (self.prefs.font_size.adjust(21) / 2 + 1)).max(14) as usize,
            );
            self.left_content(x + 66, cy, 21, if selected { Accent } else { Text }, &title);
            self.targets.push((
                Rect(
                    x + 12,
                    top,
                    width - if can_queue { 254 } else { 150 },
                    pitch - 4,
                ),
                Action::Item(i, Edit::Play),
            ));
            let hit = (pitch - 4).min(35);
            if can_queue {
                let r = Rect(right - 238, cy - hit / 2, 100, hit);
                self.targets.push((r, Action::Item(i, Edit::PlayNext)));
                if rect.has(self.mouse) {
                    let hot = r.has(self.mouse);
                    self.panel(r, 8, if hot { Accent } else { Surface }, 0);
                    self.fit_label(
                        r.0 + 50,
                        cy,
                        18,
                        if hot { OnAccent } else { Accent },
                        "接着播放",
                        92,
                    );
                }
            }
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
                let r = Rect(right - 135 + j as i32 * 39, cy - hit / 2, 36, hit);
                self.targets.push((r, Action::Item(i, op)));
                if !rect.has(self.mouse) {
                    continue;
                }
                let over = r.has(self.mouse);
                if over {
                    self.panel(r, 7, Surface, 0);
                }
                self.icon(r.0 + 18, cy, if over { Accent } else { Muted }, icon);
            }
        }
        self.list.names = names;
        if n > page as usize {
            let track = page * pitch - 4;
            self.queue_scrollbar(Rect(right - 18, y + 66, 16, track), page as usize, n);
        } else {
            self.reset_scroll();
        }
        let bottom = y + height - 52;
        self.panel(Rect(x + 26, bottom - 8, width - 52, 1), 0, Edge, 0);
        let footer_size = self.group_size(
            21,
            [
                ("播放", 74),
                ("上一个", 88),
                ("下一个", 87),
                ("仅保留当前项", 134),
                ("打乱", 84),
                ("列表循环", 72),
            ],
        );
        if self.idle {
            // A restored playlist has a pending item, not an active mpv track.
            // Share Space's handler and never offer actions requiring playback.
            let r = Rect(x + 26, bottom + 2, 132, 36);
            self.targets.push((r, Action::Key("play")));
            self.panel(r, 8, if r.has(self.mouse) { Hover } else { Selected }, 0);
            self.icon(r.0 + 32, bottom + 20, Accent, icons::PLAY);
            self.label(r.0 + 84, bottom + 20, footer_size, Accent, "播放");
        } else if n > 1 {
            self.panel(Rect(x + 18, bottom, 200, 40), 9, Canvas, 0);
            self.panel(Rect(x + 118, bottom + 10, 1, 20), 0, Edge, 0);
            self.button(
                Rect(x + 18, bottom, 100, 40),
                "上一个",
                Action::Key("previous"),
                footer_size,
            );
            self.button(
                Rect(x + 119, bottom, 99, 40),
                "下一个",
                Action::Key("next"),
                footer_size,
            );
            self.button(
                Rect(right - 160, bottom, 146, 40),
                "仅保留当前项",
                Action::Key("others"),
                footer_size,
            );
        }
        let end = right - if self.idle || n == 1 { 18 } else { 164 };
        if n > 1 {
            self.button(
                Rect(end - 230, bottom, 96, 40),
                "打乱",
                Action::Key("shuffle"),
                footer_size,
            );
        }
        let toggle = Rect(end - 134, bottom, 134, 40);
        self.targets.push((toggle, Action::Key("loop-all")));
        if toggle.has(self.mouse) {
            self.panel(toggle, 8, Hover, 0);
        }
        self.label(end - 90, bottom + 20, footer_size, Text, "列表循环");
        self.switch(end - 8, bottom + 20, self.list.looping);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_queue_keeps_index_visible_on_hover() {
        for width in [520, 588, 596, 660, 820] {
            let mut ui = Ui {
                idle: true,
                size: (width, 440),
                ..Default::default()
            };
            ui.list.count = 512;
            ui.list.current = Some(493);
            ui.list.names = vec!["clip.mp4".into(); 4];
            ui.queue_sheet(4, false);
            let rect = |key| {
                ui.targets
                    .iter()
                    .find(|(_, a)| *a == Action::Key(key))
                    .unwrap()
                    .0
            };
            let (index, save, add) = (rect("locate-current"), rect("save-list"), rect("append"));
            assert!(index.2 >= 86 && index.0 + index.2 < save.0 && save.0 + save.2 < add.0);
            ui.mouse = (index.0 + 1, index.1 + 1);
            ui.ass.clear();
            ui.queue_sheet(4, false);
            assert!(ui.ass.contains("494") && ui.ass.contains("512"));
        }
    }

    #[test]
    fn episode_and_literal_filename_survive_hover_in_english() {
        let mut ui = Ui {
            size: (1100, 680),
            ..Default::default()
        };
        ui.prefs.lang = crate::settings::Language::English;
        ui.list.names = vec![
            "设置.mp4".into(),
            "这是非常非常非常非常非常长的标题…第09集.mkv".into(),
        ];
        ui.list.count = 2;
        ui.list.current = Some(1);
        for mouse in [(0, 0), (630, 144)] {
            ui.mouse = mouse;
            ui.ass.clear();
            ui.targets.clear();
            ui.queue_sheet(4, false);
            assert!(ui.ass.contains("设置"));
            assert!(ui.ass.contains("…第09集"));
            assert!(!ui.ass.contains("……"));
        }
    }

    #[test]
    fn resizing_a_queue_preserves_navigation_and_reachable_controls() {
        for w in [520, 610, 760, 800, 960, 1210] {
            for h in [272, 300, 345, 416, 440, 564, 590, 710, 1200] {
                for compact in [false, true] {
                    let mut ui = Ui {
                        idle: true,
                        size: (w, h),
                        ..Default::default()
                    };
                    ui.prefs.compact = compact;
                    ui.prefs.full_view = true;
                    ui.list.open = true;
                    ui.list.count = 200;
                    let page = ui.page_rows();
                    assert!(page > 0);
                    ui.list.names = vec!["Episode.mp4".into(); page as usize];
                    ui.home();
                    let start = ui.targets.len();
                    ui.queue_sheet(page, false);
                    let mut plays = 0;
                    for (r, action) in &ui.targets[start..] {
                        assert!(
                            r.0 >= ui.sidebar()
                                && r.0 + r.2 <= w
                                && r.1 >= ui.page_top(0)
                                && r.1 + r.3 <= h - 36,
                            "{w}×{h} {action:?} {r:?}"
                        );
                        if matches!(action, Action::Item(_, Edit::Play)) {
                            plays += 1;
                        }
                    }
                    assert_eq!(plays, page);
                }
            }
        }
    }

    #[test]
    fn density_changes_visible_capacity_at_the_same_window_size() {
        let mut ui = Ui {
            idle: true,
            size: (1100, 680),
            ..Default::default()
        };
        assert_eq!(
            (ui.page_width(), ui.row_pitch(), ui.page_rows()),
            (1056, 56, 7)
        );
        ui.prefs.compact = true;
        assert_eq!(
            (ui.page_width(), ui.row_pitch(), ui.page_rows()),
            (1056, 36, 12)
        );
        ui.prefs.font_size = crate::settings::FontSize::Large;
        assert_eq!((ui.row_pitch(), ui.page_rows()), (40, 10));
    }

    #[test]
    fn short_video_queues_fit_the_visible_rows_and_reflect_pause() {
        for (compact, pitch) in [(false, 52), (true, 36)] {
            for n in 1..=4 {
                let mut ui = Ui {
                    size: (660, 360),
                    ..Default::default()
                };
                ui.prefs.compact = compact;
                ui.list.count = n;
                ui.list.current = Some(0);
                ui.list.names = vec!["Track.flac".into(); n];
                ui.queue_sheet(4, true);
                assert!(ui.ass.contains(icons::PAUSE));
                let bottom = 20 + 126 + pitch * n as i32;
                let toggle = ui
                    .targets
                    .iter()
                    .find(|(_, a)| *a == Action::Key("loop-all"))
                    .unwrap()
                    .0;
                assert_eq!(toggle.1 + 52, bottom);
                assert!(toggle.1 > 20 + 66 + pitch * n as i32 - 4);
                assert!(ui.targets.iter().all(|(r, _)| r.1 + r.3 <= bottom));
            }
        }
    }

    #[test]
    fn restored_queue_has_play_without_inactive_transport_or_clear() {
        for idle in [true, false] {
            for size in [(660, 464), (870, 520), (1100, 680), (1920, 1080)] {
                let mut ui = Ui {
                    size,
                    idle,
                    ..Default::default()
                };
                ui.list.open = true;
                ui.list.names = vec!["One.mp4".into(), "Two.flac".into()];
                ui.list.count = 2;
                ui.list.current = Some(1);
                ui.queue_sheet(4, false);
                for key in ["play", "previous", "next", "others", "shuffle", "loop-all"] {
                    let target = ui.targets.iter().find(|(_, a)| *a == Action::Key(key));
                    let enabled = match key {
                        "play" => idle,
                        "shuffle" | "loop-all" => true,
                        _ => !idle,
                    };
                    assert_eq!(target.is_some(), enabled, "{key}");
                    if let Some(&(Rect(x, y, w, h), action)) = target {
                        ui.mouse = (x + w / 2, y + h / 2);
                        assert_eq!(ui.hit(), Some(action));
                    }
                }
                let queued = ui
                    .targets
                    .iter()
                    .find(|(_, a)| *a == Action::Item(0, Edit::PlayNext));
                assert_eq!(queued.is_some(), !idle);
                if let Some(&(Rect(x, y, w, h), action)) = queued {
                    ui.mouse = (x + w / 2, y + h / 2);
                    assert_eq!(ui.hit(), Some(action));
                }
                let &(Rect(x, y, _, _), _) = ui
                    .targets
                    .iter()
                    .find(|(_, a)| *a == Action::Item(1, Edit::Play))
                    .unwrap();
                ui.mouse = (x + 25, y + 15);
                assert!(!ui.hover_changed((x + 30, y + 19)));
                assert!(ui.hover_changed((x + 25, y - 30)));
                assert!(ui.ass.contains("FLAC"));
            }
        }
    }
}
