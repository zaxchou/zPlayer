//! mpv owns the queue. Cache only the names visible in the open panel.
use crate::{
    mpv::Mpv,
    platform::{self, Dialog},
    settings::{self, Language},
};
use std::{
    fs,
    io::{self, BufRead, Read},
    path::Path,
};

const SESSION: &str = "playlist.txt";
// A marker before the active row survives duplicates and skipped missing files.
// Older releases ignore the marker because it isn't an absolute path.
const CURRENT: &str = "#zPlayer-current";

fn local_path(file: &str) -> bool {
    !file.is_empty()
        && file != "-"
        && !file.contains(['\0', '\n', '\r'])
        && !file.contains("://")
        && !file.starts_with(r"\\")
        && !file.starts_with("//")
}

pub fn clear_session() -> io::Result<()> {
    match fs::remove_file(settings::directory()?.join(SESSION)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

pub fn save_session(m: &Mpv, pending: Option<usize>) -> io::Result<()> {
    let current = pending.or_else(|| position(m));
    let mut data = String::new();
    let mut index = 0;
    m.playlist_paths(|file| {
        if local_path(file) {
            if current == Some(index) && !data.is_empty() {
                data.push_str(CURRENT);
                data.push('\n');
            }
            append_path(&mut data, file)?;
        }
        index += 1;
        Some(())
    })
    .ok_or_else(|| io::Error::other("playlist"))?;
    if data.is_empty() {
        clear_session()
    } else {
        settings::write(&settings::directory()?.join(SESSION), &data)
    }
}

// Keep one path plus the reader buffer, independent of queue length.
// Even a maximal Windows path in UTF-8 fits below this bound.
const MAX_ROW: usize = 128 * 1024;
fn restore_rows(
    mut data: impl BufRead,
    mut load: impl FnMut(&str) -> Result<bool, String>,
) -> Result<(usize, Option<usize>), String> {
    let mut count = 0;
    let mut selected = None;
    let mut marked = false;
    let mut row = Vec::new();
    loop {
        row.clear();
        match data
            .by_ref()
            .take(MAX_ROW as u64 + 1)
            .read_until(b'\n', &mut row)
        {
            Ok(0) | Err(_) => break,
            Ok(n) if n > MAX_ROW => {
                marked = false;
                if !row.ends_with(b"\n") && data.skip_until(b'\n').is_err() {
                    break;
                }
                continue;
            }
            _ => (),
        }
        let Ok(raw) = std::str::from_utf8(&row) else {
            marked = false;
            continue;
        };
        let file = raw
            .strip_suffix("\r\n")
            .or_else(|| raw.strip_suffix('\n'))
            .unwrap_or(raw);
        if file == CURRENT {
            marked = true;
            continue;
        }
        if local_path(file) && load(file)? {
            if marked {
                selected = Some(count);
            }
            count += 1;
        }
        marked = false;
    }
    Ok((count, selected))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    Play,
    PlayNext,
    Earlier,
    Later,
    Remove,
}

#[derive(Default)]
pub struct Playlist {
    pub open: bool,
    pub looping: bool,
    pub count: usize,
    pub current: Option<usize>,
    pub pending: Option<usize>,
    cached_first: usize,
    pub first: usize,
    pub names: Vec<String>,
    pub changed: bool,
    page: usize,
    follow: bool,
}

pub fn load(m: &Mpv, files: &[String], append: bool) -> Result<(), String> {
    let tail = if !append && !files.is_empty() {
        m.loadfile(&files[0], false)?;
        &files[1..]
    } else {
        files
    };
    if tail.len() < 8 {
        for path in tail {
            m.loadfile(path, true)?;
        }
    } else {
        let mut queue = crate::mpv::Appends::default();
        for path in tail {
            queue.push(m, path)?;
        }
        queue.flush(m)?;
    }
    if !append && !files.is_empty() {
        m.cmd(&["set", "pause", "no"])?;
    }
    Ok(())
}

pub fn position(m: &Mpv) -> Option<usize> {
    m.get(c"playlist-pos").parse().ok()
}

impl Playlist {
    pub fn restore_session(&mut self, m: &Mpv) -> Result<bool, String> {
        let Ok(data) = settings::directory().and_then(|dir| fs::File::open(dir.join(SESSION)))
        else {
            return Ok(false);
        };
        let mut queue = crate::mpv::Appends::default();
        let (count, selected) = restore_rows(io::BufReader::new(data), |file| {
            let path = Path::new(file);
            if !path.is_absolute() || !path.is_file() {
                return Ok(false);
            }
            queue.push(m, file)?;
            Ok(true)
        })?;
        queue.flush(m)?;
        self.pending = selected;
        Ok(count > 0)
    }

    pub fn show(&mut self, m: &Mpv, open: bool) {
        self.open = open;
        self.follow = open;
        self.changed = true;
        self.names.clear();
        // Normal drag-and-drop keeps its replace behavior outside the panel.
        let _ = m.cmd(&[
            "set",
            "drag-and-drop",
            if open { "append" } else { "replace" },
        ]);
    }
    pub fn scroll(&mut self, down: bool) {
        self.first = if down {
            (self.first + 1).min(self.count.saturating_sub(self.page))
        } else {
            self.first.saturating_sub(1)
        };
        self.follow = false;
    }

    pub fn page_by(&mut self, down: bool) {
        self.first = if down {
            self.first
                .saturating_add(self.page)
                .min(self.count.saturating_sub(self.page))
        } else {
            self.first.saturating_sub(self.page)
        };
        self.follow = false;
    }

    // Jump directly to the selected row without querying the intervening
    // filenames. fill_rows reuses the overlap when the target is nearby.
    pub fn locate_current(&mut self) {
        if let Some(index) = self.current {
            self.first = index
                .saturating_sub(self.page / 2)
                .min(self.count.saturating_sub(self.page));
        }
    }

    pub fn refresh(&mut self, m: &Mpv, page: usize) {
        if self.changed || self.page != page {
            let changed = std::mem::take(&mut self.changed);
            let was_visible = self
                .current
                .is_some_and(|i| (self.first..self.first + self.page).contains(&i));
            self.page = page;
            // A resize only changes the viewport. Keep overlapping names and
            // avoid asking the player for the same positions on every resize.
            let current = if changed {
                self.names.clear();
                self.count = m.read_number(c"playlist-count") as usize;
                // An idle restored selection takes precedence until Start.
                self.pending.or_else(|| position(m))
            } else {
                self.current
            };
            if let Some(index) = current
                && (self.follow || self.current != current || was_visible)
            {
                if index < self.first {
                    self.first = index;
                }
                if index >= self.first + page {
                    self.first = index + 1 - page;
                }
            }
            self.current = current;
            self.follow = false;
            self.first = self.first.min(self.count.saturating_sub(page));
        } else if self.cached_first == self.first {
            return;
        }
        self.fill_rows(|i| {
            let path = m.playlist_filename(i);
            display_name(path.rsplit(['/', '\\']).next().unwrap_or_default())
        });
    }

    // Wheel motion normally exposes one new row. Cache only the overlap,
    // discarding everything only on queue changes or disjoint jumps.
    fn fill_rows(&mut self, mut name: impl FnMut(usize) -> String) {
        let end = self.count.min(self.first + self.page);
        let old_end = self.cached_first + self.names.len();
        if self.first >= old_end || self.cached_first >= end {
            self.names.clear();
        } else if self.first > self.cached_first {
            self.names.drain(..self.first - self.cached_first);
        } else if self.first < self.cached_first {
            self.names.truncate(end - self.cached_first);
            for i in (self.first..self.cached_first).rev() {
                self.names.insert(0, name(i));
            }
        }
        self.names.truncate(end - self.first);
        self.names
            .extend((self.first + self.names.len()..end).map(name));
        self.cached_first = self.first;
    }

    fn adjust_pending(&mut self, index: usize, op: Edit) {
        let Some(selected) = self.pending else { return };
        self.pending = match op {
            Edit::Play => Some(index),
            Edit::Remove if index == selected => None,
            Edit::Remove if index < selected => Some(selected - 1),
            Edit::Earlier if index == selected => Some(selected - 1),
            Edit::Earlier if index == selected + 1 => Some(index),
            Edit::Later if index == selected => Some(selected + 1),
            Edit::Later if index + 1 == selected => Some(index),
            _ => Some(selected),
        };
    }

    pub fn edit(&mut self, m: &Mpv, index: usize, op: Edit) -> Result<(), String> {
        let n = m.read_number(c"playlist-count") as usize;
        if index >= n {
            return Ok(());
        }
        let id = index.to_string();
        self.changed = true;
        match op {
            Edit::Play => {
                m.cmd(&["playlist-play-index", &id])?;
                m.cmd(&["set", "pause", "no"])
            }
            Edit::PlayNext if self.pending.is_none() => {
                let Some(current) = position(m) else {
                    return Ok(());
                };
                if index == current || index == current + 1 {
                    return Ok(());
                }
                // mpv takes the insertion point in the original order.
                m.cmd(&["playlist-move", &id, &(current + 1).to_string()])
            }
            Edit::Earlier if index > 0 => m.cmd(&["playlist-move", &id, &(index - 1).to_string()]),
            // mpv inserts before the destination, including the one-past-end sentinel.
            Edit::Later if index + 1 < n => {
                m.cmd(&["playlist-move", &id, &(index + 2).to_string()])
            }
            Edit::Remove if position(m) != Some(index) => m.cmd(&["playlist-remove", &id]),
            _ => return Ok(()),
        }?;
        self.adjust_pending(index, op);
        Ok(())
    }
}

/// Bound both the ASS text length and the visual width of a row. Keep the
/// extension and episode number at the end of long names.
pub(crate) fn display_name(name: &str) -> String {
    let clean = |c: char| match c {
        '{' => '｛',
        '}' => '｝',
        '\\' => '＼',
        c if c.is_control() => ' ',
        c => c,
    };
    let mut result = String::with_capacity(name.len().min(120));
    let mut prefix = 0;
    let mut width = 0;
    for c in name.chars().map(clean) {
        width += if c.is_ascii() && !c.is_ascii_uppercase() {
            1
        } else {
            2
        };
        if width > 40 {
            result.truncate(prefix);
            result.push('…');
            let tail = name.char_indices().rev().nth(5).unwrap().0;
            result.extend(name[tail..].chars().map(clean));
            break;
        }
        result.push(c);
        if width <= 26 {
            prefix = result.len();
        }
    }
    result
}

fn append_path(out: &mut String, file: &str) -> Option<()> {
    if file.is_empty() || file.contains(['\0', '\n', '\r']) || file.contains("://") {
        return None;
    }
    let path;
    let name = if Path::new(file).is_absolute() {
        file
    } else {
        path = std::path::absolute(file).ok()?;
        path.to_str()?
    };
    if name.contains(['\n', '\r']) {
        return None;
    }
    out.push_str(name);
    out.push('\n');
    Some(())
}

pub fn save(m: &Mpv, lang: Language) -> Result<bool, String> {
    let n = m.read_number(c"playlist-count") as usize;
    if n == 0 {
        return Err(lang.tr("列表为空").into());
    }
    let files = platform::pick(Dialog::SaveList, lang)?;
    let Some(path) = files.first() else {
        return Ok(false);
    };
    if !Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("m3u8"))
    {
        return Err(lang.tr("请保存为 .m3u8").into());
    }
    let error = lang.tr("无法保存列表");
    // The queue may change while the native file picker is open.
    let mut data = String::from("#EXTM3U\n");
    m.playlist_paths(|file| append_path(&mut data, file))
        .ok_or(error)?;
    if data == "#EXTM3U\n" {
        return Err(lang.tr("列表为空").into());
    }
    settings::write(Path::new(path), &data).map_err(|_| error)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_stream_skips_corrupt_rows_without_leaking_selection() {
        let mut input = format!("{CURRENT}\n").into_bytes();
        input.extend(std::iter::repeat_n(b'x', MAX_ROW + 90));
        input.extend_from_slice(b"/truncated.mp4\nvalid.mp4\r\n#zPlayer-current\n\xff\n");
        input.extend_from_slice("乐曲.flac\n".repeat(10000).as_bytes());
        input.extend_from_slice(b"#zPlayer-current\nlast.mp4");
        let result = restore_rows(io::BufReader::with_capacity(7, &input[..]), |file| {
            assert!(matches!(file, "valid.mp4" | "乐曲.flac" | "last.mp4"));
            Ok(true)
        });
        assert_eq!(result.unwrap(), (10002, Some(10001)));
    }

    #[test]
    fn resizing_keeps_only_visible_names_and_fetches_new_rows_once() {
        let mut list = Playlist {
            count: 100,
            ..Default::default()
        };
        for (first, page, reads) in [
            (3, 8, 8),
            (3, 1, 0),
            (3, 5, 4),
            (5, 2, 0),
            (2, 7, 5),
            (0, 1, 1),
            (84, 16, 16),
            (99, 1, 0),
        ] {
            list.page = page;
            list.first = first;
            let mut calls = 0;
            list.fill_rows(|i| {
                calls += 1;
                i.to_string()
            });
            assert_eq!(calls, reads);
            assert_eq!(
                list.names,
                (first..first + page)
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn scroll_reuses_overlap_and_invalidates_when_a_page_jumps() {
        let mut q = Playlist {
            count: 25,
            page: 5,
            ..Default::default()
        };
        for (first, reads) in [(0, 5), (1, 1), (3, 2), (0, 3), (10, 5), (10, 0), (9, 1)] {
            q.first = first;
            let mut calls = 0;
            q.fill_rows(|i| {
                calls += 1;
                i.to_string()
            });
            assert_eq!(calls, reads);
            assert_eq!(
                q.names,
                (first..first + 5)
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn restored_selection_tracks_missing_files_duplicates_and_edits() {
        let input = format!("a\nmissing\n{CURRENT}\na\nb\n");
        let load = |file: &str| Ok(file != "missing");
        let (count, pending) = restore_rows(input.as_bytes(), load).unwrap();
        assert_eq!((count, pending), (3, Some(1)));
        assert_eq!(
            restore_rows(format!("{CURRENT}\nmissing\na").as_bytes(), load).unwrap(),
            (1, None)
        );
        assert_eq!(restore_rows(&b"a\nb"[..], load).unwrap(), (2, None));
        let mut q = Playlist {
            pending,
            ..Default::default()
        };
        q.adjust_pending(2, Edit::Play);
        assert_eq!(q.pending, Some(2));
        q.adjust_pending(1, Edit::Play);
        q.adjust_pending(0, Edit::Later);
        assert_eq!(q.pending, Some(0));
        q.adjust_pending(1, Edit::Earlier);
        assert_eq!(q.pending, Some(1));
        q.adjust_pending(0, Edit::Remove);
        assert_eq!(q.pending, Some(0));
        q.adjust_pending(0, Edit::Remove);
        assert_eq!(q.pending, None);
    }

    #[test]
    fn safe_titles_preserve_extensions() {
        let s = display_name("{xxx}这是一个很长很长很长很长很长很长的文件标题 05.mp4");
        assert!(s.ends_with("05.mp4") && s.contains('…') && !s.contains('{'));
        assert_eq!(display_name("part 1.mp4"), "part 1.mp4");
    }
    #[test]
    fn local_playlist_is_utf8_and_rejects_extra_lines() {
        let mut s = String::from("#EXTM3U\n");
        append_path(&mut s, "中文 1.mp4").unwrap();
        append_path(&mut s, "two.mp4").unwrap();
        assert!(
            s.starts_with("#EXTM3U\n") && s.ends_with("two.mp4\n") && s.contains("中文 1.mp4\n")
        );
        assert!(append_path(&mut s, "a\nb").is_none());
        assert!(append_path(&mut s, "https://example.org/clip").is_none());
    }
    #[test]
    fn session_excludes_streams_and_ambiguous_records() {
        for name in [
            "https://example.org/movie.mp4",
            "fd://0",
            "//server/share",
            r"\\server\file.mp3",
            "a\nb",
            "a\0b",
            "-",
        ] {
            assert!(!local_path(name));
        }
        assert!(local_path("音乐 1.mp3"));
    }

    #[test]
    fn locating_a_track_in_a_large_list_only_loads_visible_rows() {
        let mut q = Playlist {
            page: 8,
            count: 100000,
            ..Default::default()
        };
        for (active, first) in [(0, 0), (50102, 50098), (99999, 99992)] {
            q.current = Some(active);
            q.locate_current();
            assert_eq!(q.first, first);
            let mut reads = 0;
            q.fill_rows(|i| {
                reads += 1;
                i.to_string()
            });
            assert_eq!(reads, 8);
            assert!(q.names.contains(&active.to_string()));
            q.locate_current();
            q.fill_rows(|_| panic!("unnecessary read"));
        }
    }

    #[test]
    fn page_steps_in_a_large_playlist_read_only_visible_names() {
        let mut list = Playlist {
            count: 100_000,
            page: 9,
            current: Some(3),
            ..Default::default()
        };
        list.page_by(true);
        list.page_by(true);
        let mut queries = 0;
        list.fill_rows(|i| {
            queries += 1;
            i.to_string()
        });
        assert_eq!(queries, 9);
        assert_eq!(list.names[0], "18");
        list.page_by(false);
        assert_eq!(list.first, 9);
        list.first = 99_990;
        list.page_by(true);
        assert_eq!(list.first, 99_991);
        list.locate_current();
        assert_eq!(list.first, 0);
        list.page_by(false);
        assert_eq!(list.first, 0);
    }

    #[test]
    fn scroll_stops_at_ends() {
        let mut p = Playlist {
            count: 6,
            page: 5,
            ..Default::default()
        };
        for _ in 0..10 {
            p.scroll(true)
        }
        assert_eq!(p.first, 1);
        for _ in 0..10 {
            p.scroll(false)
        }
        assert_eq!(p.first, 0);
    }
}
