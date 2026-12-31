//! Static audio-only view. Read tags once per track and draw no animation.
use super::*;
use crate::playlist::display_name;

pub struct Song {
    title: String,
    artist: String,
    format: String,
}

impl Song {
    pub fn read(m: &Mpv) -> Self {
        let mut title = m.get("metadata/by-key/title");
        if title.trim().is_empty() {
            title = m.get("filename/no-ext");
        }
        let mut artist = m.get("metadata/by-key/artist");
        if artist.trim().is_empty() {
            artist = m.get("metadata/by-key/album");
        }
        if artist.trim().is_empty() {
            artist = clock(m.number("duration"));
        }
        Self::new(&title, &artist, &m.get("audio-codec-name"))
    }

    fn new(title: &str, artist: &str, codec: &str) -> Self {
        let title = display_name(title.trim());
        let artist = display_name(artist.trim());
        Self {
            title: format!("{{\\b1}}{title}"),
            artist: format!("{{\\b0}}{artist}"),
            format: plain(codec).to_ascii_uppercase(),
        }
    }
}

impl Ui {
    pub(super) fn music(&mut self, paused: bool) {
        if self.song.is_none()
            || self.menu != Menu::Closed
            || self.list.open
            || self.settings
            || self.help
            || self.info
            || self.modal_open()
        {
            return;
        }
        let (w, h) = self.size;
        let x = w / 2 - 308;
        let y = (h / 2).min(h - 208);
        let panel = Rect(x, y - 84, 616, 168);
        self.floating(panel, 18);
        self.targets.push((panel, Action::Key("close")));
        let disc = Rect(x + 22, y - 62, 124, 124);
        self.targets.push((disc, Action::Key("play")));
        let cx = x + 84;
        self.circle(cx, y, 62, self.blend(Accent, Purple, 68));
        self.circle(cx, y, 51, self.blend(Accent, Purple, 44));
        self.circle(cx, y, 40, Accent);
        self.circle(
            cx,
            y,
            27,
            if disc.has(self.mouse) {
                Selected
            } else {
                Surface
            },
        );
        self.icon(
            cx + i32::from(paused),
            y,
            Accent,
            if paused { icons::PLAY } else { icons::PAUSE },
        );
        let left = x + 170;
        self.icon(left + 12, y - 46, Accent, icons::HEADPHONES);
        self.left(
            left + 35,
            y - 46,
            19,
            Accent,
            if paused { "已暂停" } else { "正在播放" },
        );
        // Move strings out temporarily so the painter can reuse the cached
        // metadata without an allocation or libmpv call on pointer motion.
        if let Some(song) = self.song.take() {
            let size = if song.title.chars().count() > 33 {
                20
            } else {
                25
            };
            self.left(left, y - 2, size, Text, &song.title);
            self.left(left, y + 39, 20, Muted, &song.artist);
            if !song.format.is_empty() {
                let width = (song.format.len() as i32 * 10 + 22).clamp(66, 160);
                let badge = Rect(x + 592 - width, y - 60, width, 28);
                self.panel(badge, 8, Canvas, 0);
                self.label(badge.0 + width / 2, y - 46, 18, Muted, &song.format);
            }
            self.song = Some(song);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_view_bounds_untrusted_tags_and_respects_overlays() {
        let mut ui = Ui {
            size: (660, 360),
            song: Some(Song::new("{\\pos(0,0)}\nSong", &"乐".repeat(800), "flac")),
            ..Default::default()
        };
        ui.music(false);
        assert!(ui.ass.contains("FLAC"));
        assert!(!ui.ass.contains("{\\pos(0,0)}"));
        assert!(ui.ass.matches('乐').count() < 25);
        assert!(
            ui.targets
                .iter()
                .all(|(r, _)| r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= 660 && r.1 + r.3 <= 360 - 116)
        );
        assert!(ui.needs_paint());
        ui.ass.clear();
        ui.list.open = true;
        ui.music(true);
        assert!(ui.ass.is_empty());
        ui.song = None;
        ui.list.open = false;
        assert!(!ui.needs_paint());
    }
}
