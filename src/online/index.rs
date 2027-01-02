//! Anonymous title lookup using public Stremio addon resources.
//! Resolve a single identity before requesting subtitles. Never use a shared key.
use super::{
    Candidate, FAILED, Result, Target, edition::YearHint, http, matching, providers::encode,
};
use serde_json::Value;
mod classic;
pub(super) use classic::local_key;
mod wikidata;

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("").trim()
}
pub(super) fn normalized(title: &str) -> String {
    title
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// A stylized title can substitute one internal letter with a digit.
// Never relax a sequel number, a short name or an unqualified year.
fn stylized(a: &str, b: &str) -> bool {
    if a.len() < 5
        || a.len() != b.len()
        || !a.is_ascii()
        || !b.bytes().all(|c| c.is_ascii_alphabetic())
    {
        return false;
    }
    let mut diff = a
        .bytes()
        .zip(b.bytes())
        .enumerate()
        .filter(|(_, (x, y))| x != y);
    matches!(diff.next(),Some((i,(x,_))) if i>0 && i+1<a.len() && x.is_ascii_digit())
        && diff.next().is_none()
}

struct Query<'a> {
    title: &'a str,
    year: Option<&'a str>,
    episode: Option<(u32, u32)>,
    absolute: bool,
}
impl<'a> Query<'a> {
    fn parse(phrase: &'a str) -> Self {
        let marker = matching::episode(phrase);
        let (name, episode) = match marker {
            Some((i, s, e)) => (phrase[..i].trim(), Some((s.unwrap_or(1), e))),
            None => (phrase, None),
        };
        let (title, year) = match name.rsplit_once(' ') {
            Some((prefix, y)) if matching::year(y) => (prefix, Some(y)),
            _ => (name, None),
        };
        Self {
            absolute: matches!(marker, Some((_, None, _))),
            title,
            year,
            episode,
        }
    }
    fn kind(&self) -> &'static str {
        if self.episode.is_some() {
            "series"
        } else {
            "movie"
        }
    }

    fn resolve<'b>(&self, meta: &'b Value) -> Result<Option<&'b Value>> {
        let list = meta["metas"].as_array().ok_or(FAILED)?;
        let needle = normalized(self.title);
        let localized = needle
            .chars()
            .any(|c| matches!(c,'ぁ'..='ヿ' | '㐀'..='鿿'));
        let mut matches = Vec::new();
        for (pos, item) in list.iter().take(12).enumerate() {
            let id = text(item, "id");
            let name = text(item, "name");
            if !imdb(id)
                || text(item, "type") != self.kind()
                || name.is_empty()
                || self
                    .year
                    .is_some_and(|y| !text(item, "releaseInfo").starts_with(y))
            {
                continue;
            }
            let exact = normalized(name) == needle;
            let prefix = name
                .split_once(':')
                .is_some_and(|(base, _)| normalized(base) == needle);
            let variant = self.year.is_some() && stylized(&needle, &normalized(name));
            // An unrelated show can be the only hit for a translated query.
            // A season and matching runtime do not corroborate its identity.
            // TV results need a title match or a separate catalog below.
            let dated_movie = localized && self.episode.is_none() && self.year.is_some();
            if exact || (pos == 0 && (prefix || dated_movie || variant)) {
                matches.push((!exact, !prefix, item));
            }
        }
        matches.sort_by_key(|&(a, b, _)| (a, b));
        if matches.len() > 1 && matches[0].0 == matches[1].0 && matches[0].1 == matches[1].1 {
            return Ok(None);
        }
        Ok(matches.first().map(|m| m.2))
    }

    // A release year can differ from a festival or regional premiere.
    // Use it only as a tie-breaker for dated films, never for TV air dates.
    fn year_hint(&self, file: &str, release: &str) -> YearHint {
        let Some(expected) = self.year else {
            return YearHint::Unknown;
        };
        let boundary = |c: char| !c.is_alphanumeric();
        if self.episode.is_some() || self.title.split(boundary).any(matching::year) {
            return YearHint::Unknown;
        }
        let mut found = None;
        for name in [file, release] {
            let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
            for word in base.split(boundary).filter(|v| matching::year(v)) {
                if matches!(word, "1920" | "2048") {
                    continue;
                }
                if found.is_some_and(|prev| prev != word) {
                    return YearHint::Unknown;
                }
                found = Some(word);
            }
        }
        match found {
            Some(y) if y == expected => YearHint::Same,
            Some(_) => YearHint::Different,
            None => YearHint::Unknown,
        }
    }

    fn candidates(
        &self,
        data: &Value,
        name: &str,
        language: &str,
        id: &str,
    ) -> Result<Vec<Candidate>> {
        let mut rows = vec![];
        let mut versions = std::collections::HashMap::new();
        let mut seen = std::collections::HashSet::new();
        for sub in data["subtitles"].as_array().ok_or(FAILED)? {
            let tag = text(sub, "lang");
            if !matches!(tag, "zho" | "zhc" | "zhe" | "zht" | "chi" | "zhs") {
                continue;
            }
            let (s, e) = self.episode.unwrap_or((0, 0));
            if sub["season"].as_u64() != Some(s.into()) || sub["episode"].as_u64() != Some(e.into())
            {
                continue;
            }
            let file = text(sub, "subtitleFileName");
            let mismatched = |v: &str| {
                matching::ambiguous_episode(v)
                    || matching::episode(v)
                        .is_some_and(|(_, season, ep)| e != ep || season.is_some_and(|n| n != s))
            };
            if mismatched(file)
                || mismatched(text(sub, "movieReleaseName"))
                || !file.rsplit_once('.').is_some_and(|(_, ext)| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "srt" | "ass" | "ssa" | "vtt"
                    )
                })
            {
                continue;
            }
            let Some(url) = download_url(text(sub, "url")) else {
                continue;
            };
            let lower = file.to_lowercase();
            let hint = if tag == "zhc" || lower.contains("cantonese") || lower.contains(".yue.") {
                "粵語"
            } else if tag == "zht"
                || lower.contains(".cht")
                || lower.contains(".tw.")
                || lower.contains("繁")
            {
                "繁體中文"
            } else if tag == "zhe" || lower.contains("chs&eng") {
                "中英双语"
            } else if tag == "zhs" || lower.contains(".chs") || lower.contains("简") {
                "简体中文"
            } else {
                "中文"
            };
            let release = text(sub, "releaseFormat");
            let edition = super::edition::Edition::parse(&format!(
                "{release} {file} {}",
                text(sub, "movieReleaseName")
            ));
            if !edition.safe() {
                continue;
            }
            // An identical file on two numbered mirrors is still one candidate.
            // Deduplicate before deciding whether to ask the second catalog.
            if !seen.insert(url.rsplit('/').next().unwrap().to_owned()) {
                continue;
            }
            let episode = self
                .episode
                .map_or(String::new(), |(s, e)| format!(" S{s:02}E{e:02}"));
            let fps = sub["fpsMilli"]
                .as_u64()
                .filter(|n| (10000..=120000).contains(n))
                .map_or(String::new(), |n| format!("  {:.3}", n as f64 / 1000.));
            let version = versions.entry(hint).or_insert(0);
            *version += 1;
            let mut row = Candidate::new(
                format!(
                    "{hint} {version}{episode}  {}{}{name}  {release}{fps}",
                    edition.label(),
                    if edition.label().is_empty() { "" } else { " " }
                )
                .trim_end()
                .to_owned(),
                Target::Chinese(url),
            );
            if imdb(id) && s > 0 && e > 0 && hint != "粵語" {
                row.hint = super::preference::Hint::new(
                    id,
                    s,
                    language,
                    text(sub, "releaseGroup"),
                    hint,
                    file.rsplit('.').next().unwrap_or_default(),
                );
            }
            row.edition = edition;
            row.edition.year = self.year_hint(file, text(sub, "movieReleaseName"));
            row.priority = Some(if hint == "粵語" {
                3
            } else {
                matching::language_rank(hint, language)
            });
            rows.push((release.is_empty(), row));
        }
        // Prefer candidates explicitly identified by a release type over
        // unlabelled rips, preserving relative order within each class.
        rows.sort_by_key(|v| v.0);
        Ok(rows.into_iter().map(|v| v.1).collect())
    }
}

