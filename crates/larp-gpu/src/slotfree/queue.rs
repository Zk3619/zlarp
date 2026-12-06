//! Frame/fence policy for deferred descriptor returns. Kept independent of
//! the device so backlog behaviour can be measured without running a title.

use std::collections::VecDeque;

pub(super) const FRAMES: u64 = 3;

struct Waiting {
    slot: u64,
    frame: u64,
    stamp: u64,
}

pub(super) struct Queue {
    slots: VecDeque<Waiting>,
    /// Stamped entries form a prefix. A pending fence must not cause that
    /// prefix to be traversed again on every descriptor free.
    stamped: usize,
    #[cfg(test)]
    examined: usize,
}

pub(super) struct Ready {
    pub slots: Vec<u64>,
    pub early: u64,
    pub waited_frames: u64,
}

impl Queue {
    pub const fn new() -> Self {
        Self {
            slots: VecDeque::new(),
            stamped: 0,
            #[cfg(test)]
            examined: 0,
        }
    }

    pub fn push(&mut self, slot: u64, frame: u64) {
        self.slots.push_back(Waiting {
            slot,
            frame,
            stamp: 0,
        });
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn take_ready(&mut self, frame: u64, started: u64, finished: u64, limit: usize) -> Ready {
        let mut ready = Ready {
            slots: Vec::new(),
            early: 0,
            waited_frames: 0,
        };
        while let Some(w) = self.slots.get_mut(self.stamped) {
            #[cfg(test)]
            {
                self.examined += 1;
            }
            if frame < w.frame + FRAMES {
                break;
            }
            w.stamp = started.max(1);
            self.stamped += 1;
        }
        while let Some(w) = self.slots.front() {
            let over = self.slots.len() > limit;
            if !over && (w.stamp == 0 || finished < w.stamp) {
                break;
            }
            ready.early += u64::from(over && (w.stamp == 0 || finished < w.stamp));
            ready.waited_frames = ready
                .waited_frames
                .wrapping_add(frame.saturating_sub(w.frame));
            ready.slots.push(w.slot);
            self.slots.pop_front();
            // The emergency limit can also remove an unstamped entry.
            self.stamped = self.stamped.saturating_sub(1);
        }
        ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_require_both_frame_age_and_the_original_submission_stamp() {
        let mut q = Queue::new();
        q.push(42, 10);
        assert!(q.take_ready(12, 7, 100, 65_536).slots.is_empty());
        assert!(q.take_ready(13, 7, 6, 65_536).slots.is_empty());
        // Later submissions must not replace the first eligible stamp.
        let ready = q.take_ready(14, 99, 7, 65_536);
        assert_eq!(ready.slots, [42]);
        assert_eq!(ready.waited_frames, 4);
        assert_eq!(ready.early, 0);
        assert_eq!(q.len(), 0);
    }

    #[test]
    fn zero_submission_is_not_a_completed_stamp() {
        let mut q = Queue::new();
        q.push(1, 0);
        assert!(q.take_ready(3, 0, 0, 65_536).slots.is_empty());
        assert_eq!(q.take_ready(3, 0, 1, 65_536).slots, [1]);
    }

    #[test]
    fn cursor_matches_full_scan_through_delayed_frees_and_emergency_returns() {
        // Different threads can obtain their frame before taking the lock:
        // enqueue order need not be frame order. Keep the old policy's
        // prefix behaviour even for these delayed frees.
        let mut q = Queue::new();
        let mut old: VecDeque<Waiting> = VecDeque::new();
        let (mut random, mut frame, mut started, mut finished) = (0x639fea1du64, 0u64, 0u64, 0u64);
        let mut forced = 0;
        for step in 0..100_000 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            if random % 7 == 0 {
                frame += 1;
            }
            if random % 5 == 0 {
                started += 1;
            }
            if random % 31 == 0 {
                finished = started.saturating_sub(random % 80);
            }
            let freed_frame = frame.saturating_sub(random % 5);
            q.push(step, freed_frame);
            old.push_back(Waiting {
                slot: step,
                frame: freed_frame,
                stamp: 0,
            });
            // A small limit deliberately exercises both stamped and
            // unstamped emergency eviction, including an emptied queue.
            let limit = if step % 997 == 0 { 0 } else { 37 };
            for w in &mut old {
                if w.stamp != 0 {
                    continue;
                }
                if frame < w.frame + FRAMES {
                    break;
                }
                w.stamp = started.max(1);
            }
            let mut expected = Ready {
                slots: Vec::new(),
                early: 0,
                waited_frames: 0,
            };
            while let Some(w) = old.front() {
                let over = old.len() > limit;
                if !over && (w.stamp == 0 || finished < w.stamp) {
                    break;
                }
                expected.early += u64::from(over && (w.stamp == 0 || finished < w.stamp));
                expected.waited_frames = expected
                    .waited_frames
                    .wrapping_add(frame.saturating_sub(w.frame));
                expected.slots.push(w.slot);
                old.pop_front();
            }
            let actual = q.take_ready(frame, started, finished, limit);
            assert_eq!(actual.slots, expected.slots, "step {step}");
            assert_eq!(actual.early, expected.early, "step {step}");
            assert_eq!(actual.waited_frames, expected.waited_frames, "step {step}");
            assert_eq!(q.len(), old.len(), "step {step}");
            forced += actual.early;
        }
        assert!(forced > 0, "must exercise the emergency path");
    }

    #[test]
    fn a_pending_fence_does_not_rescan_the_stamped_backlog() {
        let mut q = Queue::new();
        for slot in 0..8_400 {
            q.push(slot, 0);
        }
        assert!(q.take_ready(3, 17, 16, 65_536).slots.is_empty());
        q.examined = 0;
        for slot in 0..2_800 {
            q.push(slot + 8_400, 3);
            assert!(q.take_ready(3, 17, 16, 65_536).slots.is_empty());
        }
        assert!(
            q.examined <= 2_800,
            "examined {} entries while no new frame became eligible",
            q.examined
        );
    }

    #[test]
    #[ignore = "manual optimized timing; not a wall-clock CI assertion"]
    fn pending_fence_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;
        for backlog in [0, 8_400, 32_768] {
            let mut times = Vec::new();
            for _ in 0..7 {
                let mut q = Queue::new();
                for slot in 0..backlog {
                    q.push(slot, 0);
                }
                black_box(q.take_ready(3, 17, 16, 65_536));
                let start = Instant::now();
                for slot in 0..2_800 {
                    q.push(slot + backlog, 3);
                    black_box(q.take_ready(black_box(3), black_box(17), black_box(16), 65_536));
                }
                times.push(start.elapsed().as_secs_f64() * 1e3);
                black_box(q);
            }
            times.sort_by(f64::total_cmp);
            eprintln!(
                "backlog={backlog} frees=2800 median_ms={:.4} min_ms={:.4} max_ms={:.4}",
                times[3], times[0], times[6]
            );
        }
    }
}
