#![cfg_attr(windows, windows_subsystem = "windows")]
mod mpv;
mod platform;
mod playback;
mod ui;

use mpv::{Event, Mpv};
use std::time::{Duration, Instant};
use ui::{Action, Menu, Ui};

#[derive(Default)]
struct Options {
    file: Option<String>,
    sub: Option<String>,
    speed: Option<f64>,
    software: bool,
    zero_copy: bool,
    auto_hwdec: bool,
    probe: bool,
    headless: bool,
}

impl Options {
    fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Self::default();
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--software" => o.software = true,
                "--zero-copy" => o.zero_copy = true,
                "--auto-hwdec" => o.auto_hwdec = true,
                "--probe" => o.probe = true,
                "--headless" => o.headless = true,
                "--sub" => o.sub = Some(args.next().ok_or("缺少字幕路径")?),
                "--speed" => {
                    let speed = args
                        .next()
                        .and_then(|v| v.parse().ok())
                        .filter(|s| (0.25..=4.).contains(s))
                        .ok_or("倍速范围为 0.25 至 4")?;
                    o.speed = Some(speed);
                }
                _ if !arg.starts_with("--") && o.file.is_none() => o.file = Some(arg),
                _ => return Err(format!("无法识别的参数 {arg}")),
            }
        }
        if o.zero_copy && (!cfg!(windows) || o.software || o.auto_hwdec || o.headless) {
            return Err("--zero-copy 仅支持 Windows D3D11 播放".into());
        }
        if (o.probe || o.sub.is_some()) && o.file.is_none() || o.headless && !o.probe {
            return Err("swiftplay [视频文件] [--sub 字幕文件] [--speed 1.5] [--software] [--probe [--headless]]".into());
        }
        Ok(o)
    }
}

fn setup(o: &Options) -> Result<Mpv, String> {
    let m = Mpv::new()?;
    playback::configure(&m, o)?;
    for (k, v) in [
        ("config", "no"),
        ("load-scripts", "no"),
        ("osc", "no"),
        ("ytdl", "no"),
        ("input-default-bindings", "no"),
        ("input-vo-keyboard", "yes"),
        ("idle", "yes"),
        ("keep-open", "yes"),
        ("force-window", if o.file.is_some() { "no" } else { "yes" }),
        ("title", "${?filename:${filename}  ·  }SwiftPlay"),
        ("autofit", "85%x85%"),
        ("cache", "auto"),
        ("audio-pitch-correction", "yes"),
        ("volume-max", "100"),
        ("sub-auto", "fuzzy"),
        ("slang", "zh,chi,zho,chs,sc,zh-CN,eng,en"),
        ("osd-level", "1"),
        ("osd-bar", "no"),
        ("osd-font-size", "26"),
        ("osd-align-y", "top"),
        ("osd-margin-y", "26"),
    ] {
        m.option(k, v)?
    }
    // Optional built-ins differ across mpv releases.
    for name in [
        "load-stats-overlay",
        "load-osd-console",
        "load-auto-profiles",
        "load-select",
        "load-positioning",
        "load-commands",
        "load-context-menu",
    ] {
        let _ = m.option(name, "no");
    }
    if let Ok(path) = std::env::var("SWIFTPLAY_LOG") {
        m.option("log-file", &path)?
    }

    if o.headless {
        m.option("ao", "null")?;
    } else if cfg!(target_os = "linux") {
        // Avoid probing JACK and SDL for several seconds on hosts without sound.
        m.option("ao", "pipewire,pulse,alsa")?;
    } else if cfg!(windows) {
        let dir = std::env::current_exe().map_err(|e| e.to_string())?;
        let fonts = dir.with_file_name("ui-fonts");
        if fonts.is_dir() {
            m.option("osd-fonts-dir", &fonts.to_string_lossy())?;
            m.option("osd-font", "SwiftPlay UI")?;
        }
        let subs = dir.with_file_name("sub-fonts");
        // Prefer installed Chinese fonts. Only load the portable CJK subset
        // on systems without the standard Microsoft YaHei font.
        let native = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .is_some_and(|root| root.join("Fonts/msyh.ttc").is_file());
        if native {
            m.option("sub-font", "Microsoft YaHei")?;
        } else if subs.join("SwiftPlayText.otf").is_file() {
            m.option("sub-font", "SwiftPlay Text")?;
            m.option("sub-fonts-dir", &subs.to_string_lossy())?;
        }
    }
    if let Some(speed) = o.speed {
        m.option("speed", &speed.to_string())?
    }
    m.initialize()?;
    m.before_decode()?;
    if !o.probe {
        m.cmd(&[
            "define-section",
            "default",
            include_str!("input.conf"),
            "force",
        ])?;
        for k in [
            "osd-width",
            "osd-height",
            "pause",
            "eof-reached",
            "speed",
            "sid",
            "aid",
            "volume",
            "mute",
            "sub-visibility",
        ] {
            m.observe(k)?
        }
    }
    Ok(m)
}

