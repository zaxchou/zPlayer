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
            if o.lean_gpu {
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
fn trim_latency_pool(pixels: f64, rate: f64, lean: bool, latency: bool, quality: bool) -> bool {
    // A depth-one swapchain, one decode worker and no interpolation.
    // Do not constrain the reference frames required by the codec itself.
    latency
        && !lean
        && !quality
        && pixels.is_finite()
        && pixels >= 3840. * 2160.
        && rate > 0.
        && rate <= 32.
}

#[cfg(any(windows, test))]
fn d3d_threads(rate: f64, low_latency: bool) -> &'static str {
    if low_latency {
        "1"
    } else if rate > 0. && rate <= 32. {
        "2"
    } else {
        "4"
    }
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

pub fn tune_decoder(m: &Mpv, _opts: &Options, first: bool, default_speed: Option<f64>) -> f64 {
    // Apply the saved rate before audio or video starts. Explicit --speed
    // takes precedence for this run. A failed set must never block loading.
    let applied = default_speed.filter(|rate| {
        _opts.speed.is_none() && m.cmd(&["set", "speed", &rate.to_string()]).is_ok()
    });
    // Reuse metadata and the playback rate for both paths. Set both policies
    // before opening the decoder so a fallback never inherits the GPU limit.
    let video = m.video_hint();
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
        if let Some(v) = &video
            && trim_latency_pool(
                v.width * v.height,
                rate,
                _opts.lean_gpu,
                _opts.low_latency,
                _opts.quality,
            )
        {
            // Restore auto on unload, even if an incoming track lacks metadata.
            // Avoid toggling global options on the active decoder.
            let _ = m.cmd(&["set", "file-local-options/hwdec-extra-frames", "5"]);
        }
        // Optional on older DLLs. Reset for each new file, including unknown rates.
        let _ = m.cmd(&["set", "hwdec-threads", d3d_threads(rate, _opts.low_latency)]);
    }
    #[cfg(windows)]
    let lean = _opts.lean_gpu && !_opts.quality && !_opts.headless;
    #[cfg(not(windows))]
    let lean = false;
    let choice = video.as_ref().map_or("0", |v| {
        threads(v.width * v.height, v.fps, speed, v.h264, lean)
    });
    let _ = m.cmd(&["set", "vd-lavc-threads", choice]);
    video.map_or(0., |v| v.width * v.height)
}

// Measure exact positioning separately from keyboard repeat and UI timing.
// The player is paused, so time-pos is stable at each playback restart.
pub fn measure_seeks(m: &mut Mpv) -> Result<(), String> {
    use crate::mpv::Event;
    use std::time::{Duration, Instant};
    let duration = m.read_number(c"duration");
    if !duration.is_finite()
        || duration <= 0.
        || !m.yes(c"seekable")
        || m.read_number(c"width") <= 0.
    {
        return Err("需要可定位且时长已知的视频".into());
    }
    for fraction in [0.7, 0.2, 0.6] {
        let target = duration * fraction;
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
                Event::Action(key, _) if key == "quit" => return Err("定位测试中止".into()),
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
    fn depth_one_uhd_pool_is_opt_in_and_rate_limited() {
        let p = 3840. * 2160.;
        for (size, rate, expect) in [
            (p, 24., true),
            (p * 4., 32., true),
            (p, 60., false),
            (p, 0., false),
            (p / 4., 30., false),
            (f64::INFINITY, 24., false),
            (p, f64::NAN, false),
        ] {
            assert_eq!(trim_latency_pool(size, rate, false, true, false), expect);
            assert!(!trim_latency_pool(size, rate, false, false, false));
            assert!(!trim_latency_pool(size, rate, true, true, false));
            assert!(!trim_latency_pool(size, rate, false, true, true));
        }
    }

    #[test]
    fn native_and_software_pools_have_independent_limits() {
        let uhd = 3840. * 2160.;
        for (fps, native) in [
            (0., "4"),
            (24., "2"),
            (30., "2"),
            (60., "4"),
            (f64::NAN, "4"),
        ] {
            assert_eq!(d3d_threads(fps, false), native);
            assert_eq!(d3d_threads(fps, true), "1");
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
