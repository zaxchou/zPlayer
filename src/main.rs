#![cfg_attr(windows, windows_subsystem = "windows")]
mod capture;
mod folder;
mod gesture;
mod i18n;
#[cfg(target_os = "macos")]
mod macos;
mod mpv;
mod online;
mod platform;
mod playback;
mod playlist;
mod seek;
mod settings;
mod shortcuts;
mod tracks;
mod ui;
#[cfg(windows)]
mod update;
mod window;

use mpv::{Event, Mpv};
use std::time::{Duration, Instant};
use ui::{Action, Menu, Ui};

#[derive(Default)]
struct Options {
    file: Option<String>,
    rest: Vec<String>,
    sub: Option<String>,
    fuzzy_subs: bool,
    sub_codepage: Option<String>,
    speed: Option<f64>,
    software: bool,
    new_window: bool,
    #[cfg(windows)]
    quick_reopen: bool,
    #[cfg(any(windows, test))]
    quality: bool,
    adapter: Option<String>,
    zero_copy: Option<bool>,
    low_latency: bool,
    #[cfg(any(windows, test))]
    lean_gpu: bool,
    auto_hwdec: bool,
    measure: bool,
    measure_seek: bool,
    probe: bool,
    headless: bool,
}

impl Options {
    #[cfg(windows)]
    fn reusable(&self) -> bool {
        !(self.new_window
            || !self.rest.is_empty()
            || self.quality
            || self.adapter.is_some()
            || self.measure
            || self.probe
            || self.software
            || self.auto_hwdec
            || self.zero_copy.is_some()
            || self.low_latency
            || self.speed.is_some()
            || self.sub_codepage.is_some()
            || self.fuzzy_subs
            || self.sub.is_some())
    }

    // Resolve once before creating the device. All subsequent tracks must use
    // the same policy as the renderer, including the software path under Wine.
    #[cfg(any(windows, test))]
    fn resolve_windows(&mut self, wine: bool) {
        if self.software || self.auto_hwdec || self.headless {
            return;
        }
        if wine && self.adapter.is_none() && !self.low_latency && self.zero_copy != Some(true) {
            self.software = true;
        }
    }

    #[cfg(any(windows, test))]
    fn allow_saved_direct(&self, enabled: bool, wine: bool) -> bool {
        enabled
            && !wine
            && !self.quality
            && !self.probe
            && !self.measure
            && !self.software
            && !self.auto_hwdec
            && !self.headless
            && self.zero_copy.is_none()
    }

    #[cfg(any(windows, test))]
    fn saved_queue(&mut self, profile: u8, wine: bool) {
        if !wine
            && !self.low_latency
            && !self.software
            && !self.auto_hwdec
            && !self.quality
            && !self.measure
            && !self.probe
            && matches!(profile, 1 | 2)
        {
            self.low_latency = true;
            self.lean_gpu = profile == 2;
        }
    }

    fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Self::default();
        let mut args = args;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                #[cfg(windows)]
                "--quality" => o.quality = true,
                "--gpu-adapter" if cfg!(windows) => {
                    o.adapter = Some(
                        args.next()
                            .filter(|name| {
                                !name.trim().is_empty()
                                    && !name.starts_with("--")
                                    && name != "help"
                                    && !name.contains(char::is_control)
                            })
                            .ok_or("请指定 D3D11 显卡名称")?,
                    );
                }
                "--new-window" => o.new_window = true,
                #[cfg(windows)]
                "--quick-reopen" => o.quick_reopen = true,
                "--software" => o.software = true,
                "--zero-copy" | "--no-zero-copy" => {
                    let enabled = arg == "--zero-copy";
                    if o.zero_copy.is_some_and(|old| old != enabled) {
                        return Err("不能同时启用和关闭零拷贝".into());
                    }
                    o.zero_copy = Some(enabled);
                }
                "--low-latency" => o.low_latency = true,
                #[cfg(windows)]
                "--lean-gpu" => {
                    o.lean_gpu = true;
                    o.low_latency = true;
                }
                "--auto-hwdec" => o.auto_hwdec = true,
                "--measure" if !o.measure_seek => o.measure = true,
                "--measure-seek" if !o.measure => {
                    o.measure = true;
                    o.measure_seek = true;
                }
                "--probe" => o.probe = true,
                "--headless" => o.headless = true,
                "--sub-codepage" => {
                    let value = args.next().ok_or("缺少字幕编码")?;
                    if !matches!(
                        value.to_ascii_lowercase().as_str(),
                        "auto"
                            | "gb18030"
                            | "gbk"
                            | "big5"
                            | "shift_jis"
                            | "windows-1252"
                            | "utf-8"
                    ) {
                        return Err("可选编码 auto / gb18030 / gbk / big5 / shift_jis / windows-1252 / utf-8".into());
                    }
                    o.sub_codepage = Some(value.to_ascii_lowercase());
                }
                "--folder" => {
                    let dir = args.next().ok_or("缺少文件夹路径")?;
                    let mut files = folder::scan(std::path::Path::new(&dir))?.into_iter();
                    let first = files.next().ok_or("文件夹中没有支持的媒体文件")?;
                    if o.file.is_none() {
                        o.file = Some(first)
                    } else {
                        o.rest.push(first)
                    }
                    o.rest.extend(files);
                }
                "--fuzzy-subs" => o.fuzzy_subs = true,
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
                _ if !arg.starts_with("--") => o.rest.push(arg),
                _ => return Err(format!("无法识别的参数 {arg}")),
            }
        }
        #[cfg(windows)]
        if o.quick_reopen
            && (!o.reusable()
                || o.file.as_deref().is_none_or(|f| {
                    f.is_empty() || f.contains("://") || f.starts_with(r"\\") || f.starts_with("//")
                }))
        {
            return Err("--quick-reopen 仅支持单窗口默认播放".into());
        }
        if o.software && o.auto_hwdec {
            return Err("--software 和 --auto-hwdec 不能同时使用".into());
        }
        if (o.zero_copy.is_some() || o.low_latency || o.adapter.is_some())
            && (!cfg!(windows) || o.software || o.auto_hwdec || o.headless)
        {
            return Err(
                "--gpu-adapter、--zero-copy 和 --low-latency 仅支持 Windows D3D11 播放".into(),
            );
        }
        if ((o.measure || o.probe || o.sub.is_some()) && o.file.is_none())
            || (o.headless && !o.probe)
            || (o.measure && o.probe)
            || ((o.measure || o.probe) && !o.rest.is_empty())
        {
            return Err("zPlayer [视频或音乐文件…] [--sub 字幕文件] [--speed 1.5] [--software] [--probe [--headless]]".into());
        }
        Ok(o)
    }
}

// Capture milestones only for explicit diagnostics. Never print or perform
// filesystem I/O before the first playback restart.
#[derive(Default)]
struct Startup {
    library: Duration,
    init: Duration,
    demux: Duration,
    loaded: Duration,
}

impl Startup {
    fn report(&self) {
        let ms = |t: Duration| t.as_secs_f64() * 1000.;
        println!(
            "library_ready_ms={:.2} engine_ready_ms={:.2} preloaded_ms={:.2} file_loaded_ms={:.2}",
            ms(self.library),
            ms(self.init),
            ms(self.demux),
            ms(self.loaded)
        );
    }
}

fn setup(
    geometry: Option<window::Bounds>,
    o: &Options,
    start: Instant,
    trace: &mut Startup,
    _direct: bool,
) -> Result<Mpv, String> {
    let lib = mpv::library()?;
    if o.probe {
        trace.library = start.elapsed();
    }
    let m = Mpv::new(lib)?;
    playback::configure(&m, o)?;
    #[cfg(windows)]
    if _direct {
        // Idle initialization creates a renderer. Keep this preference
        // optional for older DLLs. Explicit flags are checked by configure.
        let _ = m.option(c"d3d11va-zero-copy", c"yes");
    }
    for (k, v) in [
        (c"config", c"no"),
        (c"load-scripts", c"no"),
        // Dense key down/up pairs can queue behind a single UHD decode.
        // Bound input backlog without dropping a short reversal burst.
        (c"input-key-fifo-size", c"64"),
        (c"input-doubleclick-time", c"260"),
        (c"input-default-bindings", c"no"),
        (c"input-vo-keyboard", c"yes"),
        (c"idle", c"yes"),
        (c"keep-open", c"yes"),
        (
            c"force-window",
            if cfg!(target_os = "macos") || o.file.is_some() {
                c"no"
            } else {
                c"yes"
            },
        ),
        (c"title", c"${?filename:${filename}  ·  }zPlayer"),
        // The native frame is freely resizable. Letterbox the video inside it.
        (c"keepaspect-window", c"no"),
        (c"keepaspect", c"yes"),
        (c"autofit", window::initial_fit(o.file.is_none())),
        (c"screenshot-png-compression", c"1"),
        (c"cache", c"auto"),
        (c"hr-seek", c"absolute"),
        (c"audio-pitch-correction", c"yes"),
        (c"volume-max", c"100"),
        (c"sub-auto", if o.fuzzy_subs { c"fuzzy" } else { c"exact" }),
        (c"slang", c"zh,chi,zho,chs,sc,zh-CN,eng,en"),
        (c"osd-level", c"1"),
        (c"osd-bar", c"no"),
        (c"osd-font-size", c"26"),
        (c"osd-align-y", c"top"),
        (c"osd-margin-y", c"26"),
    ] {
        m.option(k, v)?
    }
    if let Some(b) = geometry {
        m.option_text(c"geometry", &b.size())?;
    } else if o.file.is_none() {
        m.option_text(c"geometry", &window::default_home_size())?;
    }
    // Let mpv find language-qualified siblings in a single directory walk.
    // No recursive search and no second file scan by the UI.
    m.option(
        c"sub-file-paths",
        if cfg!(windows) {
            c"Subs;Subtitles"
        } else {
            c"Subs:Subtitles:subs:subtitles"
        },
    )?;
    if let Some(value) = &o.sub_codepage {
        m.option_text(c"sub-codepage", value)?;
    }
    // libmpv handles drag-and-drop on its own I/O thread. Older versions
    // support non-recursive enumeration but lack the media type filter.
    let _ = m.option(c"directory-mode", c"ignore");
    let _ = m.option(c"directory-filter-types", c"video,audio");
    // Optional built-ins differ across mpv releases.
    for name in [
        c"osc",
        c"ytdl",
        c"load-stats-overlay",
        c"load-osd-console",
        c"load-auto-profiles",
        c"load-select",
        c"load-positioning",
        c"load-commands",
        c"load-context-menu",
    ] {
        let _ = m.option(name, c"no");
    }
    if let Ok(path) = std::env::var("ZPLAYER_LOG") {
        m.option_text(c"log-file", &path)?
    }

    if o.headless {
        m.option(c"ao", c"null")?;
    } else if cfg!(target_os = "linux") {
        // Avoid probing JACK and SDL for several seconds on hosts without sound.
        m.option(c"ao", c"pipewire,pulse,alsa")?;
    } else if cfg!(windows) {
        // A missing default family can disable the entire ASS overlay in Wine.
        let font = ui::font();
        m.option_text(c"osd-font", font)?;
        m.option_text(c"sub-font", font.trim_end_matches(" UI"))?;
    }
    if o.measure_seek {
        m.option(c"pause", c"yes")?;
    }
    if o.measure {
        m.option(c"ao", c"null")?;
    }
    if let Some(speed) = o.speed {
        m.option_text(c"speed", &speed.to_string())?
    }
    // Keep the title bar draggable and reserve video mouse events for scrubbing.
    let _ = m.option(c"window-dragging", c"no");
    let _ = m.option(c"drag-and-drop", c"replace");
    m.initialize()?;
    #[cfg(target_os = "macos")]
    if !o.headless {
        m.attach_window()?;
        if o.file.is_none() {
            m.cmd(&["set", "force-window", "yes"])?;
        }
    }
    if o.probe {
        trace.init = start.elapsed();
    }
    m.before_decode()?;
    if !o.probe && !o.measure {
        m.before_unload()?;
    }
    // Demux in parallel with input setup and preference loading. The preloaded
    // hook holds the decoder until file-local options have been applied.
    if let Some(path) = &o.file {
        m.loadfile(path, false)?;
        // Keep a successor for auto-advance even if the first file fails.
        if let Some(next) = o.rest.first() {
            m.loadfile(next, true)?;
        }
    }
    if !o.probe && o.file.is_none() {
        bind_input(&m)?;
    }
    Ok(m)
}

