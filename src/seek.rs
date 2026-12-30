//! An isolated key press seeks exactly. During auto-repeat, preview keyframes
//! and resolve the final target once, independent of the preview timestamps.
use crate::mpv::Mpv;
use std::time::{Duration, Instant};

const PREVIEW: Duration = Duration::from_millis(120);
const QUIET: Duration = Duration::from_millis(65);

#[derive(Default)]
pub struct Seeks {
    target: f64,
    last: Option<Instant>,
    pub due: Option<Instant>,
}

impl Seeks {
    fn push(
        &mut self,
        now: Instant,
        seconds: i32,
        duration: f64,
        pos: impl FnOnce() -> f64,
    ) -> Option<&'static str> {
        let fresh = self
            .last
            .is_none_or(|at| self.due.is_none() && now >= at + PREVIEW);
        if fresh {
            self.target = pos();
        }
        self.target = (self.target + f64::from(seconds)).clamp(0., duration);
        if fresh {
            self.last = Some(now);
            return Some("absolute+exact");
        }
        self.due = Some(now + QUIET);
        if self.last.is_some_and(|at| now >= at + PREVIEW) {
            self.last = Some(now);
            return Some("absolute+keyframes");
        }
        None
    }

    pub fn step(&mut self, m: &Mpv, seconds: i32) -> Result<(), String> {
        let duration = m.controls.duration;
        if !duration.is_finite() || duration <= 0. {
            *self = Self::default();
            return m.cmd(&["seek", &seconds.to_string(), "relative+exact"]);
        }
        if let Some(mode) = self.push(Instant::now(), seconds, duration, || m.time_pos()) {
            m.cmd(&["seek", &self.target.to_string(), mode])?;
        }
        Ok(())
    }

    pub fn flush(&mut self, m: &Mpv) -> Result<(), String> {
        if self.due.take().is_some() {
            self.last = None;
            m.cmd(&["seek", &self.target.to_string(), "absolute+exact"])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immediate_taps_and_clamped_reversals() {
        let t = Instant::now();
        let mut s = Seeks::default();
        assert_eq!(s.push(t, -5, 60., || 2.), Some("absolute+exact"));
        assert_eq!(s.due, None);
        assert_eq!(s.target, 0.);
        assert_eq!(s.push(t + PREVIEW, 5, 60., || 59.), Some("absolute+exact"));
        assert_eq!(s.target, 60.);
        assert_eq!(s.push(t + PREVIEW, -5, 60., || panic!()), None);
        assert_eq!(s.target, 55.);
        assert_eq!(s.due, Some(t + PREVIEW + QUIET));
    }

    #[test]
    fn held_keys_do_not_accumulate_keyframe_error() {
        let mut s = Seeks::default();
        let t = Instant::now();
        let mut calls = 0;
        for i in 0..30 {
            let now = t + Duration::from_millis(i * 30);
            if let Some(mode) = s.push(now, -3, 160., || {
                assert_eq!(i, 0);
                120.
            }) {
                assert_eq!(
                    mode,
                    if i == 0 {
                        "absolute+exact"
                    } else {
                        "absolute+keyframes"
                    }
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 8);
        assert_eq!(s.target, 30.);
        assert_eq!(s.due, Some(t + Duration::from_millis(870) + QUIET));
    }
}
