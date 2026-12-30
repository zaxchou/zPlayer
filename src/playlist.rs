//! mpv owns the queue. Cache only the names visible in the open panel.
use crate::{
    mpv::Mpv,
    platform::{self, Dialog},
    settings::Language,
};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    Play,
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
    pub first: usize,
    pub names: Vec<String>,
    pub changed: bool,
    page: usize,
    follow: bool,
}

pub fn load(m: &Mpv, files: &[String], append: bool) -> Result<(), String> {
    for (i, path) in files.iter().enumerate() {
        m.cmd(&[
            "loadfile",
            path,
            if i == 0 && !append {
                "replace"
            } else {
                "append"
            },
        ])?;
    }
    if !append && !files.is_empty() {
        m.cmd(&["set", "pause", "no"])?;
    }
    Ok(())
}

pub fn position(m: &Mpv) -> Option<usize> {
    m.get("playlist-pos").parse().ok()
}

impl Playlist {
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
        self.changed = true;
    }
    pub fn refresh(&mut self, m: &Mpv, page: usize) {
        if !self.changed && self.page == page {
            return;
        }
        self.changed = false;
        self.page = page;
        self.count = m.number("playlist-count") as usize;
        let current = position(m);
        if let Some(index) = current {
            if self.follow || self.current != current {
                if index < self.first {
                    self.first = index;
                }
                if index >= self.first + page {
                    self.first = index + 1 - page;
                }
            }
        }
        self.current = current;
        self.follow = false;
        self.first = self.first.min(self.count.saturating_sub(page));
        self.names.clear();
        for i in self.first..self.count.min(self.first + page) {
            let path = m.get(&format!("playlist/{i}/filename"));
            let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
            self.names.push(display_name(name));
        }
    }
    pub fn edit(&mut self, m: &Mpv, index: usize, op: Edit) -> Result<(), String> {
        let n = m.number("playlist-count") as usize;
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
            Edit::Earlier if index > 0 => m.cmd(&["playlist-move", &id, &(index - 1).to_string()]),
            // mpv inserts before the destination, including the one-past-end sentinel.
            Edit::Later if index + 1 < n => {
                m.cmd(&["playlist-move", &id, &(index + 2).to_string()])
            }
            Edit::Remove if position(m) != Some(index) => m.cmd(&["playlist-remove", &id]),
            _ => Ok(()),
        }
    }
}

/// Bound both the ASS text length and the visual width of a row. Keep the
/// extension and episode number at the end of long names.
fn display_name(name: &str) -> String {
    let chars: Vec<_> = name
        .chars()
        .map(|c| match c {
            '{' => '｛',
            '}' => '｝',
            '\\' => '＼',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let width = |c: &char| {
        if c.is_ascii() && !c.is_ascii_uppercase() {
            1
        } else {
            2
        }
    };
    if chars.iter().map(width).sum::<usize>() <= 40 {
        return chars.into_iter().collect();
    }
    let mut result = String::new();
    let mut budget = 26;
    for c in &chars {
        if budget < width(c) {
            break;
        }
        budget -= width(c);
        result.push(*c);
    }
    result.push('…');
    result.extend(&chars[chars.len() - 6..]);
    result
}

fn encode(files: impl Iterator<Item = String>) -> Option<String> {
    let mut out = String::from("#EXTM3U\n");
    for file in files {
        if file.is_empty() || file.contains(['\r', '\n']) || file.contains("://") {
            return None;
        }
        let path = std::path::absolute(&file).ok()?;
        out.push_str(path.to_str()?);
        out.push('\n');
    }
    Some(out)
}

pub fn save(m: &Mpv, lang: Language) -> Result<bool, String> {
    let n = m.number("playlist-count") as usize;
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
    let data = encode((0..n).map(|i| m.get(&format!("playlist/{i}/filename")))).ok_or(error)?;
    std::fs::write(path, data).map_err(|_| error)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_titles_preserve_extensions() {
        let s = display_name("{xxx}这是一个很长很长很长很长很长很长的文件标题 05.mp4");
        assert!(s.ends_with("05.mp4") && s.contains('…') && !s.contains('{'));
        assert_eq!(display_name("part 1.mp4"), "part 1.mp4");
    }
    #[test]
    fn local_playlist_is_utf8_and_rejects_extra_lines() {
        let s = encode(["中文 1.mp4".into(), "two.mp4".into()].into_iter()).unwrap();
        assert!(
            s.starts_with("#EXTM3U\n") && s.ends_with("two.mp4\n") && s.contains("中文 1.mp4\n")
        );
        assert!(encode(["a\nb".into()].into_iter()).is_none());
        assert!(encode(["https://example.org/clip".into()].into_iter()).is_none());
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