fn bind_input(m: &Mpv) -> Result<(), String> {
    m.bind_keys()?;
    m.watch_controls()
}

fn toast(m: &Mpv, s: &str) {
    let _ = m.cmd(&["show-text", s, "1450"]);
}
impl Ui {
    fn auto_folder(&mut self, m: &Mpv) {
        if self.siblings.is_none() && m.read_number(c"playlist-count") == 1. {
            self.siblings = folder::Pending::start(m.get(c"path"));
            self.auto_scan = self.siblings.is_some();
        }
    }
    fn notice(&self, m: &Mpv, text: &str) {
        if self.prefs.feedback != 0 {
            let _ = m.cmd(&[
                "show-text",
                text,
                if self.prefs.feedback == 1 {
                    "780"
                } else {
                    "1200"
                },
            ]);
        }
    }
    fn leave_mini(&mut self, m: &Mpv) -> Result<(), String> {
        if let Some(saved) = &self.mini {
            saved.restore(m)?;
            self.borderless = !saved.framed;
            self.mini = None;
        }
        Ok(())
    }
    fn save(&self, m: &Mpv) -> bool {
        if self.prefs.save().is_err() {
            toast(m, self.prefs.lang.tr("无法保存设置，仅本次生效"));
            return false;
        }
        true
    }
    fn action(&mut self, m: &Mpv, action: Action<'_>) -> Result<(), String> {
        let menu = self.menu;
        self.menu = Menu::Closed;
        if self.list.open
            && matches!(
                action,
                Action::Key(
                    "home" | "settings" | "help" | "open" | "speed" | "info" | "about" | "notes"
                )
            )
        {
            self.list.show(m, false);
        }
        if matches!(
            action,
            Action::Key("home" | "settings" | "help" | "playlist" | "close-media")
        ) {
            self.close_about();
        }
        match action {
            Action::PickSubtitle(index) if menu == Menu::Online => {
                self.menu = Menu::Online;
                if let Some(session) = &mut self.online {
                    session.pick(index, m.read_number(c"duration"));
                }
            }
            Action::PickSubtitle(_) => (),
            Action::Font(px) => {
                self.picker_focus = None;
                self.setting_focus = Some("font-size");
                self.prefs.font_size = settings::FontSize::from_px(px);
                self.sync_osd_text(m);
                self.save(m);
            }
            Action::Language(lang) => {
                self.picker_focus = None;
                self.setting_focus = Some("language");
                self.prefs.set_language(lang);
                self.sync_osd_text(m);
                self.save(m);
            }
            Action::Item(index, op) => self.list.edit(m, index, op)?,
            Action::DefaultSpeed(speed) => {
                m.cmd(&["set", "speed", &speed.to_string()])?;
                self.prefs.default_speed = Some(speed);
                if self.save(m) {
                    toast(m, &format!("{}  {speed}×", self.prefs.lang.tr("默认倍速")));
                }
            }
            Action::Speed(speed) => {
                m.cmd(&["set", "speed", &speed.to_string()])?;
                self.notice(m, &format!("{speed}×"));
            }
            Action::Track(prop, id) => {
                if prop == "sid" && id == 0 {
                    // Hide the selected language, so V can restore that very track.
                    m.cmd(&["set", "sub-visibility", "no"])?;
                    sync_second(m)?;
                } else {
                    if prop == "sid" {
                        clear_second(m)?;
                    }
                    m.cmd(&["set", prop, &id.to_string()])?;
                    if prop == "sid" {
                        m.cmd(&["set", "sub-visibility", "yes"])?;
                    }
                }
                if self.prefs.behavior.tracks {
                    tracks::store(m, prop == "sid", id);
                }
            }
            Action::Seek(percent) => {
                let replay = m.controls.ended;
                let duration = m.controls.duration;
                if duration.is_finite() && duration > 0. {
                    self.seeks.release(m, duration * percent / 100.)?;
                } else {
                    m.cmd(&["seek", &percent.to_string(), "absolute-percent+exact"])?;
                }
                if replay {
                    m.cmd(&["set", "pause", "no"])?
                }
            }
            Action::Key(key) => match key {
                #[cfg(windows)]
                "defaults" => self.ask(ui::Prompt::Types),
                "open" | "addsub" | "append" => {
                    let sub = key == "addsub";
                    if sub && self.idle {
                        return Ok(());
                    }
                    #[cfg(windows)]
                    self.updater.countdown(Instant::now(), false);
                    let files = platform::pick(
                        if sub {
                            platform::Dialog::Subtitle
                        } else {
                            platform::Dialog::Videos
                        },
                        self.prefs.lang,
                    )?;
                    if let Some(first) = files.first() {
                        if sub {
                            add_sub(m, first)?;
                        } else {
                            let append = key == "append"
                                && (!self.idle || m.read_number(c"playlist-count") > 0.);
                            playlist::load(m, &files, append)?;
                            if key == "append" {
                                self.list.show(m, true);
                                self.help = false;
                                self.settings = false;
                                self.visible = false;
                            }
                        }
                    }
                }
                "clear-playlist" => {
                    self.prefs.clear_playlist = !self.prefs.clear_playlist;
                    if self.save(m) {
                        let message = if self.prefs.clear_playlist {
                            if playlist::clear_session().is_err() {
                                "无法清除上次列表"
                            } else {
                                "退出时清空列表"
                            }
                        } else {
                            "退出时保存本地文件路径，下次启动恢复列表"
                        };
                        toast(m, self.prefs.lang.tr(message));
                    }
                }
                "play" if self.idle && m.read_number(c"playlist-count") > 0. => {
                    self.list
                        .edit(m, self.list.pending.unwrap_or(0), playlist::Edit::Play)?;
                }
                "page-up" | "page-down" if self.list.open => self.list.page_by(key == "page-down"),
                "siblings" if !self.idle && self.siblings.is_none() => {
                    if m.read_number(c"playlist-count") != 1. {
                        toast(m, self.prefs.lang.tr("请先单独打开一个文件"));
                    } else {
                        self.auto_scan = false;
                        self.siblings = folder::Pending::start(m.get(c"path"));
                        if self.siblings.is_none() {
                            toast(m, self.prefs.lang.tr("无法读取文件夹"));
                        }
                    }
                }
                "locate-current" => {
                    if self.list.open {
                        self.list.locate_current();
                    } else {
                        self.action(m, Action::Key("playlist"))?;
                    }
                }
                "playlist" => {
                    self.list.show(m, !self.list.open);
                    self.help = false;
                    self.settings = false;
                    self.visible = false;
                }
                "save-list" => {
                    if playlist::save(m, self.prefs.lang)? {
                        toast(m, self.prefs.lang.tr("列表已保存"));
                    }
                }
                "previous" | "next" if !self.idle => {
                    let prev = key == "previous";
                    if m.cmd(&[
                        if prev {
                            "playlist-prev"
                        } else {
                            "playlist-next"
                        },
                        "weak",
                    ])
                    .is_err()
                    {
                        toast(
                            m,
                            self.prefs.lang.tr(if prev {
                                "已经是第一项"
                            } else {
                                "已经是最后一项"
                            }),
                        );
                    } else {
                        m.cmd(&["set", "pause", "no"])?;
                    }
                }
                "shuffle" => {
                    m.cmd(&["playlist-shuffle"])?;
                    self.list.pending = None;
                    self.list.changed = true;
                }
                "others" => {
                    m.cmd(&["playlist-clear"])?;
                    self.list.pending = None;
                    self.list.changed = true;
                }
                "loop-all" => {
                    let looping = !self.list.looping;
                    if looping && self.prefs.repeat {
                        m.cmd(&["set", "loop-file", "no"])?;
                        self.prefs.repeat = false;
                        self.save(m);
                    }
                    m.cmd(&["set", "loop-playlist", if looping { "inf" } else { "no" }])?;
                    self.list.looping = looping;
                }
                "escape" if self.list.open => self.list.show(m, false),
                #[cfg(windows)]
                "gpu-settings" => self.gpu_settings = !self.gpu_settings,
                #[cfg(windows)]
                "gpu-auto" | "gpu-latency" | "gpu-lean" => {
                    self.prefs.gpu_queue = match key {
                        "gpu-lean" => 2,
                        "gpu-latency" => 1,
                        _ => 0,
                    };
                    self.save(m);
                }
                #[cfg(windows)]
                "zero-copy" => {
                    self.prefs.zero_copy = !self.prefs.zero_copy;
                    if self.save(m) {
                        toast(m, self.prefs.lang.tr("重启后生效，画面异常时请关闭零拷贝"));
                    }
                }
                #[cfg(windows)]
                "source-auto" | "source-github" | "source-gitee" => {
                    let source = settings::UpdateSource::parse(&key[7..]);
                    if self.prefs.update_source != source {
                        self.prefs.update_source = source;
                        self.updater.select_source(source, self.prefs.auto_update);
                        self.save(m);
                    }
                }
                #[cfg(windows)]
                "auto-update" => {
                    self.prefs.auto_update = !self.prefs.auto_update;
                    self.updater.arm(self.prefs.auto_update);
                    self.save(m);
                }
                #[cfg(windows)]
                "auto-restart" => {
                    self.prefs.auto_restart = !self.prefs.auto_restart;
                    if self.prefs.auto_restart {
                        self.updater.allow_restart();
                    }
                    self.save(m);
                }
                #[cfg(windows)]
                "update-later" => self.updater.defer(),
                #[cfg(windows)]
                "escape" if self.updater.seconds.is_some() => self.updater.defer(),
                #[cfg(windows)]
                "update" => {
                    if self.updater.ready() {
                        // An explicit restart on the home screen needs no second
                        // confirmation. Preserve the warning for active playback.
                        if self.idle && m.yes(c"idle-active") {
                            if let Err(reason) = self.start_install() {
                                self.ask(ui::Prompt::Error(reason));
                            }
                        } else {
                            self.ask(ui::Prompt::Install);
                        }
                    } else {
                        self.updater.check();
                        // F5 in Settings needs a visible progress indicator.
                        if self.settings {
                            self.open_about();
                        } else if !self.about_open() && !self.idle {
                            let note = match self.updater.phase {
                                update::Phase::Failed => "更新失败",
                                update::Phase::Download(_) => "下载中",
                                update::Phase::Verifying => "校验中",
                                _ => "检查中",
                            };
                            toast(m, self.prefs.lang.tr(note));
                        }
                    }
                }
                "about" if self.about_open() => self.back_from_about(),
                "about" => self.open_about(),
                "notes" => self.open_notes(),
                "about-back" | "escape" if self.about_open() => self.back_from_about(),
                "project" | "star" | "issues" | "releases" | "previous-release"
                    if self.about_open() && !crate::platform::project_page(key) =>
                {
                    toast(m, self.prefs.lang.tr("无法打开浏览器"));
                }
                "edit-skin" => {
                    if self.edit_skin().is_err() {
                        toast(m, self.prefs.lang.tr("无法打开配色文件夹"));
                    }
                }
                "reload-skin" => {
                    let message = if self.reload_skin().is_ok() {
                        "配色已刷新"
                    } else {
                        "无法读取配色文件"
                    };
                    toast(m, self.prefs.lang.tr(message));
                }
                "jump-settings" => {
                    self.action(m, Action::Key("settings"))?;
                    self.setting_focus = Some(match self.prefs.jump {
                        3 => "s3",
                        10 => "s10",
                        30 => "s30",
                        _ => "s5",
                    });
                }
                "more-settings" | "behavior-settings" if self.settings => self.navigate(key),
                "extra-back" | "escape" if self.picking.is_some() && self.binding_editor() => {
                    self.navigate("extra-back")
                }
                "extra-back" | "escape" if self.settings && !self.extra.is_empty() => {
                    self.navigate("extra-back")
                }
                k if self.binding_editor() && self.pick_input(m, k) => (),
                k if (self.settings || self.binding_editor()) && self.extra_action(k) => {
                    if k == "max-volume" {
                        let cap = self.prefs.max_volume;
                        m.cmd(&["set", "volume-max", &cap.to_string()])?;
                        if m.controls.volume > cap as f64 {
                            m.cmd(&["set", "volume", &cap.to_string()])?;
                        }
                    }
                    if k == "folder_auto" && self.prefs.behavior.folder && !self.idle {
                        self.auto_folder(m);
                    }
                    if k == "window-mode" {
                        window::policy(m, self.prefs.window_mode);
                    }
                    self.save(m);
                }
                "settings" => {
                    self.extra = "";
                    self.picking = None;
                    #[cfg(windows)]
                    {
                        self.gpu_settings = false;
                    }
                    self.settings = !self.settings;
                    self.help = false;
                    self.visible = false;
                }
                "keys-basic" | "keys-more" | "keys-app" | "key-settings" | "mouse-settings"
                    if self.help =>
                {
                    self.shortcut_tab(match key {
                        "keys-basic" => 0,
                        "keys-more" => 1,
                        "keys-app" => 2,
                        "key-settings" => 3,
                        _ => 4,
                    });
                }
                "help" => {
                    self.shortcut_tab(0);
                    self.help = !self.help;
                    self.settings = false;
                    self.visible = false;
                }
                "home" => {
                    self.help = false;
                    self.settings = false;
                }
                "keyboard-toolbar" => {
                    self.prefs.keyboard_toolbar = !self.prefs.keyboard_toolbar;
                    self.visible = false;
                    if self.save(m) && !self.settings && !self.help {
                        toast(
                            m,
                            self.prefs.lang.tr(if self.prefs.keyboard_toolbar {
                                "键盘操作时显示工具栏"
                            } else {
                                "键盘操作时隐藏工具栏"
                            }),
                        );
                    }
                }
                "view-mode" if self.idle => {
                    self.prefs.full_view = !self.prefs.full_view;
                    self.save(m);
                }
                "language" => {
                    self.picker_focus = Some(self.language_index());
                    self.setting_focus = None;
                }
                "font-size" => {
                    self.picker_focus =
                        Some((self.prefs.font_size.px() - settings::FontSize::MIN).into());
                    self.setting_focus = Some("font-size");
                }
                "compact" | "comfortable" | "light" | "dark" | "s3" | "s5" | "s10" | "s30"
                | "repeat" | "resume" | "remember-volume" => {
                    match key {
                        "compact" | "comfortable" => self.prefs.compact = key == "compact",
                        "light" | "dark" => {
                            self.prefs.light = key == "light";
                            #[cfg(windows)]
                            platform::instance::title_theme(self.prefs.light);
                        }
                        "resume" => {
                            self.prefs.resume = !self.prefs.resume;
                            if let Some(s) = &mut self.online {
                                s.remember_groups = self.prefs.resume;
                            }
                        }
                        "repeat" => {
                            let repeat = !self.prefs.repeat;
                            if repeat && self.list.looping {
                                m.cmd(&["set", "loop-playlist", "no"])?;
                                self.list.looping = false;
                            }
                            m.cmd(&["set", "loop-file", if repeat { "inf" } else { "no" }])?;
                            self.prefs.repeat = repeat;
                        }
                        "remember-volume" => {
                            self.prefs.remember_volume = !self.prefs.remember_volume;
                            self.prefs.volume = if self.prefs.remember_volume {
                                m.controls
                                    .volume
                                    .round()
                                    .clamp(0., self.prefs.max_volume as f64)
                                    as u8
                            } else {
                                100
                            };
                        }
                        _ => self.prefs.jump = key[1..].parse().unwrap_or(5),
                    }
                    self.save(m);
                }
                #[cfg(windows)]
                "escape" if self.settings && self.gpu_settings => self.gpu_settings = false,
                "escape" if self.settings => self.settings = false,
                "escape" if self.help => self.help = false,
                "escape" if self.info && menu == Menu::Closed => self.info = false,

                #[cfg(windows)]
                "next-screen" => {
                    if m.yes(c"fullscreen") || m.yes(c"window-maximized") {
                        toast(m, self.prefs.lang.tr("请先恢复窗口大小"));
                    } else if !window::desktop::next() {
                        toast(m, self.prefs.lang.tr("没有可切换的显示器"));
                    }
                }
                "pin" => m.cmd(&["cycle", "ontop"])?,
                "mini" if self.mini.is_some() => self.leave_mini(m)?,
                "mini" if self.idle || self.song.is_some() => {
                    toast(m, self.prefs.lang.tr("迷你模式需要视频"))
                }
                "mini" if m.yes(c"fullscreen") || m.yes(c"window-maximized") => {
                    toast(m, self.prefs.lang.tr("请先恢复窗口大小"))
                }
                "mini" => {
                    self.mini = Some(window::Mini::enter(m)?);
                    self.borderless = true;
                    self.visible = false;
                }
                "border" if self.mini.is_some() => self.leave_mini(m)?,
                "border" => {
                    let framed = m.yes(c"border");
                    m.cmd(&["set", "border", if framed { "no" } else { "yes" }])?;
                    self.borderless = framed;
                }
                "escape" if self.mini.is_some() && menu == Menu::Closed => self.leave_mini(m)?,
                "escape" if menu == Menu::Closed => m.cmd(&["set", "fullscreen", "no"])?,
                "full" => {
                    self.leave_mini(m)?;
                    m.cmd(&["cycle", "fullscreen"])?;
                }
                _ if self.idle => (),
                "close-media" => {
                    self.leave_mini(m)?;
                    let selected = playlist::position(m);
                    // Unlike pause, stop tears down the decoder and its surfaces.
                    // Keep the window, queue and selection. The unload hook saves time.
                    m.cmd(&["stop", "keep-playlist"])?;
                    self.list.pending = selected;
                    self.list.show(m, false);
                    self.siblings = None;
                    self.song = None;
                    self.settings = false;
                    self.help = false;
                    self.info = false;
                    self.visible = false;
                    self.idle = true;
                    window::return_home(m);
                }
                "play" => {
                    if m.yes(c"eof-reached") {
                        m.cmd(&["seek", "0", "absolute"])?;
                        m.cmd(&["set", "pause", "no"])?;
                    } else {
                        m.cmd(&["cycle", "pause"])?
                    }
                    if self.prefs.feedback == 2 {
                        self.notice(
                            m,
                            self.prefs.lang.tr(if m.yes(c"pause") {
                                "已暂停"
                            } else {
                                "正在播放"
                            }),
                        );
                    }
                }
                "online" | "online-retry" | "online-title"
                    if !self.idle
                        && !self.page_open()
                        && (key == "online" || menu == Menu::Online) =>
                {
                    self.visible = true;
                    self.menu = Menu::Online;
                    let session = self.online.get_or_insert_with(Default::default);
                    session.remember_groups = self.prefs.resume;
                    if key == "online" && !session.rows.is_empty() && !session.busy() {
                        session.message = None;
                        session.more = false;
                    } else {
                        let source = if key == "online-title" && !session.query.is_empty() {
                            online::SearchMode::Title
                        } else {
                            online::SearchMode::Fingerprint
                        };
                        session.search(
                            m.get(c"path"),
                            source,
                            self.prefs.lang.code(),
                            &m.display_tag(c"metadata/by-key/title"),
                            &m.display_tag(c"metadata/by-key/date"),
                        );
                    }
                }
                "online-more" if menu == Menu::Online && self.misses.offer_more() => {
                    self.menu = Menu::Online;
                    if let Some(session) = &mut self.online
                        && !session.busy()
                    {
                        session.more = true;
                    }
                }
                "online-web" | "online-other" if menu == Menu::Online => {
                    self.menu = Menu::Online;
                    if let Some(session) = &self.online
                        && !session.busy()
                        && (key == "online-web" || session.more)
                        && let Some(url) = session.web_search(key == "online-other")
                        && !platform::open_page(&url)
                    {
                        toast(m, self.prefs.lang.tr("无法打开浏览器"));
                    }
                }
                "escape" | "online-back" if menu == Menu::Online => {
                    self.visible = true;
                    self.menu = Menu::Subs;
                    if let Some(session) = &mut self.online {
                        if session.more || session.message.is_some() && !session.rows.is_empty() {
                            session.dismiss();
                            self.menu = Menu::Online;
                        } else if session.busy() {
                            session.back();
                        }
                    }
                }
                "online-next" | "online-prev" if menu == Menu::Online => {
                    self.menu = Menu::Online;
                    if let Some(session) = &mut self.online {
                        session.page = if key == "online-next" {
                            session.page + 1
                        } else {
                            session.page.saturating_sub(1)
                        };
                    }
                }
                "context" if !self.idle && !self.page_open() => {
                    self.pointer(m);
                    self.anchor = self.mouse;
                    self.menu = Menu::Context;
                    self.visible = true;
                }
                "capture-menu" => self.menu = Menu::Capture,
                "capture-format" => {
                    self.prefs.jpeg = !self.prefs.jpeg;
                    self.save(m);
                    self.menu = Menu::Capture;
                }
                "capture-choose" => {
                    if let Some(dir) = capture::choose() {
                        self.prefs.screenshot_dir = Some(dir);
                        self.save(m);
                    }
                }
                "capture-folder" => {
                    if capture::folder(&self.prefs)
                        .and_then(|p| {
                            std::fs::create_dir_all(&p)?;
                            ui::skin::reveal(p)
                        })
                        .is_err()
                    {
                        toast(m, self.prefs.lang.tr("无法读取文件夹"));
                    }
                }
                "snapshot" | "snapshot-sub" | "copy-frame" => {
                    if self.capture.is_some() || self.copying.is_some() {
                        toast(m, self.prefs.lang.tr("正在截图"))
                    } else {
                        match capture::start(
                            m,
                            key == "snapshot-sub",
                            key == "copy-frame",
                            &self.prefs,
                        ) {
                            Ok(job) => self.capture = Some(job),
                            Err(_) => toast(m, self.prefs.lang.tr("截图失败")),
                        }
                    }
                }
                "default-speed" => self.menu = Menu::DefaultSpeed,
                "clear-speed" => {
                    self.prefs.default_speed = None;
                    self.save(m);
                    self.menu = Menu::Speed;
                }
                "escape" if menu == Menu::DefaultSpeed => self.menu = Menu::Speed,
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
                        ui::step(m.read_number(c"speed"), key == "faster")
                    };
                    self.action(m, Action::Speed(speed))?;
                }
                "time-mode" => self.remaining = !self.remaining,
                "mute" => {
                    m.cmd(&["cycle", "mute"])?;
                    self.volume_notice(m);
                }
                "louder" | "quieter" => {
                    self.change_volume(m, if key == "louder" { 5 } else { -5 })?;
                }
                "back" | "forward" => {
                    let step = i32::from(self.prefs.jump);
                    self.seeks
                        .step(m, if key == "forward" { step } else { -step })?;
                    if self.prefs.feedback == 2
                        && let Some(t) =
                            self.seeks.exit_target(Instant::now(), || m.yes(c"seeking"))
                    {
                        self.notice(m, &ui::clock(t));
                    }
                }
                "restart" if m.yes(c"seekable") => self.action(m, Action::Seek(0.))?,
                "frame-prev" | "frame-next" if m.read_number(c"width") > 0. => {
                    if key == "frame-next" {
                        m.cmd(&["frame-step"])?;
                    } else if m.yes(c"seekable") {
                        m.cmd(&["frame-back-step"])?;
                    }
                }
                "second-sub" => {
                    let main = m.read_number(c"sid") as i32;
                    let active = m.read_number(c"secondary-sid") as i32;
                    let tracks = m.track_labels("sub", 256);
                    let mut choices = tracks.iter().filter(|(id, _)| *id != main);
                    if main <= 0 || choices.clone().next().is_none() {
                        toast(m, self.prefs.lang.tr("需要两条字幕"));
                    } else {
                        if active > 0 {
                            choices.find(|(id, _)| *id == active);
                        }
                        if let Some((id, name)) = choices.next() {
                            m.cmd(&["set", "file-local-options/secondary-sid", &id.to_string()])?;
                            m.cmd(&["set", "sub-visibility", "yes"])?;
                            sync_second(m)?;
                            toast(
                                m,
                                &format!(
                                    "{}  {id}  {}",
                                    self.prefs.lang.tr("第二字幕"),
                                    ui::plain(name)
                                ),
                            );
                        } else {
                            clear_second(m)?;
                            toast(m, self.prefs.lang.tr("第二字幕已关闭"));
                        }
                    }
                }
                "sub-box" => {
                    let on = !subtitle_box(m);
                    set_box(m, on)?;
                    toast(
                        m,
                        self.prefs.lang.tr(if on {
                            "字幕底色已开启"
                        } else {
                            "字幕底色已关闭"
                        }),
                    );
                }
                "toggle-sub" => {
                    // Cycling can leave sid=no. Merely toggling visibility
                    // then has no effect on the picture.
                    if m.read_number(c"sid") > 0. {
                        m.cmd(&["cycle", "sub-visibility"])?;
                    } else {
                        m.cmd(&["cycle", "sid"])?;
                        if m.read_number(c"sid") > 0. {
                            m.cmd(&["set", "sub-visibility", "yes"])?;
                        } else {
                            toast(m, self.prefs.lang.tr("没有字幕"));
                        }
                    }
                    sync_second(m)?;
                    if self.prefs.behavior.tracks {
                        tracks::store(
                            m,
                            true,
                            if m.yes(c"sub-visibility") {
                                m.selected_track_id(true)
                            } else {
                                0
                            },
                        );
                    }
                }
                "nextsub" | "nextaudio" | "prevsub" | "prevaudio" => {
                    let sub = key.ends_with("sub");
                    let (prop, kind, title, off) = if sub {
                        ("sid", "sub", "字幕", "关闭字幕")
                    } else {
                        ("aid", "audio", "音轨", "音轨已关闭")
                    };
                    let direction = if key.starts_with("prev") {
                        "down"
                    } else {
                        "up"
                    };
                    if sub {
                        clear_second(m)?;
                    }
                    m.cmd(&["cycle", prop, direction])?;
                    let id = m.selected_track_id(sub);
                    if self.prefs.behavior.tracks {
                        tracks::store(m, sub, id.max(0));
                    }
                    if id > 0 {
                        if sub {
                            m.cmd(&["set", "sub-visibility", "yes"])?;
                        }
                        let name = m.selected_label(kind, id).unwrap_or_default();
                        self.notice(
                            m,
                            &format!("{}  {id}  {}", self.prefs.lang.tr(title), ui::plain(&name)),
                        );
                    } else {
                        let status = if m.track_labels(kind, 1).is_empty() {
                            if sub { "没有字幕" } else { "没有音轨" }
                        } else {
                            off
                        };
                        toast(m, self.prefs.lang.tr(status));
                    }
                }
                "second-earlier" | "second-later" => {
                    if m.text_is(c"secondary-sub-delay", b"") {
                        toast(m, self.prefs.lang.tr("独立偏移需要 mpv 0.38+"));
                    } else if m.read_number(c"secondary-sid") > 0. {
                        let step = if key == "second-later" { 1. } else { -1. };
                        let seconds =
                            ((m.read_number(c"secondary-sub-delay") * 10.).round() + step) / 10.;
                        m.cmd(&[
                            "set",
                            "file-local-options/secondary-sub-delay",
                            &seconds.to_string(),
                        ])?;
                        toast(
                            m,
                            &format!("{}  {seconds:+.1} s", self.prefs.lang.tr("第二字幕")),
                        );
                    } else {
                        toast(m, self.prefs.lang.tr("第二字幕已关闭"));
                    }
                }
                "earlier" | "later" => {
                    self.audio_sync = None;
                    let delay =
                        m.read_number(c"sub-delay") + if key == "later" { 0.1 } else { -0.1 };
                    let delay = (delay * 10.).round() as i32;
                    let seconds = f64::from(delay) / 10.;
                    m.cmd(&["set", "file-local-options/sub-delay", &seconds.to_string()])?;
                    toast(
                        m,
                        &format!("{}  {seconds:+.1} s", self.prefs.lang.tr("字幕偏移")),
                    );
                }
                "sub-larger" | "sub-smaller" => {
                    let scale = subtitle_scale(m.read_number(c"sub-scale"), key == "sub-larger");
                    m.cmd(&["set", "file-local-options/sub-scale", &scale.to_string()])?;
                    toast(
                        m,
                        &format!("{}  {:.0}%", self.prefs.lang.tr("字幕大小"), scale * 100.),
                    );
                }
                "sub-reset" => {
                    self.audio_sync = None;
                    m.cmd(&["set", "file-local-options/sub-delay", "0"])?;
                    m.cmd(&["set", "file-local-options/sub-scale", "1"])?;
                    set_box(m, false)?;
                    if !m.text_is(c"secondary-sub-delay", b"") {
                        m.cmd(&["set", "file-local-options/secondary-sub-delay", "0"])?;
                    }
                    toast(m, self.prefs.lang.tr("重置字幕"));
                }
                "info" => self.info = !self.info,
                _ => (),
            },
        }
        Ok(())
    }
    fn mouse_action(&mut self, m: &Mpv, index: usize) -> Result<(), String> {
        let key = self.prefs.mouse.action(index);
        if key == "none" {
            return Ok(());
        }
        if matches!(key, "speed" | "context" | "subs") {
            self.visible = true;
        }
        self.action(m, Action::Key(key))
    }
    fn volume_notice(&self, m: &Mpv) {
        if self.prefs.feedback == 0 {
            return;
        }
        if m.yes(c"mute") {
            self.notice(m, self.prefs.lang.tr("静音"))
        } else {
            self.notice(m, &format!("{:.0}%", m.read_number(c"volume")))
        }
    }
    fn change_volume(&self, m: &Mpv, delta: i32) -> Result<(), String> {
        m.cmd(&["set", "mute", "no"])?;
        m.cmd(&["add", "volume", &delta.to_string()])?;
        self.volume_notice(m);
        Ok(())
    }
    fn show_toolbar_for(&self, key: &str) -> bool {
        if self.confirming() {
            return false;
        }
        match key {
            "leave" | "help" | "settings" | "about" | "keyboard-toolbar" => false,
            _ if self.page_open() => false,
            "press" | "move" | "click" | "double" | "speed" | "wheel-up" | "wheel-down" => true,
            _ => self.prefs.keyboard_toolbar,
        }
    }

    fn input(&mut self, m: &Mpv, key: &str) -> Result<(), String> {
        if let Some(letter) = key.strip_prefix("quick-") {
            if self.help && self.extra == "keys" {
                if let Some(i) = self.picking {
                    if self.prefs.shortcuts.assign(i, letter) {
                        self.navigate("extra-back");
                        self.save(m);
                    } else {
                        toast(m, self.prefs.lang.tr("快捷键已占用"));
                    }
                }
            } else if !self.page_open()
                && !self.confirming()
                && let Some(command) = self.prefs.shortcuts.lookup(letter)
            {
                return self.input(m, command);
            }
            return Ok(());
        }
        self.hint_input(key);
        if matches!(key, "click" | "leave" | "cancel-button" | "double") {
            let consumed = self.gesture.end(m)?;
            if key == "click" && consumed {
                return Ok(());
            }
        }
        #[cfg(windows)]
        if self.confirming() {
            return self.prompt_input(m, key);
        }
        if self.about_open()
            && matches!(
                key,
                "tab" | "prev-tab" | "enter" | "space" | "back" | "forward" | "louder" | "quieter"
            )
        {
            return self.about_input(m, key);
        }
        if self.settings && self.picker_focus.is_some() {
            return self.picker_input(m, key);
        }
        if self.scroll_input(m, key) {
            return Ok(());
        }
        if matches!(key, "tab" | "prev-tab") {
            if self.help {
                let reverse = key == "prev-tab";
                let order = self.extra_order();
                let edge = if reverse { order.first() } else { order.last() };
                if self.binding_editor()
                    && (self.picking.is_some() || self.setting_focus != edge.copied())
                {
                    self.tab_setting(reverse);
                } else {
                    self.shortcut_tab((self.key_page + if reverse { 4 } else { 1 }) % 5);
                }
            } else if self.settings {
                self.tab_setting(key == "prev-tab");
            }
            return Ok(());
        }
        if (self.settings || self.binding_editor())
            && matches!(key, "enter" | "space")
            && let Some(action) = self.setting_focus
        {
            if action == "gpu-settings" {
                self.setting_focus = None;
            }
            return self.action(m, Action::Key(action));
        }
        if !matches!(key, "move" | "leave") {
            self.setting_focus = None;
        }
        let key = match key {
            "space" => "play",
            "enter" => "full",
            _ => key,
        };
        if self.volume_drag {
            if matches!(key, "move" | "click") {
                self.pointer(m);
                self.volume_drag = key == "move";
                return self.set_slider(m);
            }
            self.volume_drag = false;
        }
        if self.dragging {
            match key {
                "move" => {
                    self.pointer(m);
                    let now = Instant::now();
                    if let Some(percent) = self.drag_preview(now) {
                        let _ = self.seeks.drag(m, percent);
                    }
                    // Even a motion suppressed by the preview throttle changes
                    // the final subpixel target.
                    self.seeks.schedule_scrub(
                        now,
                        m.controls.paused && !m.controls.ended,
                        self.seek_percent(),
                    );
                    return Ok(());
                }
                "click" => {
                    self.pointer(m);
                    self.dragging = false;
                    self.seeks.cancel_scrub();
                    return self.action(m, Action::Seek(self.seek_percent()));
                }
                "leave" => {
                    self.seeks.cancel_scrub();
                    return Ok(());
                }
                _ => self.dragging = false,
            }
        }
        if self.list.open {
            match key {
                "wheel-up" | "wheel-down" => {
                    self.list.scroll(key == "wheel-down");
                    return Ok(());
                }
                "forward" | "back" | "full" if !self.idle => self.list.show(m, false),
                _ => (),
            }
        }
        self.visible = self.show_toolbar_for(key);
        match key {
            "wheel-up" | "wheel-down" if !self.page_open() => {
                let up = key == "wheel-up";
                match self.prefs.mouse.0[7] {
                    0 => {
                        self.change_volume(m, if up { 1 } else { -1 } * self.prefs.mouse.step())?
                    }
                    1 => self.action(m, Action::Key(if up { "forward" } else { "back" }))?,
                    2 => self.action(m, Action::Key(if up { "faster" } else { "slower" }))?,
                    _ => (),
                }
            }
            "middle-button" | "right-button" | "side-back" | "side-forward"
                if !self.page_open() && !self.idle =>
            {
                self.mouse_action(
                    m,
                    match key {
                        "middle-button" => 3,
                        "right-button" => 4,
                        "side-back" => 5,
                        _ => 6,
                    },
                )?;
            }
            "press" => {
                self.dragged_window = false;
                #[cfg(windows)]
                {
                    self.pressed_before_ready = !self.updater.ready();
                }
                self.pointer(m);
                if self.hit() == Some(Action::Key("volume-slider")) {
                    self.volume_drag = true;
                    return self.set_slider(m);
                }
                if self.title_drag() && !m.yes(c"fullscreen") {
                    // Supported by the packaged Windows backend. A legacy
                    // backend can decline without breaking ordinary clicks.
                    if m.cmd(&["begin-vo-dragging"]).is_ok() {
                        self.dragged_window = true;
                        return Ok(());
                    }
                }
                if self.hit().is_none()
                    && !self.idle
                    && !self.page_open()
                    && self.menu == Menu::Closed
                {
                    self.gesture.down(self.prefs.mouse.0[2]);
                }
                if matches!(self.hit(), Some(Action::Seek(_))) && m.controls.duration > 0. {
                    self.dragging = true;
                    self.preview_at = None;
                    self.preview_percent = None;
                }
            }
            "click" if std::mem::take(&mut self.dragged_window) => (),
            "cancel-button" => self.dragged_window = false,
            "move" => self.pointer(m),
            "leave" => {
                self.visible = false;
                self.menu = Menu::Closed
            }
            "click" | "double" => {
                self.pointer(m);
                let hit = self.hit();
                #[cfg(windows)]
                if self.pressed_before_ready
                    && self.updater.ready()
                    && hit == Some(Action::Key("update"))
                {
                    return Ok(());
                }
                if key == "double" {
                    if hit.is_none()
                        && !self.page_open()
                        && self.menu == Menu::Closed
                        && !self.idle
                        && self.prefs.mouse.action(1) != "none"
                    {
                        self.gesture.double();
                        self.mouse_action(m, 1)?
                    }
                } else if let Some(action) = hit {
                    self.action(m, action)?
                } else if self.list.open {
                    self.list.show(m, false);
                } else if self.about_open() {
                    self.close_about();
                } else if self.help || self.settings {
                    self.help = false;
                    self.settings = false
                } else if self.menu != Menu::Closed {
                    self.menu = Menu::Closed
                } else if !self.idle {
                    if self.prefs.mouse.action(1) == "none" {
                        self.mouse_action(m, 0)?
                    } else {
                        self.gesture.single();
                    }
                }
            }
            _ => self.action(m, Action::Key(key))?,
        }
        Ok(())
    }
}

