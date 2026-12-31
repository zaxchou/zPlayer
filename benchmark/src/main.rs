mod metrics;
mod report;
#[cfg(windows)]
mod windows;

use report::Run;
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, Instant, SystemTime},
};
type Result<T> = std::result::Result<T, &'static str>;

const HELP: &str = "zPlayer Benchmark · 1.3.1-dev.1
zplayer-benchmark [--player EXE] [--rounds 1..10] [--mode seek|play|both]
                  [--profiles default|memory|all] [--out NEW_DIRECTORY] VIDEO
Default: seek, 3 rounds. Extra profiles require Windows. Playback runs to EOF
(use short clips, 210 s timeout per child). Only select a trusted zPlayer build.";
const PROFILES: [(&str, &[&str]); 6] = [
    ("Default", &["--no-zero-copy"]),
    ("Direct", &["--zero-copy"]),
    ("LowLatency", &["--no-zero-copy", "--low-latency"]),
    ("DirectLowLatency", &["--zero-copy", "--low-latency"]),
    ("Lean", &["--lean-gpu", "--no-zero-copy"]),
    ("DirectLean", &["--lean-gpu", "--zero-copy"]),
];

struct Options {
    player: PathBuf,
    video: PathBuf,
    dir: PathBuf,
    rounds: u8,
    modes: &'static [bool],
    profiles: &'static [usize],
}

fn input() -> Result<String> {
    let mut s = String::new();
    io::stdout().flush().map_err(|_| "console")?;
    io::stdin().read_line(&mut s).map_err(|_| "console")?;
    Ok(s.trim().to_owned())
}
fn options(interactive: bool) -> Result<Options> {
    let mut args = env::args().skip(1);
    let mut video = None;
    let mut player = None;
    let mut dir = None;
    let mut rounds = 3;
    let mut profiles: &[usize] = &[0];
    let mut modes: &[bool] = &[false];
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--player" => player = Some(PathBuf::from(args.next().ok_or(HELP)?)),
            "--out" => dir = Some(PathBuf::from(args.next().ok_or(HELP)?)),
            "--rounds" => {
                rounds = args
                    .next()
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|r| (1..=10).contains(r))
                    .ok_or(HELP)?
            }
            "--mode" => {
                modes = match args.next().as_deref() {
                    Some("seek") => &[false],
                    Some("play") => &[true],
                    Some("both") => &[false, true],
                    _ => return Err(HELP),
                }
            }
            "--profiles" => {
                profiles = match args.next().as_deref() {
                    Some("default") => &[0],
                    Some("memory") if cfg!(windows) => &[0, 4],
                    Some("all") if cfg!(windows) => &[0, 1, 2, 3, 4, 5],
                    _ => return Err(HELP),
                }
            }
            _ if !arg.starts_with('-') && video.is_none() => video = Some(PathBuf::from(arg)),
            _ => return Err(HELP),
        }
    }
    let this = env::current_exe().map_err(|_| "location")?;
    let folder = this.parent().ok_or("location")?;
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut player = player.unwrap_or_else(|| {
        folder.join(if cfg!(windows) {
            "zPlayer.exe"
        } else {
            "zplayer"
        })
    });
    if interactive {
        #[cfg(windows)]
        {
            if !player.is_file() {
                player = windows::select(true)?;
            }
            video = Some(windows::select(false)?);
            println!(
                "\n  1   精确定位 · 默认配置     / Seek\n  2   默认与省显存对照         / Default vs Lean\n  3   六档定位对照             / All profiles\n  4   播放至结尾 · 仅限短片     / Play short clip\n  5   六档播放对照 · 仅限短片   / Play all profiles\n\n每档 3 轮。输入编号，按回车开始。直接回车选 1，Q 退出。"
            );
            match input()?.as_str() {
                "" | "1" => (),
                "2" => profiles = &[0, 4],
                "3" => profiles = &[0, 1, 2, 3, 4, 5],
                "4" => modes = &[true],
                "5" => {
                    modes = &[true];
                    profiles = &[0, 1, 2, 3, 4, 5];
                }
                _ => return Err("cancelled"),
            }
        }
    }
    let video = video.ok_or(HELP)?;
    let resolve = |p: PathBuf| std::path::absolute(p).map_err(|_| "invalid-path");
    let player = resolve(player)?;
    if !player.is_file() || player.canonicalize().ok() == this.canonicalize().ok() {
        return Err("select a trusted zPlayer executable");
    }
    if !video.is_file() {
        return Err("select a local video");
    }
    let dir = dir.unwrap_or_else(|| {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let base = if interactive {
            env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else {
            None
        };
        base.unwrap_or_else(|| PathBuf::from("."))
            .join(format!("zPlayer-report-{stamp}"))
    });
    Ok(Options {
        player,
        video: resolve(video)?,
        dir: resolve(dir)?,
        rounds,
        modes,
        profiles,
    })
}

