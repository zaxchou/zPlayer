//! Windows portable updates. No network, helper or polling on the startup path.
use crate::settings::{self, Language};
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
const DAY: Duration = Duration::from_secs(86400);
const RETRY: Duration = Duration::from_secs(21600);

fn helper(mode: &str) -> io::Result<Command> {
    let system = std::path::PathBuf::from(
        std::env::var_os("SystemRoot")
            .ok_or_else(|| io::Error::other("Missing Windows directory"))?,
    )
    .join("System32");
    let mut cmd = Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"));
    cmd.current_dir(system)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"])
        .arg(concat!(
            "$ErrorActionPreference='Stop'\n",
            include_str!(concat!(env!("OUT_DIR"), "/helper.ps1")),
            "\nInvoke-ZPlayerUpdate"
        ))
        .env_remove("PSModulePath")
        .env_remove("ZP_TEST_INSTALL")
        .env(
            "ZP_ARCH",
            if cfg!(target_arch = "aarch64") {
                "arm64"
            } else {
                "x64"
            },
        )
        .env("ZP_CURRENT", env!("CARGO_PKG_VERSION"))
        .env("ZP_MODE", mode)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(cmd)
}

fn receipt(bytes: &[u8]) -> Option<(String, String)> {
    let (version, hash) = std::str::from_utf8(bytes).ok()?.trim().split_once(' ')?;
    if version.split('.').count() != 3
        || !version.split('.').all(|n| n.parse::<u32>().is_ok())
        || hash.len() != 64
        || !hash.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return None;
    }
    Some((version.into(), hash.into()))
}

#[derive(Default)]
pub struct Updater {
    fetch: Option<Child>,
    ready: Option<(String, String)>,
    next: Option<Instant>,
    started: Option<Instant>,
    pub status: &'static str,
    pub installing: bool,
    manual: bool,
}
impl Updater {
    pub fn arm(&mut self, enabled: bool) {
        self.next = enabled.then(|| Instant::now() + Duration::from_secs(60));
    }
    pub fn button(&self) -> &'static str {
        if self.ready.is_some() {
            "安装新版  F5"
        } else if self.fetch.is_some() {
            "正在检查或下载"
        } else {
            "检查更新  F5"
        }
    }
    pub fn ready(&self) -> bool {
        self.ready.is_some()
    }
    fn start(&mut self, manual: bool) {
        if self.fetch.is_some() {
            self.manual |= manual;
            return;
        }
        self.manual = manual;
        self.status = "";
        match helper("fetch").and_then(|mut c| c.stdout(Stdio::piped()).spawn()) {
            Ok(child) => {
                self.fetch = Some(child);
                self.started = Some(Instant::now());
            }
            Err(_) => {
                self.status = "更新失败";
                if self.next.is_some() {
                    self.next = Some(Instant::now() + RETRY);
                }
            }
        }
    }
    pub fn check(&mut self) {
        if !self.ready() {
            self.start(true);
        }
    }
    pub fn version(&self) -> Option<&str> {
        self.ready.as_ref().map(|(version, _)| version.as_str())
    }
    // Called only after an explicit confirmation in the player's modal.
    pub fn install(&mut self, lang: Language, colors: [u32; 5]) -> Result<(), String> {
        let Some((version, hash)) = &self.ready else {
            return Err(lang.tr("更新失败").into());
        };
        let fail = lang.tr("更新失败");
        let exe = std::env::current_exe().map_err(|_| fail)?;
        helper("install")
            .and_then(|mut c| {
                for (key, color) in ["ZP_BG", "ZP_FG", "ZP_MUTED", "ZP_ACCENT", "ZP_ON_ACCENT"]
                    .into_iter()
                    .zip(colors)
                {
                    c.env(key, format!("#{color:06X}"));
                }
                c.env("ZP_CLOSE", lang.tr("关闭"))
                    .env("ZP_HOME", exe.parent().unwrap())
                    .env("ZP_VERSION", version)
                    .env("ZP_HASH", hash)
                    .env("ZP_PARENT", std::process::id().to_string())
                    .env("ZP_ERROR", fail)
                    .spawn()
            })
            .map_err(|_| fail)?;
        self.installing = true;
        Ok(())
    }
    pub fn deadline(&self, now: Instant) -> Option<Instant> {
        if self.fetch.is_some() {
            Some(now + Duration::from_secs(1))
        } else if self.ready.is_some() {
            None
        } else {
            self.next
        }
    }
    // Wake only at the configured check time, or while the helper is active.
    pub fn tick(&mut self, now: Instant) -> Option<&'static str> {
        if let Some(child) = self.fetch.as_mut() {
            let elapsed = now.saturating_duration_since(self.started?);
            if elapsed < Duration::from_secs(1) {
                return None;
            }
            self.started = Some(now);
            match child.try_wait() {
                Ok(None) => return None,
                Ok(Some(_)) => (),
                Err(_) => {
                    let _ = child.kill();
                }
            }
            let output = self
                .fetch
                .take()?
                .wait_with_output()
                .ok()
                .filter(|o| o.status.success());
            self.status = match output {
                Some(o) if o.stdout.is_empty() => "已是最新版",
                Some(o) if receipt(&o.stdout).is_some() => {
                    self.ready = receipt(&o.stdout);
                    "新版已下载，按 F5 安装"
                }
                _ => "更新失败",
            };
            let delay = if self.status == "更新失败" {
                RETRY
            } else {
                DAY
            };
            if self.next.is_some() {
                self.next = Some(now + delay);
            }
            if let Ok(root) = settings::directory() {
                let _ = std::fs::create_dir_all(&root);
                if self.ready.is_some() {
                    let _ = std::fs::remove_file(root.join("last-update"));
                } else {
                    let _ = std::fs::write(root.join("last-update"), delay.as_secs().to_string());
                }
            }
            return Some(if self.manual || self.ready.is_some() {
                self.status
            } else {
                ""
            });
        }
        if self.ready.is_some() || self.next.is_none_or(|t| t > now) {
            return None;
        }
        if let Ok(root) = settings::directory() {
            let stamp = root.join("last-update");
            if let Ok(modified) = stamp.metadata().and_then(|m| m.modified()) {
                let delay = if std::fs::read_to_string(stamp).is_ok_and(|v| v == "86400") {
                    DAY
                } else {
                    RETRY
                };
                if let Ok(age) = modified.elapsed() {
                    if age < delay {
                        self.next = Some(now + (delay - age));
                        return None;
                    }
                }
            }
        }
        self.start(false);
        Some("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_accept_a_version_and_sha256() {
        let hash = "f".repeat(64);
        assert!(receipt(format!("0.7.0 {hash}\r\n").as_bytes()).is_some());
        assert!(receipt(format!("../1.2.3 {hash}").as_bytes()).is_none());
        assert!(receipt(b"0.6.0 bad").is_none());
    }
}

