#[cfg(windows)]
pub mod associations;
#[cfg(windows)]
pub mod instance;
// Only fixed project destinations, never URLs from an update response.
pub(crate) fn project_page(key: &str) -> bool {
    let url = match key {
        "project" | "star" => env!("CARGO_PKG_REPOSITORY"),
        "previous-release" => concat!(
            env!("CARGO_PKG_REPOSITORY"),
            "/releases/tag/v",
            env!("ZPLAYER_PREVIOUS_PLATFORM")
        ),
        "releases" => concat!(env!("CARGO_PKG_REPOSITORY"), "/releases"),
        "issues" => concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"),
        _ => return false,
    };
    open_page(url)
}

pub(crate) fn open_page(url: &str) -> bool {
    #[cfg(windows)]
    {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        // The URL is null-terminated and its buffer lives through the call.
        unsafe {
            ShellExecuteW(
                null_mut(),
                null(),
                wide(url).as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            ) as isize
                > 32
        }
    }
    #[cfg(not(windows))]
    {
        let Ok(mut browser) = std::process::Command::new(if cfg!(target_os = "macos") {
            "/usr/bin/open"
        } else {
            "xdg-open"
        })
        .arg(url)
        .spawn() else {
            return false;
        };
        // A browser may remain attached until the user closes the tab.
        let _ = std::thread::Builder::new().spawn(move || {
            let _ = browser.wait();
        });
        true
    }
}

pub(crate) const VIDEO: &[&str] = &[
    ".mp4", ".mkv", ".mov", ".webm", ".avi", ".flv", ".wmv", ".m4v", ".ts", ".m2ts", ".mpg",
    ".mpeg", ".3gp", ".mxf", ".mts", ".vob", ".ogv", ".asf", ".rm", ".rmvb", ".3g2", ".f4v",
    ".divx",
];

pub(crate) const AUDIO: &[&str] = &[
    ".mp3", ".wav", ".wma", ".flac", ".m4a", ".aac", ".ogg", ".opus", ".oga", ".ape", ".aif",
    ".aiff", ".alac", ".mka", ".mp2", ".ac3", ".dts", ".wv", ".m4b", ".weba",
];

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[cfg(windows)]
pub fn is_wine() -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let module = GetModuleHandleW(windows_sys::w!("ntdll.dll"));
        !module.is_null() && GetProcAddress(module, c"wine_get_version".as_ptr().cast()).is_some()
    }
}

#[cfg(windows)]
pub fn animations() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = 0i32;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL synchronously.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            std::ptr::addr_of_mut!(enabled).cast(),
            0,
        ) != 0
            && enabled != 0
    }
}
#[cfg(not(windows))]
pub fn animations() -> bool {
    true
}

#[cfg(windows)]
pub fn init() {
    use windows_sys::Win32::UI::HiDpi::*;
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
#[cfg(not(windows))]
pub fn init() {}

#[cfg(windows)]
pub fn error(msg: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(msg).as_ptr(),
            wide("zPlayer").as_ptr(),
            MB_ICONERROR,
        );
    }
}
#[cfg(not(windows))]
pub fn error(msg: &str) {
    #[cfg(target_os = "macos")]
    crate::macos::alert(msg);
    eprintln!("{msg}")
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dialog {
    Videos,
    Subtitle,
    SaveList,
}

#[cfg(any(windows, test))]
fn selected_files(buf: &[u16]) -> Vec<String> {
    // OFN_EXPLORER returns either one absolute path or a directory followed
    // by individual names. Spaces in any of the components are literal.
    let mut parts = buf
        .split(|c| *c == 0)
        .take_while(|s| !s.is_empty())
        .map(String::from_utf16_lossy);
    let Some(base) = parts.next() else {
        return Vec::new();
    };
    let mut names = parts.peekable();
    if names.peek().is_none() {
        return vec![base];
    }
    let dir = std::path::Path::new(&base);
    names
        .map(|name| dir.join(name).to_string_lossy().into_owned())
        .collect()
}

// Explorer launches and drag/drop don't need the common-dialog runtime.
// Resolve only the System32 copy and hold the module until the error check.
#[cfg(windows)]
fn file_dialog(
    dialog: &mut windows_sys::Win32::UI::Controls::Dialogs::OPENFILENAMEW,
    save: bool,
) -> Result<(bool, u32), libloading::Error> {
    use windows_sys::Win32::{
        System::LibraryLoader::LOAD_LIBRARY_SEARCH_SYSTEM32, UI::Controls::Dialogs::OPENFILENAMEW,
    };
    type Show = unsafe extern "system" fn(*mut OPENFILENAMEW) -> i32;
    // SAFETY: the signatures match comdlg32.h. The synchronous call retains
    // no pointers to the dialog or to the buffers owned by pick().
    unsafe {
        let dll = libloading::os::windows::Library::load_with_flags(
            "comdlg32.dll",
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )?;
        let show = dll.get::<Show>(if save {
            b"GetSaveFileNameW\0"
        } else {
            b"GetOpenFileNameW\0"
        })?;
        let error = dll.get::<unsafe extern "system" fn() -> u32>(b"CommDlgExtendedError\0")?;
        if show(dialog) != 0 {
            Ok((true, 0))
        } else {
            Ok((false, error()))
        }
    }
}

#[cfg(windows)]
pub fn pick(mode: Dialog, lang: crate::settings::Language) -> Result<Vec<String>, String> {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let title = lang.tr(match mode {
        Dialog::Videos => "打开文件",
        Dialog::Subtitle => "选择字幕",
        Dialog::SaveList => "保存列表",
    });
    let label = wide(title);
    let pattern = VIDEO
        .iter()
        .chain(AUDIO)
        .map(|ext| format!("*{ext}"))
        .collect::<Vec<_>>()
        .join(";");
    let filter = match mode {
        Dialog::Videos => wide(&format!(
            "{} / M3U8\0{pattern};*.m3u8;*.m3u\0{}\0*.*\0",
            lang.tr("视频和音乐"),
            lang.tr("所有文件")
        )),
        Dialog::Subtitle => wide(&format!(
            "{}\0*.srt;*.ass;*.ssa;*.vtt;*.sub;*.sup;*.idx\0{}\0*.*\0",
            lang.tr("字幕"),
            lang.tr("所有文件")
        )),
        Dialog::SaveList => wide("M3U8\0*.m3u8\0"),
    };
    let mut file = vec![
        0u16;
        if mode == Dialog::Videos {
            262144
        } else {
            32768
        }
    ];
    let extension = wide("m3u8");
    let mut dialog = OPENFILENAMEW {
        hwndOwner: instance::player_window(),
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrTitle: label.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_EXPLORER
            | match mode {
                Dialog::Videos => OFN_FILEMUSTEXIST | OFN_ALLOWMULTISELECT,
                Dialog::Subtitle => OFN_FILEMUSTEXIST,
                Dialog::SaveList => OFN_OVERWRITEPROMPT,
            },
        ..Default::default()
    };
    if mode == Dialog::SaveList {
        dialog.lpstrDefExt = extension.as_ptr();
    }
    let (ok, code) =
        file_dialog(&mut dialog, mode == Dialog::SaveList).map_err(|e| format!("{title} ({e})"))?;
    if !ok {
        return if code == 0 {
            Ok(Vec::new())
        } else {
            Err(format!("{title} ({code})"))
        };
    }
    Ok(selected_files(&file))
}

#[cfg(target_os = "macos")]
pub use crate::macos::pick;
#[cfg(not(any(windows, target_os = "macos")))]
pub fn pick(mode: Dialog, lang: crate::settings::Language) -> Result<Vec<String>, String> {
    let mut cmd = std::process::Command::new("zenity");
    cmd.arg("--file-selection");
    let title = match mode {
        Dialog::Videos => {
            cmd.args(["--multiple", "--separator=\n"]);
            "打开文件"
        }
        Dialog::Subtitle => "选择字幕",
        Dialog::SaveList => {
            cmd.args(["--save", "--confirm-overwrite", "--filename=Playlist.m3u8"]);
            "保存列表"
        }
    };
    let out = cmd
        .args(["--title", lang.tr(title)])
        .output()
        .map_err(|_| "请安装 zenity 或将文件拖入窗口")?;
    match out.status.code() {
        Some(0) => Ok(String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_owned)
            .collect()),
        Some(1) => Ok(Vec::new()),
        _ => Err("无法打开文件选择器".into()),
    }
}

