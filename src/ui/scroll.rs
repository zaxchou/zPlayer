//! Scroll the open page, leaving navigation, footer and video controls stationary.
use super::*;

type PageId = (bool, Option<about::Page>, u8, &'static str, Option<usize>);

#[derive(Default)]
pub(super) struct Scroll {
    page: Option<PageId>,
    pub(super) offset: i32,
    pub(super) drawing: bool,
    max: i32,
    track: Option<(Rect, Rect)>,
    grab: Option<i32>,
    clip: String,
}

impl Ui {
    pub(crate) fn scrolling(&self) -> bool {
        self.scroll.grab.is_some()
    }

    pub(super) fn queue_scrollbar(&mut self, track: Rect, page: usize, count: usize) {
        if self.scroll.page.is_some() {
            self.reset_scroll();
        }
        let h = ((track.3 as usize * page / count) as i32).max(16);
        let offset = ((track.3 - h) as usize * self.list.first / (count - page)) as i32;
        let thumb = Rect(track.0, track.1 + offset, track.2, h);
        self.scroll.max = (count - page) as i32;
        self.scroll.track = Some((track, thumb));
        self.panel(Rect(track.0 + 6, track.1, 4, track.3), 2, Edge, 0);
        let hot = self.scrolling() || track.has(self.mouse);
        self.panel(
            Rect(track.0 + 5, thumb.1, 6, h),
            3,
            if hot { Accent } else { Muted },
            0,
        );
        self.targets.push((track, Action::Key("close")));
    }

    pub(crate) fn scroll_input(&mut self, m: &Mpv, key: &str) -> bool {
        let queue = self.list.open;
        if self.confirming()
            || !(queue
                || self.notes_open()
                || self.idle && (self.help || self.settings || self.about_open()))
        {
            return false;
        }
        if !queue && matches!(key, "wheel-down" | "wheel-up" | "page-up" | "page-down") {
            let step = if key.starts_with("page") {
                self.scroll
                    .track
                    .map_or(self.size.1 - 180, |(track, _)| track.3 - 40)
                    .max(48)
            } else {
                68
            };
            let d = if key.ends_with("down") { step } else { -step };
            self.scroll.offset = (self.scroll.offset + d).clamp(0, self.scroll.max);
            self.setting_focus = None;
            return true;
        }
        let Some((track, thumb)) = self.scroll.track else {
            return false;
        };
        if key == "press" {
            self.pointer(m);
            if track.has(self.mouse) {
                self.scroll.grab = Some(if thumb.has(self.mouse) {
                    self.mouse.1 - thumb.1
                } else {
                    thumb.3 / 2
                });
            }
        }
        if let Some(grab) = self.scroll.grab {
            if matches!(key, "press" | "move" | "click") {
                self.pointer(m);
                let travel = (track.3 - thumb.3).max(1);
                let y = (self.mouse.1 - track.1 - grab).clamp(0, travel);
                let offset = (i64::from(y) * i64::from(self.scroll.max) / i64::from(travel)) as i32;
                if queue {
                    self.list.first = offset as usize;
                } else {
                    self.scroll.offset = offset;
                }
                self.setting_focus = None;
                if key == "click" {
                    self.scroll.grab = None;
                }
                return true;
            }
            self.scroll.grab = None;
        }
        false
    }

    fn paint_page(&mut self) {
        if let Some(page) = self.about {
            self.draw_about(page);
        } else {
            if self.settings {
                self.preferences()
            } else {
                self.shortcuts()
            }
            self.setting_ring();
        }
    }

    pub(super) fn reset_scroll(&mut self) {
        self.scroll.page = None;
        self.scroll.track = None;
        self.scroll.grab = None;
        self.scroll.max = 0;
        self.scroll.offset = 0;
    }

    pub(super) fn draw_page(&mut self) {
        if self.notes_open() {
            self.paint_page();
            return;
        }
        if !self.idle {
            self.reset_scroll();
            self.paint_page();
            return;
        }
        if self.picker_focus.is_some() {
            self.scroll.grab = None;
        }
        self.draw_viewport();
        // The picker can use the entire client area. Only the settings
        // behind it should be clipped to the scrolling content.
        if self.picker_focus.is_some()
            && let Some(&(button, _)) = self.targets.iter().find(|(_, a)| {
                *a == Action::Key(if self.font_picker() {
                    "font-size"
                } else {
                    "language"
                })
            })
        {
            self.picker_dropdown(button);
        }
    }

    fn draw_viewport(&mut self) {
        let page = (
            self.settings,
            self.about,
            self.key_page,
            self.extra,
            self.picking,
        );
        if self.scroll.page != Some(page) {
            self.reset_scroll();
            self.scroll.page = Some(page);
        }
        let start = self.ass.len();
        let count = self.targets.len();
        let top = self.page_top(0);
        let bottom = self.size.1 - 42;
        let available = bottom - top;
        // Usually one pass. A resize or Tab may have moved the selected row
        // outside the viewport. Repaint once at the corrected offset.
        for pass in 0..2 {
            self.scroll.drawing = true;
            self.paint_page();
            self.scroll.drawing = false;
            let rows = &self.targets[count..];
            let height = rows.first().map_or(0, |(r, _)| r.3);
            self.scroll.max = (height - available).max(0);
            let mut next = self.scroll.offset;
            if let Some(id) = self.setting_focus
                && let Some((r, _)) = rows.iter().find(|(_, a)| *a == Action::Key(id))
            {
                next += (r.1 + r.3 + 4 - bottom).max(0) + (r.1 - top - 4).min(0);
            }
            next = next.clamp(0, self.scroll.max);
            if pass == 1 || next == self.scroll.offset {
                break;
            }
            self.scroll.offset = next;
            self.ass.truncate(start);
            self.targets.truncate(count);
        }
        self.clip_sheet(start, count, top, bottom);
    }

    pub(super) fn prepare_notes(&mut self, view: Rect, height: i32) -> i32 {
        self.scroll.max = (height - view.3).max(0);
        self.scroll.offset = self.scroll.offset.clamp(0, self.scroll.max);
        self.scroll.offset
    }

    pub(super) fn clip_sheet(&mut self, start: usize, count: usize, top: i32, bottom: i32) {
        let available = bottom - top;
        if self.scroll.max == 0 {
            self.scroll.track = None;
            self.scroll.grab = None;
            return;
        }

        // All our ASS events have an initial override block. Clip only this
        // sheet's events and its input rectangles to the very same viewport.
        let w = self.size.0;
        let scratch = &mut self.scroll.clip;
        scratch.clear();
        for line in self.ass[start..].split_inclusive('\n') {
            if let Some(rest) = line.strip_prefix('{') {
                let _ = write!(scratch, r"{{\clip(0,{top},{w},{bottom}){rest}");
            } else {
                scratch.push_str(line);
            }
        }
        self.ass.truncate(start);
        self.ass.push_str(scratch);
        for (r, _) in &mut self.targets[count..] {
            let end = (r.1 + r.3).min(bottom);
            r.1 = r.1.clamp(top, bottom);
            r.3 = (end - r.1).max(0);
        }
        let x = self.page_center() + self.page_width() / 2 + 2;
        let track = Rect(x, top, 18, available);
        let h = (available * available / (available + self.scroll.max))
            .max(25)
            .min(available - 1);
        let thumb = Rect(
            x,
            top + (available - h) * self.scroll.offset / self.scroll.max,
            18,
            h,
        );
        self.scroll.track = Some((track, thumb));
        let hot = track.has(self.mouse) || self.scrolling();
        self.panel(Rect(x + 7, top, 4, available), 2, Edge, 0);
        self.panel(
            Rect(x + 6, thumb.1, 6, h),
            3,
            if hot { Accent } else { Muted },
            0,
        );
        self.targets.push((track, Action::Key("close")));
    }
}

#[test]
fn short_sheet_scrolls_to_focus_and_resets_on_grow() {
    let mut ui = Ui {
        idle: true,
        settings: true,
        size: (900, 315),
        ..Default::default()
    };
    ui.home();
    ui.draw_page();
    assert!(ui.scroll.max > 0 && ui.scroll.track.is_some());
    let nav = ui.targets[0];
    ui.ass.clear();
    ui.targets.clear();
    ui.setting_focus = Some("clear-playlist");
    ui.home();
    ui.draw_page();
    assert!(ui.scroll.offset > 0);
    assert!(ui.targets[0] == nav);
    let (r, _) = ui
        .targets
        .iter()
        .find(|(_, a)| *a == Action::Key("clear-playlist"))
        .unwrap();
    assert!(r.3 > 0 && r.1 + r.3 <= 315 - 42);
    ui.ass.clear();
    ui.targets.clear();
    ui.size = (900, 810);
    ui.home();
    ui.draw_page();
    assert_eq!(ui.scroll.offset, 0);
    assert!(ui.scroll.track.is_none());
}
