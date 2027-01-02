//! One-shot HTTPS via the operating system's curl. No shell, curlrc,
//! redirects, URL globbing, credentials in argv, or unbounded response bodies.
use super::{AUTH, FAILED, Result};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

// Fixed slots for public endpoints only. No retained URLs, account state,
// timers or traffic in the background. Never hold a lock across a request.
#[derive(Default)]
struct Cooldown(Mutex<Option<(Instant, &'static str)>>);
impl Cooldown {
    fn check(&self, now: Instant) -> Result<()> {
        if let Ok(guard) = self.0.lock()
            && let Some((until, err)) = *guard
            && until > now
        {
            return Err(err);
        }
        Ok(())
    }
    fn pause(&self, now: Instant, code: &[u8]) {
        let (seconds, reason) = match code {
            b"429" => (120, AUTH),
            b"000" | b"500" | b"502" | b"503" | b"504" => (20, FAILED),
            _ => return,
        };
        let deadline = now + Duration::from_secs(seconds);
        if let Ok(mut guard) = self.0.lock()
            && guard.is_none_or(|(until, _)| until < deadline)
        {
            *guard = Some((deadline, reason));
        }
    }
}
fn endpoint(url: &str) -> Option<&'static Cooldown> {
    static SLOTS: [Cooldown; 12] = [const { Cooldown(Mutex::new(None)) }; 12];
    let host = url.strip_prefix("https://")?.split('/').next()?;
    Some(
        &SLOTS[match host {
            "www.shooter.cn" => 0,
            "v3-cinemeta.strem.io" | "cinemeta-live.strem.io" => 1,
            "api.tvmaze.com" => 2,
            "anime-kitsu.strem.fun" => 8,
            "raw.githubusercontent.com" => 9,
            "www.wikidata.org" => 10,
            "api.ani.zip" => 11,
            "opensubtitles-v3.strem.io" => 3,
            "api.thesubtitledb.org" => 4,
            "rosettasubs.mwatney.com" => 7,
            "commons.wikimedia.org" => 5,
            h if h.starts_with("subs") && h.ends_with(".strem.io") => 6,
            _ => return None,
        }],
    )
}
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};

const LIMIT: usize = 2 * 1024 * 1024;

#[cfg(windows)]
fn curl() -> Result<Command> {
    use std::os::windows::process::CommandExt;
    let root = std::env::var_os("SystemRoot").ok_or(FAILED)?;
    let mut cmd = Command::new(std::path::PathBuf::from(root).join(r"System32\curl.exe"));
    cmd.creation_flags(0x08000000);
    Ok(cmd)
}

#[cfg(not(windows))]
fn curl() -> Result<Command> {
    Ok(Command::new("/usr/bin/curl"))
}

// Allow only a plain config string. None of these values may add options.
fn safe(s: &str) -> bool {
    !s.contains(['"', '\\']) && !s.chars().any(char::is_control)
}

pub fn fetch(url: &str, header: &str, post: Option<&str>) -> Result<Vec<u8>> {
    match request(url, header, post) {
        Err(MOVED) if header.is_empty() && post.is_none() => {
            let next = live_catalog(url).ok_or(FAILED)?;
            match request(&next, "", None) {
                Err(MOVED) => Err(FAILED),
                other => other,
            }
        }
        Err(MOVED) => Err(FAILED),
        other => other,
    }
}

const MOVED: &str = "cinemeta-307";

// Some current series have moved to the live directory. Never follow an
// arbitrary Location. Reconstruct one fixed endpoint from a validated ID.
fn live_catalog(url: &str) -> Option<String> {
    let id = url
        .strip_prefix("https://v3-cinemeta.strem.io/meta/series/tt")?
        .strip_suffix(".json")?;
    ((7..=10).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()))
        .then(|| format!("https://cinemeta-live.strem.io/meta/series/tt{id}.json"))
}

