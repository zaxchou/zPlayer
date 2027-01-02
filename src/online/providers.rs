use super::matching::{self, language_rank};
use super::{AUTH, Candidate, FAILED, LOCAL, Result, Source, Target, http};
use serde_json::Value;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

fn sample(file: &mut File, pos: u64, buffer: &mut [u8]) -> Result<()> {
    file.seek(SeekFrom::Start(pos))
        .and_then(|_| file.read_exact(buffer))
        .map_err(|_| LOCAL)
}

fn fingerprint(source: Source, file: &mut File, len: u64) -> Result<String> {
    match source {
        Source::Shooter if len >= 12288 => {
            let mut buffer = [0; 4096];
            let mut parts = Vec::new();
            for offset in [4096, len / 3 * 2, len / 3, len - 8192] {
                sample(file, offset, &mut buffer)?;
                parts.push(format!("{:x}", md5::compute(buffer)));
            }
            Ok(parts.join(";"))
        }
        Source::Open if len >= 131072 => {
            let mut sum = len;
            let mut buffer = vec![0; 65536];
            for offset in [0, len - 65536] {
                sample(file, offset, &mut buffer)?;
                for chunk in buffer.chunks_exact(8) {
                    sum = sum.wrapping_add(u64::from_le_bytes(chunk.try_into().unwrap()));
                }
            }
            Ok(format!("{sum:016x}"))
        }
        _ => Err(LOCAL),
    }
}

pub(super) fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn header(source: Source) -> Result<String> {
    let (var, prefix) = match source {
        Source::Shooter => return Ok(String::new()),
        Source::Open => ("ZPLAYER_OPENSUBTITLES_KEY", "Api-Key: "),
        Source::Assrt => ("ZPLAYER_ASSRT_TOKEN", "Authorization: Bearer "),
    };
    let key = std::env::var(var).map_err(|_| AUTH)?;
    if key.is_empty() || key.len() > 256 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(AUTH);
    }
    Ok(format!("{prefix}{key}"))
}

fn json(bytes: &[u8]) -> Result<Value> {
    serde_json::from_slice(bytes).map_err(|_| FAILED)
}

fn field<'a>(v: &'a Value, name: &str) -> &'a str {
    v[name].as_str().unwrap_or("").trim()
}

// Server links never inherit an API header. Reject ports, credentials, IPs,
// other origins and redirects. Some providers still return http links.
fn link(source: Source, raw: &str) -> Option<String> {
    let rest = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let domains: &[&str] = match source {
        Source::Shooter => &["shooter.cn", "shooter.com.cn"],
        Source::Open => &["opensubtitles.com", "opensubtitles.org"],
        Source::Assrt => &["assrt.net"],
    };
    if raw.len() > 8192
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        || !domains.iter().any(|d| {
            host == *d
                || host
                    .strip_suffix(d)
                    .is_some_and(|prefix| prefix.ends_with('.'))
        })
        || path.is_empty()
        || raw.contains(['"', '\\', '#'])
        || raw.chars().any(char::is_control)
    {
        return None;
    }
    Some(format!("https://{}", rest.replace(' ', "%20")))
}

fn extension(name: &str) -> Option<&'static str> {
    ["srt", "ass", "ssa", "vtt"]
        .into_iter()
        .find(|ext| name.eq_ignore_ascii_case(ext))
}

fn shooter_form(hash: &str, language: &str) -> String {
    // A literal semicolon may be parsed as a form delimiter by Shooter.
    // That looks just like an unmatched video (HTTP 200, single 0xff byte).
    let lang = if language.starts_with("zh") {
        "Chn"
    } else {
        "Eng"
    };
    format!(
        "filehash={}&pathinfo=video.mkv&format=json&lang={lang}",
        encode(hash)
    )
}

fn lookup_shooter(hash: &str, language: &str) -> Result<Vec<Candidate>> {
    shooter(&http::fetch(
        "https://www.shooter.cn/api/subapi.php",
        "",
        Some(&shooter_form(hash, language)),
    )?)
}

