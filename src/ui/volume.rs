use super::*;
fn slider(button: Rect) -> Rect {
    Rect(button.0 + button.2 / 2 - 117, button.1 - 52, 234, 50)
}
fn position(r: Rect, x: i32) -> f64 {
    ((x - r.0 - 18) as f64 / (r.2 - 36) as f64).clamp(0., 1.)
}
impl Ui {
    pub(crate) fn set_slider(&self, m: &Mpv) -> Result<(), String> {
        let b = Layout::with_density(self.size, self.prefs.compact).tools[0];
        let v = (position(slider(b), self.mouse.0) * f64::from(self.prefs.max_volume)).round();
        m.cmd(&["set", "mute", "no"])?;
        m.cmd(&["set", "volume", &v.to_string()])
    }
    pub(super) fn volume_slider(&mut self, b: Rect, volume: f64, max: f64) {
        let r = slider(b);
        let bridge = Rect(r.0, r.1, r.2, r.3 + 3);
        self.volume_open = self.menu == Menu::Closed
            && !self.dragging
            && (self.volume_drag
                || b.has(self.mouse)
                || (self.volume_open && bridge.has(self.mouse)));
        if !self.volume_open {
            return;
        }
        self.floating(r, 12);
        self.targets.push((bridge, Action::Key("volume-slider")));
        let y = r.1 + r.3 / 2;
        let x = r.0 + 18;
        let w = r.2 - 36;
        let fill = (volume / max * w as f64).round().clamp(0., w as f64) as i32;
        self.panel(Rect(x, y - 2, w, 4), 2, Track, 0);
        if fill > 0 {
            self.panel(Rect(x, y - 2, fill, 4), 2, Accent, 0);
        }
        self.circle(x + fill, y, 9, Surface);
        self.circle(x + fill, y, 7, Accent);
    }
}
#[test]
fn volume_hover_reaches_both_endpoints_without_covering_buttons() {
    for w in [660, 718, 820, 1080, 2000] {
        for compact in [true, false] {
            let b = Layout::with_density((w, 460), compact).tools[0];
            let r = slider(b);
            assert!(r.0 > 0 && r.0 + r.2 < w && r.1 + r.3 < b.1);
            assert_eq!(position(r, 0), 0.);
            assert_eq!(position(r, w), 1.);
            let mut ui = Ui {
                mouse: (b.0 + 1, b.1 + 1),
                ..Default::default()
            };
            ui.volume_slider(b, 72., 100.);
            assert!(ui.volume_open);
            ui.mouse = (r.0 + 20, r.1 + 25);
            ui.volume_slider(b, 72., 100.);
            assert_eq!(ui.hit(), Some(Action::Key("volume-slider")));
        }
    }
}
#[test]
fn amplification_requires_opt_in_and_remembering_has_precedence() {
    let mut u = Ui::default();
    u.navigate("more-settings");
    assert_eq!(u.prefs.max_volume, 100);
    u.prefs.volume = 90;
    assert_eq!(u.prefs.initial_volume(), 90);
    assert!(u.extra_action("start-volume"));
    assert_eq!(u.prefs.initial_volume(), 80);
    assert!(u.extra_action("max-volume"));
    assert_eq!(u.prefs.max_volume, 125);
    u.prefs.volume = 124;
    u.prefs.remember_volume = true;
    assert_eq!(u.prefs.initial_volume(), 124);
    for _ in 0..3 {
        u.extra_action("max-volume");
    }
    assert_eq!(u.prefs.initial_volume(), 100);
}
// Formatting a static percentage must not allocate on each progress update.
pub(super) fn percent(buf: &mut [u8; 4], volume: f64) -> &str {
    let n = volume.round().clamp(0., 200.) as u8;
    *buf = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10, b'%'];
    let skip = usize::from(n < 100) + usize::from(n < 10);
    std::str::from_utf8(&buf[skip..]).unwrap()
}
#[test]
fn full_volume_range_uses_compact_decimal_labels() {
    for n in 0..=200 {
        assert_eq!(percent(&mut [0; 4], n as f64), format!("{n}%"));
    }
}
