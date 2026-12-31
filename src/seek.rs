//! An isolated key press seeks exactly. During auto-repeat, preview keyframes
//! and resolve the final target once, independent of the preview timestamps.
use crate::mpv::Mpv;
use std::time::{Duration, Instant};

// Recover if a window loses focus and its backend never sends key-up.
const RELEASE_TIMEOUT: Duration = Duration::from_millis(400);
const PREVIEW: Duration = Duration::from_millis(120);
const QUIET: Duration = Duration::from_millis(50);
const UHD_PREVIEW: Duration = Duration::from_millis(230);

#[derive(Debug, PartialEq)]
enum Mode {
    Exact,
    Preview,
}

// Only learn from completed, paused keyframe requests. No file scan or
// background work. A match can suppress a preview, never the final seek.
#[derive(Default)]
struct Keyframes {
    ranges: Vec<(f64, f64)>,
    shown: Option<f64>,
    pending: Option<f64>,
    ambiguous: bool,
}

impl Keyframes {
    fn request(&mut self, target: f64, paused: bool) -> bool {
        if paused
            && self.shown.is_some_and(|shown| {
                self.ranges
                    .iter()
                    .any(|&(start, end)| shown == start && (start..=end).contains(&target))
            })
        {
            return false;
        }
        self.shown = None;
        // Multiple outstanding requests cannot be paired with a restart.
        self.ambiguous |= self.pending.is_some() || !paused;
        self.pending = if !self.ambiguous && target.is_finite() && target >= 0. {
            Some(target)
        } else {
            None
        };
        true
    }

    fn landed(&mut self, pos: impl FnOnce() -> f64) {
        let Some(target) = self.pending.take() else {
            return;
        };
        let frame = pos();
        if frame < 0. || !(0. ..=30.).contains(&(target - frame)) {
            return;
        }
        self.shown = Some(frame);
        if let Some((_, end)) = self.ranges.iter_mut().find(|e| e.0 == frame) {
            *end = end.max(target);
        } else {
            if self.ranges.len() == 32 {
                self.ranges.remove(0);
            }
            self.ranges.push((frame, target));
        }
    }

    fn invalidate(&mut self) {
        self.pending = None;
        self.ambiguous = false;
        self.shown = None;
    }
}

#[derive(Default)]
pub struct Seeks {
    frames: Keyframes,
    target: f64,
    // Valid only while a burst has yet to send its first decoder request.
    unsent_from: Option<f64>,
    awaiting: bool,
    held: bool,
    large: bool,
    software_uhd: bool,
    defer_first: bool,
    // Last step in a burst, distinct from the last decoder submission.
    last_step: Option<Instant>,
    previous_gap: Duration,
    // Learn only from recent multi-step taps, never from key auto-repeat.
    burst_window: Duration,
    last: Option<Instant>,
    preview: Option<Instant>,
    pub due: Option<Instant>,
}

impl Seeks {
    pub fn configure(&mut self, pixels: f64, software: impl FnOnce() -> bool) {
        self.large = pixels > 1920. * 1088.;
        // Wait for the negotiated decoder. A hardware request alone is not
        // enough: large or unsupported profiles may fall back to software.
        let slow = self.large && software();
        if slow != self.software_uhd {
            // Keep pending input, but do not transfer the old decoder's
            // coalescing window across a device reset or software fallback.
            self.burst_window = Duration::ZERO;
            self.previous_gap = Duration::ZERO;
        }
        self.software_uhd = slow;
        self.defer_first = self.software_uhd && pixels > 4096. * 2160.;
    }

    pub fn drag_interval(&self) -> Duration {
        // Keep pointer feedback independent of expensive preview decoding.
        if self.software_uhd {
            UHD_PREVIEW
        } else if self.large {
            PREVIEW
        } else {
            Duration::from_millis(90)
        }
    }

    pub fn clear(&mut self) {
        *self = Self {
            frames: Keyframes {
                ranges: std::mem::take(&mut self.frames.ranges),
                ..Default::default()
            },
            large: self.large,
            software_uhd: self.software_uhd,
            defer_first: self.defer_first,
            ..Self::default()
        };
    }

    pub fn key(&mut self, repeated: bool, now: Instant) {
        if self.held && !repeated && self.due.is_some() {
            self.due = Some(now);
        }
        self.held = repeated && self.last.is_some();
    }

