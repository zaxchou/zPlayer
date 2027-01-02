//! One column per language in strings.tsv. Build the lookup table at compile time.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum Language {
    #[default]
    Hans,
    Hant,
    English,
    Japanese,
    Korean,
    Spanish,
    German,
    French,
    Russian,
    Turkish,
    Portuguese,
    Ukrainian,
    Arabic,
}

impl Language {
    pub const ALL: [Self; 13] = [
        Self::Hans,
        Self::Hant,
        Self::English,
        Self::Japanese,
        Self::Korean,
        Self::Spanish,
        Self::German,
        Self::French,
        Self::Russian,
        Self::Turkish,
        Self::Portuguese,
        Self::Ukrainian,
        Self::Arabic,
    ];

    pub fn code(self) -> &'static str {
        [
            "zh-CN", "zh-TW", "en", "ja", "ko", "es", "de", "fr", "ru", "tr", "pt-BR", "uk", "ar",
        ][self as usize]
    }

    pub fn name(self) -> &'static str {
        [
            "简体中文",
            "繁體中文",
            "English",
            "日本語",
            "한국어",
            "Español",
            "Deutsch",
            "Français",
            "Русский",
            "Türkçe",
            "Português (BR)",
            "Українська",
            "العربية",
        ][self as usize]
    }

    #[cfg(windows)]
    pub fn system() -> Self {
        // Use Windows display language, not the keyboard layout or date format.
        // SAFETY: GetUserDefaultUILanguage has no arguments or ownership contract.
        Self::windows_ui(unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() })
    }

    #[cfg(any(windows, test))]
    fn windows_ui(id: u16) -> Self {
        match id & 0x03ff {
            0x04 if matches!(id, 0x0404 | 0x0c04 | 0x1404 | 0x7c04) => Self::Hant,
            0x04 => Self::Hans,
            0x11 => Self::Japanese,
            0x12 => Self::Korean,
            0x0a => Self::Spanish,
            0x07 => Self::German,
            0x0c => Self::French,
            0x19 => Self::Russian,
            0x1f => Self::Turkish,
            0x16 => Self::Portuguese,
            0x22 => Self::Ukrainian,
            0x01 => Self::Arabic,
            _ => Self::English,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn system() -> Self {
        Self::locale(&crate::macos::locale()).unwrap_or(Self::English)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn system() -> Self {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|v| std::env::var(v).ok())
            .find(|v| !v.is_empty());
        if matches!(locale.as_deref(), Some("C" | "POSIX")) {
            return Self::English;
        }
        std::env::var("LANGUAGE")
            .ok()
            .and_then(|list| list.split(':').find_map(Self::locale))
            .or_else(|| locale.as_deref().and_then(Self::locale))
            .unwrap_or(Self::English)
    }

    #[cfg(any(not(windows), test))]
    fn locale(code: &str) -> Option<Self> {
        let mut parts = code.split(['.', '@']).next()?.split(['-', '_']);
        let primary = parts.next()?;
        if primary.eq_ignore_ascii_case("zh") {
            for part in parts {
                if part.eq_ignore_ascii_case("Hans") {
                    return Some(Self::Hans);
                }
                if ["TW", "HK", "MO", "Hant"]
                    .iter()
                    .any(|k| part.eq_ignore_ascii_case(k))
                {
                    return Some(Self::Hant);
                }
            }
            return Some(Self::Hans);
        }
        if primary.eq_ignore_ascii_case("pt") {
            return Some(Self::Portuguese);
        }
        Self::parse(primary)
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|lang| lang.code().eq_ignore_ascii_case(code))
    }
}

const LANGS: usize = Language::ALL.len();
const TEXT: &str = include_str!("strings.tsv");
const SLOTS: usize = 424;
// Empty buckets terminate probing. All indices are UTF-8 byte offsets.
const MAX_KEY: usize = 256;
// The complete table exceeds 64 KiB, but each individual line is short.
// Keep one absolute offset and store only relative column ends per bucket.
#[derive(Clone, Copy)]
struct Row {
    start: u32,
    ends: [u16; LANGS],
}