fn load(m: &Mpv, file: &str) -> Result<(), String> {
    m.cmd(&["loadfile", file, "replace"])?;
    m.cmd(&["set", "pause", "no"])
}
fn toast(m: &Mpv, s: &str) {
    let _ = m.cmd(&["show-text", s, "1450"]);
}
fn stats(m: &Mpv) -> String {
    let hw = m.get("hwdec-current");
    format!(
        "{} × {}  ·  {}  ·  {}  ·  丢帧 {}",
        m.get("width"),
        m.get("height"),
        m.get("video-format"),
        if hw.is_empty() || hw == "no" {
            "软解"
        } else {
            &hw
        },
        m.get("frame-drop-count")
    )
}

impl Ui {
    fn action(&mut self, m: &Mpv, action: Action<'_>) -> Result<(), String> {
        let menu = self.menu;
        self.menu = Menu::Closed;
        match action {
            Action::Speed(speed) => {
                m.cmd(&["set", "speed", &speed.to_string()])?;
                toast(m, &format!("{speed}×"));
            }
            Action::Track(prop, id) => {
                if prop == "sid" {
                    m.cmd(&["set", "sub-visibility", "yes"])?
                }
                m.cmd(&[
                    "set",
                    prop,
                    &if id == 0 { "no".into() } else { id.to_string() },
                ])?;
            }
            Action::Seek(percent) => {
                let replay = m.yes("eof-reached");
                m.cmd(&["seek", &percent.to_string(), "absolute-percent+exact"])?;
                if replay {
                    m.cmd(&["set", "pause", "no"])?
                }
            }
            Action::Key(key) => match key {
                #[cfg(windows)]
                "defaults" => {
                    if let Err(e) = platform::associations::manage() {
                        platform::error(&e)
                    }
                }
                "open" | "addsub" => {
                    let sub = key == "addsub";
                    if sub && self.idle {
                        return Ok(());
                    }
                    if let Some(file) = platform::pick(sub)? {
                        if sub {
                            add_sub(m, &file)?
                        } else {
                            load(m, &file)?
                        }
                    }
                }
                "escape" if menu == Menu::Closed => m.cmd(&["set", "fullscreen", "no"])?,
                "full" => m.cmd(&["cycle", "fullscreen"])?,
                _ if self.idle => (),
                "play" => {
                    if m.yes("eof-reached") {
                        m.cmd(&["seek", "0", "absolute"])?;
                        m.cmd(&["set", "pause", "no"])?;
                    } else {
                        m.cmd(&["cycle", "pause"])?
                    }
                }
                "speed" | "subs" | "audio" => {
                    let next = match key {
                        "speed" => Menu::Speed,
                        "subs" => Menu::Subs,
                        _ => Menu::Audio,
                    };
                    if next != menu {
                        self.menu = next
                    }
                }
                "normal" | "faster" | "slower" => {
                    let speed = if key == "normal" {
                        1.
                    } else {
                        ui::step(m.number("speed"), key == "faster")
                    };
                    self.action(m, Action::Speed(speed))?;
                }
                "mute" => m.cmd(&["cycle", "mute"])?,
                "louder" | "quieter" => {
                    m.cmd(&["set", "mute", "no"])?;
                    m.cmd(&["add", "volume", if key == "louder" { "5" } else { "-5" }])?;
                }
                "back" | "forward" => m.cmd(&[
                    "seek",
                    if key == "forward" { "5" } else { "-5" },
                    "relative+exact",
                ])?,
                "toggle-sub" => m.cmd(&["cycle", "sub-visibility"])?,
                "nextsub" | "nextaudio" => {
                    let sub = key == "nextsub";
                    if sub {
                        m.cmd(&["set", "sub-visibility", "yes"])?
                    }
                    let p = if sub { "sid" } else { "aid" };
                    m.cmd(&["cycle", p])?;
                    toast(
                        m,
                        &format!("{}  {}", if sub { "字幕" } else { "音轨" }, m.get(p)),
                    );
                }
                "earlier" | "later" => {
                    m.cmd(&[
                        "add",
                        "sub-delay",
                        if key == "later" { "0.1" } else { "-0.1" },
                    ])?;
                    toast(m, &format!("字幕偏移  {:+.1} s", m.number("sub-delay")));
                }
                "info" => toast(m, &stats(m)),
                _ => (),
            },
        }
        Ok(())
    }
    fn input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        match key {
            "move" => self.pointer(m),
            "leave" => {
                self.visible = false;
                self.menu = Menu::Closed
            }
            "click" | "double" => {
                self.pointer(m);
                let hit = self.hit();
                if key == "double" {
                    if hit.is_none() {
                        self.action(m, Action::Key("full"))?
                    }
                } else if let Some(action) = hit {
                    self.action(m, action)?
                } else if self.menu != Menu::Closed {
                    self.menu = Menu::Closed
                } else if !self.idle {
                    self.action(m, Action::Key("play"))?
                }
            }
            _ => self.action(m, Action::Key(key))?,
        }
        Ok(())
    }
}