    fn push(
        &mut self,
        now: Instant,
        seconds: i32,
        duration: f64,
        pos: impl FnOnce() -> f64,
    ) -> Option<Mode> {
        let fresh = !self.held
            && self
                .last
                .is_none_or(|at| self.due.is_none() && now >= at + PREVIEW);
        // The last command may still be queued while mpv decodes a long GOP.
        // time-pos can describe the previous seek until a matching restart.
        // Broken timestamps or a rejected seek must not pin the anchor indefinitely.
        let expired = self
            .last
            .is_some_and(|at| now >= at + Duration::from_secs(5));
        let anchored = fresh && !self.awaiting;
        if fresh {
            self.unsent_from = None;
        }
        if anchored || (fresh && expired) {
            self.target = pos();
        }
        let next = (self.target + f64::from(seconds)).clamp(0., duration);
        // Don't keep restarting the decoder while holding against an edge.
        // If an exact request is still due, preserve that request.
        if next == self.target {
            if self.held && self.due.is_some() {
                self.due = Some(now + RELEASE_TIMEOUT);
            }
            return None;
        }
        let cadence = self
            .last_step
            .replace(now)
            .map(|at| now.saturating_duration_since(at));
        let origin = self.target;
        self.target = next;
        if fresh {
            self.previous_gap = Duration::ZERO;
            self.awaiting = true;
            let window = if self.software_uhd
                && !self.burst_window.is_zero()
                && cadence.is_some_and(|gap| gap < Duration::from_secs(8))
            {
                self.burst_window
            } else if self.defer_first {
                // Let a 75 ms tap pair coalesce before decoding a full 8K GOP.
                Duration::from_millis(88)
            } else {
                Duration::ZERO
            };
            self.burst_window = Duration::ZERO;
            self.last = Some(now);
            if !window.is_zero() {
                // Coalesce the initial key pair before starting a long GOP.
                // Native decoding and small streams still seek immediately.
                if anchored {
                    self.unsent_from = Some(origin);
                }
                self.due = Some(now + window);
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
            let cooldown = if self.software_uhd {
                // A second preview near the end of a short burst can occupy
                // the decoder just as the final accurate request arrives.
                Duration::from_millis(350)
            } else {
                UHD_PREVIEW
            };
            let ready = self.preview.is_none_or(|at| now >= at + cooldown);
            // For a short software burst we have not submitted anything yet.
            // A preview would only block the definitive seek. Longer holds
            // still receive feedback, including when the first GOP is slow.
            // For deliberate 8K taps one early keyframe is cheap compared
            // to seconds of decoding without visual feedback. Start it on
            // the second tap, never just before the end of a short burst.
            let slow_taps =
                self.defer_first && !self.held && cadence.is_some_and(|gap| gap > QUIET);
            let interval = if slow_taps { QUIET } else { UHD_PREVIEW };
            let sustained =
                !self.defer_first || self.held || self.last.is_some_and(|at| now >= at + interval);
            ready
                && sustained
                && ((first_repeat && self.awaiting)
                    || self.last.is_some_and(|at| now >= at + UHD_PREVIEW))
        } else {
            self.last.is_some_and(|at| now >= at + PREVIEW)
        };
        if preview {
            self.last = Some(now);
            self.preview = Some(now);
        }
        // A partial UHD software seek may take longer than the entire burst.
        // On 8K a busy decoder can deliver two keystrokes together. Remember
        // one more interval so the short gap doesn't trigger a premature seek.
        let quiet = if self.software_uhd {
            let gap = cadence.unwrap_or_default();
            let budget = if self.defer_first {
                gap.max(std::mem::replace(&mut self.previous_gap, gap))
            } else {
                gap
            };
            let quiet =
                (budget + Duration::from_millis(18)).clamp(QUIET, Duration::from_millis(110));
            if !self.held && gap <= Duration::from_millis(110) {
                self.burst_window = self.burst_window.max(quiet);
            }
            quiet
        } else {
            QUIET
        };
        let mut due = now + quiet;
        if self.large {
            if let Some(at) = self.preview {
                due = due.max(at + Duration::from_millis(85));
            }
        }
        self.due = Some(if self.held {
            now + RELEASE_TIMEOUT
        } else {
            due
        });
        if preview {
            return Some(Mode::Preview);
        }
        None
    }

    fn point(&mut self, seconds: f64, now: Instant) {
        self.clear();
        self.target = seconds;
        self.last = Some(now);
        self.awaiting = true;
    }

    // The frame on screen may still be a drag preview when a key or a
    // native close arrives. Retain the subpixel target until restart.
    pub fn release(&mut self, m: &Mpv, seconds: f64) -> Result<(), String> {
        // A paused long-GOP clip can spend seconds decoding the same
        // frame again after a second click. Only elide an exact match at
        // rest. Never trust an estimated timestamp during a pending seek.
        if m.controls.paused
            && !m.controls.ended
            && seconds > 0.
            && (m.time_pos() - seconds).abs() < 0.000_001
            && !m.yes(c"seeking")
        {
            self.clear();
            return Ok(());
        }
        m.seek_exact(seconds)?;
        self.point(seconds, Instant::now());
        Ok(())
    }

    pub fn drag(&mut self, m: &Mpv, percent: f64) -> Result<(), String> {
        let seconds = m.controls.duration * percent / 100.;
        if self.frames.request(seconds, m.controls.paused) {
            m.cmd(&["seek", &percent.to_string(), "absolute-percent+keyframes"])
                .inspect_err(|_| self.frames.invalidate())?;
        }
        Ok(())
    }

    // A paused user can reverse the first step before any work was sent.
    // A held key, a changing clock or an outstanding decode must still seek.
    fn cancelled_pair(&mut self, paused: bool, stable: impl FnOnce(f64) -> bool) -> bool {
        if paused
            && !self.held
            && self
                .unsent_from
                .is_some_and(|p| (p - self.target).abs() < 0.000_001 && stable(p))
        {
            self.clear();
            return true;
        }
        false
    }

    pub fn step(&mut self, m: &Mpv, seconds: i32) -> Result<(), String> {
        let duration = m.controls.duration;
        if !duration.is_finite() || duration <= 0. {
            self.clear();
            return m.cmd(&["seek", &seconds.to_string(), "relative+exact"]);
        }
        let mode = self.push(Instant::now(), seconds, duration, || m.time_pos());
        if self.cancelled_pair(m.controls.paused && !m.controls.ended, |origin| {
            (m.time_pos() - origin).abs() < 0.000_001 && !m.yes(c"seeking")
        }) {
            return Ok(());
        }
        if let Some(mode) = mode {
            self.unsent_from = None;
            match mode {
                Mode::Exact => {
                    self.frames.invalidate();
                    m.seek_exact(self.target).inspect_err(|_| self.clear())?;
                }
                Mode::Preview => {
                    if self.frames.request(self.target, m.controls.paused) {
                        m.cmd(&["seek", &self.target.to_string(), "absolute+keyframes"])
                            .inspect_err(|_| self.frames.invalidate())?;
                    }
                }
            }
        }
        Ok(())
    }

    // A quit can arrive before the debounce timer or while a long GOP is
    // decoding. Persist the intended point without forcing an extra decode.
    pub fn exit_target(&self, now: Instant) -> Option<f64> {
        let recent = self
            .last
            .is_some_and(|at| now < at + Duration::from_secs(5));
        (self.due.is_some() || (self.awaiting && recent)).then_some(self.target)
    }

    pub fn restarted(&mut self, position: impl FnOnce() -> f64) {
        // A preview or a superseded exact seek can finish after the next
        // command was submitted. Only release the anchor at the final target.
        if self.frames.pending.is_some() {
            self.frames.landed(position);
        } else if self.awaiting && self.due.is_none() && (position() - self.target).abs() < 0.5 {
            self.awaiting = false;
        }
    }

    fn finish(&mut self, now: Instant) -> bool {
        if self.due.take().is_none() {
            return false;
        }
        self.frames.invalidate();
        self.unsent_from = None;
        self.held = false;
        self.last = Some(now);
        self.awaiting = true;
        true
    }

    pub fn flush(&mut self, m: &Mpv) -> Result<(), String> {
        if self.finish(Instant::now()) {
            m.seek_exact(self.target).inspect_err(|_| self.clear())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_keyframes_are_bounded_and_never_replace_the_final_seek() {
        let mut s = Seeks::default();
        let f = &mut s.frames;
        assert!(f.request(49., true));
        f.landed(|| 40.);
        assert!(!f.request(41., true));
        assert!(f.request(39., true));
        f.landed(|| 30.);
        assert!(f.request(43., true));
        f.landed(|| 40.);
        assert!(!f.request(48., true));
        assert!(f.request(48., false));
        f.landed(|| panic!());
        f.invalidate(); // pause starts a fresh gesture
        for i in 0..100 {
            let n = f64::from(i + 100);
            assert!(f.request(n + 0.5, true));
            f.landed(|| n);
        }
        assert_eq!(f.ranges.len(), 32);
        s.due = Some(Instant::now());
        s.target = 199.25;
        assert!(s.finish(Instant::now()));
        assert_eq!(s.target, 199.25);
        assert!(s.frames.request(199.25, true));
        s.clear();
        s.restarted(|| panic!());
    }
    #[test]
    fn reject_unpaired_and_invalid_preview_points() {
        let mut f = Keyframes::default();
        for bad in [f64::NAN, -1., 15., f64::INFINITY] {
            assert!(f.request(10., true));
            f.landed(|| bad);
        }
        assert!(f.request(10., true));
        assert!(f.request(11., true));
        f.landed(|| panic!());
        assert!(f.ranges.is_empty());
    }
    #[test]
    fn arrow_or_close_after_drag_uses_the_pointer_not_the_preview() {
        let mut s = Seeks::default();
        let t = Instant::now();
        assert!(s.frames.request(136.47, true));
        s.point(136.47, t);
        s.restarted(|| 130.);
        assert_eq!(s.exit_target(t), Some(136.47));
        s.push(t + Duration::from_millis(250), -3, 240., || {
            panic!("read stale preview")
        });
        assert_eq!(s.exit_target(t), Some(133.47));
        s.restarted(|| 133.48);
        assert_eq!(s.exit_target(t), None);
    }

    #[test]
    fn immediate_exit_keeps_the_last_request_only_until_it_lands() {
        let mut seeks = Seeks::default();
        let t = Instant::now();
        assert_eq!(seeks.exit_target(t), None);
        seeks.push(t, 5, 90., || 10.);
        seeks.push(t, 5, 90., || panic!());
        assert_eq!(seeks.exit_target(t), Some(20.));
        assert!(seeks.finish(t + QUIET));
        seeks.restarted(|| 15.);
        assert_eq!(seeks.exit_target(t + PREVIEW), Some(20.));
        assert_eq!(seeks.exit_target(t + Duration::from_secs(6)), None);
        seeks.restarted(|| 20.);
        assert_eq!(seeks.exit_target(t + PREVIEW), None);
    }

    #[test]
    fn switching_backends_drops_only_old_timing() {
        let mut s = Seeks::default();
        let pixels = 7680. * 4320.;
        s.configure(pixels, || true);
        let now = Instant::now();
        s.push(now, 3, 100., || 10.);
        s.push(now + Duration::from_millis(75), 3, 100., || panic!());
        let pending = s.due;
        assert!(pending.is_some() && !s.burst_window.is_zero());
        s.configure(pixels, || true);
        assert!(!s.burst_window.is_zero());
        s.configure(pixels, || false);
        assert!(s.burst_window.is_zero() && s.previous_gap.is_zero());
        assert_eq!(s.due, pending);
        assert_eq!(s.target, 16.);
    }

    #[test]
    fn fallback_keeps_the_pending_target_and_changes_preview_cost() {
        let mut seeks = Seeks::default();
        let t = Instant::now();
        let pixels = 7680. * 4320.;
        seeks.configure(pixels, || false);
        assert_eq!(seeks.drag_interval(), PREVIEW);
        assert_eq!(seeks.push(t, 3, 120., || 30.), Some(Mode::Exact));
        seeks.key(true, t + PREVIEW);
        seeks.push(t + PREVIEW, 3, 120., || panic!());
        seeks.configure(pixels, || true);
        assert!(seeks.defer_first);
        assert_eq!(seeks.drag_interval(), UHD_PREVIEW);
        assert!(seeks.finish(t + UHD_PREVIEW));
        assert_eq!(seeks.target, 36.);
        seeks.configure(pixels, || false);
        assert!(!seeks.defer_first);
        assert_eq!(seeks.drag_interval(), PREVIEW);
        seeks.configure(1920. * 1080., || panic!());
    }

    #[test]
    fn key_release_finalizes_a_hold_even_with_stalled_repeat_delivery() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || false);
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!(s.push(t, 3, 60., || 0.), Some(Mode::Exact));
        s.restarted(|| 3.);
        for ms in [220, 260, 450, 700] {
            s.key(true, at(ms));
            assert_ne!(s.push(at(ms), 3, 60., || panic!()), Some(Mode::Exact));
            assert_eq!(s.due, Some(at(ms) + RELEASE_TIMEOUT));
        }
        s.key(false, at(705));
        assert_eq!(s.due, Some(at(705)));
        assert!(s.finish(at(705)));
        assert!(!s.finish(at(706)));
        assert_eq!(s.target, 15.);
    }

    #[test]
    fn edge_repeat_preserves_the_target_and_taps_keep_their_debounce() {
        let mut s = Seeks::default();
        let t = Instant::now();
        s.push(t, 3, 10., || 2.);
        s.push(t, 3, 10., || panic!());
        s.key(false, t);
        assert_eq!(s.due, Some(t + QUIET));
        s.key(true, t);
        s.push(t, 3, 10., || panic!());
        assert_eq!(s.target, 10.);
        s.key(true, t + PREVIEW);
        assert_eq!(s.push(t + PREVIEW, 3, 10., || panic!()), None);
        assert!(s.finish(t + PREVIEW + RELEASE_TIMEOUT));
        assert!(!s.held);
    }

    #[test]
    fn edge_taps_preserve_pending_deadlines_and_direction_changes() {
        let t = Instant::now();
        for (start, step) in [(0., -3), (60., 3)] {
            let mut s = Seeks::default();
            s.configure(7680. * 4320., || true);
            assert_eq!(s.push(t, step, 60., || start), None);
            assert_eq!(s.exit_target(t), None);
            let inside = start - f64::from(step);
            s.push(t, step, 60., || inside);
            let due = s.due;
            assert!(due.is_some());
            assert_eq!(s.push(t, step, 60., || panic!()), None);
            assert_eq!(s.due, due);
            assert_eq!(s.exit_target(t), Some(start));
            s.push(t, -step, 60., || panic!());
            assert_eq!(s.exit_target(t), Some(inside));
            assert!(s.finish(t));
            s.restarted(|| start);
            assert_eq!(s.exit_target(t), Some(inside));
            s.restarted(|| inside);
            assert_eq!(s.exit_target(t), None);
        }
    }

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
    fn uhd_taps_track_cadence_without_delaying_first_tap_or_release() {
        let t = Instant::now();
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || true);
        assert_eq!(s.push(t, 3, 60., || 0.), Some(Mode::Exact));
        for i in 1..6 {
            let at = t + Duration::from_millis(75 * i);
            assert_ne!(s.push(at, 3, 60., || panic!()), Some(Mode::Exact));
            assert_eq!(s.due, Some(at + Duration::from_millis(93)));
        }
        let at = t + Duration::from_millis(450);
        s.key(true, at);
        s.push(at, 3, 60., || panic!());
        s.key(false, at);
        assert_eq!(s.due, Some(at));
        assert!(s.finish(at));
        assert_eq!(s.target, 21.);
    }

