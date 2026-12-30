//! An isolated key press seeks exactly. During auto-repeat, preview keyframes
//! and resolve the final target once, independent of the preview timestamps.
use crate::mpv::Mpv;
use std::time::{Duration, Instant};

const PREVIEW: Duration = Duration::from_millis(120);
const QUIET: Duration = Duration::from_millis(50);
const UHD_PREVIEW: Duration = Duration::from_millis(230);

#[derive(Debug, PartialEq)]
enum Mode {
    Exact,
    Preview,
}

#[derive(Default)]
pub struct Seeks {
    target: f64,
    awaiting: bool,
    large: bool,
    defer_first: bool,
    last: Option<Instant>,
    preview: Option<Instant>,
    pub due: Option<Instant>,
}

impl Seeks {
    pub fn configure(&mut self, pixels: f64, software: impl FnOnce() -> bool) {
        self.large = pixels > 1920. * 1088.;
        // Only query the actual decoder after the first frame, and only
        // when the stream is larger than DCI 4K.
        self.defer_first = pixels > 4096. * 2160. && software();
    }

    pub fn clear(&mut self) {
        *self = Self {
            large: self.large,
            defer_first: self.defer_first,
            ..Self::default()
        };
    }

    fn push(
        &mut self,
        now: Instant,
        seconds: i32,
        duration: f64,
        pos: impl FnOnce() -> f64,
    ) -> Option<Mode> {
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
            if self.defer_first {
                // On 8K software decoding even starting the first GOP can
                // stall input. Let a quick second tap select a preview first.
                self.due = Some(now + Duration::from_millis(42));
                return None;
            }
            return Some(Mode::Exact);
        }
        // Interrupt the expensive first GOP on the first repeat. Avoid
        // back-to-back UHD previews competing with the definitive seek.
        let first_repeat = self
            .preview
            .is_none_or(|at| self.last.is_some_and(|last| last > at));
        let preview = if self.large {
            // Driver stalls can leave gaps between repeat events. Keep a
            // separate cooldown even if a quiet timer just expired.
            let ready = self.preview.is_none_or(|at| now >= at + UHD_PREVIEW);
            ready
                && ((first_repeat && self.awaiting)
                    || self.last.is_some_and(|at| now >= at + UHD_PREVIEW))
        } else {
            self.last.is_some_and(|at| now >= at + PREVIEW)
        };
        if preview {
            self.last = Some(now);
            self.preview = Some(now);
        }
        // Don't finalize a partial burst while the first UHD frame is
        // blocking delivery of keyboard events from the playback core.
        let mut due = now + QUIET;
        if self.large {
            if let Some(at) = self.preview {
                due = due.max(at + Duration::from_millis(85));
            }
        }
        self.due = Some(due);
        if preview {
            return Some(Mode::Preview);
        }
        None
    }

    pub fn step(&mut self, m: &Mpv, seconds: i32) -> Result<(), String> {
        let duration = m.controls.duration;
        if !duration.is_finite() || duration <= 0. {
            self.clear();
            return m.cmd(&["seek", &seconds.to_string(), "relative+exact"]);
        }
        if let Some(mode) = self.push(Instant::now(), seconds, duration, || m.time_pos()) {
            match mode {
                Mode::Exact => m.seek_exact(self.target)?,
                Mode::Preview => {
                    m.cmd(&["seek", &self.target.to_string(), "absolute+keyframes"])?
                }
            }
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
            m.seek_exact(self.target)?;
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
        assert_eq!(s.push(t, -5, 60., || 2.), Some(Mode::Exact));
        assert_eq!(s.due, None);
        assert_eq!(s.target, 0.);
        s.restarted(|| 0.);
        assert_eq!(s.push(t + PREVIEW, 5, 60., || 59.), Some(Mode::Exact));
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
    fn uhd_interrupts_first_seek_but_limits_decoded_previews() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || panic!());
        let t = Instant::now();
        let mut previews = Vec::new();
        for i in 0..11 {
            if s.push(t + Duration::from_millis(i * 30), 3, 60., || 0.) == Some(Mode::Preview) {
                previews.push(i);
            }
        }
        assert_eq!(previews, [1, 9]);
        assert_eq!(s.target, 33.);
        assert_eq!(s.due, Some(t + Duration::from_millis(355)));
        assert!(s.finish(s.due.unwrap()));
        assert!(!s.finish(t + Duration::from_secs(1)));
        s.clear();
        assert!(s.large);
        assert_eq!(s.due, None);
    }

    #[test]
    fn only_oversized_software_streams_coalesce_the_first_pair() {
        let t = Instant::now();
        for software in [true, false] {
            let mut s = Seeks::default();
            s.configure(7680. * 4320., || software);
            s.clear();
            assert_eq!(s.push(t, 3, 60., || 1.), (!software).then_some(Mode::Exact));
            assert_eq!(s.due.is_some(), software);
            assert_eq!(
                s.push(t + Duration::from_millis(30), 3, 60., || panic!()),
                Some(Mode::Preview)
            );
            assert_eq!(s.target, 7.);
            assert!(s.finish(s.due.unwrap()));
        }
    }

    #[test]
    fn delayed_repeat_cannot_start_a_second_uhd_preview() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || panic!());
        let t = Instant::now();
        s.push(t, 3, 60., || 0.);
        assert_eq!(s.push(t + QUIET, 3, 60., || 0.), Some(Mode::Preview));
        assert!(s.finish(s.due.unwrap()));
        assert_eq!(
            s.push(t + Duration::from_millis(150), 3, 60., || panic!()),
            None
        );
        assert_eq!(s.target, 9.);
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
                assert_eq!(mode, if i == 0 { Mode::Exact } else { Mode::Preview });
                calls += 1;
            }
        }
        assert_eq!(calls, 8);
        assert_eq!(s.target, 30.);
        assert_eq!(s.due, Some(t + Duration::from_millis(870) + QUIET));
    }
}