#[cfg(test)]
#[test]
#[ignore = "Release verification on a signed-in Windows runner"]
fn fetch_published_release() {
    let output = helper("fetch")
        .unwrap()
        .env("ZP_CURRENT", "0.5.0")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let (version, hash) = receipt(&output.stdout).expect("GitHub release digest");
    if std::env::var_os("ZP_PRE_RELEASE").is_none() {
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
    }
    println!("Downloaded and verified zPlayer {version} from GitHub Releases");
    let path = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("zPlayer/updates")
        .join(format!("{hash}.zip"));
    assert!(path.metadata().unwrap().len() > 1_000_000);
    let sandbox = std::env::temp_dir().join(format!("zPlayer-install-test-{}", std::process::id()));
    std::fs::create_dir(&sandbox).unwrap();
    let exe = sandbox.join("zPlayer.exe");
    std::fs::write(&exe, b"previous").unwrap();
    let log = sandbox.join("test.log");
    let mut child = helper("install")
        .unwrap()
        .env_remove("GH_TOKEN")
        .env_remove("GITHUB_TOKEN")
        .env("ZP_HOME", &sandbox)
        .env("ZP_PARENT", "2147483000")
        .env("ZP_TEST_INSTALL", "1")
        .stderr(Stdio::inherit())
        .env("ZP_VERSION", &version)
        .env("ZP_HASH", &hash)
        .env("ZPLAYER_LOG", &log)
        .env("APPDATA", &sandbox)
        .spawn()
        .unwrap();
    for _ in 0..120 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if child.try_wait().unwrap().is_none() {
        let _ = child.kill();
        panic!("Install timed out");
    }
    assert!(child.wait().unwrap().success());
    assert!(exe.metadata().unwrap().len() > 100_000);
    assert!(!path.exists());
    for _ in 0..50 {
        if log.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(log.exists(), "Expected the new player to start");
    println!("Installed and restarted zPlayer {version} in a disposable directory");
}