fn clear_second(m: &Mpv) -> Result<(), String> {
    if m.read_number(c"secondary-sid") > 0. {
        m.cmd(&["set", "file-local-options/secondary-sid", "no"])?;
    }
    Ok(())
}

fn sync_second(m: &Mpv) -> Result<(), String> {
    if m.read_number(c"secondary-sid") > 0. {
        m.cmd(&[
            "set",
            "file-local-options/secondary-sub-visibility",
            if m.yes(c"sub-visibility") {
                "yes"
            } else {
                "no"
            },
        ])?;
    }
    Ok(())
}

fn set_box(m: &Mpv, on: bool) -> Result<(), String> {
    // Older libmpv infers the box from the background alpha.
    if !m.text_is(c"sub-border-style", b"") {
        m.cmd(&[
            "set",
            "file-local-options/sub-border-style",
            if on {
                "background-box"
            } else {
                "outline-and-shadow"
            },
        ])?;
    }
    m.cmd(&[
        "set",
        "file-local-options/sub-back-color",
        if on { "#99000000" } else { "#00000000" },
    ])
}

fn subtitle_box(m: &Mpv) -> bool {
    m.get(c"sub-back-color").eq_ignore_ascii_case("#99000000")
}

fn subtitle_scale(value: f64, larger: bool) -> f64 {
    let step = if larger { 1. } else { -1. };
    ((value * 10.).round() + step).clamp(5., 30.) / 10.
}

