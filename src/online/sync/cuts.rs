//! Detect insertions/removals in dialogue gaps. Never invent or delete a line.
//! A shift is trusted only when the reference independently supports both sides.
use super::peak;

const WINDOW: usize = 40;
const STEP: usize = WINDOW / 2;
const TOL: i64 = 220;

#[derive(Debug, PartialEq)]
pub(super) struct Segment {
    pub start: i64,
    pub delta: i64,
}

struct Run {
    first: usize,
    last: usize,
    shifts: Vec<i64>,
}

fn hit(times: &[i64], t: i64) -> bool {
    let i = times.partition_point(|&x| x < t - TOL);
    times.get(i).is_some_and(|&x| x <= t + TOL)
}

// Locate the cut by votes from lines that match exactly one side.
// Long unanchored intervals or heavily interleaved votes are unsafe.
fn boundary(cues: &[i64], reference: &[i64], a: &Run, b: &Run) -> Option<usize> {
    let lo = a.last - STEP;
    let hi = b.first + STEP;
    let mut votes = vec![];
    for &t in &cues[lo..hi] {
        let left = hit(reference, t + a.shifts[0]);
        let right = hit(reference, t + b.shifts[0]);
        votes.push(i32::from(left) - i32::from(right));
    }
    let left = votes.iter().filter(|&&v| v > 0).count() as i32;
    let right = votes.iter().filter(|&&v| v < 0).count() as i32;
    if left.min(right) < 9 {
        return None;
    }
    let (mut best, mut score, mut first, mut last) = (0, 0, 0, 0);
    for (i, v) in votes.iter().enumerate() {
        score += v;
        if score > best {
            best = score;
            first = i + 1;
        }
        if score == best {
            last = i + 1;
        }
    }
    if last - first > 3 || (left - best) * 8 > left + right {
        return None;
    }
    if first == 0 || last == votes.len() {
        return None;
    }
    if first == last {
        return Some(lo + first);
    }
    // If either side could own a cue, prefer a unique dialogue gap
    // that can accommodate the deletion. Never bisect continuous speech.
    let gap = |i: usize| cues[i] - cues[i - 1];
    let mut candidates = (lo + first..=lo + last).filter(|&i| {
        i > 0 && i < cues.len() && gap(i) >= (a.shifts[0] - b.shifts[0]).max(0) + 1000
    });
    let split = candidates.next()?;
    candidates.next().is_none().then_some(split)
}

pub(super) fn detect(cues: &[i64], reference: &[i64]) -> Option<Vec<Segment>> {
    if cues.len() < 120 || reference.len() < 96 || cues.last()? - cues[0] < 180_000 {
        return None;
    }
    let mut runs: Vec<Run> = vec![];
    let end = cues.len() - WINDOW;
    let mut count = 0;
    let mut supported = 0;
    for start in (0..end).step_by(STEP).chain([end]) {
        count += 1;
        let Some((shift, weight)) = peak(&cues[start..start + WINDOW], reference, 1.) else {
            continue;
        };
        if weight < 0.63 {
            continue;
        }
        supported += 1;
        let center = start + STEP;
        if let Some(r) = runs.last_mut() {
            if center - r.last > WINDOW * 3 {
                return None;
            }
            let gap = (shift - r.shifts[0]).abs();
            if gap <= 300 {
                r.last = center;
                r.shifts.push(shift);
                continue;
            }
            if gap < 900 || runs.len() >= 7 {
                return None;
            }
        }
        runs.push(Run {
            first: center,
            last: center,
            shifts: vec![shift],
        });
    }
    if runs.len() < 2
        || supported * 5 < count * 3
        || runs.first()?.first > WINDOW * 2
        || cues.len() - runs.last()?.last > WINDOW * 2
    {
        return None;
    }
    for r in &mut runs {
        if r.last - r.first < STEP {
            return None;
        }
        r.shifts.sort_unstable();
        r.shifts[0] = r.shifts[r.shifts.len() / 2];
    }
    let mut splits = vec![0];
    for pair in runs.windows(2) {
        splits.push(boundary(cues, reference, &pair[0], &pair[1])?);
    }
    splits.push(cues.len());
    let mut result = vec![];
    for (r, pair) in runs.iter().zip(splits.windows(2)) {
        let (i, j) = (pair[0], pair[1]);
        if j < i + WINDOW {
            return None;
        }
        let (delta, weight) = peak(&cues[i..j], reference, 1.)?;
        if weight < 0.6 || (delta - r.shifts[0]).abs() > 250 {
            return None;
        }
        result.push(Segment {
            start: if i == 0 { 0 } else { cues[i] },
            delta,
        });
    }
    Some(result)
}
