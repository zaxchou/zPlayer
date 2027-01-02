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
// Stable resource IDs, independent of the order of icon groups in the PE.
const FORMATS: &[(&str, &str, u16)] = &[
    (".mp4", "zplayer.MP4", 203),
    (".mkv", "zplayer.MKV", 204),
    (".mov", "zplayer.MOV", 205),
    (".avi", "zplayer.AVI", 206),
    (".mp3", "zplayer.MP3", 207),
    (".flac", "zplayer.FLAC", 208),
    (".wav", "zplayer.WAV", 209),
    (".aac", "zplayer.AAC", 210),
    (".m4a", "zplayer.M4A", 211),
];
fn handler<'a>(ext: &str, generic: &'a str) -> &'a str {
    FORMATS.iter().find(|f| f.0 == ext).map_or(generic, |f| f.1)
}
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

// Only migrate an intact pre-1.5 registration of this exact copy. In
// particular, a portable build must never take over an installed player.
// Do not read or write Explorer's UserChoice or clear its icon cache.
pub fn refresh_icons() -> Result<(), String> {
    let associations = format!(r"{CAP}\FileAssociations");
    if !read(&associations, ".mp4")?.is_some_and(|v| v.eq_ignore_ascii_case("zplayer.Video"))
        || !read(APPS, "zPlayer")?.is_some_and(|v| v.eq_ignore_ascii_case(CAP))
    {
        return Ok(());
    }
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let Some(exe) = path.to_str() else {
        return Ok(());
    };
    let cmd = format!(r#""{exe}" "%1""#);
    let icon = format!(r#""{exe}",0"#);
    if !read(&format!(r"{APP}\{COMMAND}"), "")?.is_some_and(|v| v.eq_ignore_ascii_case(&cmd))
        || !read(&format!(r"{APP}\DefaultIcon"), "")?.is_some_and(|v| v.eq_ignore_ascii_case(&icon))
    {
        return Ok(());
    }
    for &(prog, _, extensions) in TYPES {
        let class = format!(r"Software\Classes\{prog}");
        if !read(&format!(r"{class}\{COMMAND}"), "")?.is_some_and(|v| v.eq_ignore_ascii_case(&cmd))
            || !read(&format!(r"{class}\DefaultIcon"), "")?
                .is_some_and(|v| v.eq_ignore_ascii_case(&icon))
        {
            return Ok(());
        }
        for ext in extensions {
            if !read(&associations, ext)?.is_some_and(|v| v.eq_ignore_ascii_case(prog)) {
                return Ok(());
            }
        }
    }
    for &(_, prog, _) in FORMATS {
        let class = format!(r"Software\Classes\{prog}");
        if read(&class, "")?.is_some()
            || read(&format!(r"{class}\{COMMAND}"), "")?.is_some()
            || read(&format!(r"{class}\DefaultIcon"), "")?.is_some()
        {
            return Ok(());
        }
    }
    update(true)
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
    // Validate every class before making changes. An older installation
    // may have only the video ProgID. Allow relocating that installation.
    for prog in TYPES.iter().map(|v| v.0).chain(FORMATS.iter().map(|v| v.1)) {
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
    for &(ext, prog, id) in FORMATS {
        let class = format!(r"Software\Classes\{prog}");
        if register {
            set(
                &class,
                "",
                &format!("zPlayer {}", ext[1..].to_ascii_uppercase()),
            )?;
            set(
                &format!(r"{class}\DefaultIcon"),
                "",
                &format!(r#""{exe}",-{id}"#),
            )?;
            set(&format!(r"{class}\{COMMAND}"), "", &cmd)?;
        } else {
            remove(&class, None)?;
        }
    }
    for &(prog, label, extensions) in TYPES {
        let class = format!(r"Software\Classes\{prog}");
        if register {
            set(&class, "", label)?;
            let id = if prog == "zplayer.Video" { 201 } else { 202 };
            set(
                &format!(r"{class}\DefaultIcon"),
                "",
                &format!(r#""{exe}",-{id}"#),
            )?;
            set(&format!(r"{class}\{COMMAND}"), "", &cmd)?;
        }
        for ext in extensions {
            let open_with = format!(r"Software\Classes\{ext}\OpenWithProgids");
            let mapped = handler(ext, prog);
            if mapped != prog {
                remove(&open_with, Some(prog))?;
            }
            if register {
                set(&associations, ext, mapped)?;
                set(&supported, ext, "")?;
                set(&open_with, mapped, "")?;
            } else {
                remove(&open_with, Some(mapped))?;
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
                if read(&associations, ext)?.as_deref() != Some(handler(ext, prog)) {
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

pub fn defaults() -> Result<(), String> {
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

pub fn unregister() -> Result<(), String> {
    update(false)
}

pub fn cli(arg: &str) -> Option<Result<(), String>> {
    match arg {
        "--refresh-icons" => Some(refresh_icons()),
        "--register" => Some(update(true)),
        "--unregister" => Some(unregister()),
        "--defaults" => Some(defaults()),
        _ => None,
    }
}