fn request(url: &str, header: &str, post: Option<&str>) -> Result<Vec<u8>> {
    if !url.starts_with("https://") || !safe(url) || !safe(header) {
        return Err(FAILED);
    }
    let service = endpoint(url);
    if let Some(s) = service {
        s.check(Instant::now())?
    }
    let mut config = format!("url = \"{url}\"\n");
    if !header.is_empty() {
        config.push_str(&format!("header = \"{header}\"\n"));
    }
    if let Some(data) = post {
        if data.starts_with('{') {
            config.push_str("header = \"Content-Type: application/json\"\n");
        }
        config.push_str(&format!("data-raw = {}\n", serde_json::Value::from(data)));
    }
    let mut cmd = curl()?;
    cmd.args([
        "-q",
        "-gs",
        "--proto",
        "=https",
        "--connect-timeout",
        "5",
        "--max-time",
        "10",
        "--max-filesize",
        &LIMIT.to_string(),
        "--user-agent",
        concat!(
            "zPlayer/",
            env!("CARGO_PKG_VERSION"),
            " (",
            env!("CARGO_PKG_REPOSITORY"),
            ")"
        ),
        "--write-out",
        "%{http_code}",
        "--config",
        "-",
    ]);
    execute(&mut cmd, &config, service)
}

fn execute(cmd: &mut Command, config: &str, service: Option<&Cooldown>) -> Result<Vec<u8>> {
    let mut child = cmd
        .env_remove("ZPLAYER_ASSRT_TOKEN")
        .env_remove("ZPLAYER_OPENSUBTITLES_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FAILED)?;
    let mut bytes = Vec::new();
    // Close stdin before waiting for any response. curl --config - reads
    // through EOF, including for requests without a POST body.
    let sent = child.stdin.take().unwrap().write_all(config.as_bytes());
    let read = sent.and_then(|_| {
        child
            .stdout
            .take()
            .unwrap()
            .take((LIMIT + 4) as u64)
            .read_to_end(&mut bytes)
    });
    if read.is_err() || bytes.len() > LIMIT + 3 {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|_| FAILED)?;
    if let Some(s) = service {
        if matches!(status.code(), Some(6 | 7 | 28)) {
            s.pause(Instant::now(), b"000");
        } else if status.success() && bytes.len() >= 3 {
            s.pause(Instant::now(), &bytes[bytes.len() - 3..]);
        }
    }
    if !status.success() || read.is_err() || !(3..=LIMIT + 3).contains(&bytes.len()) {
        return Err(FAILED);
    }
    match &bytes[bytes.len() - 3..] {
        b"200" => {
            bytes.truncate(bytes.len() - 3);
            Ok(bytes)
        }
        b"307" => Err(MOVED),
        b"400" if bytes.windows(5).any(|b| b == b"20001" || b == b"30900") => Err(AUTH),
        b"401" | b"403" | b"406" | b"429" => Err(AUTH),
        _ => Err(FAILED),
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn closes_config_pipe_before_reading_and_interprets_status() {
    // Like curl -K -, cat won't exit before EOF. Bound the regression test.
    let echo = |text| execute(Command::new("timeout").args(["3", "cat"]), text, None);
    assert_eq!(echo("subtitle200").unwrap(), b"subtitle");
    assert_eq!(echo("redirect302"), Err(FAILED));
    assert_eq!(echo("limit429"), Err(AUTH));
    assert_eq!(echo("bad"), Err(FAILED));
}

#[cfg(test)]
#[test]
fn cooldown_is_bounded_and_isolated() {
    let t = Instant::now();
    let slot = Cooldown::default();
    for code in [b"400", b"403", b"404"] {
        slot.pause(t, code)
    }
    assert!(slot.check(t).is_ok());
    slot.pause(t, b"503");
    assert_eq!(slot.check(t), Err(FAILED));
    assert!(slot.check(t + Duration::from_secs(20)).is_ok());
    slot.pause(t, b"429");
    slot.pause(t, b"000");
    assert_eq!(slot.check(t + Duration::from_secs(119)), Err(AUTH));
    assert!(slot.check(t + Duration::from_secs(120)).is_ok());
    assert!(!std::ptr::eq(
        endpoint("https://subs1.strem.io/").unwrap(),
        endpoint("https://api.thesubtitledb.org/").unwrap()
    ));
    assert!(endpoint("https://api.opensubtitles.com/api/v1/").is_none());
}

#[test]
fn fallback_only_for_numeric_series_details() {
    let prefix = "https://v3-cinemeta.strem.io/meta/series/tt";
    assert_eq!(
        live_catalog(&format!("{prefix}37388613.json")).unwrap(),
        "https://cinemeta-live.strem.io/meta/series/tt37388613.json"
    );
    for suffix in [
        "1.json",
        "37388613.json?secret",
        "37388613/../foo.json",
        "37388613.json#",
    ] {
        assert!(live_catalog(&format!("{prefix}{suffix}")).is_none());
    }
    assert!(live_catalog("https://example.com/tt37388613.json").is_none());
}