fn add_sub(m: &Mpv, path: &str) -> Result<(), String> {
    m.cmd(&["sub-add", path, "select"])?;
    show_sub(m)
}

fn show_sub(m: &Mpv) -> Result<(), String> {
    clear_second(m)?;
    m.cmd(&["set", "sub-visibility", "yes"])
}

fn remember_window(m: &Mpv, ui: &Ui) {
    if (ui.idle || ui.prefs.window_mode == 2)
        && ui.mini.is_none()
        && !m.controls.minimized
        && !m.yes(c"fullscreen")
        && !m.yes(c"window-maximized")
    {
        window::save(m, ui.idle);
    }
}
fn save_session(m: &Mpv, ui: &Ui) {
    remember_window(m, ui);
    let prefs = &ui.prefs;
    if !prefs.clear_playlist && playlist::save_session(m, ui.list.pending).is_err() {
        platform::error(prefs.lang.tr("无法保存播放列表"));
    }
}

fn remember(m: &Mpv, ui: &mut Ui, current_video: &mut Option<u64>, loaded: bool) {
    let prefs = &mut ui.prefs;
    let file = current_video.take();
    if loaded && prefs.resume {
        let pos = if let Some(target) = ui.seeks.exit_target(Instant::now(), || m.yes(c"seeking")) {
            target
        } else if m.yes(c"eof-reached") {
            0.
        } else {
            m.time_pos()
        };
        let duration = m.read_number(c"duration");
        if duration > 0. {
            let _ = settings::remember(file, || settings::video_id(&m.get(c"path")), pos, duration);
        }
    }
    if prefs.remember_volume {
        let volume = m
            .read_number(c"volume")
            .round()
            .clamp(0., prefs.max_volume as f64) as u8;
        if volume != prefs.volume {
            prefs.volume = volume;
            let _ = prefs.save();
        }
    }
}