fn download_url(url: &str) -> Option<String> {
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    let n = host.strip_prefix("subs")?.strip_suffix(".strem.io")?;
    let file = path.strip_prefix("en/download/subencoding-stremio-utf8/src-api/file/")?;
    if n.is_empty()
        || n.len() > 2
        || !n.bytes().all(|b| b.is_ascii_digit())
        || !(1..=15).contains(&file.len())
        || !file.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some(url.to_owned())
}

fn json(url: &str) -> Result<Value> {
    serde_json::from_slice(&http::fetch(url, "", None)?).map_err(|_| FAILED)
}
fn imdb(id: &str) -> bool {
    id.strip_prefix("tt")
        .is_some_and(|d| (7..=10).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()))
}

fn competing_series(meta: &Value, year: Option<&str>, id: &str) -> bool {
    meta["metas"].as_array().is_some_and(|items| {
        items.iter().any(|m| {
            text(m, "type") == "series"
                && imdb(text(m, "id"))
                && text(m, "id") != id
                && year.is_none_or(|y| text(m, "releaseInfo").starts_with(y))
        })
    })
}

#[test]
fn an_alias_cannot_replace_a_different_series() {
    let meta = serde_json::json!({"metas":[{"name":"True Detective","type":"series","id":"tt2356777","releaseInfo":"2014"}]});
    assert!(competing_series(&meta, None, "tt7131694"));
    assert!(!competing_series(&meta, None, "tt2356777"));
    assert!(!competing_series(&meta, Some("2016"), "tt7131694"));
    assert!(!competing_series(
        &serde_json::json!({"metas":[]}),
        None,
        "tt7131694"
    ));
}

// TVmaze (CC BY-SA) provides romanized and translated series aliases.
// Use a second catalog to establish identity, not to relax season checks.
fn series_id(
    query: &Query,
    meta: &Value,
    direct: Option<&Value>,
    cancelled: &impl Fn() -> bool,
) -> Result<Option<Value>> {
    let needle = normalized(query.title);
    if let Some(v) = direct
        && normalized(text(v, "name")) == needle
    {
        return Ok(Some(v.clone()));
    }
    let list = json(&format!(
        "https://api.tvmaze.com/search/shows?q={}",
        encode(query.title)
    ))?;
    let mut shows = list
        .as_array()
        .ok_or(FAILED)?
        .iter()
        .map(|m| &m["show"])
        .filter(|s| {
            imdb(text(&s["externals"], "imdb"))
                && query
                    .year
                    .is_none_or(|y| text(s, "premiered").starts_with(y))
        });
    let Some(show) = shows.next() else {
        return Ok(direct.cloned());
    };
    let id = text(&show["externals"], "imdb");
    let name = text(show, "name");
    let exact = normalized(name) == needle;
    // Competing remakes share titles. A localized alias for just one
    // version does not disambiguate a query that omits the year.
    if (!exact || text(&meta["metas"][0], "id") != id)
        && query.year.is_none()
        && meta["metas"].as_array().is_some_and(|xs| {
            xs.iter()
                .filter(|m| {
                    normalized(text(m, "name")) == normalized(name) && text(m, "type") == "series"
                })
                .take(2)
                .count()
                > 1
        })
    {
        return Ok(None);
    }
    let agrees = text(&meta["metas"][0], "id") == id;
    if name.is_empty() || direct.is_some_and(|m| text(m, "id") != id) {
        return Ok(None);
    }
    for other in shows.filter(|s| normalized(text(s, "name")) == normalized(name)) {
        if !agrees
            || show["weight"].as_u64().unwrap_or(0)
                < other["weight"].as_u64().unwrap_or(100).saturating_add(8)
        {
            return Ok(None);
        }
    }
    if !exact && !agrees {
        // Some localized names are valid aliases of unrelated productions.
        // Do not let an AKA override competing series in the primary catalog.
        if competing_series(meta, query.year, id) {
            return Ok(None);
        }
        let n = show["id"].as_u64().ok_or(FAILED)?;
        if cancelled() {
            return Err(FAILED);
        }
        let aliases = json(&format!("https://api.tvmaze.com/shows/{n}/akas"))?;
        if !aliases
            .as_array()
            .ok_or(FAILED)?
            .iter()
            .any(|v| normalized(text(v, "name")) == needle)
        {
            return Ok(None);
        }
    }
    let year = text(show, "premiered").get(..4).unwrap_or("");
    Ok(Some(
        serde_json::json!({"id":id,"name":name,"releaseInfo":year}),
    ))
}