fn shooter(data: &[u8]) -> Result<Vec<Candidate>> {
    if data == [0xff] {
        return Ok(vec![]);
    }
    let response = json(data)?;
    let mut out = vec![];
    for group in response.as_array().ok_or(FAILED)? {
        for item in group["Files"].as_array().into_iter().flatten() {
            if let (Some(ext), Some(url)) = (
                extension(field(item, "Ext")),
                link(Source::Shooter, field(item, "Link")),
            ) {
                let delay = group["Delay"]
                    .as_i64()
                    .unwrap_or(0)
                    .clamp(-600_000, 600_000);
                let mut label = ext.to_ascii_uppercase();
                if delay != 0 {
                    label.push_str(&format!("   {delay:+} ms"));
                }
                let desc = field(group, "Desc");
                if !desc.is_empty() {
                    label.push_str("   ");
                    label.push_str(desc);
                }
                out.push(Candidate::new(label, Target::Url(url, delay)));
            }
        }
    }
    Ok(out)
}

fn opensub(data: &[u8], preferred: &str) -> Result<Vec<Candidate>> {
    let response = json(data)?;
    let mut out = Vec::new();
    for sub in response["data"].as_array().ok_or(FAILED)? {
        let attrs = &sub["attributes"];
        // The API also returns text matches when an exact lookup misses.
        if attrs["moviehash_match"] != true {
            continue;
        }
        let lang = field(attrs, "language");
        for file in attrs["files"].as_array().into_iter().flatten() {
            if let Some(id) = file["file_id"].as_u64() {
                out.push((
                    !lang.eq_ignore_ascii_case(preferred),
                    Candidate::new(
                        format!("{lang}   {}", field(file, "file_name")),
                        Target::Open(id),
                    ),
                ));
            }
        }
    }
    out.sort_by_key(|item| item.0);
    Ok(out.into_iter().map(|(_, item)| item).collect())
}

fn assrt(data: &[u8], name: &str, detail: bool) -> Result<Vec<Candidate>> {
    let response = json(data)?;
    match response["status"].as_i64() {
        Some(0) => (),
        Some(20001 | 20002 | 30900) => return Err(AUTH),
        _ => return Err(FAILED),
    }
    let compatible = |other: &str| matching::compatible(name, other);
    let mut out = vec![];
    for item in response["sub"]["subs"].as_array().ok_or(FAILED)? {
        if !detail {
            let release = field(item, "videoname");
            let title = if release.is_empty() && field(item, "title").is_empty() {
                field(item, "native_name")
            } else if release.is_empty() {
                field(item, "title")
            } else {
                release
            };
            if let Some(id) = item["id"]
                .as_u64()
                .filter(|_| !title.is_empty() && compatible(title))
            {
                out.push(Candidate::new(
                    format!("{}   {title}", field(item, "subtype")),
                    Target::Assrt(id),
                ));
            }
            continue;
        }
        // Let the user select a language or episode within a pack. Never
        // extract an archive or use a remote filename as a local path.
        let files = item["filelist"]
            .as_array()
            .map(Vec::as_slice)
            .filter(|a| !a.is_empty())
            .unwrap_or(std::slice::from_ref(item));
        for file in files {
            let filename = if file["f"].is_string() {
                field(file, "f")
            } else {
                field(file, "filename")
            };
            if filename
                .rsplit_once('.')
                .and_then(|(_, ext)| extension(ext))
                .is_none()
                || !compatible(filename)
            {
                continue;
            }
            if let Some(url) = link(Source::Assrt, field(file, "url")) {
                out.push(Candidate::new(filename.to_owned(), Target::Url(url, 0)));
            }
        }
    }
    Ok(out)
}

fn search(path: &Path, source: Source, lang: &str, query: &str) -> Result<Vec<Candidate>> {
    let meta = path.metadata().map_err(|_| LOCAL)?;
    if !meta.is_file() {
        return Err(LOCAL);
    }
    let auth = header(source)?;
    if source == Source::Assrt {
        let name = path.file_stem().and_then(|s| s.to_str()).ok_or(LOCAL)?;
        let url = format!(
            "https://api.assrt.net/v1/sub/search?q={}&cnt=12",
            encode(query)
        );
        return assrt(&http::fetch(&url, &auth, None)?, name, false);
    }
    let hash = fingerprint(
        source,
        &mut File::open(path).map_err(|_| LOCAL)?,
        meta.len(),
    )?;
    let url = format!(
        "https://api.opensubtitles.com/api/v1/subtitles?moviehash={hash}&moviehash_match=only"
    );
    opensub(&http::fetch(&url, &auth, None)?, lang)
}

