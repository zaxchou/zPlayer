//! Matroska text timings from SeekHead and Cues only. No clusters, sample
//! decoding, external tools or scans. Unsupported indexes yield no evidence.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const INFO: u64 = 0x1549a966;
const TRACKS: u64 = 0x1654ae6b;
const CUES: u64 = 0x1c53bb6b;

fn uint(bytes: &[u8]) -> Option<u64> {
    (1..=8)
        .contains(&bytes.len())
        .then(|| bytes.iter().fold(0, |n, b| n << 8 | u64::from(*b)))
}
fn vint(data: &mut &[u8], id: bool) -> Option<u64> {
    let n = data.first()?.leading_zeros() as usize + 1;
    if n > if id { 4 } else { 8 } {
        return None;
    }
    let (raw, rest) = data.split_at_checked(n)?;
    *data = rest;
    let nval = uint(raw)?;
    if id {
        return Some(nval);
    }
    let mask = (1u64 << (7 * n)) - 1;
    let size = nval & mask;
    (size != mask).then_some(size) // no unknown lengths
}
fn element<'a>(buf: &mut &'a [u8]) -> Option<(u64, &'a [u8])> {
    let id = vint(buf, true)?;
    let len = usize::try_from(vint(buf, false)?).ok()?;
    let (v, rest) = buf.split_at_checked(len)?;
    *buf = rest;
    Some((id, v))
}
fn field(mut buf: &[u8], key: u64) -> Option<&[u8]> {
    let mut value = None;
    while !buf.is_empty() {
        let (id, data) = element(&mut buf)?;
        if id == key && value.replace(data).is_some() {
            return None;
        }
    }
    value
}

