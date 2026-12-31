//! Parse the public zPlayer 1.3.0 measurement protocol. Never persist stdout.
use super::Result;

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_ascii_whitespace()
        .filter_map(|s| s.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}
fn metric(s: &str, k: &str) -> Result<f64> {
    field(s, k)
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite() && *n >= 0.)
        .ok_or("invalid-metric")
}
fn counter(s: &str, k: &str) -> Option<f64> {
    metric(s, k).ok()
}

pub fn probe(s: &str) -> Result<(u32, u32)> {
    let (w, h) = field(s, "video")
        .and_then(|v| v.split_once('x'))
        .ok_or("missing-video")?;
    match (w.parse(), h.parse()) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 => Ok((w, h)),
        _ => Err("invalid-video"),
    }
}

pub fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let i = sorted.len() / 2;
    let high = *sorted.get(i)?;
    Some(if sorted.len() % 2 == 1 {
        high
    } else {
        sorted[i - 1] * 0.5 + high * 0.5
    })
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Route {
    Native,
    DirectRequest,
    Software,
    CopyBack,
    Converted,
    Other,
    Unknown,
    Changed,
}
impl Route {
    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::DirectRequest => "direct-request",
            Self::Software => "software",
            Self::CopyBack => "copy-back",
            Self::Converted => "converted",
            Self::Other => "other",
            Self::Unknown => "unknown",
            Self::Changed => "changed",
        }
    }
}

fn route(s: &str, decoder: &str, surface: &str, path: &str) -> Route {
    let d = field(s, decoder).unwrap_or("");
    match (d, field(s, surface), field(s, path)) {
        ("no", None | Some("other"), None | Some("software")) => Route::Software,
        ("d3d11va", Some("d3d11"), Some("native")) => Route::Native,
        ("d3d11va", Some("d3d11"), Some("direct-request")) => Route::DirectRequest,
        ("d3d11va", Some("other"), Some("converted")) => Route::Converted,
        (name, _, _) if name.ends_with("-copy") => Route::CopyBack,
        ("", _, _) | ("no" | "d3d11va", _, _) => Route::Unknown,
        _ => Route::Other,
    }
}

#[derive(Debug)]
pub struct Measurement {
    pub route: Route,
    pub texture: &'static str,
    pub restart: f64,
    pub seek: Option<[f64; 3]>,
    pub max_error: Option<f64>,
    pub cpu_s: Option<f64>,
    pub peak: Option<f64>,
    pub play_s: Option<f64>,
    pub play_cpu: Option<f64>,
    pub vo_drop: Option<f64>,
    pub decoder_drop: Option<f64>,
}
impl Measurement {
    pub fn seek_ms(&self) -> Option<f64> {
        self.seek.and_then(|x| median(&x))
    }
    pub fn status(&self) -> &'static str {
        if self.max_error.is_some_and(|e| e > 40.) {
            "error-over-40ms"
        } else if matches!(self.route, Route::Changed | Route::Unknown) {
            "check-path"
        } else if self.vo_drop.unwrap_or(0.) > 0. || self.decoder_drop.unwrap_or(0.) > 0. {
            "drops"
        } else if self.play_s.is_some() && (self.vo_drop.is_none() || self.decoder_drop.is_none()) {
            "missing-drop-counters"
        } else {
            "ok"
        }
    }
}

pub fn parse(
    s: &str,
    play: bool,
    direct: bool,
    lean: bool,
    size: (u32, u32),
) -> Result<Measurement> {
    let first = s
        .lines()
        .find(|s| field(s, "restart_ms").is_some())
        .ok_or("missing-start")?;
    if metric(first, "width")? != size.0 as f64 || metric(first, "height")? != size.1 as f64 {
        return Err("size-changed");
    }
    if cfg!(windows) || field(first, "zero_copy_requested").is_some() || direct {
        let expected = if direct { "true" } else { "false" };
        if field(first, "zero_copy_requested") != Some(expected) {
            return Err("mapper-mismatch");
        }
    }
    if lean && field(first, "extra_frames") != Some("5") {
        return Err("pool-mismatch");
    }
    let mut m = Measurement {
        route: route(first, "hwdec", "surface", "surface_path"),
        texture: match field(first, "texture") {
            Some("nv12") => "nv12",
            Some("p010") => "p010",
            _ => "unknown",
        },
        restart: metric(first, "restart_ms")?,
        seek: None,
        max_error: None,
        cpu_s: counter(s, if play { "cpu_s" } else { "seek_cpu_total_s" }),
        peak: counter(s, "peak_working_set_mib"),
        play_s: None,
        play_cpu: None,
        vo_drop: None,
        decoder_drop: None,
    };
    if play {
        let end = s
            .lines()
            .find(|s| field(s, "play_s").is_some())
            .ok_or("incomplete-playback")?;
        if route(end, "hwdec_end", "surface_end", "surface_end_path") != m.route {
            m.route = Route::Changed
        }
        m.play_s = Some(metric(end, "play_s")?);
        m.play_cpu = counter(end, "play_cpu_pct");
        m.vo_drop = counter(end, "vo_drop");
        m.decoder_drop = counter(end, "decoder_drop");
    } else {
        let mut points = s.lines().filter(|s| s.starts_with("target_s="));
        let mut times = [0.; 3];
        let mut max_error = 0_f64;
        for t in &mut times {
            let line = points.next().ok_or("missing-seek")?;
            *t = metric(line, "seek_ms")?;
            let err = metric(line, "error_ms")?;
            if ((metric(line, "target_s")? - metric(line, "landed_s")?).abs() * 1000. - err).abs()
                > 0.01
            {
                return Err("inconsistent-error");
            }
            max_error = max_error.max(err);
            if route(line, "decoder", "seek_surface", "seek_surface_path") != m.route {
                m.route = Route::Changed
            }
        }
        if points.next().is_some() {
            return Err("extra-seek");
        }
        m.seek = Some(times);
        m.max_error = Some(max_error);
    }
    Ok(m)
}
