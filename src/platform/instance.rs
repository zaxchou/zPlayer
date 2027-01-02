//! Forward Explorer opens to a running copy from the same installation.
//! One message-only window runs on the player control thread. No polling,
//! background server, filesystem rendezvous or persistent daemon.
use super::{AUDIO, VIDEO};
use crate::mpv::{Event, Mpv};
use std::os::windows::ffi::OsStrExt;
use std::{
    cell::RefCell,
    ffi::c_void,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW, Threading::*},
    UI::WindowsAndMessaging::*,
};

// mpv creates the visible HWND on its own thread with libmpv's stock
// class icon. Override both icon sizes for this process's playback window.
pub fn player_window() -> HWND {
    unsafe {
        let mut hwnd = null_mut();
        loop {
            hwnd = FindWindowExW(null_mut(), hwnd, windows_sys::w!("mpv"), null());
            if hwnd.is_null() {
                return hwnd;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == GetCurrentProcessId() {
                return hwnd;
            }
        }
    }
}

pub fn title_theme(light: bool) {
    caption_color(player_window(), light);
}

fn caption_color(hwnd: HWND, light: bool) {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    if hwnd.is_null() {
        return;
    }
    let dark = i32::from(!light);
    // SAFETY: DWMWA_USE_IMMERSIVE_DARK_MODE consumes a single BOOL. Older
    // Windows builds return E_INVALIDARG and keep their native caption.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            std::ptr::addr_of!(dark).cast(),
            std::mem::size_of_val(&dark) as u32,
        );
    }
}

pub fn apply_icon(light: bool) -> bool {
    let hwnd = player_window();
    if hwnd.is_null() {
        return false;
    }
    caption_color(hwnd, light);
    unsafe {
        let module = GetModuleHandleW(null());
        let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd);
        for (kind, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            let size = windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi(metric, dpi);
            // MAKEINTRESOURCEW(1) matches assets/windows.rc. LR_SHARED keeps
            // the handles valid for the life of the process.
            let icon = LoadImageW(
                module,
                std::ptr::without_provenance(1),
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            if icon.is_null() || PostMessageW(hwnd, WM_SETICON, kind as usize, icon as isize) == 0 {
                return false;
            }
        }
    }
    true
}

const CHANNEL: usize = 0x5a503031;
const CLASS: windows_sys::core::PCWSTR = windows_sys::w!("zplayer.open.v1");
#[derive(Clone, Copy)]
enum Gate {
    Open,
    Closing,
    Ready(Instant),
}

struct Mailbox {
    gate: Gate,
    file: Option<String>,
}

impl Mailbox {
    fn offer(&mut self, file: &str, now: Instant) -> bool {
        if self.file.is_some()
            || match self.gate {
                Gate::Open => false,
                Gate::Closing => true,
                Gate::Ready(end) => now >= end,
            }
        {
            return false;
        }
        self.file = Some(file.to_owned());
        true
    }
}

thread_local! {
    static NEXT:RefCell<Mailbox>=const {RefCell::new(Mailbox { gate: Gate::Open, file: None })};
}

// Only accept absolute local media paths. Neither URLs nor command strings
// are part of this protocol. Keep network/device paths out of the receiver.
fn local_media(file: &str) -> bool {
    let b = file.as_bytes();
    b.len() > 3
        && b[0].is_ascii_alphabetic()
        && b[1..3] == *b":\\"
        && !file[3..].contains([':', '\0'])
        && VIDEO.iter().chain(AUDIO).any(|ext| {
            file.get(file.len().saturating_sub(ext.len())..)
                .is_some_and(|s| s.eq_ignore_ascii_case(ext))
        })
}

