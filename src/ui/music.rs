//! Static audio-only view. Read tags once per track and draw no animation.
use super::*;
use crate::playlist::display_name;

pub struct Song {
    title: String,
    title_size: i32,
    artist: String,
    format: String,
    album: String,
    duration: String,
    pub multiple: bool,
}

impl Song {
    pub fn read(m: &Mpv) -> Self {
        let mut title = m.display_tag(c"metadata/by-key/title");
        if title.trim().is_empty() {
            title = m.display_tag(c"filename/no-ext");
        }
        let mut artist = m.display_tag(c"metadata/by-key/artist");
        let album = m.display_tag(c"metadata/by-key/album");
        if artist.trim().is_empty() {
            artist = m.display_tag(c"metadata/by-key/album_artist");
        }
        let mut song = Self::new(&title, &artist, &m.get(c"audio-codec-name"));
        song.album = if album.trim().is_empty() || album.trim() == artist.trim() {
            String::new()
        } else {
            display_name(album.trim())
        };
        song.duration = clock(m.read_number(c"duration"));
        let hz = m.read_number(c"audio-params/samplerate");
        if (8000. ..=768000.).contains(&hz) && (1..=5).contains(&song.format.len()) {
            let _ = write!(song.format, "  ·  {} kHz", hz / 1000.);
        }
        song.multiple = m.read_number(c"playlist-count") > 1.;
        song
    }

    fn new(title: &str, artist: &str, codec: &str) -> Self {
        let title = display_name(title.trim());
        // The clock owns the last 90 units. Bound the title independently
        // of the wider playlist rows, including unbroken wide glyphs.
        let mut used = 0;
        let mut end = title.len();
        for (index, ch) in title.char_indices() {
            used += if ch.is_ascii_lowercase() && !matches!(ch, 'm' | 'w') {
                1
            } else {
                2
            };
            if used > 30 {
                end = index;
                break;
            }
        }
        let title = if end < title.len() {
            format!("{}…", &title[..end])
        } else {
            title
        };
        let artist = display_name(artist.trim());
        let width = title
            .chars()
            .map(|c| if c.is_ascii_lowercase() { 1 } else { 2 })
            .sum::<usize>();
        let title_size = if width > 30 {
            19
        } else if width > 28 {
            22
        } else {
            26
        };
        Self {
            title: format!("{{\\b1}}{title}{{\\b0}}"),
            artist,
            title_size,
            format: codec
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .take(9)
                .collect::<String>()
                .to_ascii_uppercase(),
            multiple: false,
            album: String::new(),
            duration: String::new(),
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
        // Static vector artwork. No audio callbacks, bitmap or waveform timer.
        self.panel(disc, 16, self.blend(Canvas, Accent, 12), 0);
        let wave_start = if paused {
            self.blend(Surface, Accent, 68)
        } else {
            Accent
        };
        let wave_end = if paused {
            self.blend(Surface, Purple, 68)
        } else {
            Purple
        };
        for (i, half) in [6, 14, 24, 20, 32, 43, 36, 26, 37, 19, 30, 16, 7]
            .into_iter()
            .enumerate()
        {
            let x = cx - 50 + i as i32 * 8;
            self.panel(
                Rect(x, y - half, 5, 2 * half),
                2,
                self.blend(wave_start, wave_end, i as u32 * 8),
                0,
            );
        }
        self.circle(
            cx,
            y,
            26,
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
            let both = !song.album.is_empty() && !song.artist.is_empty();
            let details = if song.album.is_empty() {
                &song.artist
            } else {
                &song.album
            };
            let title_y = if both { y - 8 } else { y - 2 };
            self.left_content(left, title_y, song.title_size, Text, &song.title);
            if both {
                self.left_content(left, y + 22, 20, Text, &song.artist);
            }
            self.left_content(
                left,
                y + if both { 49 } else { 37 },
                if both { 18 } else { 20 },
                Muted,
                details,
            );
            self.label(x + 562, title_y, 18, Muted, &song.duration);

            if !song.format.is_empty() {
                let width = (song.format.len() as i32 * 8 + 14).clamp(66, 160);
                let badge = Rect(
                    x + if song.multiple { 464 } else { 552 } - width,
                    y - 60,
                    width,
                    28,
                );
                self.panel(badge, 8, Canvas, 0);
                self.label(badge.0 + width / 2, y - 46, 18, Muted, &song.format);
            }
            // Group the transport controls above the title. Keep the
            // 38px targets and do not extend the overlay beyond this card.
            if song.multiple {
                self.panel(Rect(x + 474, y - 65, 126, 38), 10, Canvas, 0);
                self.panel(Rect(x + 557, y - 55, 1, 18), 0, Edge, 0);
            }
            for (offset, key, path) in [
                (495, "previous", "m 0 0 l 2 0 2 16 0 16 m 16 0 l 16 16 4 8"),
                (537, "next", "m 0 0 l 12 8 0 16 m 14 0 l 16 0 16 16 14 16"),
                (579, "playlist", ""),
            ] {
                if !song.multiple && key != "playlist" {
                    continue;
                }
                let cx = x + offset;
                let r = Rect(cx - 19, y - 65, 38, 38);
                self.targets.push((r, Action::Key(key)));
                let hot = r.has(self.mouse);
                if hot {
                    self.panel(r, 8, Hover, 0);
                }
                let color = if hot { Accent } else { Muted };
                if path.is_empty() {
                    self.icon(cx, y - 46, color, icons::TEXT_BULLET_LIST_LTR);
                } else {
                    self.path(cx - 8, y - 54, color, 0, path);
                }
            }
            self.song = Some(song);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_card_has_no_repaint_loop_and_uses_cached_details() {
        assert!(
            Song::new(&"樂".repeat(32), "Artist", "flac")
                .title
                .contains('…')
        );
        let mut song = Song::new("Title", "Artist", "flac");
        song.album = "Album".into();
        song.duration = "04:11".into();
        let mut ui = Ui {
            size: (1100, 680),
            song: Some(song),
            ..Default::default()
        };
        ui.music(false);
        for text in ["Title", "Artist", "Album", "04:11", "FLAC"] {
            assert!(ui.ass.contains(text));
        }
        let first = std::mem::take(&mut ui.ass);
        ui.targets.clear();
        ui.music(false);
        assert_eq!(ui.ass, first);
    }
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
