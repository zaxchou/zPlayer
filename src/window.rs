//! Window operations run only in response to a shortcut, never per frame.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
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