unsafe extern "system" fn receive(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg != WM_COPYDATA || l == 0 {
        return unsafe { DefWindowProcW(hwnd, msg, w, l) };
    }
    // Windows marshals this buffer for the duration of a synchronous WM_COPYDATA.
    let data = unsafe { &*(l as *const COPYDATASTRUCT) };
    if data.dwData != CHANNEL || data.lpData.is_null() || !(1..=131072).contains(&data.cbData) {
        return 0;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize) };
    let Ok(file) = std::str::from_utf8(bytes) else {
        return 0;
    };
    if !local_media(file) {
        return 0;
    }
    // A negative reply leaves ownership with the launching process. Never
    // acknowledge two files for one slot or accept before stop has drained.
    NEXT.with(|slot| slot.borrow_mut().offer(file, Instant::now())) as LRESULT
}

pub fn forward(path: &str) -> bool {
    // A cold launch has no receiver. Skip path normalization and process
    // inspection until a player is actually waiting for a file.
    let mut hwnd = unsafe { FindWindowExW(HWND_MESSAGE, null_mut(), CLASS, null()) };
    if hwnd.is_null() {
        return false;
    }
    let Ok(absolute) = std::path::absolute(path) else {
        return false;
    };
    let Some(file) = absolute.to_str().filter(|s| local_media(s)) else {
        return false;
    };
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    // A portable build, stable and Dev can all have receivers. Do not
    // start another decoder just because an unrelated copy was first.
    let mut buf = vec![0u16; exe.as_os_str().len() + 1];
    unsafe {
        let pid = loop {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if !process.is_null() {
                let mut len = buf.len() as u32;
                let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
                CloseHandle(process);
                if ok != 0
                    && exe
                        .as_os_str()
                        .encode_wide()
                        .eq(buf[..len as usize].iter().copied())
                {
                    break pid;
                }
            }
            hwnd = FindWindowExW(HWND_MESSAGE, hwnd, CLASS, null());
            if hwnd.is_null() {
                return false;
            }
        };
        let data = COPYDATASTRUCT {
            dwData: CHANNEL,
            cbData: file.len() as u32,
            lpData: file.as_ptr().cast_mut().cast(),
        };
        AllowSetForegroundWindow(pid);
        let mut response = 0;
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            0,
            (&data as *const COPYDATASTRUCT) as isize,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            350,
            &mut response,
        ) != 0
            && response == 1
    }
}

// No borrowed state is passed into libmpv. The thread ID stays valid
// until after the player is destroyed on this same thread.
unsafe extern "C" fn wake(thread: *mut c_void) {
    unsafe {
        PostThreadMessageW(thread as u32, WM_APP, 0, 0);
    }
}
pub enum Reopen {
    File(String),
    Quit,
    Shutdown,
}

