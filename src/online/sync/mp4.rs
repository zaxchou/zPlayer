//! Bounded timing-only reader for ordinary, unfragmented MP4 tx3g tracks.
//! Never decode samples. Skip unsupported edit lists, fragmented tracks,
//! oversized tables or malformed boxes rather than guessing their clock.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
const CAP: usize = super::MAX_CUES * 2 + 1;
fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
#[derive(Clone, Copy)]
struct Area {
    start: u64,
    end: u64,
}
impl Area {
    fn size(self) -> u64 {
        self.end - self.start
    }
    fn read(self, f: &mut File, n: usize) -> Option<Vec<u8>> {
        if n as u64 > self.size() {
            return None;
        }
        let mut data = vec![0; n];
        f.seek(SeekFrom::Start(self.start)).ok()?;
        f.read_exact(&mut data).ok()?;
        Some(data)
    }
    fn children(self, f: &mut File) -> Option<Vec<([u8; 4], Area)>> {
        let mut out = vec![];
        let mut cursor = self;
        while cursor.size() != 0 {
            if out.len() >= 128 {
                return None;
            }
            let h = cursor.read(f, 8)?;
            let (header, n) = match u32_at(&h, 0)? {
                0 => (8, cursor.size()),
                1 => (
                    16,
                    u64::from_be_bytes(cursor.read(f, 16)?[8..16].try_into().ok()?),
                ),
                n => (8, u64::from(n)),
            };
            if n < header || n > cursor.size() {
                return None;
            }
            out.push((
                h[4..8].try_into().ok()?,
                Area {
                    start: cursor.start + header,
                    end: cursor.start + n,
                },
            ));
            cursor.start += n;
        }
        Some(out)
    }
    fn child(self, f: &mut File, tag: &[u8; 4]) -> Option<Area> {
        self.children(f)?
            .into_iter()
            .find(|(t, _)| t == tag)
            .map(|(_, v)| v)
    }
}

fn times(f: &mut File, track: Area) -> Option<Vec<i64>> {
    let parts = track.children(f)?;
    let mdia = parts.iter().find(|(k, _)| k == b"mdia")?.1;
    let handler = mdia.child(f, b"hdlr")?.read(f, 12)?;
    if !matches!(&handler[8..12], b"sbtl" | b"subt" | b"text") {
        return None;
    }
    if let Some((_, edts)) = parts.iter().find(|(k, _)| k == b"edts") {
        let edit = edts.child(f, b"elst")?.read(f, 20)?;
        if edit[0] != 0
            || u32_at(&edit, 4)? != 1
            || u32_at(&edit, 12)? != 0
            || u32_at(&edit, 16)? != 65536
        {
            return None;
        }
    }
    let mdhd = mdia.child(f, b"mdhd")?.read(f, 24)?;
    let hz = u64::from(u32_at(
        &mdhd,
        match mdhd[0] {
            0 => 12,
            1 => 20,
            _ => return None,
        },
    )?);
    if hz == 0 {
        return None;
    }
    let table = mdia.child(f, b"minf")?.child(f, b"stbl")?;
    let desc = table.child(f, b"stsd")?.read(f, 16)?;
    if &desc[12..16] != b"tx3g" || u32_at(&desc, 4)? != 1 || table.child(f, b"ctts").is_some() {
        return None;
    }
    let sz = table.child(f, b"stsz")?;
    let h = sz.read(f, 12)?;
    let count = u32_at(&h, 8)? as usize;
    if !(24..=CAP).contains(&count) || u32_at(&h, 4)? != 0 {
        return None;
    }
    let sizes = sz.read(f, 12 + 4 * count)?;
    let ts = table.child(f, b"stts")?;
    let runs = u32_at(&ts.read(f, 8)?, 4)? as usize;
    if runs > count {
        return None;
    }
    let data = ts.read(f, 8 + 8 * runs)?;
    let mut result = vec![];
    let mut tick = 0u64;
    let mut idx = 0usize;
    for i in 0..runs {
        let n = u32_at(&data, 8 + i * 8)? as usize;
        if n > count - idx {
            return None;
        }
        let delta = u64::from(u32_at(&data, 12 + i * 8)?);
        for _ in 0..n {
            // Empty tx3g samples (two-byte zero length) mark gaps.
            if u32_at(&sizes, 12 + idx * 4)? > 2 && delta != 0 {
                result.push((tick * 1000 / hz) as i64);
            }
            idx += 1;
            tick += delta;
        }
    }
    (idx == count && result.len() <= super::MAX_CUES).then_some(result)
}

fn tracks(path: &Path) -> Option<Vec<Vec<i64>>> {
    if !path.extension()?.eq_ignore_ascii_case("mp4") {
        return None;
    }
    let mut f = File::open(path).ok()?;
    let root = Area {
        start: 0,
        end: f.metadata().ok()?.len(),
    };
    let moov = root.child(&mut f, b"moov")?.children(&mut f)?;
    if moov.iter().any(|(t, _)| t == b"mvex") {
        return None;
    }
    Some(
        moov.into_iter()
            .filter(|(t, _)| t == b"trak")
            .take(12)
            .filter_map(|(_, track)| times(&mut f, track).filter(|v| v.len() >= 24))
            .take(4)
            .collect(),
    )
}

// Sparse sign-only streams often precede the dialogue tracks. Prefer
// tracks covering the programme and limit the retained timelines per pick.
pub(super) fn references(path: &Path) -> Vec<Vec<i64>> {
    let mut refs = tracks(path).unwrap_or_default();
    refs.sort_by_key(|r| std::cmp::Reverse(r.len()));
    refs.dedup();
    refs
}
#[cfg(test)]
pub(super) fn reference(path: &Path) -> Option<Vec<i64>> {
    references(path).into_iter().next()
}
