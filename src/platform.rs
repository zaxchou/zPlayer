#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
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
            wide("SwiftPlay").as_ptr(),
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
    let filter = wide(if sub {
        "字幕\0*.srt;*.ass;*.ssa;*.vtt;*.sub;*.sup;*.idx\0所有文件\0*.*\0"
    } else {
        "视频\0*.mp4;*.mkv;*.mov;*.webm;*.avi;*.flv;*.wmv;*.m4v;*.ts;*.m2ts;*.mpg;*.mpeg;*.3gp;*.mxf\0所有文件\0*.*\0"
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
