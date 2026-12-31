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

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|lang| lang.code().eq_ignore_ascii_case(code))
    }
}

const LANGS: usize = Language::ALL.len();
const TEXT: &str = include_str!("strings.tsv");
const SLOTS: usize = 256;
// Empty buckets terminate probing. All indices are UTF-8 byte offsets.
const MAX_KEY: usize = 256;
type Row = [u16; LANGS + 1];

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
    assert!(data.len() < u16::MAX as usize);
    let mut index = [[0; LANGS + 1]; SLOTS];
    let mut row = [0u16; LANGS + 1];
    let mut column = 1;
    let mut count = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\t' {
            assert!(column < LANGS);
            row[column] = i as u16;
            column += 1;
        } else if data[i] == b'\n' {
            assert!(column == LANGS && count < SLOTS * 3 / 4);
            assert!((row[1] - row[0]) as usize <= MAX_KEY);
            row[LANGS] = (if i > 0 && data[i - 1] == b'\r' {
                i - 1
            } else {
                i
            }) as u16;
            let mut at = slot(data, row[0] as usize, row[1] as usize);
            while index[at][LANGS] != 0 {
                at = (at + 1) % SLOTS;
            }
            index[at] = row;
            row[0] = (i + 1) as u16;
            column = 1;
            count += 1;
        }
        i += 1;
    }
    assert!(row[0] as usize == data.len());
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
            if row[LANGS] == 0 {
                return text;
            }
            if &TEXT[row[0] as usize..row[1] as usize] == text {
                let col = self as usize;
                return &TEXT[row[col] as usize + 1..row[col + 1] as usize];
            }
            at = (at + 1) % SLOTS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
