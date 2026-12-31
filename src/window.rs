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
