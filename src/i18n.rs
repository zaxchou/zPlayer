//! Three columns: simplified Chinese (key), traditional Chinese and English.
//! Keep one text block and build a small offset index at compile time.
use crate::settings::Language;
const TEXT: &str = include_str!("strings.tsv");
const SLOTS: usize = 256;
// Empty buckets terminate probing. All indices are UTF-8 byte offsets.
const MAX_KEY: usize = 256;
type Row = [u16; 4];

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
    let mut index = [[0; 4]; SLOTS];
    let mut row = [0u16; 4];
    let mut column = 1;
    let mut count = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\t' {
            assert!(column < 3);
            row[column] = i as u16;
            column += 1;
        } else if data[i] == b'\n' {
            assert!(column == 3 && count < SLOTS * 3 / 4);
            assert!((row[1] - row[0]) as usize <= MAX_KEY);
            row[3] = (if i > 0 && data[i - 1] == b'\r' {
                i - 1
            } else {
                i
            }) as u16;
            let mut at = slot(data, row[0] as usize, row[1] as usize);
            while index[at][3] != 0 {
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
            let [a, b, c, d] = INDEX[at];
            if d == 0 {
                return text;
            }
            if &TEXT[a as usize..b as usize] == text {
                return if self == Self::Hant {
                    &TEXT[b as usize + 1..c as usize]
                } else {
                    &TEXT[c as usize + 1..d as usize]
                };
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
            assert_eq!(Language::Hant.tr(key), fields.next().unwrap());
            assert_eq!(Language::English.tr(key), fields.next().unwrap());
            assert!(fields.next().is_none());
        }
        assert_eq!(Language::English.tr("第九集.mkv"), "第九集.mkv");
    }
}
