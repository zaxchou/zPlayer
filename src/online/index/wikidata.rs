//! Wikidata (CC0) last resort. Search hits are only a join key. Require a
//! unique television entity, release year, IMDb ID and second catalog check.
use super::*;

fn exact_entities<'a>(title: &str, search: &'a Value) -> Option<Vec<&'a str>> {
    if search.get("error").is_some()
        || search.get("search-continue").is_some()
            && search["search"]
                .as_array()?
                .last()
                .is_some_and(|v| normalized(text(&v["match"], "text")) == normalized(title))
    {
        return None;
    }
    let key = normalized(title);
    let mut ids = vec![];
    for item in search["search"].as_array()? {
        if normalized(text(&item["match"], "text")) != key {
            continue;
        }
        let id = text(item, "id");
        if !id
            .strip_prefix('Q')
            .is_some_and(|v| (1..=12).contains(&v.len()) && v.bytes().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    (1..=5).contains(&ids.len()).then_some(ids)
}

fn claims<'a>(v: &'a Value, p: &str) -> impl Iterator<Item = &'a Value> {
    v["claims"][p]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| matches!(text(c, "rank"), "normal" | "preferred"))
        .map(|c| &c["mainsnak"]["datavalue"]["value"])
}

fn identify<'a>(q: &Query, ids: &[&str], data: &'a Value) -> Option<(&'a str, &'a str, &'a str)> {
    let mut found = None;
    for id in ids {
        let v = &data["entities"][*id];
        if text(v, "id") != *id || text(v, "type") != "item" {
            return None;
        }
        // TV series and anime television series. Comics, specials, live
        // action films, characters and individual season pages are excluded.
        if !claims(v, "P31").any(|c| matches!(text(c, "id"), "Q5398426" | "Q63952888")) {
            continue;
        }
        let mut dates = claims(v, "P580");
        let date = dates.next()?;
        let year = text(date, "time").strip_prefix('+')?.get(..4)?;
        if dates.next().is_some() || date["precision"].as_u64()? < 9 || !matching::year(year) {
            return None;
        }
        if q.year.is_some_and(|y| y != year) {
            continue;
        }
        let mut numbers = claims(v, "P345");
        let imdb_id = numbers.next()?.as_str()?;
        let name = text(&v["labels"]["en"], "value");
        if !imdb(imdb_id) || numbers.next().is_some() || name.is_empty() || found.is_some() {
            return None;
        }
        found = Some((imdb_id, name, year));
    }
    found
}

pub(super) fn lookup(q: &Query, cancelled: &impl Fn() -> bool) -> Result<Option<Value>> {
    if q.episode.is_none() || normalized(q.title).chars().count() < 3 || cancelled() {
        return Ok(None);
    }
    let language = if q.title.chars().any(|c| matches!(c, 'ぁ'..='ヿ')) {
        "ja"
    } else if q.title.chars().any(|c| matches!(c, '㐀'..='鿿')) {
        "zh"
    } else {
        return Ok(None);
    };
    let list = json(&format!(
        "https://www.wikidata.org/w/api.php?action=wbsearchentities&search={}&language={language}&format=json",
        encode(q.title)
    ))?;
    let Some(ids) = exact_entities(q.title, &list) else {
        return Ok(None);
    };
    if cancelled() {
        return Err(FAILED);
    }
    let data = json(&format!(
        "https://www.wikidata.org/w/api.php?action=wbgetentities&ids={}&props=claims%7Clabels&languages=en%7Czh%7Cja&format=json",
        ids.join("%7C")
    ))?;
    let Some((id, name, year)) = identify(q, &ids, &data) else {
        return Ok(None);
    };
    confirm_release(q, id, name, year, cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn claim(v: Value) -> Value {
        json!({"rank":"normal","mainsnak":{"datavalue":{"value":v}}})
    }
    #[test]
    fn reject_homonyms_bad_years_and_manga() {
        let q = Query::parse("无名测试 S01E02");
        let id = "tt1234567";
        let series = json!({"type":"item","id":"Q1","labels":{"en":{"value":"Title"}},"claims":{"P31":[claim(json!({"id":"Q5398426"}))],"P580":[claim(json!({"time":"+2020-01-01","precision":11}))],"P345":[claim(json!(id))]}});
        let mut data = json!({"entities":{"Q1":series,"Q2":series}});
        data["entities"]["Q2"]["id"] = json!("Q2");
        let ids = ["Q1", "Q2"];
        assert!(identify(&q, &ids, &data).is_none());
        data["entities"]["Q2"]["claims"]["P31"] = json!([claim(json!({"id":"Q21198342"}))]);
        assert_eq!(identify(&q, &ids, &data), Some((id, "Title", "2020")));
        assert!(identify(&Query::parse("无名测试 2023 S01E02"), &ids, &data).is_none());
        data["entities"]["Q1"]["claims"]["P345"] = json!([claim(json!("tt1234567/../other"))]);
        assert!(identify(&q, &ids, &data).is_none());
    }
    #[test]
    fn truncated_exact_matches_are_ambiguous() {
        let search = json!({"search-continue":7,"search":[{"id":"Q4","match":{"text":"同名剧"}}]});
        assert!(exact_entities("同名剧", &search).is_none());
        assert!(
            lookup(&Query::parse("同名剧 S01E02"), &|| true)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn no_prefix_or_external_paths() {
        for id in ["Q1%7CQ2", "Q1&format=x", "Q"] {
            assert!(
                exact_entities(
                    "标题示例",
                    &json!({"search":[{"id":id,"match":{"text":"标题示例"}}]})
                )
                .is_none()
            );
        }
        assert!(
            exact_entities(
                "标题示例",
                &json!({"search":[{"id":"Q1","match":{"text":"标题示例2"}}]})
            )
            .is_none()
        );
    }
    #[test]
    #[ignore = "Wikidata and Cinemeta public catalogs"]
    fn live_translated_drama() {
        let r = lookup(&Query::parse("国土安全 S02E02"), &|| false)
            .unwrap()
            .unwrap();
        assert_eq!(r["id"], "tt1796960");
        assert_eq!(r["name"], "Homeland");
    }
}
