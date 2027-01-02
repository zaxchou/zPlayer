//! Only complete, reviewed, single-episode releases at immutable revisions.
//! No directory lookup, query-derived paths, credentials or bundled captions.
use super::{Candidate, Target, edition::Edition, matching, providers::encode};

mod catalog;
use catalog::RELEASES;
pub(super) const RAW: &str = "https://raw.githubusercontent.com/";

struct Release {
    id: &'static str,
    title: &'static str,
    year: &'static str,
    aliases: &'static [&'static str],
    season: u32,
    repo: &'static str,
    team: &'static str,
    source: &'static str,
    path: &'static str,
    // Episode 1 is slot 0. A zero explicitly excludes an unreviewed episode.
    checks: &'static [u64],
}

fn encoded(path: &str) -> String {
    path.split('/').map(encode).collect::<Vec<_>>().join("/")
}

impl Release {
    fn check(&self, ep: u32) -> Option<u64> {
        self.checks
            .get(ep.checked_sub(1)? as usize)
            .copied()
            .filter(|&n| n != 0)
    }

    fn url(&self, ep: u32) -> String {
        let file = self.path.replace('#', &format!("{ep:02}"));
        format!("{RAW}{}/{}", self.repo, encoded(&file))
    }

    fn expected(&self, remote: &str) -> Option<u64> {
        let path = remote.strip_prefix(self.repo)?.strip_prefix('/')?;
        let (before, after) = self.path.split_once('#')?;
        let number = path
            .strip_prefix(&encoded(before))?
            .strip_suffix(&encoded(after))?;
        if number.len() != 2 || !number.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        self.check(number.parse().ok()?)
    }
}

// Detect mixed-up or truncated responses before decoding. This short checksum
// is not authentication. HTTPS and the pinned revision identify the source.
fn checksum(bytes: &[u8]) -> u64 {
    u64::from_be_bytes(md5::compute(bytes).0[..8].try_into().unwrap())
}

pub(super) fn verified(url: &str, bytes: &[u8]) -> bool {
    url.strip_prefix(RAW)
        .and_then(|path| RELEASES.iter().find_map(|r| r.expected(path)))
        .is_some_and(|n| checksum(bytes) == n)
}

pub(super) fn alias(title: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let r = RELEASES.iter().find(|r| r.aliases.contains(&title))?;
    Some((r.id, r.title, r.year))
}