fn add_sub(m: &Mpv, path: &str) -> Result<(), String> {
    m.cmd(&["sub-add", path, "select"])?;
    m.cmd(&["set", "sub-visibility", "yes"])
}

fn run(mut opts: Options, start: Instant) -> Result<(), String> {
    let mut m = setup(&opts)?;
    let mut ui = Ui::default();
    ui.idle = opts.file.is_none();
    if let Some(path) = &opts.file {
        load(&m, path)?
    }
    let mut hide = Instant::now();
    let mut refresh = hide;
    let mut dirty = true;
    let mut frame_due = hide;
    let mut paused = false;
    let mut entering = false;
    let mut starting_file = opts.file.is_some();
    #[cfg(windows)]
    let mut sample: Option<platform::Sample> = None;
    let deadline = start + Duration::from_secs(20);
    loop {
        let now = Instant::now();
        if opts.probe && now >= deadline {
            return Err("等待播放超时".into());
        }
        if ui.visible && now >= hide && ui.menu == Menu::Closed {
            ui.visible = false;
            dirty = true;
        }
        let running = ui.visible && !ui.idle && !paused;
        if !opts.probe && ((dirty && now >= frame_due) || (running && now >= refresh)) {
            ui.draw(&m)?;
            dirty = false;
            frame_due = now + Duration::from_millis(33);
            refresh = now + Duration::from_millis(250);
        }
        // No fixed frame loop. Hidden, paused and idle windows block in mpv.
        let mut wake = if opts.probe {
            Some(deadline)
        } else if running {
            Some(refresh)
        } else {
            None
        };
        if dirty && !opts.probe {
            wake = Some(wake.unwrap_or(frame_due).min(frame_due))
        }
        if ui.visible && ui.menu == Menu::Closed {
            wake = Some(wake.unwrap_or(hide).min(hide))
        }
        #[cfg(windows)]
        if let Some(started) = &sample {
            let done = started.at + Duration::from_secs(1);
            if now >= done {
                if let Some(detail) = started.report() {
                    let _ = m.cmd(&["show-text", &format!("{}\n{detail}", stats(&m)), "3200"]);
                }
                sample = None;
            } else {
                wake = Some(wake.unwrap_or(done).min(done));
            }
        }
        let timeout = wake
            .map(|t| t.saturating_duration_since(Instant::now()).as_secs_f64())
            .unwrap_or(-1.);
        match m.wait(timeout) {
            Event::Shutdown if opts.probe => return Err("播放已中止".into()),
            Event::Shutdown => return Ok(()),
            Event::Start => {
                entering = true;
                ui.visible = false;
                ui.idle = false;
                ui.menu = Menu::Closed;
                ui.failure = false;
                dirty = true
            }
            Event::Preloaded(id) => {
                // Always unblock the core, including when stream hints are missing.
                playback::tune_decoder(&m);
                m.resume(id)?;
            }
            Event::Loaded => {
                if let Some(sub) = opts.sub.take() {
                    if let Err(e) = add_sub(&m, &sub) {
                        if opts.probe {
                            return Err(e);
                        }
                        toast(&m, "无法载入字幕");
                    }
                }
                if !opts.probe && m.get("vid") == "no" {
                    m.cmd(&["set", "force-window", "yes"])?;
                }
            }
            Event::Restart if opts.probe => {
                let elapsed = start.elapsed().as_secs_f64() * 1000.;
                if m.number("width") == 0. {
                    return Err("未检测到视频轨".into());
                }
                println!(
                    "restart_ms={elapsed:.2} vo={} hwdec={} video={}x{} speed={} sid={} audio={}",
                    m.get("current-vo"),
                    m.get("hwdec-current"),
                    m.get("width"),
                    m.get("height"),
                    m.get("speed"),
                    m.get("sid"),
                    m.get("audio-codec-name")
                );
                return Ok(());
            }
            event @ (Event::Change | Event::Restart) => {
                if entering && matches!(event, Event::Restart) {
                    // After opening directly, retain a visible window for subsequent loads.
                    if starting_file {
                        if m.get("current-vo").is_empty() {
                            return Err("无法创建视频窗口，请尝试 --software".into());
                        }
                        m.cmd(&["set", "force-window", "yes"])?;
                        starting_file = false;
                    }
                    entering = false;
                    ui.visible = true;
                    hide = Instant::now() + Duration::from_millis(1800);
                }
                if !opts.probe {
                    paused = m.yes("pause");
                    dirty = true
                }
            }
            Event::Failed(e) => {
                if opts.probe {
                    return Err(e);
                }
                if starting_file {
                    return Err(format!("无法打开视频。\n{e}"));
                }
                entering = false;
                ui.idle = true;
                ui.failure = true;
                ui.menu = Menu::Closed;
                dirty = true;
            }
            Event::Action(key) => {
                #[cfg(windows)]
                if key == "info" && !ui.idle {
                    sample = platform::Sample::start();
                }
                ui.visible = true;
                if let Err(e) = ui.input(&m, &key) {
                    toast(&m, &e)
                }
                hide = Instant::now() + Duration::from_millis(2300);
                dirty = true;
            }
            Event::Idle | Event::Other => (),
        }
    }
}

