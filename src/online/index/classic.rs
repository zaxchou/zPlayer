//! Some local and romanized names are shared by different TV adaptations.
//! Resolve the edition before general title search. Never infer a remake
//! from a bare title, a numbered episode, or the first catalog result.
use super::{Query, normalized};

pub(super) enum Identity {
    Other,
    Reject,
    Check(&'static str, &'static str, &'static str),
}

pub(super) fn identity(q: &Query) -> Identity {
    use Identity::*;
    let Some((s, e)) = q.episode else {
        return Other;
    };
    let key = normalized(q.title);
    let base = key.strip_suffix("theanimatedseries").unwrap_or(&key);
    let animated = base != key;
    let base = base.strip_suffix("thebeautifulworld").unwrap_or(base);
    if matches!(
        base,
        "奇诺之旅" | "奇諾之旅" | "キノの旅" | "kinonotabi" | "kinosjourney"
    ) {
        return match (q.year, animated, s, e) {
            (Some("2003"), false, 1, 1..=13) => Check("tt0433498", "Kino's Journey", "2003"),
            (Some("2017"), _, 1, 1..=12) | (None, true, 1, 1..=12) => Check(
                "tt6638842",
                "Kino's Journey -the Beautiful World- the Animated Series",
                "2017",
            ),
            _ => Reject,
        };
    }
    // Do not let a generic alias service collapse a compilation, movie or
    // separately numbered second cour back into the original TV run.
    if [
        "虫师续章",
        "蟲師續章",
        "蟲師続章",
        "mushishizokushou",
        "mushishizokusho",
    ]
    .iter()
    .any(|prefix| key.starts_with(prefix))
    {
        return Reject;
    }
    match key.as_str() {
        "虫师" | "蟲師" | "虫師" | "mushishi" => match (q.year, s, e) {
            (None | Some("2005"), 1, 1..=26) | (None | Some("2005" | "2014"), 2, 1..=20) => {
                Check("tt0807832", "Mushi-Shi", "2005")
            }
            // Avoid converting a sequel-local number into an absolute one.
            _ => Reject,
        },
        "白箱" | "shirobako" => match (q.year, s, e) {
            (None | Some("2014"), 1, 1..=24) => Check("tt3985228", "Shirobako", "2014"),
            _ => Reject,
        },
        _ => Other,
    }
}

// Zoku Shou's continuous numbering restarts at 1. The separately numbered
// second cour and specials require their own evidence and are not folded in.
pub(super) fn prepare(q: &mut Query) -> bool {
    let Some((s, e)) = q.episode else { return true };
    let name = normalized(q.title);
    if matches!(
        name.as_str(),
        "虫师续章" | "蟲師續章" | "蟲師続章" | "mushishizokushou" | "mushishizokusho"
    ) {
        if (!q.absolute && s != 2) || !(1..=20).contains(&e) || q.year.is_some_and(|y| y != "2014")
        {
            return false;
        }
        q.title = "Mushi-Shi";
        q.episode = Some((2, e));
        q.absolute = false;
    }
    true
}

// A referral from another catalog must not turn an unrecognized title
// (for example a film or an OVA) into a protected TV series.
pub(super) fn compatible_id(q: &Query, id: &str) -> bool {
    if !matches!(id, "tt0807832" | "tt3985228" | "tt0433498" | "tt6638842") {
        return true;
    }
    matches!(identity(q),Identity::Check(expected,_,_) if expected==id)
}

// Offline matching is deliberately narrower than online title discovery.
// Both names must independently identify the same adaptation and episode.
pub(in crate::online) fn local_key(clean: &str) -> Option<(&'static str, u32, u32)> {
    let mut q = Query::parse(clean);
    if !prepare(&mut q) {
        return None;
    }
    let Identity::Check(id, _, _) = identity(&q) else {
        return None;
    };
    let (s, e) = q.episode?;
    Some((id, s, e))
}

#[cfg(test)]
mod tests {
    use super::super::matching;
    use super::*;
    fn classify(stem: &str) -> Option<(&'static str, u32, u32)> {
        local_key(&matching::title(stem))
    }
    #[test]
    fn ambiguous_catalog_results_are_not_authoritative() {
        for name in [
            "Kino no Tabi S01E07",
            "キノの旅 S01E07",
            "Kino no Tabi 2003 S01E07",
        ] {
            assert!(!compatible_id(&Query::parse(name), "tt6638842"));
        }
        assert!(!compatible_id(
            &Query::parse("白箱 劇場版 S01E01"),
            "tt3985228"
        ));
        assert!(!compatible_id(
            &Query::parse("Mushishi Zoku Shou 2nd Season S01E03"),
            "tt0807832"
        ));
    }

    #[test]
    fn remakes_need_an_explicit_edition() {
        for name in [
            "奇诺之旅",
            "奇諾之旅",
            "キノの旅",
            "Kino no Tabi",
            "Kino's Journey",
        ] {
            for (year, id) in [(2003, "tt0433498"), (2017, "tt6638842")] {
                assert_eq!(classify(&format!("{name} {year} S01E07")), Some((id, 1, 7)));
            }
            assert_eq!(classify(&format!("{name} S01E07")), None);
        }
        assert_eq!(
            classify("Kino no Tabi - the Beautiful World - the Animated Series S01E07"),
            Some(("tt6638842", 1, 7))
        );
        for bad in [
            "奇诺之旅 2017 S01E13",
            "Kino no Tabi 2003 S02E01",
            "奇诺之旅 2003 OVA S01E07",
            "奇诺之旅 2005 S01E01",
        ] {
            assert_eq!(classify(bad), None);
        }
    }
    #[test]
    fn separate_sequels_films_and_extras() {
        assert_eq!(classify("蟲師 S01E05"), Some(("tt0807832", 1, 5)));
        assert_eq!(classify("虫师 2014 S02E03"), Some(("tt0807832", 2, 3)));
        assert_eq!(classify("蟲師 続章 第3話"), Some(("tt0807832", 2, 3)));
        assert_eq!(classify("白箱 S01E03"), Some(("tt3985228", 1, 3)));
        for bad in [
            "蟲師 続章 S01E03",
            "Mushishi Zoku Shou Part 2 S01E01",
            "蟲師 2014 S01E01",
            "白箱 2020 S01E01",
            "白箱 S01E25",
            "白箱 OVA01",
            "剧场版 白箱 S01E03",
            "蟲師 特別篇 第2話",
        ] {
            assert_eq!(classify(bad), None, "{bad}");
        }
    }
}