pub(super) fn candidate(
    id: &str,
    season: u32,
    ep: u32,
    name: &str,
    lang: &str,
) -> Option<Candidate> {
    if !lang.starts_with("zh") {
        return None;
    }
    let r = RELEASES
        .iter()
        .find(|r| r.id == id && r.season == season && r.check(ep).is_some())?;
    let (title, year) = name.strip_suffix(')')?.rsplit_once(" (")?;
    if year != r.year || super::index::normalized(title) != super::index::normalized(r.title) {
        return None;
    }
    let mut row = Candidate::new(
        format!(
            "简体中文 · {} S{season:02}E{ep:02}  {name} {}",
            r.team, r.source
        )
        .trim_end()
        .into(),
        Target::Chinese(r.url(ep)),
    );
    row.priority = Some(matching::language_rank("简体中文", lang));
    row.edition = Edition::parse(r.source);
    Some(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn reviewed_paths_are_unique_and_never_inferred() {
        let mut paths = HashSet::new();
        let mut episodes = HashSet::new();
        let mut aliases = HashSet::new();
        let mut checks = HashSet::new();
        for r in RELEASES {
            for &name in r.aliases {
                assert!(aliases.insert(name));
                assert_eq!(super::super::index::normalized(name), name);
                assert_eq!(alias(name), Some((r.id, r.title, r.year)));
            }
            let name = format!("{} ({})", r.title, r.year);
            let s = r.season;
            let n = r.checks.len() as u32;
            assert!(n <= 99 && n > 0);
            for (season, e) in [(s, 0), (0, 1), (99, 1), (s, 100), (s, u32::MAX)] {
                assert!(candidate(r.id, season, e, &name, "zh-CN").is_none());
            }
            for e in 1..=n {
                let row = candidate(r.id, s, e, &name, "zh-CN");
                let url = r.url(e);
                let remote = url.strip_prefix(RAW).unwrap();
                assert_eq!(r.expected(remote), r.check(e));
                if r.check(e).is_none() {
                    assert_ne!(row.map(|v| v.target), Some(Target::Chinese(url)));
                    continue;
                }
                assert!(episodes.insert((r.id, s, e)));
                assert!(candidate(r.id, s, e, &name, "en").is_none());
                assert!(candidate(r.id, s, e, &format!("Other ({})", r.year), "zh").is_none());
                assert!(candidate(r.id, s, e, &format!("{} (1900)", r.title), "zh").is_none());
                assert!(checks.insert(r.check(e)), "duplicate episode content {url}");
                assert_eq!(row.unwrap().target, Target::Chinese(url.clone()));
                assert!(url.ends_with(".ass") && paths.insert(url));
            }
        }
        assert_eq!(paths.len(), 475);
        assert!(candidate("tt0000000", 1, 2, "Oshi No Ko (2023)", "zh").is_none());
        assert!(candidate("tt21030032", 1, 4, "Oshi No Ko (2023)", "zh").is_none());
        assert!(
            candidate(
                "tt13293588",
                3,
                5,
                "Mushoku Tensei: Jobless Reincarnation (2021)",
                "zh"
            )
            .is_none()
        );
    }

    #[test]
    fn reject_unlisted_paths_and_wrong_response() {
        let r = &RELEASES[0];
        let url = r.url(1);
        for bad in [
            url.replace("01%5D", "00%5D"),
            url.replace("01%5D", "+1%5D"),
            url.replace("01%5D", "001%5D"),
            url.replace(r.repo, "fake"),
            format!("{url}?other"),
        ] {
            assert_eq!(r.expected(bad.strip_prefix(RAW).unwrap()), None);
        }
        assert!(!verified(&url, b"[Script Info]\n"));
    }
}

#[test]
#[ignore = "Check pinned public trees, metadata and a non-premiere per series. Set ZPLAYER_VERIFY_ALL for all files."]
fn verify_release_index() {
    use super::{Reply, http, load};
    use std::path::Path;
    let json = |url: &str| {
        serde_json::from_slice::<serde_json::Value>(
            &http::fetch(url, "", None).unwrap_or_else(|e| panic!("{url} {e:?}")),
        )
        .unwrap()
    };
    let mut repos = std::collections::HashMap::new();
    let mut roots = std::collections::HashMap::new();
    let mut paths = 0;
    let mut loaded = 0;
    for r in RELEASES {
        // The full archive exceeds our response budget. Verify its root at
        // the pinned revision, then use the tree ID of the reviewed folder.
        let (project, rev) = r.repo.rsplit_once('/').unwrap();
        let folder = if r.repo == catalog::BIPY {
            r.path.split_once('/').unwrap().0
        } else {
            ""
        };
        let tree = repos.entry((r.repo, folder)).or_insert_with(|| {
            let mut sha = rev.to_owned();
            if !folder.is_empty() {
                let root = roots.entry(r.repo).or_insert_with(|| {
                    json(&format!(
                        "https://api.github.com/repos/{project}/git/trees/{rev}"
                    ))
                });
                assert_eq!(root["sha"], rev);
                assert_eq!(root["truncated"], false);
                let dir = root["tree"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|e| e["type"] == "tree" && e["path"] == folder)
                    .unwrap();
                sha = dir["sha"].as_str().unwrap().to_owned();
                assert!(sha.len() == 40 && sha.bytes().all(|c| c.is_ascii_hexdigit()));
            }
            let tree = json(&format!(
                "https://api.github.com/repos/{project}/git/trees/{sha}?recursive=1"
            ));
            assert_eq!(tree["sha"], sha);
            assert_eq!(tree["truncated"], false);
            tree
        });
        let id = r.id;
        let s = r.season;
        let meta = json(&format!(
            "https://v3-cinemeta.strem.io/meta/series/{id}.json"
        ));
        let m = &meta["meta"];
        assert_eq!(m["id"], id);
        assert_eq!(m["type"], "series");
        let name = format!(
            "{} ({})",
            m["name"].as_str().unwrap(),
            &m["releaseInfo"].as_str().unwrap()[..4]
        );
        let mut sampled = false;
        for ep in 1..=r.checks.len() as u32 {
            if r.check(ep).is_none() {
                continue;
            }
            let row = candidate(id, s, ep, &name, "zh-CN").unwrap_or_else(|| panic!("{id} {name}"));
            assert!(
                m["videos"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v["season"] == s
                        && v["number"] == ep
                        && v["id"] == format!("{id}:{s}:{ep}"))
            );
            let path = r
                .path
                .strip_prefix(folder)
                .unwrap()
                .trim_start_matches('/')
                .replace('#', &format!("{ep:02}"));
            assert!(
                tree["tree"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v["type"] == "blob"
                        && v["path"] == path
                        && v["size"].as_u64().is_some_and(|n| n > 0 && n <= 2_097_152)),
                "{path}"
            );
            paths += 1;
            if std::env::var_os("ZPLAYER_VERIFY_ALL").is_some() || (!sampled && ep >= 2) {
                let duration = sample_duration(id, ep);
                assert!(
                    matches!(
                        load(row.target, row.label, Path::new(""), duration),
                        Ok(Reply::Loaded(_))
                    ),
                    "{id} S{s}E{ep} rejected"
                );
                eprintln!("{id} S{s:02}E{ep:02} OK");
                sampled = true;
                loaded += 1;
                std::thread::sleep(std::time::Duration::from_millis(550));
            }
        }
        assert!(sampled);
    }
    eprintln!("paths={paths} verified={loaded}");
}

#[cfg(test)]
fn sample_duration(id: &str, ep: u32) -> f64 {
    // Approximate screening lengths only. Playback always uses the actual file.
    60. * f64::from(match (id, ep) {
        ("tt21030032", 1) => 82,
        ("tt33309549", 1) => 48,
        ("tt34119820" | "tt1847445", _) => 23,
        ("tt2575684", _) => 25,
        ("tt5607616", 13) => 29,
        ("tt5607616", 19) => 41,
        _ => 24,
    })
}

#[test]
#[ignore = "ZPLAYER_RELEASE_FILES points to unchanged, locally reviewed {id}-{season}-{episode}.ass files"]
fn review_local_releases() {
    use super::{decode_bom, fits_duration, format_of, sync};
    let dir = std::path::PathBuf::from(std::env::var_os("ZPLAYER_RELEASE_FILES").unwrap());
    let mut count = 0;
    for r in RELEASES {
        let episodes: Vec<_> = (1..=r.checks.len() as u32)
            .filter(|&ep| r.check(ep).is_some())
            .collect();

        for (i, &ep) in episodes.iter().enumerate() {
            let file = dir.join(format!("{}-{}-{ep}.ass", r.id, r.season));
            let bytes = std::fs::read(&file).unwrap();
            assert!(verified(&r.url(ep), &bytes), "{file:?}");
            let swapped = if episodes.len() > 1 {
                episodes[(i + 1) % episodes.len()]
            } else {
                1
            };
            let other = RELEASES
                .iter()
                .find(|v| v.id == r.id && v.season == r.season && v.check(swapped).is_some())
                .unwrap();
            assert_ne!(swapped, ep);
            assert!(!verified(&other.url(swapped), &bytes), "{file:?}");
            let data = decode_bom(&bytes).unwrap();
            assert!(format_of(&data).is_ok());
            let text = std::str::from_utf8(&data).unwrap();
            let cues = sync::starts(text);
            let duration = sample_duration(r.id, ep);
            assert!(
                fits_duration(&cues, duration) && sync::reviewed_dialogue(text, duration, &cues),
                "{file:?}"
            );
            eprintln!(
                "{} S{:02}E{ep:02} cues={} swap={swapped} rejected",
                r.id,
                r.season,
                cues.len()
            );
            count += 1;
        }
    }
    eprintln!("accepted={count} swapped_rejected={count}");
}
