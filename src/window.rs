//! Geometry is chosen at startup and on mode changes, never per frame.
// Client area in logical pixels. 76 header + 318 drop zone + 46 footer.
// This is only an initial size, never an aspect constraint on manual resizes.
pub const HOME_SIZE: (i32, i32) = (800, 440);

pub fn default_home_size() -> String {
    #[cfg(windows)]
    let (w, h) = desktop::home_size();
    #[cfg(not(windows))]
    let (w, h) = HOME_SIZE;
    format!("{w}x{h}")
}

#[cfg(any(windows, test))]
fn fit_home(dpi: u32, work: (i32, i32)) -> (i32, i32) {
    let (w, h) = HOME_SIZE;
    let scale = (dpi.max(96) as f64 / 96.)
        .min(work.0 as f64 * 0.9 / w as f64)
        .min(work.1 as f64 * 0.85 / h as f64);
    (
        (w as f64 * scale).round() as i32,
        (h as f64 * scale).round() as i32,
    )
}

#[test]
fn first_home_is_compact_and_fits_work_area() {
    for dpi in [96, 120, 144, 192, 240, 288] {
        assert_eq!(
            fit_home(dpi, (3840, 2080)),
            (800 * dpi as i32 / 96, 440 * dpi as i32 / 96)
        );
        for (w, h) in [(1280, 680), (768, 1024), (640, 440), (1920, 1040)] {
            let (x, y) = fit_home(dpi, (w, h));
            assert!(x <= w * 9 / 10 + 1 && y <= h * 85 / 100 + 1);
            assert!((x * 11 - y * 20).abs() <= 16);
        }
    }
}

// mpv uses the active output, including when the primary is not the current screen.
// Leave headroom for decorations, portrait sources and the taskbar.
pub fn initial_fit(idle: bool) -> &'static std::ffi::CStr {
    if idle { c"56%x72%" } else { c"60%x78%" }
}

