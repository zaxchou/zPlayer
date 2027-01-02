//! Optional secondary keys. Original shortcuts and accessibility keys remain usable.
pub const EDIT: [&str; 9] = [
    "key-play",
    "key-mute",
    "key-full",
    "key-snapshot",
    "key-copy",
    "key-subs",
    "key-pin",
    "key-mini",
    "key-list",
];
pub const ORDER: &[&str] = &[
    EDIT[0],
    EDIT[1],
    EDIT[2],
    EDIT[3],
    EDIT[4],
    EDIT[5],
    EDIT[6],
    EDIT[7],
    EDIT[8],
    "reset-keys",
];
pub const BINDINGS: [(&str, &str); 9] = [
    ("play", "播放 / 暂停"),
    ("mute", "静音切换"),
    ("full", "全屏"),
    ("snapshot", "保存画面"),
    ("copy-frame", "复制画面"),
    ("toggle-sub", "字幕显隐"),
    ("pin", "窗口置顶"),
    ("mini", "迷你窗"),
    ("playlist", "播放列表"),
];
pub const POOL: [&str; 24] = [
    "-", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "b", "d", "e", "g", "h", "k", "n", "p",
    "r", "t", "u", "w", "y",
];
#[derive(Default, Debug, PartialEq)]
pub struct Keys([u8; 9]);
impl Keys {
    pub fn read(s: &str) -> Self {
        let mut k = Self::default();
        for (i, v) in s.chars().take(9).enumerate() {
            k.assign(i, &v.to_string());
        }
        k
    }
    pub fn encode(&self) -> String {
        self.0.map(|idx| POOL[idx as usize]).concat()
    }
    pub fn label(&self, i: usize) -> &'static str {
        POOL[self.0[i] as usize]
    }
    pub fn assign(&mut self, i: usize, s: &str) -> bool {
        let Some(idx) = POOL.iter().position(|&k| k == s) else {
            return false;
        };
        if idx != 0 && self.0[i] != idx as u8 && self.0.contains(&(idx as u8)) {
            return false;
        }
        self.0[i] = idx as u8;
        true
    }
    pub fn lookup(&self, s: &str) -> Option<&'static str> {
        if s == "-" {
            return None;
        }
        self.0
            .iter()
            .position(|v| POOL[*v as usize] == s)
            .map(|i| BINDINGS[i].0)
    }
}
#[test]
fn no_reserved_or_duplicate_keys_and_every_input_is_bound() {
    let input = include_str!("input.conf");
    for k in &POOL[1..] {
        let mut matches = input
            .lines()
            .filter(|l| l.split_whitespace().next() == Some(k));
        assert_eq!(
            matches.next().unwrap(),
            format!("{k} script-message quick-{k}")
        );
        assert!(matches.next().is_none());
    }
    let mut keys = Keys::read("11q234");
    assert_eq!(keys.encode(), "1--234---");
    assert_eq!(keys.lookup("1"), Some("play"));
    assert!(!keys.assign(2, "1"));
    assert!(keys.assign(1, "5"));
    assert_eq!(keys.label(1), "5");
}
