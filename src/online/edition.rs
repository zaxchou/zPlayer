//! Local release evidence. Compare the actual file stem with both subtitle
//! metadata fields. None of these extra hints are sent to a service.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Cut {
    #[default]
    Unknown,
    Theatrical,
    Extended,
    Director,
    Final,
    Unrated,
    Uncut,
    Conflict,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Source {
    #[default]
    Unknown,
    Disc,
    Web,
    Dvd,
    Broadcast,
    Recording,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum YearHint {
    Same,
    #[default]
    Unknown,
    Different,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Edition {
    pub year: YearHint,
    cut: Cut,
    source: Source,
}
impl Edition {
    pub fn parse(input: &str) -> Self {
        let text = input.to_ascii_lowercase().replace(['\'', '’'], "");
        let words = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty());
        let mut result = Self::default();
        let mut prev = "";
        for word in words {
            let cut = match (prev, word) {
                (
                    _,
                    "theatricalcut" | "theatricaledition" | "theatrical" | "院线版" | "劇場公映版"
                    | "公映版",
                ) => Cut::Theatrical,
                (
                    _,
                    "extendedcut" | "extendededition" | "extended" | "加长版" | "加長版" | "延长版",
                ) => Cut::Extended,
                ("directors" | "director", "cut")
                | (_, "directorcut" | "directorscut" | "导演剪辑版" | "導演剪輯版") => {
                    Cut::Director
                }
                ("final", "cut") | (_, "finalcut" | "最终剪辑版" | "最終剪輯版") => {
                    Cut::Final
                }
                (_, "unrated" | "未分级版") => Cut::Unrated,
                (_, "uncut" | "未删减版" | "未刪減版") => Cut::Uncut,
                _ => Cut::Unknown,
            };
            if cut != Cut::Unknown {
                result.cut = if result.cut == Cut::Unknown || result.cut == cut {
                    cut
                } else {
                    Cut::Conflict
                };
            }
            let source = match (prev, word) {
                (
                    _,
                    "cam" | "hdcam" | "camrip" | "hdts" | "hdtc" | "telesync" | "telecine"
                    | "dvdscr" | "screener",
                )
                | ("hd", "ts" | "tc") => Source::Recording,
                (_, "bluray" | "bdrip" | "brrip" | "remux" | "bdremux") | ("blu", "ray") => {
                    Source::Disc
                }
                (_, "webdl" | "webrip") | ("web", "dl" | "rip") => Source::Web,
                (_, "dvd" | "dvdrip") => Source::Dvd,
                (_, "hdtv" | "pdtv") => Source::Broadcast,
                _ => Source::Unknown,
            };
            if source == Source::Recording || result.source == Source::Unknown {
                result.source = source
            }
            prev = word;
        }
        result
    }
    pub fn safe(self) -> bool {
        self.cut != Cut::Conflict && self.source != Source::Recording
    }
    pub fn accepts(self, other: Self) -> bool {
        self.safe() && other.safe() && (self.cut == Cut::Unknown || self.cut == other.cut)
    }
    pub fn same_cut(self, other: Self) -> bool {
        self.safe() && other.safe() && self.cut == other.cut
    }
    pub fn score(self, other: Self) -> (bool, u8) {
        let grade = if self.source != Source::Unknown {
            if self.source == other.source {
                0
            } else if other.source == Source::Unknown {
                1
            } else {
                2
            }
        } else {
            match other.source {
                Source::Disc | Source::Web => 0,
                Source::Unknown => 1,
                _ => 2,
            }
        };
        (self.cut != other.cut, grade)
    }
    pub fn label(self) -> &'static str {
        match self.cut {
            Cut::Director => "Director’s Cut",
            Cut::Extended => "Extended",
            Cut::Theatrical => "Theatrical",
            Cut::Final => "Final Cut",
            Cut::Unrated => "Unrated",
            Cut::Uncut => "Uncut",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_order_filters_before_first_choice_and_backup() {
        use super::super::{Candidate, Target, alternatives, providers::rank_release};
        let row = |label: &str| {
            let mut r = Candidate::new(label.into(), Target::Chinese(label.into()));
            r.edition = Edition::parse(label);
            r.priority = Some(0);
            r
        };
        let cases = || {
            vec![
                row("Film HDCAM"),
                row("Film Extended BluRay"),
                row("Film WEB-DL"),
                row("Film BluRay"),
                row("Film Extended WebRip"),
            ]
        };
        let mut rows = cases();
        rank_release(&mut rows, "zh-CN", "Film.2020.BluRay");
        assert_eq!(rows[0].label, "Film BluRay");
        assert_eq!(rows[1].label, "Film WEB-DL");
        assert!(rows.iter().all(|r| r.edition.safe()));
        rows[0].corroborate = Some(Box::new(row("Film Uncut")));
        assert_eq!(alternatives(&rows, 0).len(), 1);
        assert_eq!(alternatives(&rows, 0)[0].1, "Film WEB-DL");
        let mut rows = cases();
        rank_release(&mut rows, "zh-CN", "Film.2020.加长版.WEB-DL");
        assert_eq!(rows[0].label, "Film Extended WebRip");
        assert_eq!(rows.len(), 2);
        assert_eq!(alternatives(&rows, 0)[0].1, "Film Extended BluRay");
        rank_release(&mut rows, "zh-CN", "Film.2020.Theatrical");
        assert!(rows.is_empty());
    }
    #[test]
    fn edits_are_not_interchangeable_even_with_equal_runtime() {
        let dir = Edition::parse("Film.2020.Director's.Cut.WEB-DL");
        assert!(dir.accepts(Edition::parse("Film 导演剪辑版")));
        for name in [
            "Film 2020",
            "Film.2020.Extended",
            "Film 2020 公映版",
            "Film.Directors.Cut.Theatrical",
            "Film.Directors.Cut.HD-TC",
        ] {
            assert!(!dir.accepts(Edition::parse(name)), "{name}");
        }
        assert!(!Edition::parse("Film.加长版").accepts(Edition::parse("Film.未删减版")));
        assert!(!Edition::parse("Film.Final.Cut").accepts(Edition::parse("Film.FC")));
        assert!(Edition::parse("Film.TC.chs.srt").safe());
        assert!(!Edition::parse("Film.HDCAM.BluRay").safe());
        assert!(
            dir.score(Edition::parse("Directors Cut WEBRip"))
                < dir.score(Edition::parse("Directors Cut DVD"))
        );
    }
}

#[test]
fn full_edition_words_only() {
    let wanted = Edition::parse("Example.Theatrical.Cut");
    assert!(wanted.accepts(Edition::parse("Example.TheatricalCut")));
    assert!(!wanted.accepts(Edition::parse("Example.ExtendedEdition")));
    assert!(!Edition::parse("Movie.Directors.Cut").accepts(Edition::parse("Movie.DC")));
}