// Only a contiguous, regular episode list can map an absolute number.
// Never count specials or replace an explicitly requested season.
fn map_absolute(data: &Value, id: &str, n: u32) -> Option<(u32, u32)> {
    if n == 0 || n > 5000 || text(&data["meta"], "id") != id {
        return None;
    }
    let mut pairs = vec![];
    for video in data["meta"]["videos"].as_array()? {
        let season = u32::try_from(video["season"].as_u64()?).ok()?;
        if season == 0 {
            continue;
        }
        let episode = u32::try_from(video["number"].as_u64()?).ok()?;
        if episode == 0 {
            continue;
        }
        if text(video, "id") != format!("{id}:{season}:{episode}") {
            return None;
        }
        let aired = text(video, "firstAired")
            .get(..10)
            .filter(|v| v.as_bytes().get(4) == Some(&b'-') && v.as_bytes().get(7) == Some(&b'-'));
        pairs.push((season, episode, aired));
    }
    pairs.sort_unstable();
    let mut prev = (1, 0);
    let mut last_date = None;
    for (i, &(s, e, aired)) in pairs.iter().enumerate() {
        if let Some(d) = aired {
            if last_date.is_some_and(|last| d < last) {
                return None;
            }
            last_date = Some(d);
        }
        if pairs
            .get(i + 1)
            .is_some_and(|next| (next.0, next.1) == (s, e))
        {
            return None;
        }
        if !(s == prev.0 && e == prev.1 + 1 || i > 0 && s == prev.0 + 1 && e == 1) {
            return None;
        }
        if i + 1 == n as usize {
            return Some((s, e));
        }
        prev = (s, e);
    }
    None
}

// A series may be named with the premiere year of the current season.
// Accept that only if the regular season premiere verifies the year.
fn season_year(meta: &Value, id: &str, season: u32, year: &str) -> bool {
    text(&meta["meta"], "id") == id
        && meta["meta"]["videos"].as_array().is_some_and(|v| {
            v.iter().any(|ep| {
                text(ep, "id") == format!("{id}:{season}:1")
                    && ep["season"].as_u64() == Some(season.into())
                    && ep["number"].as_u64() == Some(1)
                    && text(ep, "firstAired").starts_with(&format!("{year}-"))
            })
        })
}

// Bilingual release names often join both catalog titles. Resolve each half
// independently. Never drop the localized half just because English has a hit.
fn bilingual(title: &str) -> Option<(&str, &str)> {
    let han = |s: &str| s.chars().count() >= 2 && s.chars().all(|c| matches!(c, '㐀'..='鿿'));
    let latin = |s: &str| {
        s.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')
            && s.bytes().filter(u8::is_ascii_alphabetic).count() >= 2
    };
    if let Some((a, b)) = title.split_once(' ')
        && han(a)
        && latin(b)
    {
        return Some((a, b));
    }
    if let Some((a, b)) = title.rsplit_once(' ')
        && han(b)
        && latin(a)
    {
        return Some((b, a));
    }
    None
}

fn same_work(left: &Value, right: &Value, english: &str) -> bool {
    let id = text(left, "id");
    imdb(id)
        && id == text(right, "id")
        && normalized(text(right, "name")) == normalized(english)
        && text(left, "releaseInfo")
            .get(..4)
            .is_some_and(|y| matching::year(y) && text(right, "releaseInfo").starts_with(y))
}

// Kitsu sometimes splits a franchise into separate seasons. Use it only for
// alternate titles, never for episode numbers or unverified IMDb mappings.
fn anime_alias<'a>(query: &Query, list: &'a Value) -> Option<&'a Value> {
    let key = normalized(query.title);
    if key.chars().count() < 4 {
        return None;
    }
    let mut rows = list["metas"].as_array()?.iter().filter(|r| {
        text(r, "type") == "series"
            && text(r, "animeType") == "TV"
            && query.year.is_none_or(|y| text(r, "releaseInfo") == y)
            && r["aliases"].as_array().is_some_and(|a| {
                a.iter()
                    .any(|n| n.as_str().is_some_and(|s| normalized(s) == key))
            })
    });
    let r = rows.next()?;
    if rows.next().is_some() || !imdb(text(r, "imdb_id")) || !matching::year(text(r, "releaseInfo"))
    {
        return None;
    }
    Some(r)
}

fn confirm_anime(query: &Query, alias: &Value, detail: &Value) -> Option<Value> {
    let m = &detail["meta"];
    let (s, e) = query.episode?;
    let id = text(alias, "imdb_id");
    let title = normalized(text(alias, "name"));
    if title.is_empty()
        || text(m, "id") != id
        || text(m, "type") != "series"
        || !text(m, "releaseInfo").starts_with(text(alias, "releaseInfo"))
        || normalized(text(m, "name")) != title
        || !query.absolute
            && !m["videos"].as_array()?.iter().any(|v| {
                text(v, "id") == format!("{id}:{s}:{e}") && v["season"] == s && v["number"] == e
            })
    {
        return None;
    }
    Some(serde_json::json!({"id":id,"name":text(m,"name"),"releaseInfo":text(alias,"releaseInfo")}))
}

// Only use a reviewed title when it still resolves to the original show
// and episode. A title match alone never determines the season.
fn release_alias(q: &Query) -> Option<(&'static str, &'static str, &'static str)> {
    q.episode?;
    let alias = super::fansub::alias(&normalized(q.title))?;
    q.year.is_none_or(|v| v == alias.2).then_some(alias)
}

// An ambiguous exact match can make Query::resolve return None. In that
// case the local alias still must not override an explicitly conflicting ID.
fn alias_conflict(query: &Query, meta: &Value, id: &str) -> bool {
    let needle = normalized(query.title);
    meta["metas"].as_array().is_some_and(|list| {
        list.iter().take(12).any(|m| {
            text(m, "type") == "series"
                && imdb(text(m, "id"))
                && text(m, "id") != id
                && query
                    .year
                    .is_none_or(|y| text(m, "releaseInfo").starts_with(y))
                && normalized(text(m, "name")) == needle
        })
    })
}

#[test]
fn ambiguous_titles_do_not_fall_through_to_a_reviewed_alias() {
    let q = Query::parse("夏日口袋 S01E02");
    let id = release_alias(&q).unwrap().0;
    let hits = serde_json::json!({"metas":[
        {"type":"series","name":"夏日口袋","id":id,"releaseInfo":"2025"},
        {"type":"series","name":"夏日口袋","id":"tt1234001","releaseInfo":"2005"}
    ]});
    assert!(q.resolve(&hits).unwrap().is_none());
    assert!(alias_conflict(&q, &hits, id));
    assert!(!alias_conflict(
        &Query::parse("夏日口袋 2025 S01E02"),
        &hits,
        id
    ));
    for title in [
        "夏日口袋 2005 S01E02",
        "夏日口袋剧场版 S01E02",
        "夏日口袋 2025",
        "约会大作战特别篇 S05E02",
    ] {
        assert!(release_alias(&Query::parse(title)).is_none());
    }
}

