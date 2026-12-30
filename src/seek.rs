//! An isolated key press seeks exactly. During auto-repeat, preview keyframes
//! and resolve the final target once, independent of the preview timestamps.
use crate::mpv::Mpv;
use std::time::{Duration, Instant};

const PREVIEW: Duration = Duration::from_millis(120);
const QUIET: Duration = Duration::from_millis(65);

#[derive(Default)]
pub struct Seeks {
    target: f64,
    awaiting: bool,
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
        // The last command may still be queued while mpv decodes a long GOP.
        // time-pos can describe the previous seek until a matching restart.
        // Broken timestamps or a rejected seek must not pin the anchor indefinitely.
        let expired = self
            .last
            .is_some_and(|at| now >= at + Duration::from_secs(5));
        if fresh && (!self.awaiting || expired) {
            self.target = pos();
        }
        self.target = (self.target + f64::from(seconds)).clamp(0., duration);
        if fresh {
            self.awaiting = true;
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

    pub fn restarted(&mut self, position: impl FnOnce() -> f64) {
        // A preview or a superseded exact seek can finish after the next
        // command was submitted. Only release the anchor at the final target.
        if self.awaiting && self.due.is_none() && (position() - self.target).abs() < 0.5 {
            self.awaiting = false;
        }
    }

    fn finish(&mut self, now: Instant) -> bool {
        if self.due.take().is_none() {
            return false;
        }
        self.last = Some(now);
        self.awaiting = true;
        true
    }

    pub fn flush(&mut self, m: &Mpv) -> Result<(), String> {
        if self.finish(Instant::now()) {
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
        s.restarted(|| 0.);
        assert_eq!(s.push(t + PREVIEW, 5, 60., || 59.), Some("absolute+exact"));
        assert_eq!(s.target, 60.);
        assert_eq!(s.push(t + PREVIEW, -5, 60., || panic!()), None);
        assert_eq!(s.target, 55.);
        assert_eq!(s.due, Some(t + PREVIEW + QUIET));
    }

    #[test]
    fn late_keys_keep_the_target_across_timer_and_stale_restart() {
        let t = Instant::now();
        let mut s = Seeks::default();
        let at = |ms| t + Duration::from_millis(ms);
        s.push(t, -3, 60., || 36.);
        s.push(at(34), -3, 60., || panic!());
        assert!(s.finish(at(100)));
        s.restarted(|| 33.);
        for ms in [108, 112, 146, 175, 206, 237] {
            s.push(at(ms), -3, 60., || panic!("stale time-pos"));
        }
        assert!(s.finish(at(302)));
        assert_eq!(s.target, 12.);
        s.restarted(|| 15.);
        s.push(at(500), -3, 60., || panic!("superseded seek"));
        assert_eq!(s.target, 9.);
        s.restarted(|| 9.04);
        s.push(at(2000), 3, 60., || 10.5);
        assert_eq!(s.target, 13.5);
        s.push(at(8000), 3, 60., || 18.);
        assert_eq!(s.target, 21.);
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
