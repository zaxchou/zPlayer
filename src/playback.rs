//! Select a rendering path once at startup, and size the decoder on each file.
use crate::{Options, mpv::Mpv};

#[cfg(not(any(windows, target_os = "macos")))]
fn cpu_only_x11() -> bool {
    cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_some()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
        && !["/dev/dri", "/dev/nvidiactl", "/dev/dxg"]
            .iter()
            .any(|p| std::path::Path::new(p).exists())
}

pub fn configure(m: &Mpv, o: &Options) -> Result<(), String> {
    // Local playback only needs modest read-ahead. Leave network buffering automatic.
    m.option(c"demuxer-max-bytes", c"12MiB")?;
    m.option(c"demuxer-max-back-bytes", c"2MiB")?;
    m.option(c"demuxer-readahead-secs", c"0.25")?;
    if o.headless {
        m.option(c"vo", c"null")?;
        return m.option(c"hwdec", c"no");
    }
    #[cfg(windows)]
    {
        m.option(c"vo", c"gpu,direct3d")?;
        // Use linear texture filtering to reduce intermediate scaling passes.
        // The default high-quality scaler can allocate several full-size surfaces.
        if !o.quality {
            for key in [c"scale", c"dscale", c"cscale"] {
                m.option(key, c"bilinear")?;
            }
            m.option(c"correct-downscaling", c"no")?;
            m.option(c"linear-downscaling", c"no")?;
        }
        if o.software {
            m.option(c"gpu-api", c"opengl")?;
            m.option(c"gpu-sw", c"yes")?;
            return m.option(c"hwdec", c"no");
        }
        // config=no also disables mpv's default shader cache directory.
        // Give only compiled shaders a local, per-user home. mpv creates
        // it lazily and checks the compiler versions before reusing code.
        if let Some(dir) = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
            && dir.is_absolute()
            && let Some(base) = dir.to_str()
        {
            // mp_mkdirp splits on '/' only, even on Windows. It must
            // create both levels on a clean installation.
            let cache = format!("{base}/zPlayer/shaders");
            let _ = m.option_text(c"gpu-shader-cache-dir", &cache);
        }
        if !o.auto_hwdec {
            // Keep decoder surfaces on the renderer's device. Do not probe
            // copy-back decoders if D3D11VA fails. mpv can fall back to software.
            m.option(c"gpu-api", c"d3d11")?;
            // Select the native context directly. Keep the mapper lazy: mpv
            // requests it on the renderer's own device only for eligible tracks.
            m.option(c"gpu-context", c"d3d11")?;
            if let Some(name) = &o.adapter {
                m.option_text(c"d3d11-adapter", name)?;
            }
            m.option(c"d3d11-flip", c"yes")?;
            m.option(c"hwdec", c"d3d11va")?;
            if o.low_latency {
                // The decoder's own reference surface pool stays automatic.
                m.option(c"swapchain-depth", c"1")?;
            }
            if o.lean_gpu && !o.quality {
                // Bound only *extra* decoder surfaces on the opt-in path.
                // The codec's reference pool and normal playback are untouched.
                m.option(c"hwdec-extra-frames", c"5")?;
            }
            // Do not rely on backend defaults for --no-zero-copy.
            if let Some(direct) = o.zero_copy {
                m.option(c"d3d11va-zero-copy", if direct { c"yes" } else { c"no" })?;
            }
            return Ok(());
        }
    }
    #[cfg(target_os = "macos")]
    {
        m.option(c"vo", c"libmpv")?;
        if !o.software && !o.auto_hwdec {
            return m.option(c"hwdec", c"videotoolbox,videotoolbox-copy");
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    if cpu_only_x11() && !o.auto_hwdec {
        // Don't initialize Vulkan, LLVM and VA-API just to discard them.
        // Avoid opening a second X connection to probe an unavailable XVideo adaptor.
        m.option(c"vo", c"x11")?;
        m.option(c"hwdec", c"no")?;
        m.option(c"sws-scaler", c"bilinear")?;
        m.option(c"sws-fast", c"yes")?;
        // Some mpv builds use zimg rather than libswscale for X11.
        for (key, value) in [
            (c"zimg-scaler", c"bilinear"),
            (c"zimg-dither", c"no"),
            (c"zimg-threads", c"2"),
        ] {
            let _ = m.option(key, value);
        }
        return Ok(());
    } else {
        m.option(c"vo", c"gpu,xv,x11")?;
    }
    m.option(c"hwdec", if o.software { c"no" } else { c"auto-safe" })
}

// Do not infer zero-copy from the requested option. A software fallback,
// a copy-back decoder or a filter can leave the hardware path at either end.
#[cfg(any(windows, test))]
fn native_surface(decoder: &str, vo: &str, decoded: &str, output: &str) -> bool {
    (decoder, vo, decoded, output) == ("d3d11va", "gpu", "d3d11", "d3d11")
}

#[cfg(any(windows, test))]
fn pipeline(decoder: &str, native: bool, direct: bool) -> &'static str {
    match decoder {
        "no" => "software",
        "" => "unknown",
        "d3d11va" if native && direct => "direct-request",
        "d3d11va" if native => "native",
        "d3d11va" => "converted",
        name if name.ends_with("-copy") => "copy-back",
        _ => "other",
    }
}

#[cfg(windows)]
pub fn path(m: &Mpv, decoder: &str) -> &'static str {
    let native = decoder == "d3d11va"
        && native_surface(
            decoder,
            &m.get(c"current-vo"),
            &m.get(c"video-dec-params/pixelformat"),
            &m.get(c"video-out-params/pixelformat"),
        );
    pipeline(
        decoder,
        native,
        native && m.yes(c"options/d3d11va-zero-copy"),
    )
}