pub struct Inbox(HWND);
impl Inbox {
    pub fn open(m: &Mpv) -> Option<Self> {
        unsafe {
            let h = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                hInstance: h,
                lpfnWndProc: Some(receive),
                lpszClassName: CLASS,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return None;
            }
            let hw = CreateWindowExW(
                0,
                CLASS,
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                h,
                null(),
            );
            if hw.is_null() {
                return None;
            }
            m.wake_thread(wake, GetCurrentThreadId());
            Some(Self(hw))
        }
    }
    // Explicitly requested, short-lived Explorer browsing session. Stop tears
    // down the decoder and file. force-window keeps the existing D3D device.
    // Block on the normal message pump, with one absolute deadline.
    pub fn closing(&self) {
        NEXT.with(|slot| slot.borrow_mut().gate = Gate::Closing);
    }

    pub fn wait_for_reopen(&self, m: &mut Mpv) -> Reopen {
        let hwnd = player_window();
        let deadline = Instant::now() + Duration::from_secs(4);
        if hwnd.is_null()
            || unsafe { ShowWindowAsync(hwnd, SW_HIDE) } == 0
            || m.cmd(&["stop"]).is_err()
        {
            return Reopen::Quit;
        }
        let mut stopped = false;
        while let Some(wait) = deadline.checked_duration_since(Instant::now()) {
            match self.wait(m, wait.as_secs_f64()) {
                Event::Unload(id) => {
                    if m.resume(id).is_err() {
                        break;
                    }
                }
                Event::Preloaded(id) => {
                    let _ = m.resume(id);
                    break;
                }
                Event::Open(path) => {
                    NEXT.with(|slot| slot.borrow_mut().gate = Gate::Open);
                    return Reopen::File(path);
                }
                Event::Shutdown => return Reopen::Shutdown,
                Event::Failed(_) => break,
                Event::Action(key, _) if matches!(key.as_ref(), "quit" | "close-window") => break,
                _ => (),
            }
            // Force-window can reshow the idle window on resize. Don't
            // accept a transfer until both the file and decoder are idle.
            if stopped || m.yes(c"idle-active") {
                let win = player_window();
                if win.is_null() {
                    break;
                }
                unsafe {
                    if IsWindowVisible(win) != 0 && ShowWindowAsync(win, SW_HIDE) == 0 {
                        break;
                    }
                }
                if !stopped {
                    stopped = true;
                    NEXT.with(|slot| slot.borrow_mut().gate = Gate::Ready(deadline));
                }
            }
        }
        self.closing();
        Reopen::Quit
    }

    fn poll(&self, m: &mut Mpv) -> Event {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return Event::Shutdown;
                }
                // The libmpv callback posts a thread message with no window.
                if !msg.hwnd.is_null() {
                    DispatchMessageW(&msg);
                }
            }
            if let Some((path, hidden)) = NEXT.with(|slot| {
                let mut slot = slot.borrow_mut();
                slot.file
                    .take()
                    .map(|path| (path, matches!(slot.gate, Gate::Ready(_))))
            }) {
                let win = if hidden {
                    player_window()
                } else {
                    m.read_number(c"window-id") as usize as HWND
                };
                if !win.is_null() {
                    if hidden {
                        ShowWindowAsync(win, SW_SHOW);
                    } else if IsIconic(win) != 0 {
                        ShowWindowAsync(win, SW_RESTORE);
                    }
                    SetForegroundWindow(win);
                }
                return Event::Open(path);
            }
            m.wait(0.)
        }
    }

    pub fn wait(&self, m: &mut Mpv, timeout: f64) -> Event {
        let event = self.poll(m);
        if !matches!(event, Event::Idle) || timeout == 0. {
            return event;
        }
        let ms = if timeout < 0. {
            INFINITE
        } else {
            (timeout * 1000.).ceil() as u32
        };
        let result =
            unsafe { MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
        // A wakeup signals work, not a timer tick. Drain the inbox and
        // pick up the first mpv event before running UI scheduling again.
        // Poll only once so a message storm cannot starve seek deadlines.
        if result == WAIT_OBJECT_0 {
            self.poll(m)
        } else {
            Event::Idle
        }
    }
}
impl Drop for Inbox {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn busy_stopping_and_expired_transfers_stay_with_sender() {
        let now = Instant::now();
        let end = now + Duration::from_secs(4);
        let mut slot = Mailbox {
            gate: Gate::Closing,
            file: None,
        };
        assert!(!slot.offer("early", now));
        slot.gate = Gate::Ready(end);
        assert!(slot.offer("first", now));
        assert!(!slot.offer("second", now));
        assert_eq!(slot.file.take().as_deref(), Some("first"));
        assert!(!slot.offer("late", end));
        slot.gate = Gate::Open;
        assert!(slot.offer("normal", end));
        assert!(!slot.offer("busy", end));
    }

    #[test]
    fn forward_only_absolute_media_files() {
        assert!(local_media(r"C:\视频\我的 录像.Mp4"));
        assert!(local_media(r"C:\音乐\track.FlAc"));
        for other in [
            r"..\video.mp4",
            r"C:\subtitle.ass",
            r"C:\movie.txt:other.mp4",
            r"\\host\movie.mp4",
            r"\\?\C:\movie.mp4",
            "https://example.org/movie.mp4",
            "C:\\bad\0.mp4",
        ] {
            assert!(!local_media(other));
        }
    }
}