    #[test]
    fn uhd_interrupts_first_seek_but_limits_decoded_previews() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || false);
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
    fn eight_k_coalesces_bunched_keys_and_resets_between_bursts() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || true);
        assert_eq!(s.push(t, 3, 90., || 1.), None);
        assert_eq!(s.due, Some(at(88)));
        for ms in [75, 150, 151, 225, 300] {
            assert_eq!(
                s.push(at(ms), 3, 90., || panic!()),
                (ms == 75).then_some(Mode::Preview)
            );
            assert!(s.due.unwrap() >= at(ms + 90));
            assert!(s.due.unwrap() <= at(ms + 110));
        }
        assert!(s.finish(at(410)));
        assert_eq!(s.target, 19.);
        s.restarted(|| 19.);
        s.push(at(800), -3, 90., || 16.);
        s.push(at(830), -3, 90., || panic!());
        assert_eq!(s.due, Some(at(880)));
        assert_eq!(s.target, 10.);
    }

    #[test]
    fn short_software_bursts_skip_both_the_first_gop_and_the_preview() {
        let t = Instant::now();
        for pixels in [5120. * 2880., 7680. * 4320.] {
            let mut s = Seeks::default();
            s.configure(pixels, || true);
            s.clear();
            assert_eq!(s.drag_interval(), UHD_PREVIEW);
            assert_eq!(s.push(t, 3, 60., || 1.), None);
            assert_eq!(s.due, Some(t + Duration::from_millis(88)));
            assert_eq!(
                s.push(t + Duration::from_millis(30), 3, 60., || panic!()),
                None
            );
            assert_eq!(s.target, 7.);
            assert!(s.finish(s.due.unwrap()));
            assert!(!s.finish(t + PREVIEW));
        }
    }

    #[test]
    fn paused_8k_pair_only_cancels_before_any_submission() {
        let t = Instant::now();
        for gap in [25, 75] {
            for (paused, same) in [(true, true), (false, true), (true, false)] {
                let mut s = Seeks::default();
                s.configure(7680. * 4320., || true);
                assert_eq!(s.push(t, 3, 90., || 15.5), None);
                assert!(!s.cancelled_pair(paused, |_| panic!()));
                s.push(t + Duration::from_millis(gap), -3, 90., || panic!());
                assert_eq!(
                    s.cancelled_pair(paused, |p| same && p == 15.5),
                    paused && same
                );
                assert_eq!(s.finish(t + UHD_PREVIEW), !(paused && same));
                assert!(s.unsent_from.is_none());
            }
        }
    }

    #[test]
    fn reverse_burst_learns_the_previous_cadence_only_for_software_uhd() {
        for sw in [true, false] {
            let t = Instant::now();
            let at = |ms| t + Duration::from_millis(ms);
            let mut s = Seeks::default();
            s.configure(3840. * 2160., || sw);
            assert_eq!(s.push(t, 3, 60., || 0.), Some(Mode::Exact));
            s.push(at(75), 3, 60., || panic!());
            assert!(s.finish(at(185)));
            s.restarted(|| 6.);
            let first = s.push(at(650), -3, 60., || 6.);
            if sw {
                assert_eq!(first, None);
                assert_eq!(s.due, Some(at(743)));
                // A keyframe on the second 4K tap avoids a long wait for feedback.
                assert_eq!(s.push(at(725), -3, 60., || panic!()), Some(Mode::Preview));
                assert!(s.finish(at(820)));
                assert_eq!(s.target, 0.);
                s.restarted(|| 0.);
                assert_eq!(s.push(at(9000), 3, 60., || 0.), Some(Mode::Exact));
            } else {
                assert_eq!(first, Some(Mode::Exact));
            }
        }
    }
    #[test]
    fn software_4k_taps_are_immediate_and_previews_leave_room_for_the_final_seek() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || true);
        let t = Instant::now();
        let mut modes = Vec::new();
        for i in 0..11 {
            if let Some(mode) = s.push(t + Duration::from_millis(i * 30), 3, 60., || 0.) {
                modes.push(mode);
            }
        }
        assert_eq!(modes, [Mode::Exact, Mode::Preview]);
        assert_eq!(s.target, 33.);
        assert_eq!(s.due, Some(t + Duration::from_millis(350)));
    }

    #[test]
    fn hd_and_hardware_stay_immediate_and_sustained_software_keys_preview() {
        let t = Instant::now();
        let mut s = Seeks::default();
        s.configure(1920. * 1080., || panic!());
        assert_eq!(s.push(t, 3, 60., || 0.), Some(Mode::Exact));
        s.configure(7680. * 4320., || false);
        s.clear();
        assert_eq!(s.push(t, 3, 60., || 0.), Some(Mode::Exact));
        s.configure(7680. * 4320., || true);
        s.clear();
        for i in 0..10 {
            let mode = s.push(t + Duration::from_millis(i * 30), 3, 60., || 0.);
            assert_eq!(mode, (i == 8).then_some(Mode::Preview));
        }
        assert_eq!(s.target, 30.);
    }

    #[test]
    fn delayed_repeat_cannot_start_a_second_uhd_preview() {
        let mut s = Seeks::default();
        s.configure(3840. * 2160., || false);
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
