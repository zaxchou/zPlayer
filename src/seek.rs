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
    // A paused click may land just after the target. Only the *same*
    // requested timestamp can reuse that verified, still-visible frame.
    paused_request: bool,
    settled: Option<(f64, f64)>,
    // Keep a paused relative seek on its logical timeline. A decoded frame
    // may be later than the requested point, especially at VFR boundaries.
    paused_keys: bool,
    key_frame: Option<f64>,
    target: f64,
    // Valid only while a burst has yet to send its first decoder request.
    unsent_from: Option<f64>,
    awaiting: bool,
    held: bool,
    tap_due: Option<Instant>,
    backwards: bool,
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
    // Only a stationary paused pointer gets an exact preview. This deadline
    // is independent of the key repeat timer and never delays release.
    scrub: Option<(Instant, f64)>,
}

impl Seeks {
    pub fn configure(&mut self, pixels: f64, software: impl FnOnce() -> bool) {
        let was_large = self.large;
        self.large = pixels > 1920. * 1088.;
        // Wait for the negotiated decoder. A hardware request alone is not
        // enough: large or unsupported profiles may fall back to software.
        let slow = self.large && software();
        if slow != self.software_uhd || was_large != self.large {
            // A fallback can replace the displayed frame before an older
            // restart arrives. Never learn a preview from that restart.
            self.frames.invalidate();
            self.scrub = None;
            self.forget_landing();
            self.preview = None;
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

    // A restart is only a readiness hint, not proof that a specific
    // seek landed. Keep a minimum gap even on stale or duplicate events.
    pub fn drag_after_restart(&self, now: Instant, deadline: Instant) -> Instant {
        if self.large && !self.software_uhd {
            deadline.min(now + Duration::from_millis(65))
        } else {
            deadline
        }
    }

    pub fn schedule_scrub(&mut self, now: Instant, paused: bool, percent: f64) {
        self.scrub = (paused && self.large && !self.software_uhd && (0. ..100.).contains(&percent))
            .then_some((now + Duration::from_millis(150), percent));
    }

    pub fn scrub_deadline(&self) -> Option<Instant> {
        self.scrub.map(|(at, _)| at)
    }

    pub fn take_scrub(&mut self, now: Instant) -> Option<f64> {
        if self.scrub_deadline()? > now {
            return None;
        }
        self.scrub.take().map(|(_, percent)| percent)
    }

    pub fn cancel_scrub(&mut self) {
        self.scrub = None;
    }

    pub fn forget_landing(&mut self) {
        self.paused_keys = false;
        self.key_frame = None;
        self.paused_request = false;
        self.settled = None;
    }

    pub fn clear_for_input(&mut self, key: &str) {
        if self.paused_keys && matches!(key, "snapshot" | "snapshot-sub" | "copy-frame") {
            return;
        }
        // A pointer press can arrive before the previous click completes.
        // Preserve only a direct paused seek, never keyboard burst state.
        if matches!(key, "press" | "click" | "move")
            && (self.paused_request || self.settled.is_some())
        {
            return;
        }
        self.clear();
    }

    fn same_request(&self, seconds: f64, now: Instant) -> bool {
        self.paused_request
            && self.awaiting
            && self.target == seconds
            && self
                .last
                .is_some_and(|at| now.saturating_duration_since(at) < Duration::from_secs(2))
    }

    fn same_frame(&self, seconds: f64, pos: f64) -> bool {
        (pos - seconds).abs() < 0.000_001 || self.settled == Some((seconds, pos))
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

    // A real down event has an up or repeat coming. Starting an 8K software
    // GOP at 88 ms can block mpv through its entire first repeat interval.
    // Leave atomic bindings alone and bound the wait for a lost release.
    pub fn wait_for_repeat(&mut self) {
        if self.defer_first
            && self.unsent_from.is_some()
            && let (Some(due), Some(at)) = (self.due, self.last)
        {
            self.tap_due = Some(due);
            self.due = Some(at + RELEASE_TIMEOUT);
        }
    }

    pub fn key(&mut self, repeated: bool, now: Instant) {
        if let Some(due) = self.tap_due.take()
            && !repeated
        {
            // Restore the original tap deadline. A release after the
            // coalescing window is already due, without a second delay.
            self.due = Some(due);
        }
        if self.held && !repeated && self.due.is_some() {
            self.due = Some(now);
        }
        self.held = repeated && self.last.is_some();
    }

    #[cfg(test)]
    fn push(
        &mut self,
        now: Instant,
        seconds: i32,
        duration: f64,
        pos: impl FnOnce() -> f64,
    ) -> Option<Mode> {
        self.push_checked(now, seconds, duration, pos, || false)
    }

    fn push_checked(
        &mut self,
        now: Instant,
        seconds: i32,
        duration: f64,
        pos: impl FnOnce() -> f64,
        seeking: impl FnOnce() -> bool,
    ) -> Option<Mode> {
        let fresh = !self.held
            && self
                .last
                .is_none_or(|at| self.due.is_none() && now >= at + PREVIEW);
        // The last command may still be queued while mpv decodes a long GOP.
        // time-pos can describe the previous seek until a matching restart.
        let anchored = fresh && self.exit_target(now, seeking).is_none();
        if fresh {
            self.unsent_from = None;
        }
        if anchored {
            let visible = pos();
            if self.key_frame != Some(visible) {
                self.key_frame = None;
                self.target = visible;
            }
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
        let reversed = self.backwards != (seconds < 0);
        self.backwards = seconds < 0;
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
            // A quick reversal needs its definitive frame, not a speculative
            // keyframe in between. During an unsubmitted 8K software hold,
            // give a short repeat burst time to finish before decoding.
            let reversing = reversed && !self.held && !self.software_uhd;
            let short_hold = self.held
                && self.defer_first
                && self.unsent_from.is_some()
                && self.last.is_some_and(|at| now < at + cooldown);
            ready
                && !reversing
                && !short_hold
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
        if self.large
            && let Some(at) = self.preview
        {
            due = due.max(at + Duration::from_millis(85));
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
        let paused = m.controls.paused && !m.controls.ended && seconds > 0.;
        if paused {
            if self.same_request(seconds, Instant::now()) && m.yes(c"seeking") {
                return Ok(());
            }
            if self.same_frame(seconds, m.time_pos()) && !m.yes(c"seeking") {
                if self.settled.is_none() {
                    self.clear();
                }
                return Ok(());
            }
        }
        m.seek_exact(seconds)?;
        self.point(seconds, Instant::now());
        self.paused_request = paused && self.large;
        Ok(())
    }

    pub fn drag(&mut self, m: &Mpv, percent: f64) -> Result<(), String> {
        self.begin_preview();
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
            && self.unsent_from.is_some_and(|p| {
                let visible = self.key_frame.unwrap_or(p);
                (p - self.target).abs() < 0.000_001
                    && (visible - p).abs() <= 0.05
                    && stable(visible)
            })
        {
            let (target, frame) = (self.target, self.key_frame);
            self.clear();
            if frame.is_some() {
                self.target = target;
                self.key_frame = frame;
                self.paused_keys = true;
            }
            return true;
        }
        false
    }

    fn begin_step(&mut self, paused: bool) {
        self.paused_request = false;
        self.settled = None;
        self.paused_keys = paused;
        if !paused {
            self.key_frame = None;
        }
    }

    pub fn step(&mut self, m: &Mpv, seconds: i32) -> Result<(), String> {
        self.begin_step(m.controls.paused && !m.controls.ended);
        let duration = m.controls.duration;
        if !duration.is_finite() || duration <= 0. {
            self.clear();
            return m.cmd(&["seek", &seconds.to_string(), "relative+exact"]);
        }
        let mode = self.push_checked(
            Instant::now(),
            seconds,
            duration,
            || m.time_pos(),
            || m.yes(c"seeking"),
        );
        if self.cancelled_pair(m.controls.paused && !m.controls.ended, |origin| {
            (m.time_pos() - origin).abs() < 0.000_001 && !m.yes(c"seeking")
        }) {
            return Ok(());
        }
        if let Some(mode) = mode {
            // The previous frame no longer belongs to the new request.
            self.key_frame = None;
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
    pub fn exit_target(&self, now: Instant, seeking: impl FnOnce() -> bool) -> Option<f64> {
        // Only query mpv for unusually long seeks. Keep the requested target
        // through slow UHD GOPs but bound the lifetime of a stuck decoder.
        (self.due.is_some()
            || (self.awaiting
                && self.last.is_some_and(|at| {
                    let age = now.saturating_duration_since(at);
                    age < Duration::from_secs(5) || (age < Duration::from_secs(30) && seeking())
                })))
        .then_some(self.target)
    }

    fn begin_preview(&mut self) {
        // An exact preview from a previous pause in the same drag is no
        // longer the intended resume point. Keep the learned GOP ranges.
        self.forget_landing();
        self.awaiting = false;
        self.last = None;
    }

    pub fn restart_if_ready(
        &mut self,
        seeking: impl FnOnce() -> bool,
        position: impl FnOnce() -> f64,
    ) {
        if (self.paused_request || self.frames.pending.is_some()) && seeking() {
            return;
        }
        self.restarted(position);
    }

    fn restarted(&mut self, position: impl FnOnce() -> f64) {
        // A preview or a superseded exact seek can finish after the next
        // command was submitted. Only release the anchor at the final target.
        self.settled = None;
        let paused = self.paused_request;
        if self.frames.pending.is_some() {
            self.frames.landed(position);
        } else if self.awaiting && self.due.is_none() {
            let pos = position();
            if self.paused_keys && pos.is_finite() {
                // Remember what is visible, not proof of a correct landing.
                // Even after the pending timeout, a stale frame must not
                // shift the next request by an entire GOP.
                self.key_frame = Some(pos);
            }
            if paused {
                if !(0. ..=0.05).contains(&(pos - self.target)) {
                    return;
                }
                self.paused_request = false;
                self.settled = Some((self.target, pos));
            }
            if (pos - self.target).abs() < 0.5 {
                self.awaiting = false;
            }
        }
    }

    fn finish(&mut self, now: Instant) -> bool {
        if self.due.take().is_none() {
            return false;
        }
        self.frames.invalidate();
        self.tap_due = None;
        self.key_frame = None;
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
    fn paused_steps_do_not_accumulate_rounded_pts() {
        let mut s = Seeks::default();
        let t = Instant::now();
        let start = 2867. / 12288.;
        let mut visible = start;
        for i in 0..100 {
            let step = if i % 10 < 5 { 3 } else { -3 };
            s.begin_step(true);
            s.push(t + Duration::from_secs(i), step, 24., || visible);
            let count = 5 - ((i + 1) % 10).abs_diff(5);
            let goal = start + 3. * count as f64;
            assert!((s.target - goal).abs() < 1e-9);
            visible = goal + (i % 4) as f64 / 120.;
            s.restarted(|| visible);
        }
        // A real change in position wins over the saved anchor.
        s.push(t + Duration::from_secs(102), 3, 24., || 2.);
        assert_eq!(s.target, 5.);
        s.restarted(|| 5.02);
        s.begin_step(false);
        s.push(t + Duration::from_secs(103), 3, 24., || 5.02);
        assert_eq!(s.target, 8.02);
    }

    #[test]
    fn paused_wrong_frame_does_not_become_the_origin_after_a_snapshot() {
        let mut s = Seeks::default();
        let t = Instant::now();
        s.begin_step(true);
        s.push(t, -3, 24., || 9.508219);
        s.restarted(|| 9.574870);
        assert!(s.awaiting);
        s.clear_for_input("snapshot");
        s.begin_step(true);
        s.push(t + Duration::from_secs(35), -3, 24., || 9.574870);
        assert!((s.target - 3.508219).abs() < 1e-9);
        s.clear_for_input("frame-next");
        assert!(s.key_frame.is_none());
    }

    #[test]
    fn cancelling_a_paused_software_pair_keeps_the_fractional_anchor() {
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || true);
        let t = Instant::now();
        s.begin_step(true);
        s.push(t, 3, 24., || 1.5);
        assert!(s.finish(t + QUIET));
        s.restarted(|| 4.52);
        s.push(t + Duration::from_secs(1), 3, 24., || 4.52);
        s.push(t + Duration::from_millis(1050), -3, 24., || panic!());
        assert!(s.cancelled_pair(true, |p| p == 4.52));
        s.push(t + Duration::from_secs(3), -3, 24., || 4.52);
        assert_eq!(s.target, 1.5);
    }

    #[test]
    fn cancellation_cannot_hide_a_previous_wrong_frame() {
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || true);
        let t = Instant::now();
        s.begin_step(true);
        s.push(t, -3, 24., || 9.508219);
        assert!(s.finish(t + QUIET));
        s.restarted(|| 9.574870);
        s.push(t + Duration::from_secs(35), -3, 24., || 9.574870);
        s.push(t + Duration::from_millis(35050), 3, 24., || panic!());
        assert!(!s.cancelled_pair(true, |_| panic!()));
        assert!(s.finish(t + Duration::from_secs(36)));
        assert!(s.key_frame.is_none());
        assert!((s.target - 6.508219).abs() < 1e-9);
    }

    #[test]
    fn superseded_restart_cannot_settle_a_paused_preview() {
        let mut s = Seeks::default();
        let now = Instant::now();
        s.point(4.2, now);
        s.paused_request = true;
        s.restart_if_ready(|| true, || panic!("estimated PTS"));
        s.restart_if_ready(|| false, || 4.);
        assert!(s.same_request(4.2, now));
        assert_eq!(s.exit_target(now, || false), Some(4.2));
        s.restart_if_ready(|| false, || 4.208333);
        assert!(s.same_frame(4.2, 4.208333));
        assert!(!s.same_request(4.2, now));
        s.point(6., now);
        s.paused_request = true;
        s.begin_preview();
        assert!(s.exit_target(now, || false).is_none());
        s.restart_if_ready(|| panic!("idle"), || panic!("old frame"));
        assert!(!s.same_request(6., now));
    }

    #[test]
    fn paused_drag_only_settles_once_after_the_last_move() {
        let mut s = Seeks::default();
        let start = Instant::now();
        s.schedule_scrub(start, true, 35.);
        assert_eq!(s.scrub_deadline(), None);
        s.configure(7680. * 4320., || false);
        for (paused, target) in [(false, 50.), (true, f64::NAN), (true, 100.)] {
            s.schedule_scrub(start, paused, target);
            assert_eq!(s.scrub_deadline(), None);
        }
        s.schedule_scrub(start, true, 35.);
        let first = s.scrub_deadline().unwrap();
        s.schedule_scrub(start + PREVIEW, true, 70.);
        assert_eq!(s.take_scrub(first), None);
        assert_eq!(s.take_scrub(first + PREVIEW), Some(70.));
        assert_eq!(s.take_scrub(first + PREVIEW), None);
        s.schedule_scrub(start, true, 35.);
        s.configure(7680. * 4320., || true);
        assert_eq!(s.take_scrub(first), None);
        s.schedule_scrub(start, true, 35.);
        assert_eq!(s.scrub_deadline(), None);
        s.configure(7680. * 4320., || false);
        s.schedule_scrub(start, true, 35.);
        s.cancel_scrub();
        assert_eq!(s.take_scrub(first), None);
    }

    #[test]
    fn paused_click_coalescing_expires_and_never_swallows_new_targets() {
        let t = Instant::now();
        let mut s = Seeks::default();
        s.point(4.2, t);
        assert!(!s.same_request(4.2, t));
        s.paused_request = true;
        s.clear_for_input("press");
        s.clear_for_input("click");
        assert!(s.same_request(4.2, t + PREVIEW));
        assert!(!s.same_request(4.21, t + PREVIEW));
        assert!(!s.same_request(4.2, t + Duration::from_secs(2)));
        s.forget_landing();
        assert!(!s.same_request(4.2, t));
    }

    #[test]
    fn paused_click_requires_identical_target_and_unchanged_verified_pts() {
        let mut s = Seeks::default();
        s.point(4.2, Instant::now());
        s.paused_request = true;
        assert!(!s.same_frame(4.2, 4.208333));
        s.restarted(|| 4.208333);
        for key in ["press", "click", "move"] {
            s.clear_for_input(key);
            assert!(s.same_frame(4.2, 4.208333));
            assert!(!s.same_frame(4.20001, 4.208333));
            assert!(!s.same_frame(4.2, 4.25));
        }
        s.clear_for_input("space");
        assert!(!s.same_frame(4.2, 4.208333));
        for (paused, pos) in [(false, 4.21), (true, 4.19), (true, 4.3)] {
            s.point(4.2, Instant::now());
            s.paused_request = paused;
            s.restarted(|| pos);
            assert!(s.settled.is_none());
        }
    }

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
        assert_eq!(s.exit_target(t, || false), Some(136.47));
        s.push(t + Duration::from_millis(250), -3, 240., || {
            panic!("read stale preview")
        });
        assert_eq!(s.exit_target(t, || false), Some(133.47));
        s.restarted(|| 133.48);
        assert_eq!(s.exit_target(t, || false), None);
    }

    #[test]
    fn immediate_exit_keeps_the_last_request_only_until_it_lands() {
        let mut seeks = Seeks::default();
        let t = Instant::now();
        assert_eq!(seeks.exit_target(t, || false), None);
        seeks.push(t, 5, 90., || 10.);
        seeks.push(t, 5, 90., || panic!());
        assert_eq!(seeks.exit_target(t, || false), Some(20.));
        assert!(seeks.finish(t + QUIET));
        seeks.restarted(|| 15.);
        assert_eq!(seeks.exit_target(t + PREVIEW, || false), Some(20.));
        assert_eq!(
            seeks.exit_target(t + Duration::from_secs(6), || false),
            None
        );
        seeks.restarted(|| 20.);
        assert_eq!(seeks.exit_target(t + PREVIEW, || false), None);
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
    fn only_early_uhd_hardware_restarts_advance_drag_previews() {
        let mut s = Seeks::default();
        let t = Instant::now();
        let due = t + PREVIEW;
        let early = t + Duration::from_millis(12);
        assert_eq!(s.drag_after_restart(early, due), due);
        s.configure(7680. * 4320., || false);
        let faster = s.drag_after_restart(early, due);
        assert_eq!(faster, t + Duration::from_millis(77));
        assert_eq!(s.drag_after_restart(early, faster), faster);
        assert_eq!(
            s.drag_after_restart(t + Duration::from_millis(80), due),
            due
        );
        assert_eq!(s.drag_after_restart(t + PREVIEW, faster), faster);
        s.configure(7680. * 4320., || true);
        assert_eq!(
            s.drag_after_restart(early, t + UHD_PREVIEW),
            t + UHD_PREVIEW
        );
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
            assert_eq!(s.exit_target(t, || false), None);
            let inside = start - f64::from(step);
            s.push(t, step, 60., || inside);
            let due = s.due;
            assert!(due.is_some());
            assert_eq!(s.push(t, step, 60., || panic!()), None);
            assert_eq!(s.due, due);
            assert_eq!(s.exit_target(t, || false), Some(start));
            s.push(t, -step, 60., || panic!());
            assert_eq!(s.exit_target(t, || false), Some(inside));
            assert!(s.finish(t));
            s.restarted(|| start);
            assert_eq!(s.exit_target(t, || false), Some(inside));
            s.restarted(|| inside);
            assert_eq!(s.exit_target(t, || false), None);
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
    fn decoder_fallback_discards_stale_previews_without_losing_release() {
        let t = Instant::now();
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || false);
        s.push(t, 3, 100., || 10.);
        s.push(t + QUIET, 3, 100., || panic!());
        assert!(s.frames.request(16., true));
        let due = s.due.unwrap();
        s.configure(7680. * 4320., || true);
        s.restarted(|| panic!("late preview"));
        assert_eq!(s.due, Some(due));
        assert!(s.finish(due));
        assert_eq!(s.target, 16.);
        assert!(!s.finish(due));
    }

    #[test]
    fn long_seek_retains_the_requested_position_only_while_busy() {
        let mut s = Seeks::default();
        let t = Instant::now();
        s.point(37.5, t);
        let late = t + Duration::from_secs(6);
        assert_eq!(s.exit_target(t, || panic!()), Some(37.5));
        assert_eq!(s.exit_target(late, || true), Some(37.5));
        assert_eq!(s.exit_target(late, || false), None);
        assert_eq!(
            s.exit_target(t + Duration::from_secs(30), || panic!()),
            None
        );
        s.push_checked(late, 3, 100., || panic!("stale preview"), || true);
        assert_eq!(s.target, 40.5);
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
    fn software_eight_k_waits_for_repeat_and_flushes_only_the_final_goal() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || true);
        assert_eq!(s.push(t, 3, 60., || 1.25), None);
        s.wait_for_repeat();
        assert_eq!(s.due, Some(at(400)));
        for ms in [200, 233, 266, 299] {
            s.key(true, at(ms));
            assert_eq!(s.push(at(ms), 3, 60., || panic!()), None);
        }
        s.key(false, at(300));
        assert_eq!(s.due, Some(at(300)));
        assert!(s.finish(at(300)));
        assert_eq!(s.target, 16.25);
        assert!(!s.finish(at(400)));
    }

    #[test]
    fn software_taps_keep_the_original_window_and_lost_release_is_bounded() {
        let t = Instant::now();
        for release in [Some(20), Some(150), None] {
            let mut s = Seeks::default();
            s.configure(7680. * 4320., || true);
            s.push(t, 3, 60., || 1.);
            s.wait_for_repeat();
            if let Some(ms) = release {
                s.key(false, t + Duration::from_millis(ms));
                assert_eq!(s.due, Some(t + Duration::from_millis(88)));
            } else {
                assert_eq!(s.due, Some(t + RELEASE_TIMEOUT));
            }
            assert!(s.finish(t + RELEASE_TIMEOUT));
            s.key(false, t + RELEASE_TIMEOUT);
            assert!(s.due.is_none());
        }
    }

    #[test]
    fn opposite_native_taps_skip_only_the_intermediate_preview() {
        let t = Instant::now();
        let mut s = Seeks::default();
        s.configure(7680. * 4320., || false);
        assert_eq!(s.push(t, 3, 60., || 1.25), Some(Mode::Exact));
        s.wait_for_repeat();
        assert!(s.due.is_none());
        let at = t + Duration::from_millis(75);
        assert_eq!(s.push(at, -3, 60., || panic!()), None);
        assert_eq!(s.due, Some(at + QUIET));
        assert!(s.finish(at + QUIET));
        assert_eq!(s.target, 1.25);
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
