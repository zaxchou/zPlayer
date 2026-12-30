//! Select a rendering path once at startup, and size the decoder on each file.
use crate::{Options, mpv::Mpv};

#[cfg(not(windows))]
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
    m.option("demuxer-max-bytes", "12MiB")?;
    m.option("demuxer-max-back-bytes", "2MiB")?;
    m.option("demuxer-readahead-secs", "0.5")?;
    if o.headless {
        m.option("vo", "null")?;
        return m.option("hwdec", "no");
    }
    #[cfg(windows)]
    {
        // WineD3D can accept a D3D11 swap chain but corrupt the actual video.
        // Explicit backend choices still win under Wine.
        let wine = o.zero_copy != Some(true)
            && !o.low_latency
            && !o.auto_hwdec
            && crate::platform::is_wine();
        m.option("vo", "gpu,direct3d")?;
        // Use linear texture filtering to reduce intermediate scaling passes.
        // The default high-quality scaler can allocate several full-size surfaces.
        if !o.quality {
            for key in ["scale", "dscale", "cscale"] {
                m.option(key, "bilinear")?;
            }
            m.option("correct-downscaling", "no")?;
            m.option("linear-downscaling", "no")?;
        }
        if o.software || wine {
            m.option("gpu-api", "opengl")?;
            m.option("gpu-sw", "yes")?;
            return m.option("hwdec", "no");
        }
        if !o.auto_hwdec {
            // Keep decoder surfaces on the renderer's device. Do not probe
            // copy-back decoders if D3D11VA fails. mpv can fall back to software.
            m.option("gpu-api", "d3d11")?;
            m.option("d3d11-flip", "yes")?;
            m.option("hwdec", "d3d11va")?;
            if o.low_latency {
                // Limit queued presents only. Keep the decoder's reference
                // surfaces and its driver-dependent allocation policy intact.
                m.option("swapchain-depth", "1")?;
            }
            if o.zero_copy == Some(true) {
                // Load only the native mapper on the renderer's device. A
                // decoder fallback can still use ordinary software frames.
                m.option("gpu-context", "d3d11")?;
                m.option("gpu-hwdec-interop", "d3d11va")?;
                // Sampling decoder surfaces directly is driver dependent.
                m.option("d3d11va-zero-copy", "yes")?;
            }
            return Ok(());
        }
    }
    #[cfg(not(windows))]
    if cpu_only_x11() && !o.auto_hwdec {
        // Don't initialize Vulkan, LLVM and VA-API just to discard them.
        // Avoid opening a second X connection to probe an unavailable XVideo adaptor.
        m.option("vo", "x11")?;
        m.option("hwdec", "no")?;
        m.option("sws-scaler", "bilinear")?;
        m.option("sws-fast", "yes")?;
        // Some mpv builds use zimg rather than libswscale for X11.
        for (key, value) in [
            ("zimg-scaler", "bilinear"),
            ("zimg-dither", "no"),
            ("zimg-threads", "2"),
        ] {
            let _ = m.option(key, value);
        }
        return Ok(());
    } else {
        m.option("vo", "gpu,xv,x11")?;
    }
    m.option("hwdec", if o.software { "no" } else { "auto-safe" })
}

// A configured option alone proves neither hardware decoding nor a direct
// path to the VO. Report the observed hardware surface, not a GPU copy count.
#[cfg(windows)]
pub fn surface(m: &Mpv) -> &'static str {
    if m.get("hwdec-current") == "d3d11va"
        && m.get("current-vo") == "gpu"
        && m.get("video-out-params/pixelformat") == "d3d11"
    {
        "d3d11"
    } else {
        "other"
    }
}

fn threads(pixels: f64, fps: f64, speed: f64, h264: bool) -> &'static str {
    if pixels <= 0. || fps <= 0. || fps * speed > 60. {
        "0"
    } else if pixels > 1920. * 1088. {
        // Large frame-thread pools add multiple decoded surfaces per core.
        // Keep full parallelism for high refresh rates or workstations.
        if fps * speed > 32. || std::thread::available_parallelism().is_ok_and(|n| n.get() > 6) {
            "0"
        } else if pixels > 4096. * 2160. {
            "4"
        } else {
            "3"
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

pub fn tune_decoder(m: &Mpv) -> f64 {
    // Reuse the demuxer's metadata rather than opening the file twice.
    let video = m.video_hint();
    let choice = video.as_ref().map_or("0", |video| {
        threads(
            video.width * video.height,
            video.fps,
            m.number("speed"),
            video.h264,
        )
    });
    let _ = m.cmd(&["set", "vd-lavc-threads", choice]);
    video.map_or(0., |v| v.width * v.height)
}

// Measure exact positioning separately from keyboard repeat and UI timing.
// The player is paused, so time-pos is stable at each playback restart.
pub fn measure_seeks(m: &mut Mpv) -> Result<(), String> {
    use crate::mpv::Event;
    use std::time::{Duration, Instant};
    let duration = m.number("duration");
    if !duration.is_finite() || duration <= 0. || !m.yes("seekable") || m.number("width") <= 0. {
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
                    println!(
                        "target_s={target:.6} landed_s={landed:.6} error_ms={error:.2} seek_ms={elapsed:.2} decoder={}",
                        m.get("hwdec-current")
                    );
                    break;
                }
                Event::Shutdown | Event::Unload(_) => return Err("定位测试中止".into()),
                Event::Failed(error) => return Err(error),
                Event::Action(key) if key == "quit" => return Err("定位测试中止".into()),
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
    fn scale_threads_with_decode_work() {
        let hd = 1920. * 1080.;
        assert_eq!(threads(hd, 30., 1., true), "1");
        assert_eq!(threads(hd, 30., 1., false), "2");
        assert_eq!(threads(hd, 30., 2., true), "4");
        assert_eq!(threads(hd, 60., 2., true), "0");
        assert!(matches!(threads(hd * 4., 24., 1., true), "3" | "0"));
        assert_eq!(threads(0., 24., 1., true), "0");
        assert_eq!(threads(hd, 0., 1., true), "0");
    }
}