// Diagnostics only. Plane format is the backing texture, e.g. nv12 or p010.
// The GPU driver may still copy between resources internally.
#[cfg(windows)]
pub fn sample_path(m: &Mpv, decoder: &str, surface_key: &str, format_key: &str) {
    let route = path(m, decoder);
    let observed = if matches!(route, "direct-request" | "native") {
        "d3d11"
    } else {
        "other"
    };
    let plane = if observed == "d3d11" {
        m.get(c"video-out-params/hw-pixelformat")
    } else {
        String::new()
    };
    print!(
        "{surface_key}={observed} {surface_key}_path={route} {format_key}={} ",
        if plane.is_empty() { "unknown" } else { &plane }
    );
}

// With frame threading, each extra in-flight frame can retain tens of
// MiB at UHD. Let high-rate streams keep libavcodec's throughput policy.
fn uhd_threads(pixels: f64, cores: usize, h264: bool, lean: bool) -> &'static str {
    match (cores, pixels > 4096. * 2160.) {
        (0..=6, false) => "3",
        // On a 4-vCPU Windows runner, using three workers saved memory but
        // slowed 8K HEVC seeks. Keep four for non-AVC software fallback.
        (0..=4, true) if h264 || cfg!(target_os = "linux") => "3",
        (0..=6, true) => "4",
        (_, false) => "6",
        (7..=10, true) => "8",
        // Above 4K, AVC often falls back even on GPUs with HEVC support.
        // Limit frames in flight only in the opt-in memory profile.
        (_, true) if lean && h264 => "8",
        (_, true) => "12",
    }
}

#[cfg(any(windows, test))]
fn compact_hevc(v: &crate::mpv::VideoHint, rate: f64) -> bool {
    // Limit both source and effective rates. Slowing a 60 fps clip down
    // must not opt it into the small pool on open.
    v.codec == crate::mpv::VideoCodec::Hevc
        && v.width > 0.
        && v.height > 0.
        && (3840. * 2160. ..=f64::MAX).contains(&(v.width * v.height))
        && v.fps > 0.
        && v.fps <= 30.
        && rate > 0.
        && rate <= 30.
}

#[cfg(any(windows, test))]
fn file_spares(
    v: &crate::mpv::VideoHint,
    rate: f64,
    applied: bool,
    low_latency: bool,
    lean: bool,
    quality: bool,
) -> Option<&'static str> {
    if !applied || quality {
        return None;
    }
    if compact_hevc(v, rate) {
        // Keep the verified 2+2 policy except for an explicit lean,
        // single-slot presentation queue. Never trim codec references.
        return Some(if lean && low_latency { "1" } else { "2" });
    }
    let pixels = v.width * v.height;
    if !low_latency
        || v.codec == crate::mpv::VideoCodec::Hevc
        || !(v.width > 0.
            && v.height > 0.
            && pixels.is_finite()
            && v.fps > 0.
            && v.fps <= 32.
            && rate > 0.
            && rate <= 32.)
    {
        return None;
    }
    // On the measured AVC path the second worker accounted for two
    // surfaces. Recover those from spares only, never from concurrency.
    if v.codec == crate::mpv::VideoCodec::H264 {
        if pixels >= 3840. * 2160. {
            return Some("3");
        }
        if pixels >= 1920. * 1080. {
            return Some("4");
        }
    }
    (!lean && pixels >= 3840. * 2160.).then_some("5")
}