fn confirm_release(
    q: &Query,
    id: &str,
    name: &str,
    year: &str,
    cancelled: &impl Fn() -> bool,
) -> Result<Option<Value>> {
    if cancelled() {
        return Err(FAILED);
    }
    let detail = json(&format!(
        "https://v3-cinemeta.strem.io/meta/series/{id}.json"
    ))?;
    let info = serde_json::json!({"imdb_id":id,"name":name,"releaseInfo":year});
    Ok(confirm_anime(q, &info, &detail))
}

#[test]
fn translated_names_are_scoped_to_series_and_year() {
    for v in [
        "Onimai S01E02",
        "お兄ちゃんはおしまい 2023 S01E02",
        "别当欧尼酱了 第2集",
    ] {
        assert_eq!(release_alias(&Query::parse(v)).unwrap().0, "tt21929424");
    }
    for v in ["Onimai 2023", "Onimai 2021 S01E02", "Onimai Another S01E02"] {
        assert!(release_alias(&Query::parse(v)).is_none());
    }
}

// ANI.ZIP may describe only a single anime season. Use it solely as
// corroboration for one directory hit, never to number or infer episodes.
fn anime_mapping(q: &Query, show: &Value, map: &Value) -> bool {
    let id = text(show, "id");
    let Some(year) = text(show, "releaseInfo").get(..4) else {
        return false;
    };
    let title = normalized(q.title);
    imdb(id)
        && text(show, "type") == "series"
        && matching::year(year)
        && q.year.is_none_or(|y| year == y)
        && map["mappings"]["type"] == "TV"
        && map["mappings"]["imdb_id"] == id
        && text(&map["episodes"]["1"], "airdate").starts_with(&format!("{year}-"))
        && ["ja", "zh-Hans", "zh-Hant"]
            .iter()
            .any(|k| normalized(text(&map["titles"], k)) == title)
}

#[test]
fn mapping_requires_a_real_local_title_id_type_and_year() {
    let show = serde_json::json!({"id":"tt7078180","releaseInfo":"2018","type":"series"});
    let q = Query::parse("紫罗兰永恒花园 S01E04");
    let mut data = serde_json::json!({"titles":{"zh-Hans":"紫罗兰永恒花园"},"mappings":{"type":"TV","imdb_id":"tt7078180"},"episodes":{"1":{"airdate":"2018-01-11"}}});
    assert!(anime_mapping(&q, &show, &data));
    for (path, v) in [
        ("/mappings/type", "Movie"),
        ("/mappings/imdb_id", "tt1234567"),
        ("/episodes/1/airdate", "2019-01-01"),
        ("/titles/zh-Hans", "紫罗兰永恒花园外传"),
    ] {
        let old = data.pointer(path).unwrap().clone();
        *data.pointer_mut(path).unwrap() = serde_json::Value::from(v);
        assert!(!anime_mapping(&q, &show, &data));
        *data.pointer_mut(path).unwrap() = old;
    }
}

fn resolve_item(query: &Query, cancelled: &impl Fn() -> bool) -> Result<Option<Value>> {
    if cancelled() {
        return Err(FAILED);
    }
    let url = format!(
        "https://v3-cinemeta.strem.io/catalog/{}/top/search={}.json",
        query.kind(),
        encode(query.title)
    );
    let meta = json(&url);
    let meta = match meta {
        Ok(m) => m,
        Err(_) if query.episode.is_some() => serde_json::json!({"metas":[]}),
        Err(e) => return Err(e),
    };
    let direct = query.resolve(&meta)?;
    if cancelled() {
        return Err(FAILED);
    }
    let verified = match classic::identity(query) {
        classic::Identity::Reject => return Ok(None),
        classic::Identity::Check(id, name, year) => Some((id, name, year)),
        classic::Identity::Other => release_alias(query),
    };
    if let Some((id, name, year)) = verified {
        if direct.is_some_and(|m| text(m, "id") != id) || alias_conflict(query, &meta, id) {
            return Ok(None);
        }
        return confirm_release(query, id, name, year, cancelled);
    }
    let item = if query.episode.is_some() {
        match series_id(query, &meta, direct, cancelled) {
            Ok(v) => v,
            // A localized first hit is a guess. A failed corroborating
            // service is never evidence for that guess.
            Err(_)
                if direct
                    .is_some_and(|m| normalized(text(m, "name")) == normalized(query.title)) =>
            {
                direct.cloned()
            }
            Err(e) => return Err(e),
        }
    } else {
        direct.cloned()
    };
    let item = if item.is_none()
        && let Some(year) = query.year
        && let Some((season, _)) = query.episode
        && season > 1
        && !cancelled()
    {
        let unqualified = Query {
            year: None,
            ..*query
        };
        let Some(v) = unqualified.resolve(&meta)? else {
            return wikidata::lookup(query, cancelled);
        };
        let id = text(v, "id");
        let detail = json(&format!(
            "https://v3-cinemeta.strem.io/meta/series/{id}.json"
        ))?;
        season_year(&detail, id, season, year).then(|| v.clone())
    } else {
        item
    };
    if item.is_none()
        && query.episode.is_some()
        && direct.is_none()
        && !cancelled()
        && (query.absolute
            || query
                .title
                .chars()
                .any(|c| matches!(c,'ぁ'..='ヿ' | '㐀'..='鿿'))
            || query.title.split_whitespace().any(|s| {
                matches!(
                    s.to_ascii_lowercase().as_str(),
                    "no" | "ni" | "wo" | "wa" | "to" | "ga"
                )
            }))
        && !meta["metas"].as_array().is_some_and(|xs| {
            xs.iter()
                .any(|m| normalized(text(m, "name")) == normalized(query.title))
        })
    {
        let results = json(&format!(
            "https://anime-kitsu.strem.fun/catalog/anime/kitsu-anime-list/search={}.json",
            encode(query.title)
        ));
        if results.is_err() && !cancelled() {
            return match wikidata::lookup(query, cancelled)? {
                Some(item) => Ok(Some(item)),
                None => Err(FAILED),
            };
        }
        if let Some(alias) = anime_alias(query, &results?)
            && !cancelled()
        {
            let id = text(alias, "imdb_id");
            let detail = json(&format!(
                "https://v3-cinemeta.strem.io/meta/series/{id}.json"
            ))?;
            return Ok(confirm_anime(query, alias, &detail));
        }
    }
    if item.is_none() && direct.is_none() {
        if query.episode.is_some()
            && !cancelled()
            && query
                .title
                .chars()
                .any(|c| matches!(c,'ぁ'..='ヿ' | '㐀'..='鿿'))
            && let Some([only]) = meta["metas"].as_array().map(Vec::as_slice)
            && let id = text(only, "id")
            && imdb(id)
            && text(only, "type") == "series"
            && let Ok(map) = json(&format!("https://api.ani.zip/mappings?imdb_id={id}"))
            && anime_mapping(query, only, &map)
        {
            let year = &text(only, "releaseInfo")[..4];
            return confirm_release(query, id, text(only, "name"), year, cancelled);
        }
        return wikidata::lookup(query, cancelled);
    }
    Ok(item)
}