// The player's public measurement output is a few short lines. Bound the read
// and drain it concurrently so even a failed build cannot fill the pipe.
fn capture(cmd: &mut Command, timeout: Duration) -> Result<String> {
    let mut child = cmd
        .env_remove("ZPLAYER_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "start-failed")?;
    let mut pipe = child.stdout.take().unwrap().take(65537);
    let reader = thread::spawn(move || {
        let mut s = String::new();
        pipe.read_to_string(&mut s).map(|_| s)
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err("player-failed"),
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("timeout");
            }
        }
    }
    let s = reader
        .join()
        .map_err(|_| "read-failed")?
        .map_err(|_| "read-failed")?;
    if s.len() > 65536 {
        return Err("excess-output");
    }
    Ok(s)
}
fn order(profiles: &[usize], round: u8) -> Vec<usize> {
    let mut order = profiles.to_vec();
    if round % 2 == 0 {
        order.reverse()
    }
    order
}
fn measure(o: &Options, play: bool, idx: usize, size: (u32, u32)) -> Result<metrics::Measurement> {
    let mut cmd = Command::new(&o.player);
    cmd.arg(if play { "--measure" } else { "--measure-seek" });
    let flags = PROFILES[idx].1;
    if cfg!(windows) {
        cmd.args(flags);
    }
    let output = capture(cmd.arg(&o.video), Duration::from_secs(210))?;
    metrics::parse(
        &output,
        play,
        flags.contains(&"--zero-copy"),
        flags.contains(&"--lean-gpu"),
        size,
    )
}
fn system(_player: &Path) -> String {
    #[cfg(windows)]
    {
        windows::inventory(_player)
    }
    #[cfg(not(windows))]
    {
        format!(
            "{} {} · default profile",
            env::consts::OS,
            env::consts::ARCH
        )
    }
}
fn run(interactive: bool) -> Result<()> {
    let o = options(interactive)?;
    let system = system(&o.player);
    println!("{system}\n检查视频 / Inspecting video…");
    let probe = capture(
        Command::new(&o.player)
            .args(["--probe", "--headless"])
            .arg(&o.video),
        Duration::from_secs(60),
    )?;
    let size = metrics::probe(&probe)?;
    fs::create_dir(&o.dir).map_err(|_| "choose a new, writable report directory")?;
    println!("{} × {}   ·   {}", size.0, size.1, o.dir.display());
    let mut runs = Vec::new();
    for &play in o.modes {
        for round in 1..=o.rounds {
            for idx in order(o.profiles, round) {
                let profile = PROFILES[idx].0;
                let mode = if play { "Play" } else { "Seek" };
                print!("  {round}/{}   {mode:<5}   {profile:<18} ", o.rounds);
                let _ = io::stdout().flush();
                let result = measure(&o, play, idx, size);
                match &result {
                    Ok(m) => println!(
                        "{:<15} {:>8.2} {}   {}",
                        m.route.name(),
                        m.seek_ms().or(m.play_s).unwrap(),
                        if play { "s" } else { "ms" },
                        m.status()
                    ),
                    Err(message) => println!("{message}"),
                }
                runs.push(Run {
                    round,
                    profile,
                    play,
                    result,
                });
                let planned = o.modes.len() * o.profiles.len() * usize::from(o.rounds);
                let info = format!(
                    "{system}\n\n已记录 {}/{} 次测试，包含失败和异常。",
                    runs.len(),
                    planned
                );
                let (md, csv) = report::export(&runs, size, &info);
                for (file, text) in [("runs.csv", csv), ("report.md", md)] {
                    fs::write(o.dir.join(file), text).map_err(|_| "cannot write report")?;
                }
            }
        }
    }
    println!(
        "\n本地报告 / Report   {}",
        o.dir.join("report.md").display()
    );
    #[cfg(windows)]
    if interactive {
        windows::open_folder(&o.dir);
    }
    if runs
        .iter()
        .any(|r| r.result.as_ref().map_or(true, |m| m.status() != "ok"))
    {
        return Err("see report.md for incomplete or flagged runs");
    }
    Ok(())
}
fn main() -> ExitCode {
    if env::args().skip(1).any(|s| s == "--help" || s == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let interactive = cfg!(windows) && env::args_os().len() == 1;
    println!(
        "zPlayer Benchmark  {}    ·    Local only",
        env!("CARGO_PKG_VERSION")
    );
    let result = run(interactive);
    if let Err("cancelled") = result {
        return ExitCode::SUCCESS;
    }
    if let Err(e) = result {
        eprintln!("⚠  {e}")
    }
    if interactive {
        println!("按回车退出 / Enter to close");
        let _ = input();
    }
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests;
