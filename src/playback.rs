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
        let wine = !o.zero_copy && !o.auto_hwdec && crate::platform::is_wine();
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
            if o.zero_copy {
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

pub fn tune_decoder(m: &Mpv) {
    // Reuse the demuxer's metadata rather than opening the file twice.
    let mut choice = "0";
    for i in 0..(m.number("track-list/count") as usize).min(32) {
        let key = format!("track-list/{i}");
        if m.get(&format!("{key}/type")) == "video" && !m.yes(&format!("{key}/albumart")) {
            let num = |name: &str| m.number(&format!("{key}/{name}"));
            choice = threads(
                num("demux-w") * num("demux-h"),
                num("demux-fps"),
                m.number("speed"),
                m.get(&format!("{key}/codec")) == "h264",
            );
            break;
        }
    }
    let _ = m.cmd(&["set", "vd-lavc-threads", choice]);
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
