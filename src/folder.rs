//! Explicit, one-level folder playback. The normal file-open path does no scan.
use crate::{mpv::Mpv, platform};
use std::{cmp::Ordering, fs, path::Path, thread};

fn digits(s: &[u8]) -> usize {
    s.iter().take_while(|b| b.is_ascii_digit()).count()
}

// Compare numeric runs by significant length so arbitrarily long episode IDs
// cannot overflow. Break ties using the original names for stable ordering.
fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    while let (Some(c), Some(d)) = (x.first(), y.first()) {
        let ord = if c.is_ascii_digit() && d.is_ascii_digit() {
            let (u, v) = (digits(x), digits(y));
            let (l, r) = (&x[..u], &y[..v]);
            let l = &l[l.iter().take_while(|b| **b == b'0').count()..];
            let r = &r[r.iter().take_while(|b| **b == b'0').count()..];
            (x, y) = (&x[u..], &y[v..]);
            l.len().cmp(&r.len()).then_with(|| l.cmp(r))
        } else {
            (x, y) = (&x[1..], &y[1..]);
            c.to_ascii_lowercase().cmp(&d.to_ascii_lowercase())
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    x.len().cmp(&y.len()).then_with(|| a.cmp(b))
}

fn supported(name: &str) -> bool {
    !name.starts_with('.')
        && !name.contains(['\r', '\n'])
        && name.rfind('.').is_some_and(|i| {
            platform::VIDEO
                .iter()
                .chain(platform::AUDIO)
                .any(|ext| name[i..].eq_ignore_ascii_case(ext))
        })
}

pub fn scan(dir: &Path) -> Result<Vec<String>, String> {
    let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    let mut prefix = 0;
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !supported(&name) || !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        if let Ok(path) = entry.path().into_os_string().into_string() {
            // All entries share the same parent. Avoid comparing the directory
            // prefix for every pair in a large season or album collection.
            prefix = path.len() - name.len();
            files.push(path);
        }
    }
    files.sort_unstable_by(|a, b| natural(&a[prefix..], &b[prefix..]));
    Ok(files)
}

// Only one request may be active. Keep all mpv calls on the UI thread and
// yield between small batches, including during keyboard seeks.
pub enum Pending {
    Read(thread::JoinHandle<Option<Vec<String>>>),
    Append(std::vec::IntoIter<String>, usize),
}
impl Pending {
    pub fn start(path: String) -> Option<Self> {
        if path.contains("://") || path.starts_with(r"\\") || path.starts_with("//") {
            return None;
        }
        thread::Builder::new()
            .spawn(move || {
                let source = std::path::absolute(path).ok()?;
                let mut all = scan(source.parent()?).ok()?;
                let start = all
                    .iter()
                    .position(|f| same_file_name(Path::new(f), &source))?;
                all.drain(..=start);
                Some(all)
            })
            .ok()
            .map(Self::Read)
    }

    pub fn step(self, m: &Mpv) -> Result<Option<Self>, &'static str> {
        let (mut files, mut count) = match self {
            Self::Read(job) if !job.is_finished() => return Ok(Some(Self::Read(job))),
            Self::Read(job) => {
                let files = job.join().ok().flatten().ok_or("无法读取文件夹")?;
                if files.is_empty() {
                    return Err("没有后续文件");
                }
                (files.into_iter(), 1)
            }
            Self::Append(files, count) => (files, count),
        };
        if m.read_number(c"playlist-count") as usize != count {
            return Err("列表已更改");
        }
        for path in files.by_ref().take(16) {
            m.loadfile(&path, true).map_err(|_| "无法打开文件")?;
            count += 1;
        }
        Ok((files.len() > 0).then_some(Self::Append(files, count)))
    }
}
fn same_file_name(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.file_name()
            .zip(b.file_name())
            .is_some_and(|(x, y)| x.eq_ignore_ascii_case(y))
    } else {
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn episodes_are_sorted_by_season_and_number_not_by_digit_count() {
        let mut names = [
            "S1E2",
            "S1E11",
            "S2E1",
            "S1E03",
            "s1e1",
            "S1E9999999999999999999999",
        ];
        names.sort_unstable_by(|a, b| natural(a, b));
        assert_eq!(
            names,
            [
                "s1e1",
                "S1E2",
                "S1E03",
                "S1E11",
                "S1E9999999999999999999999",
                "S2E1"
            ]
        );
        assert_eq!(natural("第4集", "第30集"), Ordering::Less);
        assert_eq!(natural("00", "0"), Ordering::Greater);
    }
    #[test]
    fn include_only_known_media_extensions() {
        for f in ["音乐.FlAc", "电影.MKV", "E01.MP4"] {
            assert!(supported(f))
        }
        for f in [
            ".sample.mp4",
            "E01.srt",
            "cover.jpg",
            "list.m3u8",
            "movie.mp4.txt",
            "a\nb.mp4",
        ] {
            assert!(!supported(f))
        }
    }
}