fn run(mut opts: Options, start: Instant) -> Result<(), String> {
    #[cfg(windows)]
    let reuse = opts.reusable();
    #[cfg(windows)]
    if reuse
        && !opts.quick_reopen
        && opts
            .file
            .as_deref()
            .is_some_and(platform::instance::forward)
    {
        return Ok(());
    }
    let interactive = !opts.probe && !opts.measure;
    let mut ui = Ui::default();
    ui.idle = opts.file.is_none();
    #[cfg(windows)]
    let wine = platform::is_wine();
    if ui.idle {
        // A window without a file creates its GPU context in initialize().
        ui.prefs = settings::Settings::load();
        #[cfg(windows)]
        opts.saved_queue(ui.prefs.gpu_queue, wine);
    }
    #[cfg(windows)]
    opts.resolve_windows(wine);
    #[cfg(windows)]
    let startup_direct = ui.idle && opts.allow_saved_direct(ui.prefs.zero_copy, wine);
    #[cfg(not(windows))]
    let startup_direct = false;
    let mut trace = Startup::default();
    let mut bounds = if ui.idle { window::home_bounds() } else { None };
    let mut m = setup(bounds, &opts, start, &mut trace, startup_direct)?;
    #[cfg(windows)]
    let inbox = if reuse {
        platform::instance::Inbox::open(&m)
    } else {
        None
    };
    if interactive {
        // With a direct open, force-window=no and the preloaded hook keep
        // the renderer unopened. Read preferences while the demuxer works,
        // then apply the user's mapper before releasing that hook.
        if !ui.idle {
            ui.prefs = settings::Settings::load();
            #[cfg(windows)]
            {
                let explicit = opts.low_latency;
                opts.saved_queue(ui.prefs.gpu_queue, wine);
                if !explicit && opts.low_latency {
                    m.cmd(&["set", "swapchain-depth", "1"])?;
                    if opts.lean_gpu {
                        m.cmd(&["set", "hwdec-extra-frames", "5"])?;
                    }
                }
            }
            #[cfg(windows)]
            if opts.allow_saved_direct(ui.prefs.zero_copy, wine) {
                // An unsupported saved option must not prevent playback.
                m.enable_direct_sampling();
            }
        }
        if !ui.idle {
            bounds = window::load(ui.prefs.window_mode);
            if let Some(b) = bounds {
                let _ = m.cmd(&["set", "geometry", &b.size()]);
            }
        }
        if ui.prefs.window_mode != 0 {
            window::policy(&m, ui.prefs.window_mode);
        }
        if cfg!(target_os = "macos")
            || ui.prefs.font_size != settings::FontSize::Normal
            || !matches!(
                ui.prefs.lang,
                settings::Language::Hans | settings::Language::English
            )
        {
            ui.sync_osd_text(&m);
        }
        #[cfg(windows)]
        ui.updater
            .select_source(ui.prefs.update_source, ui.prefs.auto_update);
        if ui.idle && !ui.prefs.clear_playlist && ui.list.restore_session(&m)? {
            ui.list.show(&m, true);
        }
        if ui.prefs.max_volume != 100 {
            m.cmd(&["set", "volume-max", &ui.prefs.max_volume.to_string()])?;
        }
        if ui.prefs.initial_volume() != 100 {
            m.cmd(&["set", "volume", &ui.prefs.initial_volume().to_string()])?;
        }
        if ui.prefs.repeat {
            m.cmd(&["set", "loop-file", "inf"])?;
        }
    }
    // Resolve the first local resume point in parallel with demuxing.
    // Redirects (including M3U) must still look up the actual playing path.
    let mut initial_resume = opts
        .file
        .as_deref()
        .filter(|_| interactive && ui.prefs.resume)
        .map(|path| {
            let data = settings::history();
            let point = settings::resume_point(path, &data);
            (path, data, point)
        });
    let mut initial_queue = std::mem::take(&mut opts.rest);
    let mut append_tail = |m: &Mpv| {
        let files = std::mem::take(&mut initial_queue);
        playlist::load(m, files.get(1..).unwrap_or_default(), true)
    };
    let mut video_pixels = 0.;
    let mut current_video = None;
    let mut loaded = false;

    let mut pending_song = false;
    let mut started: Option<Instant> = None;
    #[cfg(windows)]
    let mut play_sample = None::<platform::Sample>;
    let mut hide = Instant::now();
    let mut refresh = hide;
    let mut dirty = true;
    let mut motion = false;
    let mut frame_due = hide;
    let mut was_minimized = false;
    let mut resume_on_restore = false;
    let mut was_ended = false;
    let mut first_video = interactive && ui.prefs.behavior.mini;
    if interactive && ui.prefs.behavior.pin {
        let _ = m.cmd(&["set", "ontop", "yes"]);
    }
    let mut entering = false;
    let mut starting_file = opts.file.is_some();
    // A direct open has no window yet. Let demux and decoder initialization
    // start before the synchronous input and property registrations.
    let mut pending_input = starting_file && !opts.probe;
    #[cfg(windows)]
    let mut sample: Option<platform::Sample> = None;
    #[cfg(windows)]
    let mut needs_icon = interactive;
    #[cfg(target_os = "macos")]
    if interactive {
        macos::ready();
    }
    let deadline = start + Duration::from_secs(20);
    loop {
        let now = Instant::now();
        #[cfg(windows)]
        if interactive {
            let was_ready = ui.updater.ready();
            if let Some(notice) = ui.updater.tick(now) {
                if !was_ready && ui.updater.ready() {
                    ui.update_ready();
                }
                dirty = true;
                if !notice.is_empty()
                    && !ui.confirming()
                    && !ui.about_open()
                    && !ui.settings
                    && !ui.idle
                {
                    toast(&m, ui.prefs.lang.tr(notice));
                }
            }
            let eligible = ui.prefs.auto_restart
                && ui.updater.ready()
                && !m.controls.minimized
                && !loaded
                && !entering
                && !starting_file
                && ui.restart_home();
            dirty |= ui.updater.countdown(now, eligible);
            if ui.updater.installing {
                save_session(&m, &ui);
                remember(&m, &mut ui, &mut current_video, loaded);
                loaded = false;
                m.cmd(&["quit"])?;
                ui.updater.installing = false;
            }
        }
        if ui.audio_sync.as_ref().is_some_and(online::Job::finished)
            && let Some(job) = ui.audio_sync.take()
            && job.apply(&m)
        {
            toast(&m, ui.prefs.lang.tr("字幕已自动同步"));
            dirty = true;
        }
        if let Some(session) = &mut ui.online
            && session.poll(
                &mut ui.misses,
                || m.get(c"path"),
                |sub| {
                    let Some(path) = sub.path.to_str() else {
                        return false;
                    };
                    if m.cmd(&["sub-add", path, "select", &sub.title])
                        .and_then(|_| show_sub(&m))
                        .is_err()
                    {
                        return false;
                    }
                    ui.audio_sync = online::Job::start(&m, sub);
                    let delay = sub.delay_ms as f64 / 1000.;
                    let _ = m.cmd(&["set", "file-local-options/sub-delay", &delay.to_string()]);
                    if sub.corrected {
                        toast(&m, ui.prefs.lang.tr("字幕已自动同步"));
                    }
                    true
                },
            )
        {
            if session.source.is_none() && ui.menu == Menu::Online {
                ui.menu = Menu::Closed;
            }
            dirty = true;
        }
        if (opts.probe || opts.measure_seek) && now >= deadline {
            return Err("等待播放超时".into());
        }
        if ui.visible && !ui.dragging && !ui.volume_drag && now >= hide && ui.menu == Menu::Closed {
            ui.visible = false;
            dirty = true;
        }
        // A restore delivers a property event, so hidden windows need
        // neither pointer samples nor progress redraws. Do not defer audio,
        // input, pending seeks, file changes or update deadlines.
        let minimized = m.controls.minimized;
        if bounds.is_some()
            && m.controls.width > 0.
            && !minimized
            && let Some(b) = bounds.take()
        {
            b.place();
        }
        if minimized && !was_minimized && interactive {
            resume_on_restore = ui.prefs.behavior.min_pause
                && loaded
                && !m.yes(c"pause")
                && m.cmd(&["set", "pause", "yes"]).is_ok();
            ui.gesture.reset(&m);
            ui.dragging = false;
            ui.volume_drag = false;
            ui.discard_overlay(&m)?;
        }
        if !minimized && was_minimized && std::mem::take(&mut resume_on_restore) && loaded {
            let _ = m.cmd(&["set", "pause", "no"]);
        }
        was_minimized = minimized;
        if minimized {
            dirty = false;
            motion = false;
        }
        // mpv exposes the latest pointer position, not the position when each
        // message was queued. Sample it once per UI frame, even on a 1 kHz mouse.
        if motion && !entering && now >= frame_due {
            motion = false;
            if ui.dragging || ui.volume_drag || ui.scrolling() {
                ui.input(&m, "move")?;
                dirty = true;
            } else {
                let show = !ui.idle && ui.show_toolbar_for("move");
                dirty |= ui.hover(&m) || ui.visible != show;
                ui.visible = show;
            }
            if !dirty {
                frame_due = now + Duration::from_millis(33);
            }
        }
        if !minimized && !entering && ui.hint_deadline().is_some_and(|at| now >= at) {
            dirty = true;
        }
        // Continue processing keyboard and decoder events, but don't schedule
        // a second timer to repaint an already empty overlay.
        if dirty && !ui.needs_paint() {
            dirty = false;
        }
        let running = !entering
            && !minimized
            && ((ui.visible && !ui.dragging) || (!cfg!(windows) && ui.metrics_visible()))
            && !ui.idle
            && !m.controls.paused
            && !m.controls.ended;
        if !entering && !opts.probe && ((dirty && now >= frame_due) || (running && now >= refresh))
        {
            refresh = now + ui.draw(&mut m)?;
            dirty = ui.home_animating;
            frame_due = now + Duration::from_millis(if ui.dragging { 16 } else { 33 });
        }
        // No fixed frame loop. Hidden, paused and idle windows block in mpv.
        let mut wake = if opts.probe || opts.measure_seek {
            Some(deadline)
        } else if running {
            Some(refresh)
        } else {
            None
        };
        if !minimized
            && !entering
            && let Some(at) = ui.hint_deadline()
        {
            // Respect the existing repaint cap if the deadline just elapsed.
            let at = at.max(frame_due);
            wake = Some(wake.unwrap_or(at).min(at));
        }
        if let Some(at) = ui.gesture.deadline() {
            wake = Some(wake.unwrap_or(at).min(at));
        }
        if let Some(task) = ui.copying.take() {
            if task.is_finished() {
                if task.join().unwrap_or(false) {
                    ui.notice(&m, ui.prefs.lang.tr("已复制截图"))
                } else {
                    toast(&m, ui.prefs.lang.tr("复制失败"))
                }
            } else {
                ui.copying = Some(task);
                let at = now + Duration::from_millis(50);
                wake = Some(wake.unwrap_or(at).min(at));
            }
        }
        if let Some(at) = ui.seeks.due {
            wake = Some(wake.unwrap_or(at).min(at));
        }
        if !ui.dragging || !m.controls.paused || m.controls.ended || minimized || entering {
            ui.seeks.cancel_scrub();
        } else if !motion && let Some(at) = ui.seeks.scrub_deadline() {
            wake = Some(wake.unwrap_or(at).min(at));
        }
        if !entering && (dirty || motion) && !opts.probe {
            wake = Some(wake.unwrap_or(frame_due).min(frame_due))
        }
        if ui.visible && !ui.dragging && !ui.volume_drag && ui.menu == Menu::Closed {
            wake = Some(wake.unwrap_or(hide).min(hide))
        }
        #[cfg(windows)]
        if !minimized && ui.metrics_visible() {
            if sample.is_none() {
                sample = platform::Sample::start();
            }
            if let Some(prev) = &sample {
                let done = prev.at + Duration::from_secs(1);
                if now >= done {
                    ui.resources = prev.report();
                    ui.invalidate_metrics();
                    sample = platform::Sample::start();
                    dirty = true;
                    continue;
                }
                wake = Some(wake.unwrap_or(done).min(done));
            }
        } else {
            sample = None;
            ui.resources = None;
        }
        #[cfg(windows)]
        if let Some(at) = ui.updater.deadline() {
            wake = Some(wake.unwrap_or(at).min(at));
        }
        if let Some(scan) = ui.siblings.take() {
            match scan.step(&m) {
                Ok(Some(next)) => {
                    let at = now + Duration::from_millis(16);
                    wake = Some(wake.unwrap_or(at).min(at));
                    ui.siblings = Some(next);
                }
                Ok(None) if ui.auto_scan => ui.auto_scan = false,
                Err(_) if ui.auto_scan => ui.auto_scan = false,
                Ok(None) => {
                    ui.list.show(&m, true);
                    dirty = true;
                    continue;
                }
                Err(reason) => toast(&m, ui.prefs.lang.tr(reason)),
            }
        }
        if ui.audio_sync.is_some() || ui.online.as_ref().is_some_and(|session| session.busy()) {
            let at = Instant::now() + Duration::from_millis(80);
            wake = Some(wake.unwrap_or(at).min(at));
        }
        let timeout = wake
            .map(|t| t.saturating_duration_since(Instant::now()).as_secs_f64())
            .unwrap_or(-1.);
        #[cfg(windows)]
        let event = if let Some(inbox) = &inbox {
            inbox.wait(&mut m, timeout)
        } else {
            m.wait(timeout)
        };
        #[cfg(not(windows))]
        let event = m.wait(timeout);
        // If opening fails or an early input changes the queue, preserve the
        // original argument order before processing it.
        if matches!(event, Event::Failed(_) | Event::Action(..)) {
            append_tail(&m)?;
        }
        match event {
            #[cfg(windows)]
            Event::Open(path) => {
                if std::path::Path::new(&path).is_file() {
                    // The unload hook saves any in-flight seek before resetting it.
                    if let Err(e) = playlist::load(&m, std::slice::from_ref(&path), false) {
                        toast(&m, &e)
                    }
                } else {
                    toast(&m, ui.prefs.lang.tr("无法打开文件"))
                }
            }
            Event::Shutdown if opts.probe || opts.measure => return Err("播放已中止".into()),
            Event::Shutdown => return Ok(()),
            Event::Captured(ok) => {
                if let Some(job) = ui.capture.take() {
                    match job.finish(ok) {
                        Ok(Some(task)) => ui.copying = Some(task),
                        Ok(None) => ui.notice(&m, ui.prefs.lang.tr("截图已保存")),
                        Err(_) => toast(&m, ui.prefs.lang.tr("截图失败")),
                    }
                }
            }
            Event::DecoderChange(software) => {
                ui.invalidate_metrics();
                // The initial restart handles negotiation. On subsequent
                // changes retain the exact seek target and pending release.
                if loaded && !entering {
                    ui.seeks.configure(video_pixels, || software);
                    dirty |= ui.info;
                }
            }
            Event::QueueChange => {
                if let Some(song) = &mut ui.song {
                    let multiple = m.read_number(c"playlist-count") > 1.;
                    dirty |= song.multiple != multiple;
                    song.multiple = multiple;
                }
                if ui.list.open {
                    ui.list.changed = true;
                    dirty = true;
                }
            }
            Event::Start => {
                resume_on_restore = false;
                ui.gesture.reset(&m);
                ui.audio_sync = None;
                ui.online = None;
                ui.invalidate_metrics();
                ui.siblings = None;
                #[cfg(windows)]
                {
                    needs_icon = interactive;
                }
                ui.seeks = Default::default();
                motion = false;
                pending_song = false;
                ui.song = None;
                ui.list.pending = None;
                ui.list.changed = true;
                entering = true;
                ui.dragging = false;
                ui.volume_drag = false;
                ui.visible = false;
                if ui.idle && interactive {
                    remember_window(&m, &ui);
                    bounds = None;
                    window::leave_home(&m, ui.prefs.window_mode);
                }
                ui.idle = false;
                ui.hint_input("leave");
                ui.close_about();
                ui.menu = Menu::Closed;
                ui.failure = false;
                ui.help = false;
                ui.picker_focus = None;
                ui.settings = false;
                dirty = true
            }
            Event::Unload(id) => {
                ui.audio_sync = None;
                ui.online = None;
                // A drop or native close may unload the file while the
                // decoder is still presenting a temporary preview frame.
                remember(&m, &mut ui, &mut current_video, loaded);
                ui.seeks = Default::default();
                loaded = false;
                m.resume(id)?;
            }
            Event::Preloaded(id) => {
                if opts.probe {
                    trace.demux = start.elapsed();
                }
                if interactive && ui.prefs.resume {
                    let (id, position) = match initial_resume.take() {
                        Some((_, data, _)) if data.is_empty() => (None, None),
                        Some((input, data, point)) => {
                            let path = m.get(c"path");
                            if path == *input {
                                point
                            } else {
                                settings::resume_point(&path, &data)
                            }
                        }
                        None => {
                            let data = settings::history();
                            if data.is_empty() {
                                (None, None)
                            } else {
                                settings::resume_point(&m.get(c"path"), &data)
                            }
                        }
                    };
                    current_video = id;
                    if let Some(pos) = position {
                        let _ = m.cmd(&["set", "file-local-options/start", &pos.to_string()]);
                    }
                }
                let video = tracks::startup(
                    &m,
                    interactive && ui.prefs.behavior.tracks,
                    opts.sub.is_some(),
                    current_video,
                );
                video_pixels =
                    playback::tune_decoder(&m, &opts, pending_input, ui.prefs.default_speed, video);
                m.resume(id)?;
                if std::mem::take(&mut pending_input) {
                    bind_input(&m)?;
                }
            }
            Event::Loaded => {
                #[cfg(target_os = "macos")]
                if interactive {
                    macos::window(&["set", "title", &m.get(c"filename")]);
                }
                if opts.probe {
                    trace.loaded = start.elapsed();
                }
                loaded = true;
                if let Some(sub) = opts.sub.take()
                    && let Err(e) = add_sub(&m, &sub)
                {
                    if opts.probe {
                        return Err(e);
                    }
                    toast(&m, ui.prefs.lang.tr("无法载入字幕"));
                }
                if !opts.probe && m.text_is(c"vid", b"no") {
                    m.cmd(&["set", "force-window", "yes"])?;
                    pending_song = interactive;
                }
            }
            Event::Restart if opts.probe => {
                let elapsed = start.elapsed().as_secs_f64() * 1000.;
                trace.report();
                if m.read_number(c"width") == 0. {
                    return Err("未检测到视频轨".into());
                }
                println!(
                    "restart_ms={elapsed:.2} vo={} hwdec={} video={}x{} speed={} sid={} audio={}",
                    m.get(c"current-vo"),
                    m.get(c"hwdec-current"),
                    m.get(c"width"),
                    m.get(c"height"),
                    m.get(c"speed"),
                    m.get(c"sid"),
                    m.get(c"audio-codec-name")
                );
                return Ok(());
            }
            event @ (Event::Change | Event::VideoChange | Event::Restart) => {
                if !m.controls.paused || m.controls.ended || matches!(event, Event::VideoChange) {
                    ui.seeks.forget_landing();
                    ui.seeks.cancel_scrub();
                }
                if matches!(event, Event::VideoChange | Event::Restart) {
                    ui.invalidate_metrics();
                }
                #[cfg(windows)]
                if needs_icon && m.controls.width > 0. && m.controls.height > 0. {
                    needs_icon = !platform::instance::apply_icon(ui.prefs.light);
                }
                if matches!(event, Event::Restart) {
                    ui.seeks
                        .restart_if_ready(|| m.yes(c"seeking"), || m.time_pos());
                    if ui.dragging
                        && let Some(deadline) = ui.preview_at
                    {
                        ui.preview_at = Some(ui.seeks.drag_after_restart(Instant::now(), deadline));
                    }
                }
                let ended = m.controls.ended;
                if ended
                    && !was_ended
                    && interactive
                    && loaded
                    && !entering
                    && ui.prefs.behavior.end_home
                    && !ui.prefs.repeat
                    && !ui.list.looping
                    && m.yes(c"eof-reached")
                    && m.read_number(c"playlist-pos") + 1. >= m.read_number(c"playlist-count")
                {
                    let _ = ui.action(&m, Action::Key("close-media"));
                }
                was_ended = ended;
                if opts.measure && !entering && started.is_some() && m.controls.ended {
                    let played = started.unwrap_or(now).elapsed().as_secs_f64();
                    #[cfg(windows)]
                    if let Some((one_core, cpus)) =
                        play_sample.as_ref().and_then(platform::Sample::usage)
                    {
                        let normalized = one_core / cpus as f64;
                        print!(
                            "play_cpu_one_core_pct={one_core:.2} play_cpu_pct={normalized:.2} logical_cpus={cpus} "
                        );
                    }
                    let decoder = m.get(c"hwdec-current");
                    #[cfg(windows)]
                    playback::sample_path(&m, &decoder, "surface_end", "texture_end");
                    println!(
                        "play_s={played:.3} duration={} vo_drop={} decoder_drop={} frames={} hwdec_end={}",
                        m.get(c"duration"),
                        m.get(c"frame-drop-count"),
                        m.get(c"decoder-frame-drop-count"),
                        m.get(c"estimated-frame-count"),
                        decoder
                    );
                    #[cfg(windows)]
                    if let Some((cpu, peak)) = platform::Sample::totals() {
                        println!("cpu_s={cpu:.3} peak_working_set_mib={peak:.1}");
                    }
                    return Ok(());
                }
                if entering && matches!(event, Event::Restart) {
                    // Audio parameters may still be unavailable at FILE_LOADED.
                    // Read once at the first restart so the card has the sample rate.
                    if std::mem::take(&mut pending_song) {
                        ui.song = Some(ui::Song::read(&m));
                    }
                    if opts.measure {
                        started = Some(Instant::now());
                        #[cfg(windows)]
                        if !opts.measure_seek {
                            play_sample = platform::Sample::start();
                        }
                        let ms = start.elapsed().as_secs_f64() * 1000.;
                        let decoder = m.get(c"hwdec-current");
                        #[cfg(windows)]
                        {
                            print!(
                                "zero_copy_requested={} ",
                                m.yes(c"options/d3d11va-zero-copy")
                            );
                            playback::sample_path(&m, &decoder, "surface", "texture");
                            print!(
                                "software_threads={} hwdec_threads={} extra_frames={} ",
                                m.get(c"options/vd-lavc-threads"),
                                m.get(c"options/hwdec-threads"),
                                m.get(c"options/hwdec-extra-frames")
                            );
                        }
                        println!(
                            "restart_ms={ms:.2} width={} height={} vo={} hwdec={} swapchain_depth={} pixel_format={}",
                            m.get(c"width"),
                            m.get(c"height"),
                            m.get(c"current-vo"),
                            decoder,
                            m.get(c"options/swapchain-depth"),
                            m.get(c"video-dec-params/pixelformat")
                        );
                        if opts.measure_seek {
                            return playback::measure_seeks(&mut m);
                        }
                    }
                    ui.seeks
                        .configure(video_pixels, || m.conservative_preview());
                    // After opening directly, retain a visible window for subsequent loads.
                    if starting_file {
                        if m.text_is(c"current-vo", b"") {
                            return Err("无法创建视频窗口，请尝试 --software".into());
                        }
                        m.cmd(&["set", "force-window", "yes"])?;
                        starting_file = false;
                        // The first two files are already queued. Avoid
                        // contending with the first decode for a long list.
                        // Early actions and failures drain this queue above.
                        append_tail(&m)?;
                    }
                    entering = false;
                    if interactive && ui.prefs.behavior.folder {
                        ui.auto_folder(&m);
                    }
                    if first_video && ui.song.is_none() && m.read_number(c"width") > 0. {
                        first_video = false;
                        let _ = ui.action(&m, Action::Key("mini"));
                    }
                    // Keep startup free of toolbar font loading, subtitle movement
                    // and redraws until the user actually points at the video.
                    ui.visible = false;
                }
                if !opts.probe {
                    dirty = true
                }
            }
            Event::Failed(e) => {
                ui.seeks = Default::default();
                if opts.probe || opts.measure {
                    return Err(e);
                }
                // Some invalid or redirected inputs never reach on_preloaded.
                if std::mem::take(&mut pending_input) {
                    bind_input(&m)?;
                }
                if starting_file && m.read_number(c"playlist-count") <= 1. {
                    return Err(format!("{}\n{e}", ui.prefs.lang.tr("无法打开文件。")));
                }
                if starting_file {
                    m.cmd(&["set", "force-window", "yes"])?;
                    starting_file = false;
                }
                entering = false;
                ui.idle = true;
                window::return_home(&m);
                ui.siblings = None;
                ui.song = None;
                ui.failure = true;
                ui.menu = Menu::Closed;
                dirty = true;
            }
            Event::Motion if !entering && !opts.probe => {
                motion = true;
                hide = Instant::now() + Duration::from_millis(2300);
            }
            Event::Motion => (),
            Event::Action(key, _) if matches!(key.as_ref(), "quit" | "close-window") => {
                #[cfg(windows)]
                if let Some(inbox) = &inbox {
                    inbox.closing();
                }
                #[cfg(windows)]
                let may_reopen = opts.quick_reopen
                    && key == "close-window"
                    && loaded
                    && !entering
                    && !wine
                    && !ui.idle
                    && ui.mini.is_none()
                    && ui.capture.is_none()
                    && ui.copying.is_none()
                    && ui.online.is_none()
                    && ui.audio_sync.is_none()
                    && !ui.updater.installing
                    && !ui.confirming()
                    && !minimized
                    && !ui.dragging
                    && !m.yes(c"fullscreen")
                    && m.text_is(c"hwdec-current", b"d3d11va");
                if interactive {
                    save_session(&m, &ui);
                    remember(&m, &mut ui, &mut current_video, loaded);
                    loaded = false;
                }
                #[cfg(windows)]
                if may_reopen && let Some(inbox) = &inbox {
                    ui.siblings = None;
                    use platform::instance::Reopen;
                    match inbox.wait_for_reopen(&mut m) {
                        Reopen::Shutdown => return Ok(()),
                        Reopen::Quit => (),
                        Reopen::File(path) => {
                            ui.seeks = Default::default();
                            ui.list.show(&m, false);
                            playlist::load(&m, &[path], false)?;
                            entering = true;
                            continue;
                        }
                    }
                }
                m.cmd(&["quit"])?;
            }
            // Don't let key-up show the toolbar or bypass queued inputs.
            Event::ArrowUp => ui.seeks.key(false, Instant::now()),
            Event::Action(key, _) if key == "close-media" && (entering || !loaded) => (),
            Event::Action(key, state) => {
                if matches!(key.as_ref(), "forward" | "back") {
                    ui.seeks.key(state == mpv::KeyState::Repeat, Instant::now());
                }
                // Clicks sample their own exact position. A queued motion must
                // never re-open a toolbar hidden by a subsequent keyboard seek.
                motion = false;
                // Preserve ordering with pause, pointer seeks and track changes.
                if !matches!(key.as_ref(), "forward" | "back" | "leave") {
                    if let Err(e) = ui.seeks.flush(&m) {
                        toast(&m, &e);
                    }
                    ui.seeks.clear_for_input(&key);
                }
                // A release can arrive between a resize and the next
                // rate-limited paint. Never click a stale button or commit
                // a drag using the previous monitor's timeline width.
                if matches!(key.as_ref(), "press" | "click" | "double")
                    && ui.stale_pointer_layout(&m.controls)
                {
                    if m.controls.width < 1. || m.controls.height < 1. {
                        ui.dragging = false;
                        ui.volume_drag = false;
                        continue;
                    }
                    refresh = now + ui.draw(&mut m)?;
                }
                let was_visible = ui.visible || ui.list.open;
                if let Err(e) = ui.input(&m, &key) {
                    toast(&m, &e)
                } else if state == mpv::KeyState::Down {
                    ui.seeks.wait_for_repeat();
                }
                if was_visible && !ui.visible && !ui.list.open {
                    // Clear the old overlay before the next seek restart, even when
                    // the UI was just painted and would otherwise be rate-limited.
                    frame_due = Instant::now();
                }
                hide = Instant::now() + Duration::from_millis(2300);
                dirty = true;
            }
            // Drain queued input before committing the final position. A slow
            // preview can otherwise make the timer fire between queued keys.
            Event::Idle if ui.gesture.deadline().is_some_and(|at| now >= at) => {
                if ui.gesture.tick(&m, now) && !ui.idle && !ui.page_open() {
                    if let Err(e) = ui.mouse_action(&m, 0) {
                        toast(&m, &e)
                    }
                    dirty = true;
                }
            }
            // Wait until queued input is drained. A late keyframe preview,
            // resized window or changed pointer must not commit an old target.
            Event::Idle
                if !motion
                    && ui.dragging
                    && ui
                        .seeks
                        .scrub_deadline()
                        .is_some_and(|at| Instant::now() >= at) =>
            {
                let duration = m.controls.duration;
                if let Some(percent) = ui.seeks.take_scrub(Instant::now())
                    && duration.is_finite()
                    && duration > 0.
                    && !ui.stale_pointer_layout(&m.controls)
                    && ui.seek_percent() == percent
                    && !m.yes(c"seeking")
                    && m.yes(c"seekable")
                    && ui.seeks.release(&m, duration * percent / 100.).is_ok()
                {
                    ui.preview_percent = Some(percent);
                }
            }
            Event::Idle if ui.seeks.due.is_some_and(|t| now >= t) => {
                if let Err(e) = ui.seeks.flush(&m) {
                    toast(&m, &e);
                }
            }
            // Drain queued input (especially a dropped file or Esc) before
            // committing. Ask mpv again in case a file has just begun loading.
            #[cfg(windows)]
            Event::Idle if ui.updater.due(Instant::now()) => {
                if !m.yes(c"idle-active")
                    || (ui.prefs.clear_playlist && m.read_number(c"playlist-count") > 0.)
                {
                    ui.updater.defer();
                } else if let Err(reason) = ui.start_install() {
                    ui.ask(ui::Prompt::Error(reason));
                }
                dirty = true;
            }
            Event::Idle | Event::Other => (),
        }
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    if !std::env::args_os().any(|arg| arg == "--headless") {
        return macos::run();
    }
    player_main()
}
fn player_main() {
    let start = Instant::now();
    platform::init();
    let mut args = std::env::args().skip(1).peekable();
    #[cfg(windows)]
    if args.len() == 1
        && let Some(result) = platform::associations::cli(args.peek().unwrap())
    {
        if let Err(e) = result {
            platform::error(&e);
            std::process::exit(1)
        }
        return;
    }
    let mut probe = false;
    let args = args
        .by_ref()
        .inspect(|arg| probe |= matches!(arg.as_str(), "--probe" | "--measure" | "--measure-seek"));
    if let Err(e) = Options::parse(args).and_then(|o| run(o, start)) {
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
    fn playback_keys_and_pointer_have_independent_toolbar_behavior() {
        let mut ui = Ui::default();
        for key in [
            "forward",
            "back",
            "play",
            "louder",
            "quieter",
            "mute",
            "faster",
            "full",
            "nextsub",
            "prevsub",
            "prevaudio",
            "nextaudio",
            "info",
        ] {
            assert!(!ui.show_toolbar_for(key), "{key}");
        }
        for key in ["move", "click", "double", "speed", "wheel-up", "wheel-down"] {
            assert!(ui.show_toolbar_for(key), "{key}");
        }
        ui.prefs.keyboard_toolbar = true;
        assert!(ui.show_toolbar_for("forward"));
        assert!(!ui.show_toolbar_for("leave"));
        ui.help = true;
        assert!(!ui.show_toolbar_for("move"));
    }

    #[test]
    fn d3d11_adapter_is_one_argument_and_only_for_the_native_path() {
        for command in [
            "--gpu-adapter",
            "--gpu-adapter --software",
            "--gpu-adapter GPU --software",
            "--gpu-adapter GPU --auto-hwdec",
            "--gpu-adapter help",
        ] {
            assert!(parse(command).is_err());
        }
        for model in ["Intel(R) Arc(TM)", "AMD Radeon RX", "NVIDIA GeForce RTX"] {
            let o = Options::parse(
                ["--gpu-adapter", model, "film.mp4"]
                    .into_iter()
                    .map(str::to_owned),
            );
            if cfg!(windows) {
                let o = o.unwrap();
                assert_eq!(o.adapter.as_deref(), Some(model));
                assert_eq!(o.file.as_deref(), Some("film.mp4"));
            } else {
                assert!(o.is_err());
            }
        }
    }
    #[test]
    #[cfg(windows)]
    fn quick_reopen_requires_an_interactive_reusable_window() {
        assert!(!parse("film.mp4").unwrap().quick_reopen);
        assert!(parse("--quick-reopen film.mp4").unwrap().quick_reopen);
        assert!(parse("--quick-reopen").is_err());
        assert!(parse("--quick-reopen https://example.org/test.mp4").is_err());
        assert!(parse(r"--quick-reopen \\server\film.mp4").is_err());
        for args in [
            "--new-window a",
            "--probe a",
            "--measure a",
            "--measure-seek a",
            "--auto-hwdec a",
            "--software a",
            "--quality a",
            "a b",
            "--speed 2 a",
        ] {
            assert!(parse(&format!("--quick-reopen {args}")).is_err());
        }
    }

    #[test]
    fn queue_profile_never_overrides_explicit_backend_or_measurement() {
        for (profile, latency, lean) in [
            (0, false, false),
            (1, true, false),
            (2, true, true),
            (9, false, false),
        ] {
            let mut o = Options::default();
            o.saved_queue(profile, false);
            assert_eq!((o.low_latency, o.lean_gpu), (latency, lean));
        }
        for flag in ["--software", "--auto-hwdec", "--probe a", "--measure a"] {
            let mut o = parse(flag).unwrap();
            o.saved_queue(2, false);
            assert!(!o.low_latency && !o.lean_gpu);
        }
        let mut o = Options::default();
        o.saved_queue(2, true);
        assert!(!o.low_latency);
        o.low_latency = true;
        o.saved_queue(2, false);
        assert!(!o.lean_gpu);
    }
    #[test]
    fn windows_mapper_preference_respects_the_selected_backend() {
        for (wine, explicit, pref, software, expected) in [
            (false, None, true, false, Some(true)),
            (false, Some(false), true, false, Some(false)),
            (true, None, true, true, None),
            (true, Some(true), false, false, Some(true)),
        ] {
            let mut options = Options {
                zero_copy: explicit,
                ..Default::default()
            };
            options.resolve_windows(wine);
            if options.allow_saved_direct(pref, wine) {
                options.zero_copy = Some(true);
            }
            assert_eq!((options.software, options.zero_copy), (software, expected));
        }
        let quality = Options {
            quality: true,
            ..Default::default()
        };
        assert!(!quality.allow_saved_direct(true, false));
        for choice in [
            "--software",
            "--auto-hwdec",
            "--probe --headless movie.mp4",
            "--measure movie.mp4",
            "--probe movie.mp4",
        ] {
            let mut opts = parse(choice).unwrap();
            opts.resolve_windows(false);
            assert!(!opts.allow_saved_direct(true, false));
            assert_eq!(opts.zero_copy, None);
        }
    }

    #[test]
    fn subtitle_matching_and_codepage_are_opt_in() {
        assert!(!parse("a.mp4").unwrap().fuzzy_subs);
        let manual = parse("a.mp4 --fuzzy-subs --sub-codepage GB18030").unwrap();
        assert!(manual.fuzzy_subs);
        assert_eq!(manual.sub_codepage.as_deref(), Some("gb18030"));
        assert!(parse("--sub-codepage").is_err());
        assert!(parse("--sub-codepage --software").is_err());
    }
    #[test]
    fn cli_validates_speed_and_arguments() {
        for arg in [
            "--software --auto-hwdec a.mp4",
            "--no-zero-copy --zero-copy a.mp4",
            "--zero-copy --software a.mp4",
            "--zero-copy --auto-hwdec a.mp4",
            "--low-latency --software a.mp4",
            "--low-latency --auto-hwdec a.mp4",
            "--lean-gpu --auto-hwdec a.mp4",
            "--lean-gpu --software a.mp4",
            "--low-latency --probe --headless a.mp4",
            "--speed NaN",
            "--speed 4.01",
            "--speed 0",
            "--speed",
            "--sub",
            "--headless",
            "--probe",
            "--measure",
            "--measure-seek",
            "--measure-seek --measure a.mp4",
            "--measure --measure-seek a.mp4",
            "--measure-seek --probe a.mp4",
            "--probe --measure a.mp4",
            "--measure --headless a.mp4",
            "--probe a.mp4 b.mp4",
        ] {
            assert!(parse(arg).is_err(), "{arg}");
        }
        assert_eq!(
            parse("--low-latency --zero-copy a.mp4").is_ok(),
            cfg!(windows)
        );
        #[cfg(windows)]
        {
            let lean = parse("--lean-gpu film.mp4").unwrap();
            assert!(lean.lean_gpu && lean.low_latency);
            assert!(!parse("--low-latency film.mp4").unwrap().lean_gpu);
        }
        let list = parse("one.mp4 two.mp4 --speed 1.25 three.mkv").unwrap();
        assert_eq!(list.rest, ["two.mp4", "three.mkv"]);
        let o = parse("视频.mp4 --sub 电影.srt --speed 1.35 --probe --headless").unwrap();
        assert_eq!(o.speed, Some(1.35));
        assert_eq!(o.sub.as_deref(), Some("电影.srt"));
        assert!(o.probe && o.headless);
    }

    #[test]
    fn subtitle_scale_is_bounded_and_reversible() {
        for i in 5..30 {
            let x = f64::from(i) / 10.;
            let next = super::subtitle_scale(x, true);
            assert_eq!(super::subtitle_scale(next, false), x);
        }
        assert_eq!(super::subtitle_scale(0.5, false), 0.5);
        assert_eq!(super::subtitle_scale(3., true), 3.);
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
