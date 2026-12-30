//! Per-user Windows file associations. Only the Settings app chooses defaults.
use super::{AUDIO, VIDEO, wide};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND},
    System::Registry::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};

const CAP: &str = r"Software\zplayer\Capabilities";
const APPS: &str = r"Software\RegisteredApplications";
const TYPES: &[(&str, &str, &[&str])] = &[
    ("zplayer.Video", "zPlayer Video", VIDEO),
    ("zplayer.Audio", "zPlayer Audio", AUDIO),
];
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
    let registration = read(APPS, "zPlayer")?;
    let application = read(&format!(r"{APP}\{COMMAND}"), "")?;
    let mut owned = false;
    let mut same_application = application
        .as_ref()
        .is_none_or(|s| s.eq_ignore_ascii_case(&cmd));
    if registration
        .as_ref()
        .is_some_and(|p| !p.eq_ignore_ascii_case(CAP))
    {
        return Err("发现其他同名应用，未修改关联格式。".into());
    }
    // Validate both classes before making changes. An older installation
    // may have only the video ProgID. Allow relocating that installation.
    for &(prog, _, _) in TYPES {
        let key = format!(r"Software\Classes\{prog}\{COMMAND}");
        if let Some(old) = read(&key, "")? {
            if !old.eq_ignore_ascii_case(&cmd) {
                if !register {
                    return Err("请从已关联格式的 zPlayer 目录中取消关联。".into());
                }
                if registration.is_none()
                    || !application
                        .as_ref()
                        .is_some_and(|s| s.eq_ignore_ascii_case(&old))
                {
                    return Err(format!("关联格式冲突：{prog}"));
                }
            }
            same_application |= application
                .as_ref()
                .is_some_and(|s| s.eq_ignore_ascii_case(&old));
            owned = true;
        }
    }
    if !same_application {
        return Err("发现其他同名应用，未修改关联格式。".into());
    }
    if !register && !owned && application.is_none() {
        return Ok(());
    }

    if register {
        set(APP, "FriendlyAppName", "zPlayer")?;
        set(&format!(r"{APP}\DefaultIcon"), "", &icon)?;
        set(&format!(r"{APP}\{COMMAND}"), "", &cmd)?;
        set(CAP, "ApplicationName", "zPlayer")?;
        set(
            CAP,
            "ApplicationDescription",
            "zPlayer · Video and music player",
        )?;
        set(CAP, "ApplicationIcon", &icon)?;
    } else {
        remove(APPS, Some("zPlayer"))?;
    }
    let associations = format!(r"{CAP}\FileAssociations");
    let supported = format!(r"{APP}\SupportedTypes");
    for &(prog, label, extensions) in TYPES {
        let class = format!(r"Software\Classes\{prog}");
        if register {
            set(&class, "", label)?;
            set(&format!(r"{class}\DefaultIcon"), "", &icon)?;
            set(&format!(r"{class}\{COMMAND}"), "", &cmd)?;
        }
        for ext in extensions {
            let open_with = format!(r"Software\Classes\{ext}\OpenWithProgids");
            if register {
                set(&associations, ext, prog)?;
                set(&supported, ext, "")?;
                set(&open_with, prog, "")?;
            } else {
                remove(&open_with, Some(prog))?;
                remove(&supported, Some(ext))?;
            }
        }
        if !register {
            remove(&class, None)?;
        }
    }
    if register {
        set(APPS, "zPlayer", CAP)?;
        // Registration makes the player eligible. Only Windows can confirm
        // UserChoice. Read back the advertised capabilities before opening Settings.
        for &(prog, _, extensions) in TYPES {
            for ext in extensions {
                if read(&associations, ext)?.as_deref() != Some(prog) {
                    return Err(format!("无法确认关联格式：{ext}"));
                }
            }
        }
    } else {
        remove(APP, Some("FriendlyAppName"))?;
        remove(&format!(r"{APP}\DefaultIcon"), None)?;
        remove(&format!(r"{APP}\{COMMAND}"), None)?;
        remove(CAP, None)?;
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
    Err("已添加视频和音乐格式。请在 Windows 设置 → 应用 → 默认应用 中搜索 zPlayer。".into())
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
    let title = wide(lang.tr("zPlayer · 关联格式"));
    let prompt = wide(lang.tr("将 zPlayer 加入视频和音乐播放器候选列表？\n\n是  —  添加或修复关联格式并打开 Windows 设置。请分别在「视频播放器」和「音乐播放器」中选择 zPlayer，或搜索 zPlayer 按扩展名选择。\n\n否  —  移除 zPlayer 的格式关联。\n取消  —  保持不变。"));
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
            let confirm =
                wide(lang.tr(
                    "请先在 Windows 中选择其他默认播放器。确定移除 zPlayer 的视频和音乐关联吗？",
                ));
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