pub(super) fn lookup(
    phrase: &str,
    language: &str,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<Candidate>> {
    let mut query = Query::parse(phrase);
    if query.title.chars().count() < 2 || query.title.len() > 180 || cancelled() {
        return Ok(vec![]);
    }
    if !classic::prepare(&mut query) {
        return Ok(vec![]);
    }
    let pair = match classic::identity(&query) {
        classic::Identity::Reject => return Ok(vec![]),
        classic::Identity::Other => bilingual(query.title),
        classic::Identity::Check(..) => None,
    };
    let item = if let Some((local, english)) = pair {
        let Some(en) = resolve_item(
            &Query {
                title: english,
                ..query
            },
            cancelled,
        )?
        else {
            return Ok(vec![]);
        };
        let Some(zh) = resolve_item(
            &Query {
                title: local,
                ..query
            },
            cancelled,
        )?
        else {
            return Ok(vec![]);
        };
        same_work(&zh, &en, english).then_some(en)
    } else {
        resolve_item(&query, cancelled)?
    };
    let Some(item) = item else { return Ok(vec![]) };
    let id = text(&item, "id");
    if query.episode.is_some() {
        let safe = match pair {
            Some((local, english)) => [local, english]
                .into_iter()
                .all(|title| classic::compatible_id(&Query { title, ..query }, id)),
            None => classic::compatible_id(&query, id),
        };
        if !safe {
            return Ok(vec![]);
        }
    }
    if cancelled() {
        return Err(FAILED);
    }
    if query.absolute
        && let Some((_, n)) = query.episode
    {
        let detail = json(&format!(
            "https://v3-cinemeta.strem.io/meta/series/{id}.json"
        ))?;
        let Some(pair) = map_absolute(&detail, id, n) else {
            return Ok(vec![]);
        };
        query.episode = Some(pair);
    }
    if cancelled() {
        return Err(FAILED);
    }
    let mut name = text(&item, "name").to_owned();
    if let Some(year) = text(&item, "releaseInfo")
        .get(..4)
        .filter(|y| matching::year(y))
    {
        name.push_str(&format!(" ({year})"));
    }
    let episode = query
        .episode
        .map_or(String::new(), |(s, e)| format!(":{s}:{e}"));
    let resource = format!("{}/{id}{episode}", query.kind());
    let main = json(&format!(
        "https://opensubtitles-v3.strem.io/subtitles/{resource}.json"
    ))
    .and_then(|d| query.candidates(&d, &name, language, id));
    if cancelled() {
        return Err(FAILED);
    }
    // A single release or only a regional dub is a poor fallback if the cut
    // is wrong. Cap network traffic when the first source has plenty of choices.
    if main.as_ref().is_ok_and(|v| {
        v.iter()
            .filter(|r| r.priority.is_some_and(|n| n <= 1))
            .count()
            >= 3
            && v.iter().any(|r| r.priority == Some(0))
    }) {
        return main;
    }
    let other = super::index_db::lookup(&resource, &name, query.episode, language);
    let mut failed = main.is_err() || other.is_err();
    let mut rows = main.unwrap_or_default();
    rows.extend(other.unwrap_or_default());
    if let Some((s, e)) = query.episode
        && s > 0
        && e > 0
        && rows
            .iter()
            .filter(|r| r.priority.is_some_and(|n| n < 3))
            .take(2)
            .count()
            <= 1
        && !cancelled()
    {
        failed |= super::rosetta::supplement(id, s, e, &name, &mut rows).is_err();
    }
    if let Some((s, e)) = query.episode
        && let Some(row) = super::fansub::candidate(id, s, e, &name, language)
    {
        rows.push(row);
    }
    if rows.is_empty() && failed {
        Err(FAILED)
    } else {
        Ok(rows)
    }
}

// The catalog's language field alone is insufficient. Do not attach Japanese
// dialogue or an English-only file mislabeled as Chinese.
pub(super) fn visible_text(line: &str) -> impl Iterator<Item = char> + '_ {
    let mut tag = false;
    line.chars().filter(move |&c| match c {
        '{' => {
            tag = true;
            false
        }
        '}' => {
            tag = false;
            false
        }
        _ => !tag,
    })
}

pub(super) fn function_word(c: char) -> bool {
    "的了在是我你他這这吗吧麼么们們沒没什不都让讓对對".contains(c)
}

pub(super) fn chinese(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    // Some anime VTTs put a Japanese cue and a translation on separate
    // lines with the same time. Count complete Chinese lines independently
    // so kana in their parallel translation does not disqualify both.
    let (mut han, mut kana, mut lines, mut translated, mut japanese) = (0, 0, 0, 0, 0);
    let ass = text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with("[Script Info]");
    for line in text.lines().take(4000) {
        let line = if ass {
            // Neither the style name, actor, staff comments nor a font
            // override is evidence of actual Chinese dialogue.
            let Some(body) = line
                .strip_prefix("Dialogue:")
                .and_then(|x| x.splitn(10, ',').nth(9))
            else {
                continue;
            };
            body
        } else {
            line
        };
        let (mut h, mut k, mut function_word) = (0, 0, false);
        for c in visible_text(line) {
            match c {
                '㐀'..='鿿' => {
                    h += 1;
                    function_word |= self::function_word(c);
                }
                'ぁ'..='ヿ' => k += 1,
                _ => {}
            }
        }
        if k > 0 {
            japanese += 1;
        }
        if h > 0 && k == 0 {
            lines += 1;
            if h >= 4 && function_word {
                translated += 1;
            }
        }
        han += h;
        kana += k;
    }
    lines >= 3 && han >= 12 && (han > kana * 2 || translated >= 12 && translated * 3 >= japanese)
}