fn main() {
    let start = Instant::now();
    platform::init();
    #[cfg(windows)]
    if std::env::args().len() == 2 {
        if let Some(result) = platform::associations::cli(&std::env::args().nth(1).unwrap()) {
            if let Err(e) = result {
                platform::error(&e);
                std::process::exit(1)
            }
            return;
        }
    }
    let probe = std::env::args().any(|a| a == "--probe");
    if let Err(e) = Options::parse(std::env::args().skip(1)).and_then(|o| run(o, start)) {
        if probe {
            eprintln!("{e}")
        } else {
            platform::error(&e)
        }
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(args: &str) -> Result<Options, String> {
        Options::parse(args.split_whitespace().map(String::from))
    }

    #[test]
    fn cli_validates_speed_and_arguments() {
        for arg in [
            "--speed NaN",
            "--speed 4.01",
            "--speed 0",
            "--speed",
            "--sub",
            "--headless",
            "--probe",
            "a.mp4 b.mp4",
        ] {
            assert!(parse(arg).is_err(), "{arg}");
        }
        let o = parse("视频.mp4 --sub 电影.srt --speed 1.35 --probe --headless").unwrap();
        assert_eq!(o.speed, Some(1.35));
        assert_eq!(o.sub.as_deref(), Some("电影.srt"));
        assert!(o.probe && o.headless);
    }

    #[test]
    fn speed_steps_are_bounded_and_reversible() {
        for pair in ui::SPEEDS.windows(2) {
            assert_eq!(ui::step(pair[0], true), pair[1]);
            assert_eq!(ui::step(pair[1], false), pair[0]);
        }
        assert_eq!(ui::step(1.35, true), 1.5);
        assert_eq!(ui::step(4., true), 4.);
        assert_eq!(ui::step(0.25, false), 0.25);
    }

    #[test]
    fn time_format_handles_hours_and_missing_positions() {
        assert_eq!(ui::clock(-1.), "00:00");
        assert_eq!(ui::clock(3599.99), "59:59");
        assert_eq!(ui::clock(3601.), "1:00:01");
    }
}