pub(super) fn configured(source: Source) -> bool {
    header(source).is_ok()
}

// No account or filename required. Try the preferred language first and use
// the other supported catalog only on a genuine miss. Keep errors distinct.
fn select_sources(
    lang: &str,
    use_open: bool,
    mut lookup: impl FnMut(Source, &str) -> Result<Vec<Candidate>>,
) -> Result<Vec<Candidate>> {
    let mut primary = lookup(Source::Shooter, lang);
    if primary.as_ref().is_ok_and(Vec::is_empty) {
        primary = lookup(
            Source::Shooter,
            if lang.starts_with("zh") {
                "en"
            } else {
                "zh-CN"
            },
        );
    }
    if use_open && !primary.as_ref().is_ok_and(|rows| !rows.is_empty()) {
        match lookup(Source::Open, lang) {
            Ok(rows) if !rows.is_empty() => return Ok(rows),
            Err(_) if primary.is_ok() => return Err(FAILED),
            _ => (),
        }
    }
    primary
}

pub(super) fn find(
    path: &Path,
    title: Option<&str>,
    lang: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<Candidate>> {
    let meta = path.metadata().map_err(|_| LOCAL)?;
    if !meta.is_file() || cancelled() {
        return Err(LOCAL);
    }
    if let Some(query) = title {
        let mut failed = false;
        let mut extra = Vec::new();
        if configured(Source::Assrt) {
            match search(path, Source::Assrt, lang, query) {
                Ok(rows) => extra = rows,
                Err(_) => failed = true,
            }
        }
        if cancelled() {
            return Err(FAILED);
        }
        match super::catalog::lookup(query, lang, meta.len(), &cancelled) {
            Ok(mut rows) if !extra.is_empty() => {
                rows.extend(extra);
                return Ok(rows);
            }
            Err(_) if !extra.is_empty() => return Ok(extra),
            Ok(rows) if rows.is_empty() && failed => return Err(FAILED),
            result => return result,
        }
    }
    let hash = fingerprint(
        Source::Shooter,
        &mut File::open(path).map_err(|_| LOCAL)?,
        meta.len(),
    )?;
    fingerprint_results(
        path,
        lang,
        configured(Source::Open),
        cancelled,
        |provider, language| {
            if provider == Source::Open {
                return search(path, provider, language, "");
            }
            lookup_shooter(&hash, language)
        },
    )
}

fn fingerprint_results(
    path: &Path,
    lang: &str,
    use_open: bool,
    cancelled: impl Fn() -> bool,
    mut lookup: impl FnMut(Source, &str) -> Result<Vec<Candidate>>,
) -> Result<Vec<Candidate>> {
    let mut nearby = None;
    let result = select_sources(lang, use_open, |provider, language| {
        if cancelled() {
            return Err(FAILED);
        }
        // Only after the preferred fingerprint missed. Don't let an English
        // fallback hide a matching Chinese sidecar, or scan a directory twice.
        if provider == Source::Shooter && lang.starts_with("zh") && language == "en" {
            let rows = matching::nearby(path, lang);
            if rows.iter().any(|r| {
                let (Target::Local(file) | Target::LocalAlias(file)) = &r.target else {
                    return false;
                };
                language_rank(&r.label, lang) < 2
                    && file
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_file() && (24..=2 * 1024 * 1024).contains(&m.len()))
            }) {
                return Ok(rows);
            }
            nearby = Some(rows);
        }
        lookup(provider, language)
    });
    if cancelled() {
        return Err(FAILED);
    }
    if !result.as_ref().is_ok_and(|v| !v.is_empty()) && !matches!(result, Err(LOCAL)) {
        let local = nearby.unwrap_or_else(|| matching::nearby(path, lang));
        if !local.is_empty() {
            return Ok(local);
        }
    }
    result
}