#[test]
fn opening_sizes_do_not_fill_the_desktop() {
    for idle in [true, false] {
        let opt = initial_fit(idle).to_str().unwrap();
        let (x, y) = opt.split_once('x').unwrap();
        let percent = |s: &str| s.trim_end_matches('%').parse::<i32>().unwrap();
        for (w, h) in [
            (1366, 768),
            (1920, 1080),
            (1080, 1920),
            (3840, 2160),
            (5120, 1440),
        ] {
            let work = Bounds {
                x: 0,
                y: 0,
                w: w * percent(x) / 100,
                h: h * percent(y) / 100,
            };
            for (vw, vh) in [(7680, 4320), (2160, 3840), (5000, 1080)] {
                let b = work.fit(vw, vh);
                assert!(b.w <= w * 60 / 100 && b.h <= h * 78 / 100);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[cfg(any(windows, test))]
impl Bounds {
    fn fit(self, width: i32, height: i32) -> Self {
        let scale = (f64::from(self.w) / f64::from(width.max(1)))
            .min(f64::from(self.h) / f64::from(height.max(1)))
            .min(1.);
        let w = (f64::from(width) * scale).round().max(1.) as i32;
        let h = (f64::from(height) * scale).round().max(1.) as i32;
        Self {
            x: self.x + (self.w - w) / 2,
            y: self.y + (self.h - h) / 2,
            w,
            h,
        }
    }
}

#[cfg(windows)]
pub mod desktop {
    use super::Bounds;
    use crate::platform::instance::player_window;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    };

    unsafe extern "system" fn collect(screen: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
        // SAFETY: EnumDisplayMonitors visits synchronously while the Vec lives.
        unsafe {
            (&mut *(data as *mut Vec<HMONITOR>)).push(screen);
        }
        1
    }
    fn area(screen: HMONITOR) -> Option<Bounds> {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(screen, &mut info) } == 0 {
            return None;
        }
        let r = info.rcWork;
        (r.right > r.left && r.bottom > r.top).then(|| Bounds {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
        })
    }
    pub(super) fn home_size() -> (i32, i32) {
        let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        let Some(work) = area(monitor) else {
            return super::HOME_SIZE;
        };
        super::fit_home(unsafe { GetDpiForSystem() }, (work.w, work.h))
    }
    fn place(hwnd: HWND, b: Bounds) -> bool {
        unsafe {
            SetWindowPos(
                hwnd,
                null_mut(),
                b.x,
                b.y,
                b.w,
                b.h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ) != 0
        }
    }
    fn rect(hwnd: HWND) -> Option<Bounds> {
        let mut r = RECT::default();
        if hwnd.is_null() || unsafe { GetWindowRect(hwnd, &mut r) } == 0 {
            return None;
        }
        Some(Bounds {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
        })
    }

    pub(super) fn capture() -> Option<Bounds> {
        rect(player_window())
    }

    // mpv accepts "border" before its window thread has finished changing
    // WS_CAPTION. Placing the outer rect too early loses one non-client area
    // on entry and adds it on exit. Synchronize only the two mode transitions.
    pub(super) fn wait_frame(framed: bool) {
        let hwnd = player_window();
        let until = std::time::Instant::now() + std::time::Duration::from_millis(150);
        while !hwnd.is_null() && std::time::Instant::now() < until {
            let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
            if (style & WS_CAPTION == WS_CAPTION) == framed {
                // Finish the pending SWP_FRAMECHANGED on the owner thread.
                unsafe {
                    SendMessageTimeoutW(hwnd, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 50, null_mut());
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    pub(super) fn shrink(aspect: f64) -> bool {
        let hwnd = player_window();
        if hwnd.is_null() {
            return false;
        }
        let Some(work) = area(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }) else {
            return false;
        };
        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f64 / 96.;
        let width = (448. * dpi)
            .min(360. * dpi * aspect)
            .min(f64::from(work.w) * 0.8);
        let mut small = work.fit(width.round() as i32, (width / aspect).round() as i32);
        let pad = (16. * dpi).round() as i32;
        small.x = work.x + (work.w - small.w - pad).max(0);
        small.y = work.y + (work.h - small.h - pad).max(0);
        place(hwnd, small)
    }
    pub(super) fn restore(old: Bounds) -> bool {
        let hwnd = player_window();
        if hwnd.is_null() {
            return false;
        }
        let r = RECT {
            left: old.x,
            top: old.y,
            right: old.x + old.w,
            bottom: old.y + old.h,
        };
        let Some(work) = area(unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST) }) else {
            return false;
        };
        let mut b = work.fit(old.w, old.h);
        b.x = old.x.clamp(work.x, work.x + work.w - b.w);
        b.y = old.y.clamp(work.y, work.y + work.h - b.h);
        place(hwnd, b)
    }

    pub fn next() -> bool {
        let hwnd = player_window();
        let Some(old) = rect(hwnd) else {
            return false;
        };
        let mut screens = Vec::<HMONITOR>::new();
        // Monitor order can change on hot-plug. Enumerate at the point of use.
        unsafe {
            let current = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if EnumDisplayMonitors(
                null_mut(),
                null(),
                Some(collect),
                std::ptr::addr_of_mut!(screens) as LPARAM,
            ) == 0
                || screens.len() < 2
            {
                return false;
            }
            let Some(index) = screens.iter().position(|s| *s == current) else {
                return false;
            };
            let target = screens[(index + 1) % screens.len()];
            let Some(work) = area(target) else {
                return false;
            };
            let before = GetDpiForWindow(hwnd);
            let (mut dx, mut dy) = (0, 0);
            let ratio = if before > 0
                && GetDpiForMonitor(target, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) == 0
                && dx > 0
            {
                f64::from(dx) / f64::from(before)
            } else {
                1.
            };
            let scaled = |size| (f64::from(size) * ratio).round() as i32;
            place(hwnd, work.fit(scaled(old.w), scaled(old.h)))
        }
    }
}

use crate::mpv::Mpv;

pub struct Mini {
    pub framed: bool,
    pinned: bool,
    #[cfg(windows)]
    bounds: Bounds,
    #[cfg(not(windows))]
    scale: f64,
}

impl Mini {
    pub fn enter(m: &Mpv) -> Result<Self, String> {
        let w = m.read_number(c"dwidth");
        let h = m.read_number(c"dheight");
        if !(w > 0. && h > 0.) {
            return Err("Mini · video only".into());
        }
        let saved = Self {
            framed: m.yes(c"border"),
            pinned: m.yes(c"ontop"),
            #[cfg(windows)]
            bounds: desktop::capture().ok_or("Mini · window unavailable")?,
            #[cfg(not(windows))]
            // window-scale is the last requested option, not the current
            // size after an interactive resize. Restore the actual width.
            scale:if m.controls.width>=1. {(m.controls.width+0.5)/w}else{m.read_number(c"window-scale")},
        };
        let result = (|| {
            m.cmd(&["set", "border", "no"])?;
            m.cmd(&["set", "ontop", "yes"])?;
            #[cfg(windows)]
            desktop::wait_frame(false);
            #[cfg(windows)]
            if !desktop::shrink((w / h).clamp(0.25, 4.)) {
                return Err("Mini · resize failed".into());
            }
            #[cfg(not(windows))]
            m.cmd(&[
                "set",
                "window-scale",
                &(448_f64.min(m.controls.width.max(1.)) / w)
                    .min(360. / h)
                    .clamp(0.01, 10.)
                    .to_string(),
            ])?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = saved.restore(m);
            return Err(e);
        }
        Ok(saved)
    }
    pub fn restore(&self, m: &Mpv) -> Result<(), String> {
        m.cmd(&["set", "ontop", if self.pinned { "yes" } else { "no" }])?;
        m.cmd(&["set", "border", if self.framed { "yes" } else { "no" }])?;
        #[cfg(windows)]
        desktop::wait_frame(self.framed);
        #[cfg(windows)]
        if !desktop::restore(self.bounds) {
            return Err("Mini · restore failed".into());
        }
        #[cfg(not(windows))]
        if self.scale > 0. {
            m.cmd(&["set", "window-scale", &self.scale.to_string()])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ultrawide_to_portrait_respects_taskbars_and_negative_origins() {
        for (x, y, w, h) in [
            (-1080, -200, 1080, 1880),
            (3840, 60, 3440, 1380),
            (0, 0, 640, 320),
        ] {
            let work = Bounds { x, y, w, h };
            for scale in [50, 100, 125, 150, 175, 200, 300, 400] {
                let b = work.fit(1280 * scale / 100, 720 * scale / 100);
                assert!(b.x >= x && b.y >= y && b.x + b.w <= x + w && b.y + b.h <= y + h);
                assert!((b.w * 9 - b.h * 16).abs() <= 9);
            }
        }
    }
}

impl Bounds {
    fn parse(s: &str) -> Option<Self> {
        let mut values = s.split(',').map(|v| v.parse::<i32>().ok());
        let b = Self {
            x: values.next()??,
            y: values.next()??,
            w: values.next()??,
            h: values.next()??,
        };
        (values.next().is_none()
            && (-100000..=100000).contains(&b.x)
            && (-100000..=100000).contains(&b.y)
            && (240..=16384).contains(&b.w)
            && (135..=16384).contains(&b.h))
        .then_some(b)
    }
    pub fn size(self) -> String {
        format!("{}x{}", self.w, self.h)
    }
    pub fn place(self) {
        #[cfg(windows)]
        desktop::restore(self);
    }
}
pub fn home_bounds() -> Option<Bounds> {
    read_bounds("home-window.ini")
}

pub fn load(mode: u8) -> Option<Bounds> {
    if mode != 2 {
        return None;
    }
    read_bounds("window.ini")
}
fn read_bounds(file: &str) -> Option<Bounds> {
    let p = crate::settings::directory().ok()?.join(file);
    Bounds::parse(&crate::settings::read_small(&p, 96).ok()?)
}
pub fn save(_m: &crate::mpv::Mpv, home: bool) {
    #[cfg(windows)]
    let Some(b) = desktop::capture() else { return };
    #[cfg(not(windows))]
    let b = Bounds {
        x: 0,
        y: 0,
        w: _m.controls.width.round() as i32,
        h: _m.controls.height.round() as i32,
    };
    let data = format!("{},{},{},{}", b.x, b.y, b.w, b.h);
    if Bounds::parse(&data).is_some()
        && let Ok(root) = crate::settings::directory()
    {
        let path = root.join(if home {
            "home-window.ini"
        } else {
            "window.ini"
        });
        if crate::settings::read_small(&path, 96).ok().as_deref() != Some(data.as_str()) {
            let _ = crate::settings::write(&path, &data);
        }
    }
}
#[test]
fn portable_bounds_reject_minimized_and_corrupt_records() {
    for bad in [
        "0,0,1,0",
        "0,0,0,360",
        "1,2,3,4",
        "2147483647,0,800,600",
        "0,0,900,600,5",
    ] {
        assert!(Bounds::parse(bad).is_none());
    }
    assert_eq!(
        Bounds::parse("-2048,-200,800,500").unwrap().size(),
        "800x500"
    );
}
// A remembered idle geometry must not stretch the first video or carry its
// aspect into subsequent videos. Keep the decoded frame aspect untouched.
pub fn leave_home(m: &crate::mpv::Mpv, mode: u8) {
    let _ = m.cmd(&["set", "geometry", ""]);
    policy(m, if mode == 3 { 3 } else { 0 });
}
pub fn return_home(m: &crate::mpv::Mpv) {
    if let Some(b) = home_bounds() {
        let _ = m.cmd(&["set", "geometry", &b.size()]);
        b.place();
    } else {
        // The first launch can be a file association, before Home has ever
        // been shown. Do not save the video's last size as a new preference.
        let _ = m.cmd(&["set", "geometry", &default_home_size()]);
    }
}

pub fn policy(m: &crate::mpv::Mpv, mode: u8) {
    // Some older system mpv builds lack auto-window-resize. Keep video aspect
    // correction enabled even when the outer window is independent.
    let lock = matches!(mode, 1 | 2);
    let _ = m.cmd(&["set", "auto-window-resize", if lock { "no" } else { "yes" }]);
    // All four modes control initial size only, never the user’s drag ratio.
    let _ = m.cmd(&[
        "set",
        "autofit",
        if mode == 3 { "90%x88%" } else { "60%x78%" },
    ]);
}
#[test]
fn window_modes_cycle_and_do_not_change_other_prefs() {
    let mut ui = crate::ui::Ui::default();
    ui.navigate("more-settings");
    for expected in [1, 2, 3, 0] {
        assert!(ui.extra_action("window-mode"));
        assert_eq!(ui.prefs.window_mode, expected);
    }
    assert_eq!(ui.prefs, Default::default())
}