#[cfg(test)]
pub(super) fn catalog_canary() -> Result<usize> {
    let v = json(
        "https://v3-cinemeta.strem.io/catalog/movie/top/search=Night%20of%20the%20Living%20Dead.json",
    )?;
    Ok(usize::from(
        Query::parse("Night of the Living Dead 1968")
            .resolve(&v)?
            .is_some_and(|m| text(m, "id") == "tt0063350"),
    ))
}
#[cfg(test)]
pub(super) fn tv_canary() -> Result<usize> {
    let v = json("https://api.tvmaze.com/search/shows?q=Sherlock%20Holmes")?;
    Ok(v.as_array()
        .ok_or(FAILED)?
        .iter()
        .filter(|item| imdb(text(&item["show"]["externals"], "imdb")))
        .count())
}
#[cfg(test)]
pub(super) fn sub_canary() -> Result<Vec<Candidate>> {
    Query::parse("Night of the Living Dead 1968").candidates(
        &json("https://opensubtitles-v3.strem.io/subtitles/movie/tt0063350.json")?,
        "Night of the Living Dead",
        "zh-CN",
        "tt0063350",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_titles_require_the_same_identity() {
        assert_eq!(bilingual("星空 Star Field"), Some(("星空", "Star Field")));
        assert_eq!(bilingual("Star Field 星空"), Some(("星空", "Star Field")));
        assert_eq!(bilingual("星空 2001"), None);
        let a = serde_json::json!({"id":"tt1234567","releaseInfo":"2020","name":"Star Field"});
        assert!(same_work(&a, &a, "Star Field"));
        for (key, value) in [
            ("id", "tt7654321"),
            ("releaseInfo", "2019"),
            ("name", "Star Field: Part II"),
        ] {
            let mut b = a.clone();
            b[key] = value.into();
            assert!(!same_work(&a, &b, "Star Field"));
        }
    }
    #[test]
    fn ambiguous_releases_and_redirects_are_rejected() {
        let meta = serde_json::json!({"metas":[{"id":"tt1234567","name":"Dune","type":"movie","releaseInfo":"1984"},{"id":"tt9876543","name":"Dune","type":"movie","releaseInfo":"2021"}]});
        assert!(Query::parse("Dune").resolve(&meta).unwrap().is_none());
        assert_eq!(
            Query::parse("Dune 2021").resolve(&meta).unwrap().unwrap()["id"],
            "tt9876543"
        );
        assert!(Query::parse("Dune 2020").resolve(&meta).unwrap().is_none());
        assert!(download_url("https://subs5.strem.io.example.com/en/download/subencoding-stremio-utf8/src-api/file/123").is_none());
        assert!(download_url("https://subs5.strem.io/en/download/subencoding-stremio-utf8/src-api/file/123?url=evil").is_none());
        assert!(!chinese("字幕示例\nEnglish only".as_bytes()));
        assert!(!chinese(
            "今日はどうですか\n今日はどうですか\n今日はどうですか".as_bytes()
        ));
        assert!(chinese("第一句话\n第二句话\n第三句话".as_bytes()));
    }
    #[test]
    fn bilingual_anime_and_japanese_only_are_distinct() {
        let jp = "今日はどこへ行きたいですか\n".repeat(30);
        let pair = jp.clone() + &"你今天想去哪里？\n".repeat(30);
        assert!(chinese(pair.as_bytes()));
        assert!(!chinese(
            (jp + "字幕组制作\n字幕组制作\n字幕组制作").as_bytes()
        ));
        assert!(!chinese("TV listing and credits".as_bytes()));
    }

    #[test]
    fn stylized_names_keep_year_and_sequel_guards() {
        assert!(stylized("ab3de", "abcde"));
        assert!(!stylized("abcd3", "abcde"));
        assert!(!stylized("a12de", "abcde"));
        let data = serde_json::json!({"metas":[{"id":"tt1234567","name":"abcde","type":"movie","releaseInfo":"1998"}]});
        for (q, ok) in [
            ("ab3de", false),
            ("ab3de 1997", false),
            ("ab3de 1998", true),
        ] {
            assert_eq!(Query::parse(q).resolve(&data).unwrap().is_some(), ok);
        }
    }
    #[test]
    fn verify_season_premiere_without_borrowing_another_year() {
        let meta = serde_json::json!({"meta":{"id":"tt1234567","videos":[{"id":"tt1234567:2:1","number":1,"season":2,"firstAired":"2020-01-02"}]}});
        assert!(season_year(&meta, "tt1234567", 2, "2020"));
        assert!(!season_year(&meta, "tt1234567", 2, "2021"));
        assert!(!season_year(&meta, "tt1234567", 3, "2020"));
        assert!(!season_year(&meta, "tt1234568", 2, "2020"));
    }

    #[test]
    fn secondary_prefix_cannot_steal_a_romanized_alias() {
        let meta = serde_json::json!({"metas":[{"name":"Main Series","type":"series","id":"tt1234567"},{"name":"Romaji: Special","type":"series","id":"tt2345678"}]});
        assert!(
            Query::parse("Romaji S02E01")
                .resolve(&meta)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn absolute_mapping_skips_specials_and_rejects_gaps() {
        let id = "tt1234567";
        let rows = |(s, e)| serde_json::json!({"season":s,"number":e,"id":format!("{id}:{s}:{e}")});
        let mut meta = serde_json::json!({"meta":{"id":id,"videos":[rows((0,1)),rows((1,1)),rows((1,2)),rows((2,1))]}});
        assert_eq!(map_absolute(&meta, id, 3), Some((2, 1)));
        assert_eq!(map_absolute(&meta, id, 4), None);
        let mut duplicate = meta.clone();
        duplicate["meta"]["videos"]
            .as_array_mut()
            .unwrap()
            .push(rows((2, 1)));
        assert_eq!(map_absolute(&duplicate, id, 3), None);
        meta["meta"]["videos"][2]["firstAired"] = serde_json::json!("2023-04-05");
        meta["meta"]["videos"][3]["firstAired"] = serde_json::json!("2022-10-03");
        assert_eq!(map_absolute(&meta, id, 3), None);
        assert_eq!(map_absolute(&meta, id, 2), Some((1, 2)));
        meta["meta"]["videos"][2] = rows((1, 3));
        assert_eq!(map_absolute(&meta, id, 3), None);
        assert!(!Query::parse("Example S03E05").absolute);
        assert!(Query::parse("Example 第26集").absolute);
    }
    #[test]
    fn movie_year_ignores_tv_title_numbers_dimensions_and_disagreements() {
        let q = Query::parse("Example 2021");
        assert_eq!(
            q.year_hint("Example.2021.1080p.srt", "Example 2021"),
            YearHint::Same
        );
        assert_eq!(
            q.year_hint("Example.srt", "Example 2020"),
            YearHint::Different
        );
        for (file, release) in [
            ("Example.2020.srt", "Example 2021"),
            ("Example 1920x1080", "Example 2048.1080"),
            ("folder.2020/Example.srt", "Example 2021p"),
        ] {
            assert_eq!(q.year_hint(file, release), YearHint::Unknown);
        }
        for phrase in [
            "Example",
            "Example 2021 S02E01",
            "1917 2019",
            "Film 2001 2021",
        ] {
            assert_eq!(
                Query::parse(phrase).year_hint("Film.2021.srt", ""),
                YearHint::Unknown
            );
        }
    }

    #[test]
    fn year_only_breaks_ties_and_does_not_override_explicit_choices() {
        use super::super::{alternatives, providers::rank_release};
        let make = |i: i32, lang: &str, name: &str| {
            serde_json::json!({"lang":lang,"season":0,"episode":0,
            "subtitleFileName":name,"url":format!("https://subs5.strem.io/en/download/subencoding-stremio-utf8/src-api/file/{i}")})
        };
        let ranked = |other: &str, wanted: &str, lang: &str| {
            let data = serde_json::json!({"subtitles":[make(1,"zhs","Film.2022.BluRay.srt"),make(2,lang,other)]});
            let mut rows = Query::parse("Film 2021")
                .candidates(&data, "Film (2021)", "zh-CN", "tt1234567")
                .unwrap();
            rank_release(&mut rows, "zh-CN", wanted);
            rows
        };
        let stem = "Film.2021.BluRay";
        let rows = ranked("Film.2021.BluRay.srt", stem, "zht");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].edition.year, YearHint::Same);
        assert_eq!(rows[1].edition.year, YearHint::Different);
        assert!(alternatives(&rows, 0).is_empty());
        for (name, lang) in [
            ("Film.2021.WEB-DL.srt", "zht"),
            ("Film.2021.Extended.BluRay.srt", "zht"),
            ("Film.2021.HDCAM.srt", "zht"),
            ("Film.2021.BluRay.srt", "zhc"),
            ("Film.BluRay.srt", "zht"),
        ] {
            assert_eq!(
                ranked(name, stem, lang)[0].edition.year,
                YearHint::Different
            );
        }
        assert_eq!(
            ranked("Film.2021.Extended.BluRay.srt", "Film.2021.Extended", "zht").len(),
            1
        );
    }

    #[test]
    fn exact_season_and_episode_are_required() {
        let q = Query::parse("节目 2022 S02E03");
        let mut sub = serde_json::json!({"subtitles":[{"lang":"zho","season":2,"episode":3,
        "subtitleFileName":"Show.S02E03.chs.srt","url":"https://subs5.strem.io/en/download/subencoding-stremio-utf8/src-api/file/123"}]});
        let count = |v: &Value| q.candidates(v, "Show", "zh-CN", "tt1234567").unwrap().len();
        assert_eq!(count(&sub), 1);
        for release in [
            "Show.S02E04",
            "Show S02E03E04",
            "Show.S02E03-04",
            "Show S01E03",
        ] {
            sub["subtitles"][0]["movieReleaseName"] = release.into();
            assert_eq!(count(&sub), 0, "{release}");
        }
        sub["subtitles"][0]["movieReleaseName"] = "Show.S02E03".into();
        sub["subtitles"][0]["season"] = 1.into();
        assert_eq!(count(&sub), 0);
        sub["subtitles"][0]["season"] = 2.into();
        sub["subtitles"][0]["subtitleFileName"] = "Show.S02E04.srt".into();
        assert_eq!(count(&sub), 0);
    }

    #[test]
    #[ignore = "Live search, download and text validation only. No commercial videos required."]
    fn live_chinese_index() {
        // Approximate full runtimes in minutes, for duration screening only.
        // This diagnostic has no commercial video and does not assess sync.
        diagnostic(&[
            ("黑客帝国 1999", 136),
            ("星际穿越 2014", 169),
            ("千与千寻 2001", 125),
            ("Inception 2010", 148),
            ("His Girl Friday 1940", 88),
            ("Night of the Living Dead 1968", 96),
            ("绝命毒师 S01E01", 58),
            ("Game of Thrones S01E01", 62),
            ("Friends S01E01", 22),
            ("进击的巨人 S01E01", 24),
            ("葬送的芙莉莲 第3集", 24),
            ("Spy x Family S01E01", 24),
            ("Demon Slayer S01E01", 24),
            ("Death Note S01E01", 23),
            ("Sherlock Holmes 1954 S01E01", 27),
            ("Kumo to chûrippu 1943", 16),
            ("Momotaro no umiwashi 1943", 37),
            ("The Dark Knight 2008", 152),
            ("Parasite 2019", 132),
            ("肖申克的救赎 1994", 142),
            ("Titanic 1997", 194),
            ("Stranger Things S02E03", 51),
            ("The Last of Us S01E02", 53),
            ("Better Call Saul S03E05", 49),
            ("Chernobyl S01E02", 65),
            ("Death Note 2006 S01E01", 23),
            ("鬼灭之刃 S01E01", 24),
            ("Fullmetal Alchemist Brotherhood S01E03", 24),
            ("One Punch Man S01E01", 24),
            ("Your Name 2016", 107),
            ("The Godfather 1972", 175),
            ("Forrest Gump 1994", 142),
            ("Dune 2021", 155),
            ("The Truman Show 1998", 103),
            ("老友记 第二季 第三集", 22),
            ("Breaking Bad S03E07", 47),
            ("Game of Thrones 2x09", 55),
            ("The Boys Season 2 Episode 3", 59),
            ("Sherlock 2010 S02E01", 89),
            ("The Walking Dead S03E01", 43),
            ("Shingeki no Kyojin S02E01", 24),
            ("[Group] Shingeki no Kyojin - 26 [1080p]", 24),
            ("鋼の錬金術師 FULLMETAL ALCHEMIST S01E05", 24),
            ("咒术回战 第二季第1话", 24),
            ("Sousou no Frieren S01E04", 24),
            ("One Punch Man S02E01", 24),
            ("Naruto S01E01", 23),
            ("スパイファミリー S01E02", 24),
        ]);
    }

    #[test]
    #[ignore = "Independent commercial title searches. Does not play commercial movies."]
    fn live_validation_set() {
        diagnostic(&[
            ("Fight Club 1999", 139),
            ("The Prestige 2006", 130),
            ("Arrival 2016", 116),
            ("寻梦环游记 2017", 105),
            ("House of Cards 2013 S02E01", 50),
            ("Black Mirror S03E01", 63),
            ("The Office 2005 S04E03", 22),
            ("怪奇物语 第三季第5集", 52),
            ("Vinland Saga S02E03", 24),
            ("Mob Psycho 100 S02E04", 24),
            ("ぼっち・ざ・ろっく！ S01E01", 24),
            ("ハイキュー!! S01E03", 24),
        ]);
    }

    #[test]
    #[ignore = "Frozen independent test set; never passed to the production resolver"]
    fn heldout_chinese_search() {
        frozen(include_str!("../../tests/subtitles/heldout.tsv"), 36);
    }
    #[test]
    #[ignore = "Independent validation, never used by the resolver"]
    fn fresh_chinese_search() {
        frozen(include_str!("../../tests/subtitles/validation.tsv"), 24);
    }
    fn frozen(tsv: &str, count: usize) {
        let queries: Vec<_> = tsv
            .lines()
            .map(|line| {
                let fields: Vec<_> = line.split('\t').collect();
                assert_eq!(fields.len(), 5);
                (fields[1], fields[2].parse().unwrap())
            })
            .collect();
        assert_eq!(queries.len(), count);
        diagnostic(&queries);
    }

    fn diagnostic(queries: &[(&str, u32)]) {
        use super::super::{Reply, alternatives, providers::rank, try_load};
        for &(raw, minutes) in queries {
            let phrase = matching::title(raw);
            let result = lookup(&phrase, "zh-CN", &|| false).and_then(|mut rows| {
                rank(&mut rows, "zh-CN");
                let Some(row) = rows.first() else {
                    return Ok((0, String::new(), String::new(), 0));
                };
                let Reply::Loaded(sub) = try_load(
                    (row.target.clone(), row.label.clone()),
                    alternatives(&rows, 0),
                    std::path::Path::new(""),
                    minutes as f64 * 60.,
                    &std::sync::atomic::AtomicBool::new(false),
                )?
                else {
                    return Err(FAILED);
                };
                let track = std::fs::read_to_string(&sub.path).unwrap();
                let cues = super::super::sync::starts(&track);
                Ok((
                    rows.len(),
                    row.label.clone(),
                    sub.title.clone(),
                    *cues.last().unwrap() / 1000,
                ))
            });
            match result {
                Ok((n, first, loaded, last)) => {
                    eprintln!("Q|{raw}|{phrase}|{minutes}|{n}|{first}|{loaded}|{last}")
                }
                Err(e) => eprintln!("Q|{raw}|{phrase}|{minutes}|ERR|{e}||0"),
            }
            std::thread::sleep(std::time::Duration::from_millis(650));
        }
    }
}

#[test]
fn anime_alias_needs_exact_identity_and_real_episode() {
    use serde_json::json;
    let q = Query::parse("Hikari no Umi S02E03");
    let a = json!({"type":"series","animeType":"TV","name":"Ocean of Light","aliases":["Hikari no Umi"],"imdb_id":"tt1234567","releaseInfo":"2019"});
    assert!(anime_alias(&q, &json!({"metas":[a,a]})).is_none());
    assert!(anime_alias(&q, &json!({"metas":[a]})).is_some());
    let mut m = json!({"meta":{"type":"series","id":"tt1234567","name":"Ocean of Light","releaseInfo":"2019–","videos":[{"season":2,"number":3,"id":"tt1234567:2:3"}]}});
    assert!(confirm_anime(&q, &a, &m).is_some());
    assert!(confirm_anime(&Query::parse("Hikari no Umi S01E03"), &a, &m).is_none());
    m["meta"]["releaseInfo"] = json!("2021");
    assert!(confirm_anime(&q, &a, &m).is_none());
}

#[cfg(test)]
#[test]
#[ignore]
fn anime_two_directories() {
    let q = Query::parse("Shingeki no Kyojin 第26集");
    let list=json("https://anime-kitsu.strem.fun/catalog/anime/kitsu-anime-list/search=Shingeki%20no%20Kyojin.json").unwrap();
    let alias = anime_alias(&q, &list).unwrap();
    let detail = json("https://v3-cinemeta.strem.io/meta/series/tt2560140.json").unwrap();
    assert!(confirm_anime(&q, alias, &detail).is_some());
    assert_eq!(map_absolute(&detail, "tt2560140", 26), Some((2, 1)));
}

#[test]
fn avoid_duplicate_mirrors_before_source_fallback() {
    let make = |host: &str| {
        serde_json::json!({"lang":"zhs","season":1,"episode":2,
 "subtitleFileName":"Film.S01E02.srt","url":format!("https://{host}.strem.io/en/download/subencoding-stremio-utf8/src-api/file/123")})
    };
    let j = serde_json::json!({"subtitles":[make("subs"),make("subs4"),make("subs5")]});
    let rows = Query::parse("Example S01E02")
        .candidates(&j, "Example", "zh-CN", "tt1234567")
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert!(matches!(&rows[0].target,Target::Chinese(u) if u.starts_with("https://subs4.")));
}
#[cfg(test)]
pub(super) fn alias_canary() -> Result<usize> {
    let list = json(
        "https://anime-kitsu.strem.fun/catalog/anime/kitsu-anime-list/search=Shingeki%20no%20Kyojin.json",
    )?;
    Ok(usize::from(
        anime_alias(&Query::parse("Shingeki no Kyojin 第26集"), &list)
            .is_some_and(|m| text(m, "imdb_id") == "tt2560140"),
    ))
}

#[test]
fn ass_metadata_is_not_translation() {
    let make = |body: &str| {
        format!("[Script Info]\n[Events]\n{}",format!("Dialogue: 0,0:01:00.00,0:01:01.00,我的中文字幕,字幕组,0,0,0,,{{\\fn中文字体}}{body}\n").repeat(30))
    };
    assert!(!chinese(make("This is English.").as_bytes()));
    assert!(chinese(make("这是一段中文对白。").as_bytes()));
}

#[test]
fn localized_rank_one_is_not_identity_evidence() {
    let meta = serde_json::json!({"metas":[{"id":"tt14168162","name":"Bosch: Legacy","type":"series","releaseInfo":"2022"}]});
    for phrase in ["傲骨贤妻 S02E04", "傲骨贤妻 2022 S02E04", "別番組 第4集"] {
        assert!(Query::parse(phrase).resolve(&meta).unwrap().is_none());
    }
    assert!(
        Query::parse("Bosch Legacy S02E04")
            .resolve(&meta)
            .unwrap()
            .is_some()
    );
}