pub(super) fn rank(rows: &mut Vec<Candidate>, lang: &str) {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    rows.retain(|row| seen.insert(row.target.clone()));
    rows.sort_by_key(|row| {
        row.priority
            .unwrap_or_else(|| language_rank(&row.label, lang))
    });
}

pub(super) fn rank_release(rows: &mut Vec<Candidate>, lang: &str, stem: &str) {
    if !lang.starts_with("zh") {
        rank(rows, lang);
        return;
    }
    let edition = super::edition::Edition::parse(stem);
    rows.retain(|r| edition.accepts(r.edition));
    // Keep language preference inside each cut, and preserve stable ordering
    // for equally strong evidence. Edition checks apply before dedup/fallback.
    rank(rows, lang);
    rows.sort_by_key(|r| {
        let (cut, media) = edition.score(r.edition);
        let language = r.priority.unwrap_or_else(|| language_rank(&r.label, lang));
        (language >= 3, cut, media, language)
    });
    // A language preference can otherwise outrank an equally suitable
    // release bearing the requested year. Never cross a cut or media tier.
    use super::edition::YearHint;
    if let Some(first) = rows.first()
        && first.edition.year == YearHint::Different
        && let Some(index) = rows.iter().position(|r| {
            r.edition.year == YearHint::Same
                && r.priority.is_some_and(|n| n < 3)
                && first.edition.same_cut(r.edition)
                && edition.score(first.edition) == edition.score(r.edition)
        })
    {
        rows[..=index].rotate_right(1);
    }
}

pub fn files(path: &Path, id: u64) -> Result<Vec<Candidate>> {
    let url = format!("https://api.assrt.net/v1/sub/detail?id={id}");
    let data = http::fetch(&url, &header(Source::Assrt)?, None)?;
    assrt(
        &data,
        path.file_stem().and_then(|s| s.to_str()).ok_or(LOCAL)?,
        true,
    )
}