#[cfg(any(windows, test))]
fn d3d_threads(rate: f64) -> &'static str {
    // A single worker can return the last frame before the next HEVC
    // keyframe on a backwards seek, even with the automatic surface pool.
    // Presentation depth must not pick decoder threading. This also covers
    // missing codec hints and track changes within a file.
    if rate > 0. && rate <= 32. { "2" } else { "4" }
}

#[cfg(any(windows, test))]
fn short_read_ahead(v: &crate::mpv::VideoHint, rate: f64, fixed: impl FnOnce() -> bool) -> bool {
    // Avoid speculative compressed packets on heavy, long-GOP local seeks.
    // Keep the 12 MiB ceiling available for bursts and large packets.
    v.width * v.height >= 7680. * 4320. && compact_hevc(v, rate) && fixed()
}

#[cfg(windows)]
fn fixed_drive(path: &str) -> bool {
    use std::path::{Component, Prefix};
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    let path = std::path::Path::new(path);
    if !path.is_absolute() {
        return false;
    }
    let Some(Component::Prefix(p)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(drive) = p.kind() else {
        return false;
    };
    let root = [u16::from(drive), 58, 92, 0];
    // SAFETY: NUL-terminated drive root, live throughout the call.
    // DRIVE_FIXED = 3. Exclude removable, remote and unknown volumes.
    unsafe { GetDriveTypeW(root.as_ptr()) == 3 }
}

fn threads(pixels: f64, fps: f64, speed: f64, h264: bool, lean: bool) -> &'static str {
    if pixels <= 0. || fps <= 0. || fps * speed > 60. {
        "0"
    } else if pixels > 1920. * 1088. {
        if fps * speed > 32. {
            "0"
        } else {
            uhd_threads(
                pixels,
                std::thread::available_parallelism().map_or(4, usize::from),
                h264,
                lean,
            )
        }
    } else if fps * speed > 32. {
        "4"
    } else if h264 && fps * speed <= 30. {
        // Avoid retaining an extra decoded frame for SD and HD AVC.
        "1"
    } else {
        "2"
    }
}

fn decode_speed(first: bool, initial: Option<f64>, live: impl FnOnce() -> f64) -> f64 {
    if first { initial.unwrap_or(1.) } else { live() }
}

pub fn tune_decoder(
    m: &Mpv,
    _opts: &Options,
    first: bool,
    default_speed: Option<f64>,
    video: Option<crate::mpv::VideoHint>,
) -> f64 {
    // Apply the saved rate before audio or video starts. Explicit --speed
    // takes precedence for this run. A failed set must never block loading.
    let applied = default_speed.filter(|rate| {
        _opts.speed.is_none() && m.cmd(&["set", "speed", &rate.to_string()]).is_ok()
    });
    // Reuse metadata and the playback rate for both paths. Set both policies
    // before opening the decoder so a fallback never inherits the GPU limit.
    // mpv creates the audio-only window before notifying FILE_LOADED.
    // Request it while on_preloaded still holds the core, otherwise audio
    // may reach PLAYBACK_RESTART before a current-vo exists.
    if video.is_none() && _opts.file.is_some() && !_opts.probe && !_opts.headless {
        let _ = m.cmd(&["set", "force-window", "yes"]);
    }
    let speed = if video.is_some() {
        applied.unwrap_or_else(|| decode_speed(first, _opts.speed, || m.read_number(c"speed")))
    } else {
        1.
    };
    #[cfg(windows)]
    if !_opts.headless
        && !_opts.auto_hwdec
        && !_opts.software
        && (!_opts.quality || _opts.low_latency)
    {
        let rate = video.as_ref().map_or(0., |v| v.fps * speed);
        // Keep normal presentation depth. Older DLLs may lack hwdec-threads,
        // so retain automatic buffering if they reject the new policy.
        let applied = m
            .cmd(&["set", "file-local-options/hwdec-threads", d3d_threads(rate)])
            .is_ok();
        if let Some(extra) = video.as_ref().and_then(|v| {
            file_spares(
                v,
                rate,
                applied,
                _opts.low_latency,
                _opts.lean_gpu,
                _opts.quality,
            )
        }) {
            // Restore auto on unload, even if an incoming track lacks metadata.
            let _ = m.cmd(&["set", "file-local-options/hwdec-extra-frames", extra]);
            if video
                .as_ref()
                .is_some_and(|v| short_read_ahead(v, rate, || fixed_drive(&m.get(c"path"))))
            {
                let _ = m.cmd(&["set", "file-local-options/demuxer-readahead-secs", "0.125"]);
            }
        }
    }
    #[cfg(windows)]
    let lean = _opts.lean_gpu && !_opts.quality && !_opts.headless;
    #[cfg(not(windows))]
    let lean = false;
    let choice = video.as_ref().map_or("0", |v| {
        threads(
            v.width * v.height,
            v.fps,
            speed,
            v.codec == crate::mpv::VideoCodec::H264,
            lean,
        )
    });
    let _ = m.cmd(&["set", "vd-lavc-threads", choice]);
    video.map_or(0., |v| v.width * v.height)
}

