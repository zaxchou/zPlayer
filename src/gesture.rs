//! Stored indices address a fixed action table, never arbitrary mpv commands.
pub const ACTIONS: [(&str, &str); 12] = [
    ("none", "关闭"),
    ("play", "播放 / 暂停"),
    ("full", "全屏"),
    ("mute", "静音"),
    ("context", "播放菜单"),
    ("back", "后退"),
    ("forward", "前进"),
    ("speed", "调整倍速"),
    ("snapshot", "截图"),
    ("subs", "字幕"),
    ("pin", "窗口置顶"),
    ("mini", "迷你窗"),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Map(pub [u8; 9]);
impl Default for Map {
    fn default() -> Self {
        Self([1, 2, 1, 3, 4, 5, 6, 0, 2])
    }
}
impl Map {
    pub fn step(&self) -> i32 {
        [1, 2, 5, 10][self.0[8] as usize]
    }
    pub fn action(&self, n: usize) -> &'static str {
        ACTIONS[self.0[n] as usize].0
    }
    pub fn limit(n: usize) -> u8 {
        match n {
            2 => 4,
            7 | 8 => 4,
            _ => ACTIONS.len() as u8,
        }
    }
    pub fn read(&mut self, s: &str) {
        for (n, v) in s.split(',').take(9).enumerate() {
            if let Ok(i) = v.parse::<u8>()
                && i < Self::limit(n)
            {
                self.0[n] = i
            }
        }
    }
    pub fn encode(self) -> String {
        self.0.map(|v| v.to_string()).join(",")
    }
}
#[test]
fn mapped_actions_are_bounded() {
    let mut map = Map::default();
    map.read("9,255,4,4,3,x,2,9,0,more");
    assert_eq!(map.action(0), "subs");
    assert_eq!(map.action(1), "full");
    assert_eq!(map.step(), 1);
    assert_eq!(map.0[2], 1);
    assert_eq!(map.0[7], 0);
}
use crate::mpv::Mpv;
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Press {
    tap: Option<Instant>,
    hold: Option<(Instant, u8)>,
    restore: Option<f64>,
    ignore_release: bool,
}
impl Press {
    pub fn deadline(&self) -> Option<Instant> {
        self.tap.into_iter().chain(self.hold.map(|h| h.0)).min()
    }
    pub fn down(&mut self, rate: u8) {
        self.ignore_release = false;
        self.hold = (rate != 0).then(|| (Instant::now() + Duration::from_millis(440), rate))
    }
    pub fn single(&mut self) {
        self.tap = Some(Instant::now() + Duration::from_millis(270))
    }
    pub fn double(&mut self) {
        self.tap = None;
        self.hold = None;
        self.ignore_release = true;
    }
    pub fn end(&mut self, m: &Mpv) -> Result<bool, String> {
        self.hold = None;
        if let Some(rate) = self.restore.take() {
            m.cmd(&["set", "speed", &rate.to_string()])?;
            return Ok(true);
        }
        Ok(std::mem::take(&mut self.ignore_release))
    }
    pub fn reset(&mut self, m: &Mpv) {
        let _ = self.end(m);
        *self = Self::default();
    }
    pub fn tick(&mut self, m: &Mpv, now: Instant) -> bool {
        if self.tap.is_some_and(|at| at <= now) {
            self.tap = None;
            return true;
        }
        if let Some((at, n)) = self.hold
            && now >= at
        {
            self.hold = None;
            let rate = m.read_number(c"speed");
            if rate > 0.
                && m.cmd(&["set", "speed", ["1", "2", "3", "4"][n as usize]])
                    .is_ok()
            {
                self.restore = Some(rate)
            }
        }
        false
    }
}
#[test]
fn double_click_cancels_tap_and_hold() {
    let mut g = Press::default();
    g.single();
    let t = g.deadline();
    g.down(1);
    assert_eq!(t, g.deadline());
    g.double();
    assert!(g.deadline().is_none() && g.ignore_release);
    g.down(0);
    assert!(g.deadline().is_none() && !g.ignore_release);
}