pub fn open_link(id: u64) -> Result<String> {
    let body = format!(r#"{{"file_id":{id},"sub_format":"srt"}}"#);
    let reply = http::fetch(
        "https://api.opensubtitles.com/api/v1/download",
        &header(Source::Open)?,
        Some(&body),
    )?;
    link(Source::Open, field(&json(&reply)?, "link")).ok_or(FAILED)
}

#[cfg(test)]
pub(super) fn canary() -> Result<usize> {
    let hash = concat!(
        "09d179e119dab0e053b0f99315e9c34b;0c8899a3ac10292fa1c5fcd32af1a80d;",
        "a5028840052e9430e527a3998d462277;62424897269e3b1be315f5ff4d28f1ab"
    );
    Ok(lookup_shooter(hash, "zh-CN")?.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_independent_fingerprint_vectors() {
        let path = std::env::temp_dir().join(format!("zplayer-sample-{}", std::process::id()));
        let mut file = File::options()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        use std::io::Write;
        file.write_all(&(0..160000).map(|i| (i % 251) as u8).collect::<Vec<_>>())
            .unwrap();
        let shooter = fingerprint(Source::Shooter, &mut file, 160000);
        let open = fingerprint(Source::Open, &mut file, 160000);
        assert!(fingerprint(Source::Open, &mut file, 120000).is_err());
        assert!(fingerprint(Source::Shooter, &mut file, 4096).is_err());
        drop(file);
        std::fs::remove_file(path).unwrap();
        assert_eq!(
            shooter.unwrap(),
            "c67faf40372a3d42b00e265e0f6b36a9;efaf3a5de998367f61ae261e58b9a229;353814cf4fb55bfd17413610d396777c;d355b6b63942e3119e4bb9a3a58a7f38"
        );
        assert_eq!(open.unwrap(), "e89f5414cb829299");
    }

    #[test]
    fn chinese_sidecar_precedes_other_languages_but_not_a_fingerprint_hit() {
        let dir = std::env::temp_dir().join(format!("zp-local-sub-{}", std::process::id()));
        let subs = dir.join("Subs");
        std::fs::create_dir_all(subs.join("nested")).unwrap();
        for f in [
            "Show.S02E07.zh-Hans.srt",
            "Show.S02E07.Extended.chs.srt",
            "Show.S02E08.chs.ass",
            "Show.S01E07.chs.srt",
            "Show.S02E07-08.chs.srt",
            "nested/Show.S02E07.chs.ass",
        ] {
            std::fs::write(subs.join(f), "1\n00:00:01,000 --> 00:00:02,000\n你好\n").unwrap();
        }
        let video = dir.join("Show.S02E07.WEB-DL.mkv");
        let rows = fingerprint_results(
            &video,
            "zh-CN",
            false,
            || false,
            |_, lang| {
                assert_eq!(lang, "zh-CN");
                Ok(vec![])
            },
        )
        .unwrap();
        let success = fingerprint_results(
            &video,
            "zh-CN",
            false,
            || false,
            |_, _| Ok(vec![Candidate::new("exact".into(), Target::Open(1))]),
        )
        .unwrap();
        let failed =
            fingerprint_results(&video, "zh-CN", false, || false, |_, _| Err(FAILED)).unwrap();
        std::fs::write(subs.join("Show.S02E07.zh-Hans.srt"), b"").unwrap();
        let alternate = fingerprint_results(
            &video,
            "zh-CN",
            false,
            || false,
            |_, lang| {
                if lang == "en" {
                    Ok(vec![Candidate::new("English".into(), Target::Open(2))])
                } else {
                    Ok(vec![])
                }
            },
        )
        .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(alternate[0].label, "English");
        assert_eq!(rows.len(), 1, "{:?}", rows);
        assert_eq!(rows[0].label, "Subs/Show.S02E07.zh-Hans.srt");
        assert!(rows[0].local() && failed[0].local());
        assert_eq!(success[0].label, "exact");
    }
    #[test]
    fn automatic_lookup_stops_on_hit_and_distinguishes_errors() {
        let hit = || Ok(vec![Candidate::new("sub".into(), Target::Open(1))]);
        let mut calls = Vec::new();
        let result = select_sources("zh-CN", true, |source, lang| {
            calls.push((source, lang.to_owned()));
            if lang == "en" { hit() } else { Ok(vec![]) }
        });
        assert_eq!(result.unwrap().len(), 1);
        assert_eq!(
            calls,
            [
                (Source::Shooter, "zh-CN".into()),
                (Source::Shooter, "en".into())
            ]
        );
        calls.clear();
        select_sources("en", true, |source, lang| {
            calls.push((source, lang.to_owned()));
            if source == Source::Open {
                hit()
            } else {
                Err(FAILED)
            }
        })
        .unwrap();
        assert_eq!(
            calls,
            [(Source::Shooter, "en".into()), (Source::Open, "en".into())]
        );
        let mut count = 0;
        assert!(
            select_sources("en", false, |_, _| {
                count += 1;
                Err(FAILED)
            })
            .is_err()
        );
        assert_eq!(count, 1);
        assert!(
            select_sources("en", false, |source, _| {
                assert_eq!(source, Source::Shooter);
                Ok(vec![])
            })
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    fn language_order_is_stable_and_identical_targets_are_collapsed() {
        let mut rows = vec![
            Candidate::new("English".into(), Target::Open(1)),
            Candidate::new("简体".into(), Target::Open(2)),
            Candidate::new("简体 2".into(), Target::Open(3)),
            Candidate::new("other".into(), Target::Open(2)),
        ];
        rank(&mut rows, "zh-CN");
        assert_eq!(
            rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(),
            ["简体", "简体 2", "English"]
        );
    }

    #[test]
    fn shooter_form_preserves_all_four_parts_and_uses_a_placeholder() {
        assert_eq!(
            shooter_form("aa;bb;cc;dd", "zh-CN"),
            "filehash=aa%3Bbb%3Bcc%3Bdd&pathinfo=video.mkv&format=json&lang=Chn"
        );
        assert!(shooter_form("a;b;c;d", "en").ends_with("&lang=Eng"));
    }

    #[test]
    fn shooter_keeps_delays_on_unnamed_subtitles() {
        let rows = shooter(
            br#"[{"Files":[{"Ext":"srt","Link":"https://www.shooter.cn/a"}]},
        {"Desc":"","Delay":-500,"Files":[{"Ext":"srt","Link":"https://www.shooter.cn/b"}]}]"#,
        )
        .unwrap();
        assert_eq!(rows[0].label, "SRT");
        assert_eq!(rows[1].label, "SRT   -500 ms");
    }

    #[test]
    #[ignore = "Explicit network check using a public fingerprint, no local video or subtitle download"]
    fn shooter_live_lookup() {
        // Public US TV sample from github.com/YouCD/subtitle/blob/master/pkg/shooter/shooter_test.go
        let hash = concat!(
            "09d179e119dab0e053b0f99315e9c34b;0c8899a3ac10292fa1c5fcd32af1a80d;",
            "a5028840052e9430e527a3998d462277;62424897269e3b1be315f5ff4d28f1ab"
        );
        let rows = lookup_shooter(hash, "zh-CN").unwrap();
        eprintln!("Shooter returned {} text subtitle candidates", rows.len());
        assert!(!rows.is_empty());
    }

    #[test]
    fn shooter_filters_archives_and_escapes_osd_control_text() {
        let data = br#"[{"Desc":"{\\pos(1,2)}\nsub","Delay":-70,"Files":[
          {"Ext":"SRT","Link":"http://file.shooter.cn/path/sub.srt"},
          {"Ext":"zip","Link":"https://file.shooter.cn/b.zip"}]}]"#;
        let rows = shooter(data).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].label.contains(['{', '}', '\\', '\n']));
        assert!(matches!(&rows[0].target,Target::Url(link,-70) if link.starts_with("https://")));
        assert!(shooter(&[255]).unwrap().is_empty());
        assert!(shooter(b"<html>").is_err());
    }

    #[test]
    fn opensubtitles_requires_a_positive_match_and_prefers_ui_language() {
        let rows=opensub(br#"{"data":[
          {"attributes":{"language":"en","moviehash_match":true,"files":[{"file_id":1,"file_name":"a"}]}},
          {"attributes":{"language":"zh-cn","moviehash_match":false,"files":[{"file_id":2}]}},
          {"attributes":{"language":"zh-cn","files":[{"file_id":3}]}},
          {"attributes":{"language":"zh-cn","moviehash_match":true,"files":[{"file_id":4,"file_name":"b"}]}}
        ]}"#,"zh-CN").unwrap();
        assert_eq!(rows.len(), 2);
        assert!(matches!(rows[0].target, Target::Open(4)));
        assert!(matches!(rows[1].target, Target::Open(1)));
    }

    #[test]
    fn assrt_screens_series_and_pack_entries() {
        let series = "例子.S02E03";
        let data = br#"{"status":0,"sub":{"subs":[
          {"id":17,"videoname":"show.s2e3"},{"id":18,"videoname":"show.S02E04"}]}}"#;
        let rows = assrt(data, series, false).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(matches!(rows[0].target, Target::Assrt(17)));
        let files = br#"{"status":0,"sub":{"subs":[{"filelist":[
          {"f":"show.S02E03.chs.srt","url":"http://file0.assrt.net/a"},
          {"f":"show.S03E03.srt","url":"http://file0.assrt.net/b"},
          {"f":"show.zip","url":"http://file0.assrt.net/archive"},
          {"f":"show.srt","url":"https://127.0.0.1/test"}]}]}}"#;
        let rows = assrt(files, series, true).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(matches!(&rows[0].target,Target::Url(link,0) if link=="https://file0.assrt.net/a"));
        assert_eq!(
            assrt(br#"{"status":30900}"#, series, false).unwrap_err(),
            AUTH
        );
        assert_eq!(encode("你 &?"), "%E4%BD%A0%20%26%3F");
    }

    #[test]
    fn links_are_scoped_to_each_provider() {
        for url in [
            "https://evilassrt.net/x",
            "file:///tmp/x",
            "https://assrt.net@invalid.org/x",
            "https://assrt.net:444/x",
            "https://assrt.net/x\noutput = foo",
            "https://shooter.cn/s.srt",
            "https://assrt.net/x\\y",
            "https://assrt.net.invalid/test",
        ] {
            assert!(link(Source::Assrt, url).is_none(), "{url}");
        }
    }
}