// Measure exact positioning separately from keyboard repeat and UI timing.
// The player is paused, so time-pos is stable at each playback restart.
pub fn measure_seeks(m: &mut Mpv) -> Result<(), String> {
    let duration = m.read_number(c"duration");
    if !duration.is_finite()
        || duration <= 0.
        || !m.yes(c"seekable")
        || m.read_number(c"width") <= 0.
    {
        return Err("需要可定位且时长已知的视频".into());
    }
    let targets = [0.7, 0.2, 0.6].map(|fraction| duration * fraction);
    #[cfg(feature = "dev-preview")]
    if let Ok(list) = std::env::var("ZPLAYER_REPLAY_SEEKS") {
        // Replay the same absolute requests even if keyboard rounding changes.
        let replay = replay_targets(&list, duration)?;
        return measure_targets(m, &replay, true);
    }
    measure_targets(m, &targets, false)
}

#[cfg(feature = "dev-preview")]
fn replay_targets(list: &str, duration: f64) -> Result<Vec<f64>, String> {
    let mut targets = Vec::new();
    for value in list.split(',') {
        let target = value
            .parse::<f64>()
            .ok()
            .filter(|t| (0. ..duration).contains(t))
            .ok_or("Invalid seek replay")?;
        if targets.len() >= 128 {
            return Err("Invalid seek replay".into());
        }
        targets.push(target);
    }
    Ok(targets)
}

