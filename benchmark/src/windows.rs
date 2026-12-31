use crate::Result;
use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Graphics::Gdi::{DISPLAY_DEVICE_MIRRORING_DRIVER, DISPLAY_DEVICEW, EnumDisplayDevicesW},
        Storage::FileSystem::{
            GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
        },
        System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        UI::{
            Controls::Dialogs::*,
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
        },
    },
    core::w,
};

pub fn select(player: bool) -> Result<PathBuf> {
    let mut buf = [0u16; 32768];
    let mut options = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFile: buf.as_mut_ptr(),
        nMaxFile: buf.len() as u32,
        lpstrTitle: if player {
            w!("选择官方 zPlayer.exe · Choose trusted zPlayer.exe")
        } else {
            w!("选择测试视频 · Choose local video")
        },
        lpstrFilter: if player {
            w!("zPlayer.exe\0zPlayer.exe\0\0")
        } else {
            w!("Video\0*.mp4;*.mkv;*.mov;*.webm;*.avi;*.ts;*.m4v;*.m2ts\0All\0*.*\0\0")
        },
        Flags: OFN_EXPLORER
            | OFN_PATHMUSTEXIST
            | OFN_FILEMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_HIDEREADONLY,
        ..Default::default()
    };
    // The dialog borrows the UTF-16 buffer synchronously and includes a terminator.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if GetOpenFileNameW(&mut options) == 0 {
            return Err(if CommDlgExtendedError() == 0 {
                "cancelled"
            } else {
                "file dialog failed"
            });
        }
    }
    let n = buf.iter().position(|&c| c == 0).ok_or("path too long")?;
    let path = PathBuf::from(OsString::from_wide(&buf[..n]));
    if player
        && !path
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("zPlayer.exe"))
    {
        return Err("select zPlayer.exe");
    }
    Ok(path)
}

fn string(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())])
}

fn registry(key: &str, name: &str) -> Option<String> {
    let mut buf = [0u16; 512];
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let mut size = size_of_val(&buf) as u32;
    // Only read named REG_SZ values into our fixed-size buffer.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (status == 0).then(|| string(&buf))
}
fn version(path: &Path) -> Option<String> {
    let path = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    // Query the fixed block while its backing vector is alive.
    unsafe {
        let len = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if len == 0 || len > 1024 * 1024 {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, len, data.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut ptr = null_mut();
        let mut bytes = 0;
        if VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut ptr, &mut bytes) == 0
            || ptr.is_null()
            || bytes < size_of::<VS_FIXEDFILEINFO>() as u32
        {
            return None;
        }
        let block = ptr.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        let (ms, ls) = (block.dwFileVersionMS, block.dwFileVersionLS);
        Some(format!(
            "{}.{}.{}.{}",
            ms >> 16,
            ms & 65535,
            ls >> 16,
            ls & 65535
        ))
    }
}

fn clean(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphanumeric() || " .()-+@/—".contains(*c))
        .take(128)
        .collect::<String>()
        .trim()
        .into()
}
pub fn inventory(player: &Path) -> String {
    let cpu = registry(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_default();
    let mut adapters = Vec::new();
    for index in 0..64 {
        let mut info = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        // EnumDisplayDevicesW fills one struct without retaining any pointers.
        if unsafe { EnumDisplayDevicesW(null(), index, &mut info, 0) } == 0 {
            break;
        }
        if info.StateFlags & DISPLAY_DEVICE_MIRRORING_DRIVER != 0 {
            continue;
        }
        let key = string(&info.DeviceKey);
        let driver = key
            .split_at_checked(r"\Registry\Machine\".len())
            .filter(|(prefix, _)| prefix.eq_ignore_ascii_case(r"\Registry\Machine\"))
            .and_then(|(_, key)| registry(key, "DriverVersion"))
            .unwrap_or_else(|| "—".into());
        let item = format!(
            "{} ({})",
            clean(&string(&info.DeviceString)),
            clean(&driver)
        );
        if !adapters.contains(&item) {
            adapters.push(item)
        }
    }
    format!(
        "Windows {} · zPlayer {} · CPU {}\n\n显示适配器（枚举结果，未确认渲染设备） · {}",
        std::env::consts::ARCH,
        version(player).unwrap_or_else(|| "—".into()),
        clean(&cpu),
        if adapters.is_empty() {
            "—".into()
        } else {
            adapters.join(" / ")
        }
    )
}

// Only reveal the newly created local report directory, never a media path.
pub fn open_folder(path: &Path) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let folder = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    unsafe {
        ShellExecuteW(null_mut(), w!("open"), folder.as_ptr(), null(), null(), 1);
    }
}
