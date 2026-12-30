#[cfg(windows)]
pub mod associations;
#[cfg(windows)]
pub mod instance;
#[cfg(windows)]
const VIDEO: &[&str] = &[
    ".mp4", ".mkv", ".mov", ".webm", ".avi", ".flv", ".wmv", ".m4v", ".ts", ".m2ts", ".mpg",
    ".mpeg", ".3gp", ".mxf", ".mts", ".vob", ".ogv", ".asf", ".rm", ".rmvb", ".3g2", ".f4v",
    ".divx",
];

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[cfg(windows)]
pub fn is_wine() -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let module = GetModuleHandleW(wide("ntdll.dll").as_ptr());
        !module.is_null() && GetProcAddress(module, c"wine_get_version".as_ptr().cast()).is_some()
    }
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
    eprintln!("{msg}")
}

#[cfg(windows)]
pub fn pick(sub: bool) -> Result<Option<String>, String> {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let pattern = VIDEO
        .iter()
        .map(|ext| format!("*{ext}"))
        .collect::<Vec<_>>()
        .join(";");
    let videos = format!("视频\0{pattern}\0所有文件\0*.*\0");
    let filter = wide(if sub {
        "字幕\0*.srt;*.ass;*.ssa;*.vtt;*.sub;*.sup;*.idx\0所有文件\0*.*\0"
    } else {
        &videos
    });
    let mut file = vec![0u16; 32768];
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
        ..Default::default()
    };
    // The dialog borrows both UTF-16 buffers for this synchronous call.
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        let code = unsafe { CommDlgExtendedError() };
        return if code == 0 {
            Ok(None)
        } else {
            Err(format!("文件选择失败 ({code})"))
        };
    }
    let len = file.iter().position(|v| *v == 0).unwrap_or(file.len());
    Ok(Some(String::from_utf16_lossy(&file[..len])))
}

#[cfg(not(windows))]
pub fn pick(sub: bool) -> Result<Option<String>, String> {
    let title = if sub { "选择字幕" } else { "打开视频" };
    let out = std::process::Command::new("zenity")
        .args(["--file-selection", "--title", title])
        .output()
        .map_err(|_| "请安装 zenity 或将文件拖入窗口")?;
    match out.status.code() {
        Some(0) => Ok(Some(
            String::from_utf8_lossy(&out.stdout)
                .trim_end_matches('\n')
                .into(),
        )),
        Some(1) => Ok(None),
        _ => Err("无法打开文件选择器".into()),
    }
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
    pub fn report(&self) -> Option<(f64, f64)> {
        let seconds = Self::ticks()?.saturating_sub(self.ticks) as f64 / 10_000_000.;
        let elapsed = self.at.elapsed().as_secs_f64();
        let cpus = std::thread::available_parallelism().ok()?.get() as f64;
        let cpu = seconds * 100. / (cpus * elapsed);
        Some((cpu, Self::memory()?.WorkingSetSize as f64 / 1048576.))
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

// A missing preference means keyboard playback keeps the picture clear.
// No directory is created unless the user explicitly changes the setting.
fn preference_file() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    base.is_absolute()
        .then(|| base.join("zPlayer").join("keyboard-toolbar"))
}

pub fn keyboard_toolbar() -> bool {
    use std::io::Read;
    let mut value = [0; 1];
    preference_file()
        .and_then(|p| std::fs::File::open(p).ok())
        .is_some_and(|mut f| f.read_exact(&mut value).is_ok() && value == *b"1")
}

pub fn save_keyboard_toolbar(show: bool) -> std::io::Result<()> {
    let path =
        preference_file().ok_or_else(|| std::io::Error::other("missing config directory"))?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(path, if show { b"1" } else { b"0" })
}
