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
        .env_remove("ZP_PROGRESS")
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
        .env(
            "ZP_PREVIEW",
            if cfg!(feature = "dev-preview") {
                "1"
            } else {
                "0"
            },
        )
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Download(u8),
    Verifying,
    Current,
    Failed,
    MirrorUnavailable,
    Ready,
}

fn progress(bytes: &[u8]) -> Option<Phase> {
    let end = bytes.iter().rposition(|&b| b == b'\n')?;
    let line = std::str::from_utf8(&bytes[..end])
        .ok()?
        .lines()
        .next_back()?
        .trim();
    match line {
        "V" => Some(Phase::Verifying),
        _ => line
            .strip_prefix('D')?
            .parse::<u8>()
            .ok()
            .filter(|&p| p < 100)
            .map(Phase::Download),
    }
}

// Two attempts (GitHub, then mirror) can each emit 100 percentage lines.
// Leave the pipe intact for wait_with_output and never wait for a read.
fn peek(child: &Child) -> Option<Phase> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Pipes::PeekNamedPipe;
    let mut buf = [0u8; 2048];
    let mut n = 0;
    let pipe = child.stdout.as_ref()?;
    // SAFETY: the child owns the live pipe and both outputs outlive this call.
    let ok = unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle(),
            buf.as_mut_ptr().cast(),
            buf.len() as u32,
            &mut n,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    progress(&buf[..n as usize])
}

const RESTART_DELAY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Updater {
    source: settings::UpdateSource,
    fetch: Option<Child>,
    ready: Option<(String, String)>,
    next: Option<Instant>,
    started: Option<Instant>,
    pub phase: Phase,
    pub seconds: Option<u64>,
    restart_at: Option<Instant>,
    deferred: bool,
    poll_at: Option<Instant>,
    pub installing: bool,
    manual: bool,
}
impl Updater {
    fn stop_fetch(&mut self) {
        if let Some(mut child) = self.fetch.take() {
            if child.kill().is_ok() {
                let _ = child.wait();
            }
            if let Some(root) = std::env::var_os("LOCALAPPDATA") {
                let profile = if cfg!(feature = "dev-preview") {
                    "zPlayer-Dev"
                } else {
                    "zPlayer"
                };
                let _ = std::fs::remove_file(
                    std::path::PathBuf::from(root)
                        .join(profile)
                        .join("updates")
                        .join(format!("download-{}.part", child.id())),
                );
            }
        }
    }

    pub fn select_source(&mut self, source: settings::UpdateSource, enabled: bool) {
        if self.source != source {
            // A stale receipt or idle countdown must never survive a source change.
            let manual = self.manual && self.fetch.is_some();
            self.stop_fetch();
            *self = Self {
                source,
                ..Self::default()
            };
            if manual {
                self.check();
            }
        }
        self.arm(enabled);
    }