const fn slot(bytes: &[u8], begin: usize, end: usize) -> usize {
    let mut h = 0usize;
    let mut i = begin;
    while i < end {
        h = h.wrapping_mul(31).wrapping_add(bytes[i] as usize);
        i += 1;
    }
    h % SLOTS
}

static INDEX: [Row; SLOTS] = {
    let data = TEXT.as_bytes();
    assert!(data.len() < u32::MAX as usize);
    let mut index = [Row {
        start: 0,
        ends: [0; LANGS],
    }; SLOTS];
    let mut start = 0;
    let mut ends = [0; LANGS];
    let mut column = 0;
    let mut count = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\t' || data[i] == b'\n' {
            let crlf = data[i] == b'\n' && i > start && data[i - 1] == b'\r';
            let end = i - start - crlf as usize;
            assert!(end <= u16::MAX as usize && column < LANGS);
            ends[column] = end as u16;
            column += 1;
        }
        if data[i] == b'\n' {
            assert!(column == LANGS && count < SLOTS * 3 / 4);
            assert!(ends[0] > 0 && ends[0] as usize <= MAX_KEY);
            let mut at = slot(data, start, start + ends[0] as usize);
            while index[at].ends[0] != 0 {
                at = (at + 1) % SLOTS;
            }
            index[at] = Row {
                start: start as u32,
                ends,
            };
            start = i + 1;
            column = 0;
            count += 1;
        }
        i += 1;
    }
    assert!(start == data.len());
    index
};

impl Language {
    pub fn tr(self, text: &str) -> &str {
        if self == Self::Hans || text.len() > MAX_KEY || text.is_ascii() {
            return text;
        }
        let mut at = slot(text.as_bytes(), 0, text.len());
        loop {
            let row = &INDEX[at];
            if row.ends[0] == 0 {
                return text;
            }
            let base = row.start as usize;
            if &TEXT[base..base + row.ends[0] as usize] == text {
                let col = self as usize;
                return &TEXT[base + row.ends[col - 1] as usize + 1..base + row.ends[col] as usize];
            }
            at = (at + 1) % SLOTS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn region_variants_choose_the_corresponding_ui() {
        use Language::*;
        for (id, locale, expected) in [
            (0x0804, "zh_CN.UTF-8", Hans),
            (0x1004, "zh-Hans-SG", Hans),
            (0x0404, "zh_TW", Hant),
            (0x0c04, "zh-HK", Hant),
            (0x1404, "zh-Hant-MO", Hant),
            (0x0409, "en_US", English),
            (0x0411, "ja_JP.UTF-8", Japanese),
            (0x0412, "ko_KR", Korean),
            (0x080a, "es_MX", Spanish),
            (0x0c07, "de_AT", German),
            (0x0c0c, "fr_CA", French),
            (0x0419, "ru_RU", Russian),
            (0x041f, "tr_TR", Turkish),
            (0x0816, "pt_PT", Portuguese),
            (0x0422, "uk_UA", Ukrainian),
            (0x0c01, "ar_EG", Arabic),
        ] {
            assert_eq!(Language::windows_ui(id), expected);
            assert_eq!(Language::locale(locale), Some(expected));
        }
        assert_eq!(Language::windows_ui(0x0410), English);
        assert_eq!(Language::locale("it_IT"), None);
    }

    #[test]
    fn translations_resolve_all_collisions_and_leave_dynamic_text_alone() {
        let mut seen = std::collections::BTreeSet::new();
        for line in TEXT.lines() {
            let mut fields = line.split('\t');
            let key = fields.next().unwrap();
            assert!(seen.insert(key));
            assert_eq!(Language::Hans.tr(key), key);
            for (i, lang) in Language::ALL.into_iter().enumerate() {
                assert_eq!(i, lang as usize);
                assert_eq!(Language::parse(lang.code()), Some(lang));
                if i > 0 {
                    let value = fields.next().unwrap();
                    assert!(!value.trim().is_empty() && !value.contains(['{', '}', '\\']));
                    assert_eq!(lang.tr(key), value);
                }
            }
            assert!(fields.next().is_none());
        }
        assert_eq!(Language::English.tr("第九集.mkv"), "第九集.mkv");
    }
}