fn header(f: &mut File, at: u64, end: u64, expected: u64) -> Option<(u64, u64)> {
    let mut bytes = [0; 12];
    f.seek(SeekFrom::Start(at)).ok()?;
    f.read_exact(&mut bytes).ok()?;
    let mut slice = &bytes[..];
    if vint(&mut slice, true)? != expected {
        return None;
    }
    let size = vint(&mut slice, false)?;
    let start = at.checked_add((bytes.len() - slice.len()) as u64)?;
    (start.checked_add(size)? <= end).then_some((start, size))
}
fn read(f: &mut File, at: u64, end: u64, tag: u64, limit: u64) -> Option<Vec<u8>> {
    let (pos, n) = header(f, at, end, tag)?;
    if n > limit {
        return None;
    }
    let mut out = vec![0; n as usize];
    f.seek(SeekFrom::Start(pos)).ok()?;
    f.read_exact(&mut out).ok()?;
    Some(out)
}
fn offset(mut seeks: &[u8], key: u64) -> Option<u64> {
    let mut result = None;
    while !seeks.is_empty() {
        let (id, entry) = element(&mut seeks)?;
        if id == 0x4dbb
            && uint(field(entry, 0x53ab)?)? == key
            && result.replace(uint(field(entry, 0x53ac)?)?).is_some()
        {
            return None;
        }
    }
    result
}
fn text_tracks(mut data: &[u8]) -> Option<Vec<(u64, Vec<i64>)>> {
    let mut tracks = vec![];
    let mut seen = vec![];
    while !data.is_empty() {
        let (id, track) = element(&mut data)?;
        if id != 0xae {
            continue;
        }
        let num = uint(field(track, 0xd7)?)?;
        if num == 0 || seen.len() >= 64 || seen.contains(&num) {
            return None;
        }
        seen.push(num);
        if uint(field(track, 0x83)?)? != 17 || tracks.len() == 4 {
            continue;
        }
        if !matches!(
            field(track, 0x86)?,
            b"S_TEXT/UTF8" | b"S_TEXT/ASS" | b"S_TEXT/SSA" | b"S_TEXT/WEBVTT"
        ) {
            continue;
        }
        let mut children = track;
        let mut supported = true;
        while !children.is_empty() {
            let (id, value) = element(&mut children)?;
            match id {
                0x55aa | 0x56aa | 0x537f if uint(value)? != 0 => supported = false, // forced, delay, offset
                0x88 if uint(value)? == 0 => supported = false,
                0x23314f | 0x6d80 => supported = false, // custom track scale or encoding
                _ => {}
            }
        }
        if supported {
            tracks.push((num, vec![]))
        }
    }
    (!tracks.is_empty()).then_some(tracks)
}
fn times(
    mut cues: &[u8],
    mut tracks: Vec<(u64, Vec<i64>)>,
    scale: u64,
    segment_size: u64,
) -> Option<Vec<Vec<i64>>> {
    let mut count = 0;
    while !cues.is_empty() {
        let (id, mut point) = element(&mut cues)?;
        if id != 0xbb {
            continue;
        }
        count += 1;
        if count > 60_000 {
            return None;
        }
        let ticks = uint(field(point, 0xb3)?)?;
        let ms = (ticks.checked_mul(scale)? / 1_000_000) as i64;
        while !point.is_empty() {
            let (id, pos) = element(&mut point)?;
            if id != 0xb7 {
                continue;
            }
            let num = uint(field(pos, 0xf7)?)?;
            if let Some((_, v)) = tracks.iter_mut().find(|(n, _)| *n == num) {
                if uint(field(pos, 0xf1)?)? >= segment_size
                    || v.len() >= super::MAX_CUES
                    || v.last().is_some_and(|&last| last > ms)
                {
                    return None;
                }
                if v.last().is_none_or(|&last| ms - last >= 200) {
                    v.push(ms)
                }
            }
        }
    }
    Some(
        tracks
            .into_iter()
            .map(|(_, v)| v)
            .filter(|v| v.len() >= 90)
            .collect(),
    )
}
fn extract(path: &Path) -> Option<Vec<Vec<i64>>> {
    let mut f = File::open(path).ok()?;
    let end = f.metadata().ok()?.len();
    let doc = read(&mut f, 0, end, 0x1a45dfa3, 4096)?;
    if field(&doc, 0x4282)? != b"matroska" {
        return None;
    }
    let (pos, len) = header(&mut f, 0, end, 0x1a45dfa3)?;
    let (base, size) = header(&mut f, pos + len, end, 0x18538067)?;
    if base + size != end {
        return None;
    }
    let seek = read(&mut f, base, end, 0x114d9b74, 65536)?;
    let mut section = |id, max| read(&mut f, base.checked_add(offset(&seek, id)?)?, end, id, max);
    let tracks = text_tracks(&section(TRACKS, 262144)?)?;
    let mut scale = None;
    let info = section(INFO, 65536)?;
    let mut fields = &info[..];
    while !fields.is_empty() {
        let (id, data) = element(&mut fields)?;
        if id == 0x2ad7b1 && scale.replace(uint(data)?).is_some() {
            return None;
        }
    }
    let scale = scale.unwrap_or(1_000_000);
    if scale == 0 {
        return None;
    }
    times(&section(CUES, super::LIMIT)?, tracks, scale, size)
}
pub(super) fn references(path: &Path, duration: f64) -> Vec<Vec<i64>> {
    if !(360.0..=360000.0).contains(&duration) {
        return vec![];
    }
    let mut refs = extract(path).unwrap_or_default();
    refs.retain(|r| super::full_dialogue(r, duration));
    refs
}

#[test]
fn truncated_and_unknown_sizes_never_produce_evidence() {
    for b in [&[0][..], &[0xa0, 0xff], &[0xa0, 0x82, 1], &[0xa0, 1, 0, 0]] {
        assert!(element(&mut &b[..]).is_none());
    }
    assert!(field(&[0xb3, 0x81, 1, 0xb3, 0x81, 2], 0xb3).is_none());
    assert!(
        times(
            &[0xbb, 0x83, 0xb3, 0x81, 2],
            vec![(1, vec![])],
            u64::MAX,
            100
        )
        .is_none()
    );
}
#[test]
#[ignore = "Matroska remuxes with English UTF8 and ASS subtitle cues"]
fn real_mkv_evidence() {
    let root = std::path::PathBuf::from(std::env::var_os("ZPLAYER_MKV_FIXTURES").unwrap());
    for (name, dur) in [("snow", 4246.), ("cut", 5300.)] {
        let path = root.join(format!("{name}.mkv"));
        let refs = references(&path, dur);
        eprintln!(
            "{name} indexed {:?}",
            refs.iter().map(Vec::len).collect::<Vec<_>>()
        );
        assert_eq!(refs.len(), 1);
        let orig =
            super::starts(&std::fs::read_to_string(root.join(format!("{name}.srt"))).unwrap());
        let result = super::evaluate(&orig, &refs, dur).unwrap();
        assert!(result.is_some());
        let end = orig[orig.len() - 1];
        let wrong = orig.iter().rev().map(|v| end - v).collect::<Vec<_>>();
        assert!(super::evaluate(&wrong, &refs, dur).is_err());
    }
}
