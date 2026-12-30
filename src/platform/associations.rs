//! Per-user Windows file associations. Only the Settings app chooses defaults.
use super::{VIDEO, wide};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND},
    System::Registry::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};

const CAP: &str = r"Software\zplayer\Capabilities";
const APPS: &str = r"Software\RegisteredApplications";
const PROG: &str = "zplayer.Video";
const CLASS: &str = r"Software\Classes\zplayer.Video";
const APP: &str = r"Software\Classes\Applications\zPlayer.exe";
const COMMAND: &str = r"shell\open\command";

fn check(code: u32, path: &str) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "{path} — {}",
            std::io::Error::from_raw_os_error(code as i32)
        ))
    }
}

fn read(key: &str, name: &str) -> Result<Option<String>, String> {
    let mut buf = vec![0u16; 32768 + 32];
    let mut size = (buf.len() * 2) as u32;
    // The buffer size is in bytes and RegGetValueW includes the terminator.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if matches!(rc, ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) {
        return Ok(None);
    }
    check(rc, key)?;
    Ok(Some(String::from_utf16_lossy(
        &buf[..(size as usize / 2).saturating_sub(1)],
    )))
}

fn set(key: &str, name: &str, value: &str) -> Result<(), String> {
    let data = wide(value);
    check(
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                wide(key).as_ptr(),
                wide(name).as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            )
        },
        key,
    )
}
fn remove(key: &str, name: Option<&str>) -> Result<(), String> {
    let rc = unsafe {
        match name {
            Some(n) => RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(n).as_ptr()),
            None => RegDeleteTreeW(HKEY_CURRENT_USER, wide(key).as_ptr()),
        }
    };
    if matches!(rc, ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) {
        return Ok(());
    }
    check(rc, key)
}

fn update(register: bool) -> Result<(), String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = path.to_str().ok_or("程序路径无法转换为 UTF-8")?;
    let cmd = format!(r#""{exe}" "%1""#);
    let icon = format!(r#""{exe}",0"#);
    let existing = read(&format!(r"{CLASS}\{COMMAND}"), "")?;
    let application = read(&format!(r"{APP}\{COMMAND}"), "")?;
    if read(APPS, "zPlayer")?.is_some_and(|p| p != CAP)
        || application
            .as_ref()
            .is_some_and(|s| s != &cmd && Some(s) != existing.as_ref())
    {
        return Err("发现其他同名应用，未修改注册信息。".into());
    }
    if register {
        set(CLASS, "", "zPlayer 视频")?;
        set(&format!(r"{CLASS}\DefaultIcon"), "", &icon)?;
        set(APP, "FriendlyAppName", "zPlayer")?;
        for key in [CLASS, APP] {
            set(&format!(r"{key}\{COMMAND}"), "", &cmd)?;
        }
        set(CAP, "ApplicationName", "zPlayer")?;
        set(
            CAP,
            "ApplicationDescription",
            "轻量视频播放器，支持字幕、倍速和硬件解码",
        )?;
        set(CAP, "ApplicationIcon", &icon)?;
        for ext in VIDEO {
            set(&format!(r"{CAP}\FileAssociations"), ext, PROG)?;
            set(&format!(r"{APP}\SupportedTypes"), ext, "")?;
            set(
                &format!(r"Software\Classes\{ext}\OpenWithProgids"),
                PROG,
                "",
            )?;
        }
        set(APPS, "zPlayer", CAP)?;
    } else {
        if existing
            .as_ref()
            .is_some_and(|old| !old.eq_ignore_ascii_case(&cmd))
        {
            return Err("另一个目录的 zPlayer 已注册，请从该目录取消注册。".into());
        }
        if existing.is_none() && application.is_none() {
            return Ok(());
        }
        remove(APPS, Some("zPlayer"))?;
        for ext in VIDEO {
            remove(
                &format!(r"Software\Classes\{ext}\OpenWithProgids"),
                Some(PROG),
            )?;
            remove(&format!(r"{APP}\SupportedTypes"), Some(ext))?;
        }
        remove(APP, Some("FriendlyAppName"))?;
        remove(&format!(r"{APP}\{COMMAND}"), None)?;
        remove(CAP, None)?;
        remove(CLASS, None)?;
    }
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null()) };
    Ok(())
}

fn defaults() -> Result<(), String> {
    update(true)?;
    for uri in [
        "ms-settings:defaultapps?registeredAppUser=zPlayer",
        "ms-settings:defaultapps",
    ] {
        let result = unsafe {
            ShellExecuteW(
                null_mut(),
                null(),
                wide(uri).as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize > 32 {
            return Ok(());
        }
    }
    Err("已注册。请在 Windows 设置 → 应用 → 默认应用 中搜索 zPlayer。".into())
}

pub fn cli(arg: &str) -> Option<Result<(), String>> {
    match arg {
        "--register" => Some(update(true)),
        "--unregister" => Some(update(false)),
        "--defaults" => Some(defaults()),
        _ => None,
    }
}

pub fn manage(lang: crate::settings::Language) -> Result<(), String> {
    let title = wide(lang.tr("zPlayer · 默认播放器"));
    let prompt = wide(if lang != crate::settings::Language::Hans {
        lang.tr("注册提示")
    } else {
        "是  —  注册视频格式并打开 Windows 默认应用设置。请搜索 zPlayer 并确认需要的格式。\n\n否  —  取消当前用户的 zPlayer 注册。\n\n取消  —  保持不变。"
    });
    let answer = unsafe {
        MessageBoxW(
            null_mut(),
            prompt.as_ptr(),
            title.as_ptr(),
            MB_YESNOCANCEL | MB_ICONQUESTION | MB_SETFOREGROUND,
        )
    };
    match answer {
        IDYES => defaults(),
        IDNO => {
            let confirm = wide(if lang == crate::settings::Language::Hans {
                "请先在 Windows 设置中为需要的格式选择其他播放器。确定取消 zPlayer 注册吗？"
            } else {
                lang.tr("取消注册提示")
            });
            if unsafe {
                MessageBoxW(
                    null_mut(),
                    confirm.as_ptr(),
                    title.as_ptr(),
                    MB_OKCANCEL | MB_DEFBUTTON2,
                )
            } == IDOK
            {
                update(false)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