#[cfg(test)]
#[test]
fn native_file_selection_preserves_spaces_and_unicode() {
    let multi: Vec<u16> = "Movies 1\0第一幕.mp4\0Part 2.mkv\0\0"
        .encode_utf16()
        .collect();
    let selected = selected_files(&multi);
    assert_eq!(selected.len(), 2);
    assert_eq!(
        std::path::Path::new(&selected[1]),
        std::path::Path::new("Movies 1").join("Part 2.mkv")
    );
    assert_eq!(
        selected_files(&"片段 1.mkv\0\0".encode_utf16().collect::<Vec<_>>()),
        ["片段 1.mkv"]
    );
}

// Only sample while the performance panel is open. No background polling or monitoring thread.
#[cfg(windows)]
pub struct Sample {
    pub at: std::time::Instant,
    ticks: u64,
}
#[cfg(windows)]
impl Sample {
    fn ticks() -> Option<u64> {
        use windows_sys::Win32::{Foundation::FILETIME, System::Threading::*};
        let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        if unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &mut created,
                &mut exited,
                &mut kernel,
                &mut user,
            )
        } == 0
        {
            return None;
        }
        let to_u64 = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        Some(to_u64(kernel) + to_u64(user))
    }
    pub fn start() -> Option<Self> {
        Some(Self {
            at: std::time::Instant::now(),
            ticks: Self::ticks()?,
        })
    }
    // A single sample supplies both common units. Keep process startup out
    // of the playback interval, but still report it in the lifetime totals.
    pub fn usage(&self) -> Option<(f64, usize)> {
        let seconds = Self::ticks()?.saturating_sub(self.ticks) as f64 / 10_000_000.;
        let elapsed = self.at.elapsed().as_secs_f64();
        let cpus = std::thread::available_parallelism().ok()?.get();
        if elapsed > 0. {
            Some((seconds * 100. / elapsed, cpus))
        } else {
            None
        }
    }
    pub fn report(&self) -> Option<(f64, f64)> {
        let (one_core, cpus) = self.usage()?;
        Some((
            one_core / cpus as f64,
            Self::memory()?.WorkingSetSize as f64 / 1048576.,
        ))
    }

    fn memory() -> Option<windows_sys::Win32::System::ProcessStatus::PROCESS_MEMORY_COUNTERS> {
        use windows_sys::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
        let mut mem = PROCESS_MEMORY_COUNTERS::default();
        let size = std::mem::size_of_val(&mem) as u32;
        if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut mem, size) } == 0 {
            return None;
        }
        Some(mem)
    }

    pub fn totals() -> Option<(f64, f64)> {
        Some((
            Self::ticks()? as f64 / 10_000_000.,
            Self::memory()?.PeakWorkingSetSize as f64 / 1048576.,
        ))
    }
}

pub const PREVIOUS: &str = env!("ZPLAYER_PREVIOUS_PLATFORM");