    fn stamp(&self) -> &'static str {
        match self.source {
            settings::UpdateSource::Auto => "last-update",
            settings::UpdateSource::GitHub => "last-update-github",
            settings::UpdateSource::Gitee => "last-update-gitee",
        }
    }
    pub fn arm(&mut self, enabled: bool) {
        self.next = enabled.then(|| Instant::now() + Duration::from_secs(60));
    }
    pub fn show_on_home(&self) -> bool {
        self.ready() || (self.manual && self.phase != Phase::Idle) || self.fetch.is_some()
    }
    pub fn defer(&mut self) {
        self.deferred = true;
        self.restart_at = None;
        self.seconds = None;
    }
    pub fn allow_restart(&mut self) {
        self.deferred = false;
    }
    // The countdown is opt-in. Losing the home screen resets the full grace
    // period, including when a file dialog or another panel was opened.
    pub fn countdown(&mut self, now: Instant, eligible: bool) -> bool {
        let previous = self.seconds;
        if eligible && self.ready() && !self.deferred && !self.installing {
            let at = *self.restart_at.get_or_insert(now + RESTART_DELAY);
            self.seconds =
                Some(at.saturating_duration_since(now).as_millis().div_ceil(1000) as u64);
        } else {
            self.restart_at = None;
            self.seconds = None;
        }
        previous != self.seconds
    }
    pub fn due(&self, now: Instant) -> bool {
        self.restart_at.is_some_and(|at| now >= at)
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
        self.phase = Phase::Checking;
        match helper("fetch").and_then(|mut c| {
            c.env("ZP_SOURCE", self.source.code())
                .env("ZP_PROGRESS", "1")
                .stdout(Stdio::piped())
                .spawn()
        }) {
            Ok(child) => {
                self.fetch = Some(child);
                self.started = Some(Instant::now());
                self.poll_at = Some(Instant::now() + Duration::from_millis(500));
            }
            Err(_) => {
                self.phase = Phase::Failed;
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
    // Only a validated receipt may enter this path. The helper rehashes the ZIP.
    pub fn install(&mut self, lang: Language, colors: [u32; 5]) -> Result<(), String> {
        if self.installing {
            return Ok(());
        }
        self.defer();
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
    pub fn deadline(&self) -> Option<Instant> {
        if let Some(at) = self.restart_at {
            return Some(at - Duration::from_secs(self.seconds.unwrap_or(1).saturating_sub(1)));
        }
        if self.fetch.is_some() {
            self.poll_at
        } else if self.ready() {
            None
        } else {
            self.next
        }
    }

    fn finish(&mut self, bytes: Option<&[u8]>) {
        self.ready = bytes.and_then(|b| {
            let output = std::str::from_utf8(b).ok()?;
            let (version, hash) = receipt(output.lines().next_back()?.as_bytes())?;
            let tuple = |s: &str| {
                let mut nums = s.split('.').map(|part| part.parse::<u32>().ok());
                Some((nums.next()??, nums.next()??, nums.next()??))
            };
            (tuple(&version)? > tuple(env!("CARGO_PKG_VERSION"))?).then_some((version, hash))
        });
        self.phase = if self.ready() {
            Phase::Ready
        } else if bytes.is_some_and(|b| String::from_utf8_lossy(b).lines().next_back() == Some("M"))
        {
            Phase::MirrorUnavailable
        } else if bytes == Some(&[][..]) {
            Phase::Current
        } else {
            Phase::Failed
        };
    }

    pub fn tick(&mut self, now: Instant) -> Option<&'static str> {
        if let Some(child) = self.fetch.as_mut() {
            if now < self.poll_at? {
                return None;
            }
            self.poll_at = Some(now + Duration::from_millis(500));
            let timeout = now.saturating_duration_since(self.started?) > Duration::from_secs(360);
            let output = match child.try_wait() {
                Ok(None) if !timeout => {
                    let phase = peek(child)?;
                    if phase == self.phase {
                        return None;
                    }
                    self.phase = phase;
                    return Some("");
                }
                Ok(Some(_)) => self
                    .fetch
                    .take()?
                    .wait_with_output()
                    .ok()
                    .filter(|o| o.status.success()),
                _ => {
                    self.stop_fetch();
                    None
                }
            };
            self.poll_at = None;
            self.started = None;
            self.finish(output.as_ref().map(|o| o.stdout.as_slice()));
            let delay = if matches!(self.phase, Phase::Failed | Phase::MirrorUnavailable) {
                RETRY
            } else {
                DAY
            };
            if self.next.is_some() {
                self.next = Some(now + delay);
            }
            if let Ok(root) = settings::directory() {
                let _ = std::fs::create_dir_all(&root);
                if self.ready() {
                    let _ = std::fs::remove_file(root.join(self.stamp()));
                } else {
                    let _ = std::fs::write(root.join(self.stamp()), delay.as_secs().to_string());
                }
            }
            return Some(match self.phase {
                Phase::Ready if self.manual => "新版已下载，按 F5 安装",
                Phase::Current if self.manual => "已是最新版",
                Phase::MirrorUnavailable if self.manual => "镜像暂不可用，请稍后重试",
                Phase::Failed if self.manual => "更新失败",
                _ => "",
            });
        }
        if self.ready.is_some() || self.next.is_none_or(|t| t > now) {
            return None;
        }
        if let Ok(root) = settings::directory() {
            let stamp = root.join(self.stamp());
            if let Ok(modified) = stamp.metadata().and_then(|m| m.modified()) {
                let delay = if std::fs::read_to_string(stamp).is_ok_and(|v| v == "86400") {
                    DAY
                } else {
                    RETRY
                };
                if let Ok(age) = modified.elapsed()
                    && age < delay
                {
                    self.next = Some(now + (delay - age));
                    return None;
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
    fn progress_cannot_authorize_installation() {
        let mut u = Updater::default();
        assert_eq!(progress(b"D0\r\nD34\r\nD6"), Some(Phase::Download(34)));
        assert_eq!(progress(b"D90\nV\r\n"), Some(Phase::Verifying));
        assert_eq!(progress(b"D100\n"), None);
        u.finish(Some(b""));
        assert_eq!(u.phase, Phase::Current);
        u.finish(Some(b"M\r\n"));
        assert_eq!(u.phase, Phase::MirrorUnavailable);
        assert!(!u.ready());
        for bytes in [None, Some(&b"D99\nV\n"[..]), Some(&b"8.1.1 bad"[..])] {
            u.finish(bytes);
            assert_eq!(u.phase, Phase::Failed);
            assert!(!u.ready());
        }
        let hash = "a".repeat(64);
        for v in ["0.1.0", env!("CARGO_PKG_VERSION")] {
            u.finish(Some(format!("{v} {hash}").as_bytes()));
            assert!(!u.ready());
        }
        u.finish(Some(
            format!("D0\r\nD50\r\nV\r\n99.1.2 {hash}\r\n").as_bytes(),
        ));
        assert_eq!(u.version(), Some("99.1.2"));
    }

    #[test]
    fn restart_grace_resets_on_playback_and_respects_later() {
        let mut u = Updater::default();
        let now = Instant::now();
        assert!(!u.countdown(now, true));
        u.finish(Some(format!("99.0.0 {}", "f".repeat(64)).as_bytes()));
        assert!(!u.countdown(now, false));
        assert_eq!(u.deadline(), None);
        assert!(u.countdown(now, true));
        assert_eq!(u.seconds, Some(10));
        assert_eq!(u.deadline(), Some(now + Duration::from_secs(1)));
        assert!(u.countdown(now + Duration::from_secs(8), true));
        assert_eq!(u.seconds, Some(2));
        assert!(u.countdown(now + Duration::from_secs(9), false));
        assert!(!u.due(now + RESTART_DELAY));
        assert!(u.countdown(now + RESTART_DELAY, true));
        assert!(u.due(now + RESTART_DELAY * 2));
        u.defer();
        assert!(!u.countdown(now + RESTART_DELAY * 3, true));
        assert_eq!(u.deadline(), None);
        assert!(u.ready());
    }

    #[test]
    fn switching_source_invalidates_receipt_and_restart() {
        let mut u = Updater::default();
        let now = Instant::now();
        u.finish(Some(format!("99.0.0 {}", "f".repeat(64)).as_bytes()));
        assert!(u.countdown(now, true));
        u.select_source(settings::UpdateSource::Gitee, false);
        assert!(!u.ready() && !u.due(now + RESTART_DELAY));
        assert_eq!(u.phase, Phase::Idle);
        assert_eq!(u.deadline(), None);
        assert_eq!(u.stamp(), "last-update-gitee");
        u.select_source(settings::UpdateSource::GitHub, true);
        assert_eq!(u.stamp(), "last-update-github");
        assert!(u.deadline().is_some());
    }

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
        .join(if cfg!(feature = "dev-preview") {
            "zPlayer-Dev/updates"
        } else {
            "zPlayer/updates"
        })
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
