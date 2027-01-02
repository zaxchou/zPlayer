//! Anonymous Stremio configuration. Only the verified episode ID is sent.
//! No translation, accounts, filename, fingerprint or video. Only accept
//! SubDL-backed SRT responses from the public addon's own HTTPS endpoint.
use super::{Candidate, FAILED, Result, Target, http, matching};
use serde_json::Value;

const BASE: &str = "https://rosettasubs.mwatney.com/";
// Generated with the public configure page. zho, AI off, proxy on, no ad edits.
const CONFIG: &str = "eyJsYW5ndWFnZXMiOlsiemhvIl0sInByb3ZpZGVycyI6WyJzdWJkbCIsIm9wZW5zdWJ0aXRsZXMiXSwiYWlNb2RlIjoib2ZmIiwicHJveHlTdWJ0aXRsZXMiOnRydWUsImluY2x1ZGVIZWFyaW5nSW1wYWlyZWQiOnRydWUsInJlbW92ZUFkcyI6ZmFsc2UsImR1YWxTdWJ0aXRsZXMiOmZhbHNlLCJkdWFsU3VidGl0bGVzTmF0aXZlTGFuZyI6ImVuZyJ9";
const PREFIX: &str = "https://rosettasubs.mwatney.com/sub/";

// Read the addon's URL-safe JSON envelope as *untrusted* metadata. Never
// follow the inner URL or construct new download links from its fields.
fn envelope(encoded: &str) -> Option<Value> {
    if encoded.is_empty() || encoded.len() > 3072 || encoded.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(encoded.len() * 3 / 4);
    let (mut acc, mut bits) = (0u16, 0);
    for b in encoded.bytes() {
        let n = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        acc = acc << 6 | u16::from(n);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if acc != 0 {
        return None;
    }
    serde_json::from_slice(&out).ok()
}

fn inspect(url: &str) -> Option<Value> {
    envelope(url.strip_prefix(PREFIX)?.strip_suffix(".srt")?)
}

fn release(v: &Value) -> Option<&str> {
    let s = v["rn"].as_str()?.trim();
    (!s.is_empty() && s.len() <= 320 && !matching::ambiguous_episode(s)).then_some(s)
}

pub(super) fn needs_reference(url: &str) -> bool {
    url.starts_with(PREFIX)
        && inspect(url).is_none_or(|v| release(&v).and_then(matching::episode).is_none())
}

fn valid(meta: &Value, id: &str, s: u32, e: u32) -> Option<bool> {
    if meta["id"] != id
        || meta["l"] != "zho"
        || meta["se"] != s
        || meta["ep"] != e
        || meta["f"] != "zip"
    {
        return None;
    }
    for key in ["u", "fb"] {
        if key == "fb" && meta[key].is_null() {
            continue;
        }
        let file = meta[key]
            .as_str()?
            .strip_prefix("https://dl.subdl.com/subtitle/")?
            .strip_suffix(".zip")?;
        if file.is_empty() || !file.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            return None;
        }
    }
    let name = release(meta)?;
    if !super::edition::Edition::parse(name).safe() {
        return None;
    }
    match matching::episode(name) {
        Some((_, Some(a), b)) if a == s && b == e => Some(true),
        None => Some(false),
        _ => None,
    }
}

pub(super) fn supplement(
    id: &str,
    s: u32,
    e: u32,
    name: &str,
    rows: &mut Vec<Candidate>,
) -> Result<()> {
    let url = format!("{BASE}{CONFIG}/subtitles/series/{id}:{s}:{e}.json");
    let data: Value = serde_json::from_slice(&http::fetch(&url, "", None)?).map_err(|_| FAILED)?;
    let mut count = 0;
    for sub in data["subtitles"].as_array().ok_or(FAILED)?.iter().take(12) {
        if sub["lang"] != "zho" || !sub["id"].as_str().is_some_and(|v| v.starts_with("subdl-")) {
            continue;
        }
        let Some(url) = sub["url"].as_str() else {
            continue;
        };
        let Some(meta) = inspect(url) else { continue };
        match valid(&meta, id, s, e) {
            Some(true) => {
                count += 1;
                let mut row = Candidate::new(
                    format!("中文 · RS{count} S{s:02}E{e:02}  {name}"),
                    Target::Chinese(url.to_owned()),
                );
                row.priority = Some(2);
                row.edition = super::edition::Edition::parse(release(&meta).unwrap());
                rows.push(row);
            }
            Some(false) => {
                // Pack names do not establish an episode. Keep these out of
                // the visible list and require a second source's cue timeline.
                if let Some(primary) = rows.first_mut()
                    && primary.corroborate.is_none()
                    && matches!(&primary.target,Target::Chinese(u) if u.starts_with("https://api.thesubtitledb.org/"))
                {
                    let mut pack = Candidate::new(
                        format!("中文 · RS S{s:02}E{e:02}  {name}"),
                        Target::Chinese(url.to_owned()),
                    );
                    pack.edition = super::edition::Edition::parse(release(&meta).unwrap());
                    primary.corroborate = Some(Box::new(pack));
                }
            }
            None => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_requires_exact_episode_and_host() {
        let mut v = serde_json::json!({"id":"tt1234567","se":1,"ep":3,"l":"zho","rn":"Series S01E03","f":"zip","u":"https://dl.subdl.com/subtitle/123-456.zip"});
        let check = |v: &Value| valid(v, "tt1234567", 1, 3);
        assert_eq!(check(&v), Some(true));
        for (k, value) in [
            ("rn", "Series S01E04"),
            ("rn", "Series S01E03E04"),
            ("rn", "Series S02E03"),
            ("id", "tt1234568"),
            ("l", "eng"),
            ("fb", "https://example.org/123.zip"),
        ] {
            let mut wrong = v.clone();
            wrong[k] = value.into();
            assert_eq!(check(&wrong), None);
        }
        v["rn"] = "season pack".into();
        assert_eq!(check(&v), Some(false));
        assert!(inspect("https://example.invalid/sub/e30.srt").is_none());
        assert!(inspect(&format!("{PREFIX}e30.srt?next=x")).is_none());
        assert!(envelope("a").is_none());
        assert_eq!(envelope(CONFIG).unwrap()["aiMode"], "off");
    }
}
