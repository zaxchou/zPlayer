//! Opt-in per-file track choices. No network URLs, filenames or external track IDs.
use crate::{mpv::Mpv, settings};
fn rows(
    m: &Mpv,
    restoring: bool,
    known_id: Option<u64>,
) -> Option<(u64, std::path::PathBuf, String)> {
    let db = settings::directory().ok()?.join("tracks.ini");
    let text = settings::read_small(&db, 16384).unwrap_or_default();
    if restoring && text.is_empty() {
        return None;
    }
    let path = m.get(c"path");
    if path.starts_with("//") || path.starts_with(r"\\") {
        return None;
    }
    let id = known_id.or_else(|| settings::video_id(&path))?;
    Some((id, db, text))
}
fn read(text: &str, id: u64) -> [i32; 2] {
    text.lines()
        .find_map(|line| {
            let (key, pair) = line.split_once('=')?;
            if key.parse::<u64>().ok()? != id {
                return None;
            }
            let (a, b) = pair.split_once(',')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        })
        .unwrap_or([-1, -1])
}
fn merge(text: &str, id: u64, sub: bool, v: i32) -> String {
    let mut pair = read(text, id);
    pair[sub as usize] = v;
    let prefix = format!("{id}=");
    let mut out = format!("{prefix}{},{}\n", pair[0], pair[1]);
    for line in text
        .lines()
        .filter(|l| l.len() < 64 && !l.starts_with(&prefix))
        .take(127)
    {
        out.push_str(line);
        out.push('\n');
    }
    out
}
pub fn store(m: &Mpv, sub: bool, id: i32) {
    let Some((key, path, text)) = rows(m, false, None) else {
        return;
    };
    let v = if id > 0 && !m.embedded(sub, id) {
        -1
    } else {
        id
    };
    let _ = settings::write(&path, &merge(&text, key, sub, v));
}
pub fn startup(
    m: &Mpv,
    remember: bool,
    explicit: bool,
    known_id: Option<u64>,
) -> Option<crate::mpv::VideoHint> {
    let [audio, sub] = remember
        .then(|| rows(m, true, known_id))
        .flatten()
        .map(|(key, _, text)| read(&text, key))
        .unwrap_or([-1, -1]);
    let sub = if explicit { -1 } else { sub };
    let (video, [audio_ok, sub_ok]) = m.startup_tracks([audio, sub]);
    if audio_ok {
        let _ = m.cmd(&["set", "file-local-options/aid", &audio.to_string()]);
    }
    if sub == 0 {
        let _ = m.cmd(&["set", "file-local-options/sub-visibility", "no"]);
    } else if sub_ok {
        let _ = m.cmd(&["set", "file-local-options/sid", &sub.to_string()]);
        let _ = m.cmd(&["set", "file-local-options/sub-visibility", "yes"]);
    }
    video
}
#[test]
fn track_choices_stay_independent_bounded_and_file_local() {
    let mut data = String::new();
    for id in 0..200 {
        data = merge(&data, id, false, 3);
    }
    data = merge(&data, 198, true, 0);
    assert_eq!(read(&data, 198), [3, 0]);
    assert_eq!(read(&data, 199), [3, -1]);
    assert_eq!(read(&data, 1), [-1, -1]);
    assert_eq!(data.lines().count(), 128);
    assert_eq!(read("22=bad,3", 22), [-1, -1]);
}
