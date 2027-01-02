//! TheSubtitleDB public addon. Only send the resolved work and episode ID.
//! The public configuration encodes {"l":["zh","ze","zt"],"h":"include","n":50,"p":3}.
//! No tokens, API keys, raw file names or local duration in the request.
use super::{Candidate, FAILED, Result, Target, http, matching};
use serde_json::Value;
const BASE: &str = "https://api.thesubtitledb.org/integrations/stremio/";
const CONFIG: &str = "eyJsIjpbInpoIiwiemUiLCJ6dCJdLCJoIjoiaW5jbHVkZSIsIm4iOjUwLCJwIjozfQ";
fn valid(url: &str) -> bool {
    let Some(id) = url
        .strip_prefix(BASE)
        .and_then(|s| s.strip_prefix("s/"))
        .and_then(|s| s.strip_suffix(".vtt"))
    else {
        return false;
    };
    (12..=80).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
}
pub(super) fn lookup(
    resource: &str,
    name: &str,
    episode: Option<(u32, u32)>,
    lang: &str,
) -> Result<Vec<Candidate>> {
    let url = format!("{BASE}{CONFIG}/subtitles/{resource}.json");
    let data: Value = serde_json::from_slice(&http::fetch(&url, "", None)?).map_err(|_| FAILED)?;
    let mut out = Vec::new();
    let suffix = episode.map_or(String::new(), |(s, e)| format!(" S{s:02}E{e:02}"));
    for sub in data["subtitles"].as_array().ok_or(FAILED)?.iter().take(12) {
        let hint = match sub["lang"].as_str() {
            Some("chi" | "zho" | "zh") => "中文",
            Some("Chinese (Traditional)" | "zht") => "繁體中文",
            Some("Chinese and English" | "zhe") => "中英双语",
            _ => continue,
        };
        let Some(url) = sub["url"].as_str().filter(|s| valid(s)) else {
            continue;
        };
        let mut row = Candidate::new(
            format!("{hint} · DB{}{}  {name}", out.len() + 1, suffix),
            Target::Chinese(url.to_owned()),
        );
        row.priority = Some(matching::language_rank(hint, lang));
        out.push(row);
    }
    Ok(out)
}

#[cfg(test)]
#[test]
fn hosts_and_paths_are_exact() {
    assert!(valid(&format!("{BASE}s/0123456789-_aa.vtt")));
    for url in [
        "https://api.thesubtitledb.org.example.org/integrations/stremio/s/0123456789-_aa.vtt",
        "https://api.thesubtitledb.org/integrations/stremio/s/../../otherpath.vtt",
        "https://api.thesubtitledb.org/integrations/stremio/s/0123456789-_aa.vtt?next=x",
    ] {
        assert!(!valid(url));
    }
}
