//! Only one asynchronous full-size readback at a time, none during ordinary playback.
use crate::mpv::Mpv;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
pub struct Job(PathBuf, bool);

#[cfg(windows)]
mod native;
#[cfg(windows)]
pub use native::choose;
#[cfg(not(windows))]
pub fn choose() -> Option<PathBuf> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    let out = Command::new("osascript")
        .args(["-e", "POSIX path of (choose folder)"])
        .output()
        .ok()?;
    #[cfg(not(any(windows, target_os = "macos")))]
    let out = Command::new("zenity")
        .args(["--file-selection", "--directory"])
        .output()
        .ok()?;
    let path = PathBuf::from(
        String::from_utf8(out.stdout)
            .ok()?
            .trim_end_matches(['\r', '\n']),
    );
    (out.status.success() && path.is_absolute() && path.is_dir()).then_some(path)
}
pub fn folder(prefs: &crate::settings::Settings) -> io::Result<PathBuf> {
    if let Some(p) = &prefs.screenshot_dir {
        return Ok(p.clone());
    }
    #[cfg(windows)]
    if let Some(dir) = native::pictures() {
        return Ok(dir.join("zPlayer"));
    }
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("Pictures/zPlayer"))
        .ok_or(io::ErrorKind::NotFound.into())
}
fn stem(name: &str, time: f64) -> String {
    let mut name: String = name
        .chars()
        .take(56)
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    if name.trim_matches([' ', '.']).is_empty() {
        name = "zPlayer".into()
    }
    let t = time.max(0.) as u64;
    format!("{name}_{:02}-{:02}-{:02}", t / 3600, t / 60 % 60, t % 60)
}
fn reserve(dir: &Path, base: &str, ext: &str) -> io::Result<Job> {
    fs::create_dir_all(dir)?;
    for i in 0..1000 {
        let suffix = if i == 0 {
            String::new()
        } else {
            format!("_{i}")
        };
        let path = dir.join(format!("{base}{suffix}.{ext}"));
        match fs::File::create_new(&path) {
            Ok(_) => return Ok(Job(path, false)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}
pub fn start(
    m: &Mpv,
    subs: bool,
    copy: bool,
    prefs: &crate::settings::Settings,
) -> io::Result<Job> {
    if m.read_number(c"width") < 1. {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let job = if copy {
        let mut j = reserve(
            &std::env::temp_dir(),
            &format!("zplayer-{}", std::process::id()),
            "png",
        )?;
        j.1 = true;
        j
    } else {
        reserve(
            &folder(prefs)?,
            &stem(&m.get(c"filename/no-ext"), m.time_pos()),
            if prefs.jpeg { "jpg" } else { "png" },
        )?
    };
    m.capture(job.0.to_str().ok_or(io::ErrorKind::InvalidData)?, subs)
        .map_err(io::Error::other)?;
    Ok(job)
}
impl Job {
    pub fn finish(mut self, ok: bool) -> io::Result<Option<std::thread::JoinHandle<bool>>> {
        if !ok {
            self.1 = true;
        }
        if !ok || !self.0.metadata().is_ok_and(|x| x.len() > 0) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if !self.1 {
            return Ok(None);
        }
        std::thread::Builder::new()
            .spawn(move || copy_image(&self.0))
            .map(Some)
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if self.1 || self.0.metadata().is_ok_and(|x| x.len() == 0) {
            let _ = fs::remove_file(&self.0);
        }
    }
}
#[cfg(windows)]
fn copy_image(path: &Path) -> bool {
    native::copy(path).unwrap_or(false)
}
#[cfg(not(windows))]
fn copy_image(path: &Path) -> bool {
    clipboard(path).is_ok_and(|s| s.success())
}
#[cfg(not(windows))]
fn clipboard(path: &Path) -> io::Result<std::process::ExitStatus> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "set the clipboard to (read POSIX file (item 1 of argv) as «class PNGf»)",
                "-e",
                "end run",
            ])
            .arg(path)
            .status()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some()
            && let Ok(s) = Command::new("wl-copy")
                .args(["--type", "image/png"])
                .stdin(fs::File::open(path)?)
                .status()
            && s.success()
        {
            return Ok(s);
        }
        Command::new("xclip")
            .args(["-selection", "clipboard", "-t", "image/png", "-i"])
            .stdin(fs::File::open(path)?)
            .status()
    }
}
#[test]
fn clipboard_temps_are_removed_even_on_failure() {
    let mut j = reserve(
        &std::env::temp_dir(),
        &format!("test-copy-{}", std::process::id()),
        "png",
    )
    .unwrap();
    j.1 = true;
    let p = j.0.clone();
    fs::write(&p, b"partial").unwrap();
    assert!(j.finish(false).is_err());
    assert!(!p.exists());
}
#[test]
fn never_overwrite_on_same_frame() {
    let name = stem("星际:穿越/..", 5025.);
    assert_eq!(name, "星际_穿越_.._01-23-45");
    let d = std::env::temp_dir().join(format!("zp-{}", std::process::id()));
    let a = reserve(&d, &name, "png").unwrap();
    let b = reserve(&d, &name, "png").unwrap();
    assert_ne!(a.0, b.0);
    drop((a, b));
    fs::remove_dir(d).unwrap();
}
