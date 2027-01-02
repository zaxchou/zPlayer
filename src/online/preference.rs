//! A small, versioned hint file. No media paths, titles, URLs or subtitle text.
//! Fingerprints here are for matching preferences, not anonymization.
use crate::settings;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

const FILE: &str = "subtitle-preferences-v1";
const LIMIT: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hint(u64, u64);
fn key(v: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

impl Hint {
    pub fn new(
        id: &str,
        season: u32,
        lang: &str,
        group: &str,
        track: &str,
        extension: &str,
    ) -> Option<Self> {
        if season == 0
            || !lang.starts_with("zh")
            || !(2..=72).contains(&group.len())
            || !group
                .chars()
                .all(|c| c.is_alphanumeric() || " ._@-".contains(c))
            || matches!(
                group.to_ascii_lowercase().as_str(),
                "unknown" | "none" | "n/a"
            )
        {
            return None;
        }
        Some(Self(
            key((id, season, lang)),
            key((group.to_lowercase(), track, extension.to_ascii_lowercase())),
        ))
    }
    fn read(path: &Path) -> Vec<Self> {
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return vec![];
        }
        settings::read_small(path, LIMIT * 34)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| {
                let (a, b) = l.split_once(' ')?;
                if a.len() != 16 || b.len() != 16 {
                    return None;
                }
                Some(Self(
                    u64::from_str_radix(a, 16).ok()?,
                    u64::from_str_radix(b, 16).ok()?,
                ))
            })
            .take(LIMIT)
            .collect()
    }
    fn store(self, path: &Path) {
        let previous = Self::read(path);
        if previous.contains(&self) {
            return;
        }
        let data = std::iter::once(self)
            .chain(previous.into_iter().filter(|p| p.0 != self.0))
            .take(LIMIT)
            .map(|Self(a, b)| format!("{a:016x} {b:016x}\n"))
            .collect::<String>();
        let _ = settings::write(path, &data);
    }
    pub fn save(self) {
        if let Ok(dir) = settings::directory() {
            self.store(&dir.join(FILE))
        }
    }
    pub fn load() -> Vec<Self> {
        settings::directory().map_or_else(|_| vec![], |dir| Self::read(&dir.join(FILE)))
    }
}

#[test]
fn bounded_without_titles_or_groups() {
    let tmp = std::env::temp_dir().join(format!(
        "zp-hints-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for i in 1..=35 {
        Hint::new("tt1234567", i, "zh-CN", "Team", "简体中文", "srt")
            .unwrap()
            .store(&tmp);
    }
    let hint = Hint::new("tt1234567", 35, "zh-CN", "Team 2", "中英双语", "ass").unwrap();
    hint.store(&tmp);
    let data = Hint::read(&tmp);
    assert_eq!(data.len(), LIMIT);
    assert_eq!(data[0], hint);
    assert_eq!(data.iter().filter(|x| x.0 == hint.0).count(), 1);
    assert_eq!(std::fs::metadata(&tmp).unwrap().len(), 1088);
    assert!(!std::fs::read_to_string(&tmp).unwrap().contains("Team"));
    assert!(Hint::new("tt1234567", 35, "zh-CN", "../Other", "中文", "ass").is_none());
    std::fs::remove_file(tmp).unwrap();
}

// Only reorder an already eligible tie. Never mix cuts, sources or dubs.
pub(super) fn prefer(rows: &mut [super::Candidate], known: &[Hint]) {
    let Some(first) = rows.first() else { return };
    if first.priority.is_none_or(|n| n >= 3) || first.corroborate.is_some() {
        return;
    }
    if let Some(i) = rows.iter().position(|r| {
        r.priority == first.priority
            && r.edition == first.edition
            && r.hint.is_some_and(|h| known.contains(&h))
    }) {
        rows[..=i].rotate_right(1);
    }
}

#[test]
fn tie_break_only_in_same_show_language_season_and_edition() {
    use super::{Candidate, Target, edition::Edition};
    let hint = |id, season, lang, team| Hint::new(id, season, lang, team, "简体中文", "srt");
    let known = hint("tt1234567", 1, "zh-CN", "Team").unwrap();
    let first = hint("tt1234567", 1, "zh-CN", "Another");
    for (h, edition, win) in [
        (Some(known), "WEB-DL", true),
        (Some(known), "BluRay", false),
        (Some(known), "Extended.WEB-DL", false),
        (hint("tt1234567", 2, "zh-CN", "Team"), "WEB-DL", false),
        (hint("tt1234567", 1, "zh-TW", "Team"), "WEB-DL", false),
        (hint("tt9999999", 1, "zh-CN", "Team"), "WEB-DL", false),
    ] {
        let make = |name: &str, hint, release: &str| {
            let mut c = Candidate::new(name.to_owned(), Target::Chinese(name.to_owned()));
            c.hint = hint;
            c.edition = Edition::parse(release);
            c.priority = Some(0);
            c
        };
        let mut rows = [make("a", first, "WEB-DL"), make("b", h, edition)];
        prefer(&mut rows, &[known]);
        assert_eq!(rows[0].label == "b", win);
    }
}

pub(super) fn selected(rows: &[super::Candidate], label: &str) -> Option<Hint> {
    let mut found = rows.iter().filter(|r| r.label == label);
    let first = found.next()?;
    if found.next().is_some() {
        return None;
    }
    first.hint
}
#[test]
fn learn_only_the_unique_loaded_backup() {
    let make = |label: &str, n| {
        let mut row =
            super::Candidate::new(label.into(), super::Target::Chinese(format!("item{n}")));
        row.hint = Some(Hint(1, n));
        row
    };
    let mut rows = vec![make("first", 1), make("backup", 2)];
    assert_eq!(selected(&rows, "backup"), Some(Hint(1, 2)));
    assert_eq!(selected(&rows, "missing"), None);
    rows.push(make("backup", 3));
    assert_eq!(selected(&rows, "backup"), None);
}