fn measure_targets(m: &mut Mpv, targets: &[f64], replay: bool) -> Result<(), String> {
    use crate::mpv::Event;
    use std::time::{Duration, Instant};
    for &target in targets {
        if replay {
            std::thread::sleep(Duration::from_millis(75));
        }
        let start = Instant::now();
        m.seek_exact(target)?;
        loop {
            let remaining = Duration::from_secs(60)
                .checked_sub(start.elapsed())
                .ok_or("定位超时")?;
            match m.wait(remaining.as_secs_f64()) {
                Event::Restart => {
                    let elapsed = start.elapsed().as_secs_f64() * 1000.;
                    let landed = m.time_pos();
                    let error = (landed - target).abs() * 1000.;
                    let decoder = m.get(c"hwdec-current");
                    print!(
                        "target_s={target:.6} landed_s={landed:.6} error_ms={error:.2} seek_ms={elapsed:.2} decoder={decoder}"
                    );
                    #[cfg(windows)]
                    {
                        print!(" ");
                        sample_path(m, &decoder, "seek_surface", "seek_texture");
                    }
                    println!();
                    break;
                }
                Event::Shutdown | Event::Unload(_) => return Err("定位测试中止".into()),
                Event::Failed(error) => return Err(error),
                Event::Action(key, _) if matches!(key.as_ref(), "quit" | "close-window") => {
                    return Err("定位测试中止".into());
                }
                _ => (),
            }
        }
    }
    #[cfg(windows)]
    if let Some((cpu, peak)) = crate::platform::Sample::totals() {
        println!("seek_cpu_total_s={cpu:.3} peak_working_set_mib={peak:.1}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(feature = "dev-preview")]
    fn preview_replay_validates_the_entire_sequence() {
        assert_eq!(
            replay_targets("9.483154,6.508219", 24.).unwrap(),
            [9.483154, 6.508219]
        );
        for bad in [
            "",
            "1,",
            "-1",
            "0,NaN",
            "inf",
            "24",
            &("1,".repeat(128) + "1"),
        ] {
            assert!(replay_targets(bad, 24.).is_err());
        }
    }

    #[test]
    fn first_direct_open_skips_speed_query_but_later_files_follow_live_speed() {
        assert_eq!(decode_speed(true, None, || unreachable!()), 1.);
        assert_eq!(decode_speed(true, Some(1.25), || unreachable!()), 1.25);
        assert_eq!(decode_speed(false, Some(1.25), || 2.), 2.);
    }

    #[test]
    fn mapper_request_does_not_mask_fallback_or_conversion() {
        assert_eq!(pipeline("d3d11va", true, true), "direct-request");
        assert_eq!(pipeline("d3d11va", true, false), "native");
        for flag in [true, false] {
            assert_eq!(pipeline("d3d11va", false, flag), "converted");
            assert_eq!(pipeline("d3d11va-copy", false, flag), "copy-back");
            assert_eq!(pipeline("no", false, flag), "software");
            assert_eq!(pipeline("", false, flag), "unknown");
        }
    }

    #[test]
    fn native_requires_both_ends_of_the_video_chain() {
        assert!(native_surface("d3d11va", "gpu", "d3d11", "d3d11"));
        for (d, v, a, b) in [
            ("no", "gpu", "d3d11", "d3d11"),
            ("d3d11va-copy", "gpu", "nv12", "d3d11"),
            ("d3d11va", "direct3d", "d3d11", "d3d11"),
            ("d3d11va", "gpu", "", "d3d11"),
            ("d3d11va", "gpu", "d3d11", "yuv420p"),
        ] {
            assert!(!native_surface(d, v, a, b));
        }
    }

    #[test]
    fn compact_decoder_requires_known_low_rate_uhd_hevc() {
        use crate::mpv::{VideoCodec::*, VideoHint};
        let eligible = |width, height, fps, speed, codec| {
            let v = VideoHint {
                width,
                height,
                fps,
                codec,
            };
            compact_hevc(&v, fps * speed)
        };
        assert!(eligible(3840., 2160., 30., 1., Hevc));
        assert!(eligible(7680., 4320., 24., 1.25, Hevc));
        assert!(!eligible(1920., 1080., 24., 1., Hevc));
        assert!(!eligible(f64::INFINITY, 2160., 24., 1., Hevc));
        for (fps, speed, codec) in [
            (24., 1., H264),
            (24., 1., Other),
            (60., 0.5, Hevc),
            (24., 2., Hevc),
            (0., 1., Hevc),
            (f64::NAN, 1., Hevc),
            (24., 0., Hevc),
            (24., f64::NAN, Hevc),
        ] {
            assert!(!eligible(3840., 2160., fps, speed, codec));
        }
    }

    #[test]
    fn file_pool_never_bypasses_rate_or_worker_checks() {
        use crate::mpv::{VideoCodec::*, VideoHint};
        let mut v = VideoHint {
            width: 3840.,
            height: 2160.,
            fps: 24.,
            codec: Hevc,
        };
        for (latency, lean) in [(false, false), (true, false), (true, true)] {
            assert_eq!(
                file_spares(&v, 24., true, latency, lean, false),
                Some(if lean { "1" } else { "2" })
            );
            assert_eq!(file_spares(&v, 24., false, latency, lean, false), None);
            assert_eq!(file_spares(&v, 24., true, latency, lean, true), None);
            assert_eq!(file_spares(&v, 31., true, latency, lean, false), None);
        }
        for codec in [Hevc, H264, Other] {
            v.codec = codec;
            for fps in [0., 60., f64::NAN] {
                v.fps = fps;
                assert_eq!(file_spares(&v, 30., true, true, false, false), None);
            }
        }
        v.fps = 32.;
        assert_eq!(file_spares(&v, 32., true, true, false, false), Some("5"));
        assert_eq!(file_spares(&v, 32., false, true, false, false), None);
        assert_eq!(file_spares(&v, 32., true, false, false, false), None);
        assert_eq!(file_spares(&v, 32., true, true, true, false), None);
        for pixels in [0., 1920., f64::INFINITY, f64::NAN] {
            v.width = pixels;
            assert_eq!(file_spares(&v, 32., true, true, false, false), None);
        }
    }

    #[test]
    fn lean_pool_never_changes_worker_count_or_fast_source_limits() {
        use crate::mpv::{VideoCodec::*, VideoHint};
        let mut v = VideoHint {
            codec: Hevc,
            width: 7680.,
            height: 4320.,
            fps: 24.,
        };
        for rate in [24., 30.] {
            assert_eq!(d3d_threads(rate), "2");
            assert_eq!(file_spares(&v, rate, true, true, true, false), Some("1"));
            assert_eq!(file_spares(&v, rate, true, true, false, false), Some("2"));
            assert_eq!(file_spares(&v, rate, true, false, true, false), Some("2"));
            assert!(short_read_ahead(&v, rate, || true));
            assert!(!short_read_ahead(&v, rate, || false));
        }
        assert!(!short_read_ahead(&v, 36., || panic!()));
        v.fps = 60.;
        assert_eq!(file_spares(&v, 30., true, true, true, false), None);
        assert!(!short_read_ahead(&v, 30., || panic!()));
        v.fps = 24.;
        v.width = 3840.;
        v.height = 2160.;
        assert!(!short_read_ahead(&v, 24., || panic!()));
        v.codec = H264;
        assert_eq!(file_spares(&v, 24., true, true, false, false), Some("3"));
        assert_eq!(file_spares(&v, 24., true, false, false, false), None);
        v.width = 1920.;
        v.height = 1080.;
        assert_eq!(file_spares(&v, 24., true, true, true, false), Some("4"));
        assert_eq!(file_spares(&v, 24., false, true, true, false), None);
        v.fps = 60.;
        assert_eq!(file_spares(&v, 30., true, true, true, false), None);
    }

    #[test]
    fn native_and_software_pools_have_independent_limits() {
        let uhd = 3840. * 2160.;
        for (fps, native) in [
            (0., "4"),
            (24., "2"),
            (30., "2"),
            (32., "2"),
            (32.01, "4"),
            (60., "4"),
            (f64::NAN, "4"),
        ] {
            assert_eq!(d3d_threads(fps), native);
        }
        assert_eq!(uhd_threads(uhd, 4, false, false), "3");
        assert_eq!(uhd_threads(uhd * 4., 4, true, false), "3");
        assert_eq!(uhd_threads(uhd * 4., 6, true, false), "4");
        assert_eq!(
            uhd_threads(4. * uhd, 4, false, false),
            if cfg!(target_os = "linux") { "3" } else { "4" }
        );
        assert_eq!(uhd_threads(4. * uhd, 6, false, false), "4");
        assert_eq!(uhd_threads(uhd, 32, false, false), "6");
        assert_eq!(uhd_threads(4. * uhd, 32, false, false), "12");
        for (cores, normal, lean) in [(4, "3", "3"), (6, "4", "4"), (8, "8", "8"), (16, "12", "8")]
        {
            assert_eq!(uhd_threads(4. * uhd, cores, true, false), normal);
            assert_eq!(uhd_threads(4. * uhd, cores, true, true), lean);
        }
        assert_eq!(uhd_threads(4. * uhd, 16, false, true), "12");
        assert_eq!(uhd_threads(uhd, 16, true, true), "6");
        assert_eq!(threads(4. * uhd, 24., 2., true, true), "0");
        assert_eq!(threads(uhd, 30., 2., false, false), "0");
    }

    #[test]
    fn scale_threads_with_decode_work() {
        let hd = 1920. * 1080.;
        assert_eq!(threads(hd, 30., 1., true, false), "1");
        assert_eq!(threads(hd, 30., 1., false, false), "2");
        assert_eq!(threads(hd, 30., 2., true, false), "4");
        assert_eq!(threads(hd, 60., 2., true, false), "0");
        assert!(matches!(threads(hd * 4., 24., 1., true, false), "3" | "6"));
        assert_eq!(threads(0., 24., 1., true, false), "0");
        assert_eq!(threads(hd, 0., 1., true, false), "0");
    }
}
