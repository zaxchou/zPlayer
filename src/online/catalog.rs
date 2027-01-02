//! Public title lookup. Only invoked after the user chooses Search by title.
//! Build all download addresses locally, never follow URLs from search data.
use super::{Candidate, FAILED, Result, Target, http, matching, providers::encode};
use serde_json::Value;

fn language_name(tag: &str) -> &str {
    match tag {
        "zh-hans" | "zh-cn" | "zh-sg" => "简体中文",
        "zh-hant" | "zh-tw" | "zh-hk" | "zh-mo" => "繁體中文",
        "zh" => "中文",
        "pt" => "Português",
        _ => crate::i18n::Language::parse(tag).map_or(tag, |v| v.name()),
    }
}

fn commons(data: &[u8], query: &str, lang: &str) -> Result<Vec<Candidate>> {
    let title = without_year(query);
    let json: Value = serde_json::from_slice(data).map_err(|_| FAILED)?;
    let pages = json["query"]["search"].as_array().ok_or(FAILED)?;
    let preferred = lang.split('-').next().unwrap_or(lang);
    let mut rows = Vec::new();
    let mut editions = std::collections::HashMap::new();
    let prefix = title.to_lowercase();
    for page in pages {
        let Some(raw) = page["title"].as_str() else {
            continue;
        };
        let Some((file, tag)) = raw
            .strip_prefix("TimedText:")
            .and_then(|s| s.strip_suffix(".srt"))
            .and_then(|s| s.rsplit_once('.'))
        else {
            continue;
        };
        let Some((stem, ext)) = file.rsplit_once('.') else {
            continue;
        };
        if !matches!(ext, "ogv" | "webm" | "mp4" | "ogg")
            || tag.len() > 16
            || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !matches!(tag.split('-').next(),Some(t) if t == preferred || t == "en")
            || !matching::compatible(query, stem)
        {
            continue;
        }
        // A prefix alone also finds sequels, trailers, clips and unrelated works.
        let lower = stem.to_lowercase();
        let Some(suffix) = lower.strip_prefix(&prefix) else {
            continue;
        };
        if !suffix.is_empty() && suffix.starts_with(char::is_alphanumeric) {
            continue;
        }
        let mut words = suffix
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty());
        if !words.all(|w| {
            matches!(
                w.to_ascii_lowercase().as_str(),
                "film" | "movie" | "hd" | "hq" | "full"
            ) || matching::year(w)
                || matching::technical(w)
        }) {
            continue;
        }
        let url = format!(
            "https://commons.wikimedia.org/w/index.php?title={}&action=raw",
            encode(raw)
        );
        let language = language_name(tag);
        let version = editions.entry(language).or_insert(0);
        *version += 1;
        let mut row = Candidate::new(
            format!("{language} {version}  ·  {stem}"),
            if tag.split('-').next() == Some("zh") {
                Target::Chinese(url)
            } else {
                Target::Url(url, 0)
            },
        );
        // Rank by the catalog language, never by incidental words in the title.
        row.priority = Some(match tag {
            "zh-hans" | "zh-hant" => matching::language_rank(tag, lang),
            "zh-cn" | "zh-sg" | "zh-tw" | "zh-hk" | "zh-mo" | "zh" => {
                matching::language_rank(language, lang) + 1
            }
            _ if tag.starts_with(preferred) => 0,
            _ => 4,
        });
        rows.push(row);
    }
    Ok(rows)
}

fn without_year(query: &str) -> &str {
    query
        .rsplit_once(' ')
        .filter(|(_, y)| matching::year(y))
        .map_or(query, |(name, _)| name)
}

pub(super) fn lookup(
    query: &str,
    lang: &str,
    bytes: u64,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<Candidate>> {
    let title = without_year(query);
    if title.chars().count() < 2 || title.len() > 240 {
        return Ok(vec![]);
    }
    let url = format!(
        "https://commons.wikimedia.org/w/api.php?action=query&list=search&srnamespace=102&srlimit=100&srprop=&srsearch={}&format=json",
        encode(&format!("intitle:\"{title}\""))
    );
    let mut failed = false;
    let fallback = match http::fetch(&url, "", None).and_then(|data| commons(&data, query, lang)) {
        Ok(rows) => rows,
        Err(_) => {
            failed = true;
            vec![]
        }
    };
    if lang.starts_with("zh") && !fallback.iter().any(|r| r.priority.is_some_and(|n| n < 4)) {
        match super::index::lookup(query, lang, cancelled) {
            Ok(mut rows) if !rows.is_empty() => {
                rows.extend(fallback);
                return Ok(rows);
            }
            Err(_) => failed = true,
            _ => (),
        }
    }
    if !fallback.is_empty() {
        return Ok(fallback);
    }
    if cancelled() {
        return Err(FAILED);
    }
    let rows = super::archive::lookup(title, bytes, cancelled)?;
    if failed && rows.is_empty() {
        return Err(FAILED);
    }
    Ok(rows)
}

#[cfg(test)]
pub(super) fn canary() -> Result<Vec<Candidate>> {
    let url = "https://commons.wikimedia.org/w/api.php?action=query&list=search&srnamespace=102&srlimit=100&srprop=&srsearch=intitle%3A%22Night%20of%20the%20Living%20Dead%22&format=json";
    let mut rows = commons(
        &http::fetch(url, "", None)?,
        "Night of the Living Dead 1968",
        "zh-CN",
    )?;
    rows.retain(|row| matches!(row.target, Target::Chinese(_)));
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Live lookup and download of open movie subtitles"]
    fn live_open_movies() {
        for title in ["Elephants Dream 2006", "Sintel 2010", "Tears of Steel 2012"] {
            let mut rows = lookup(title, "zh-CN", 0, &|| false).unwrap();
            super::super::providers::rank(&mut rows, "zh-CN");
            let row = rows.into_iter().next().expect("missing candidate");
            eprintln!("{title} -> {}", row.label);
            let result =
                super::super::download(row.target, row.label, std::path::Path::new("")).unwrap();
            assert!(matches!(result, super::super::Reply::Loaded(_)));
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }
    #[test]
    fn commons_rejects_near_misses_and_encodes_the_page() {
        let data = br#"{"query":{"search":[
        {"title":"TimedText:Moonlight.webm.en.srt"},
        {"title":"TimedText:Moon 2.webm.en.srt"},
        {"title":"TimedText:Moon (1998).webm.en.srt"},
        {"title":"TimedText:Moon trailer.webm.en.srt"},
        {"title":"TimedText:Moon HD.webm.fr.srt"},
        {"title":"TimedText:Moon HD.webm.en.srt"},
        {"title":"TimedText:Moon (HQ).ogv.zh-hans.srt"}]}}"#;
        let rows = commons(data, "moon 2009", "zh-CN").unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[1].label.starts_with("简体中文 1"));
        assert!(rows[0].priority > rows[1].priority);
        assert!(
            matches!(&rows[1].target,Target::Chinese(url) if url=="https://commons.wikimedia.org/w/index.php?title=TimedText%3AMoon%20%28HQ%29.ogv.zh-hans.srt&action=raw")
        );
        assert!(commons(b"{}", "Moon", "en").is_err());
    }
}
