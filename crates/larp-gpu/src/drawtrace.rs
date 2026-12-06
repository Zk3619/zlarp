//! Bounded, lazy diagnostic draw text. Resource descriptions are expensive;
//! reserve a frame slot before asking a recording thread to produce them.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const LIMIT: u64 = 256;
const GENERATION: u64 = 1 << 32;

pub(super) struct Trace {
    // High word: generation; low word: reserved slots (including in-flight text).
    slots: AtomicU64,
    lines: Mutex<Vec<String>>,
}

impl Trace {
    pub(super) const fn new() -> Self {
        Self {
            slots: AtomicU64::new(0),
            lines: Mutex::new(Vec::new()),
        }
    }

    fn reserve(&self) -> Option<u64> {
        self.slots
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                ((n & 0xffff_ffff) < LIMIT).then_some(n + 1)
            })
            .ok()
            .map(|n| n & !0xffff_ffff)
    }

    pub(super) fn record(
        &self,
        capture_frame: bool,
        logged: bool,
        text: impl FnOnce() -> String,
        log: impl FnOnce(&str),
    ) {
        let generation = if capture_frame { self.reserve() } else { None };
        if generation.is_none() && !logged {
            return;
        }
        let line = text();
        if logged {
            log(&line);
        }
        if let Some(generation) = generation {
            let mut lines = self.lines.lock().unwrap_or_else(|e| e.into_inner());
            // A present may have drained this generation while text was made.
            if self.slots.load(Ordering::Relaxed) & !0xffff_ffff == generation {
                lines.push(line);
            }
        }
    }

    pub(super) fn take(&self) -> Vec<String> {
        let mut lines = self.lines.lock().unwrap_or_else(|e| e.into_inner());
        let previous = self.slots.load(Ordering::Relaxed);
        self.slots.store(
            (previous & !0xffff_ffff).wrapping_add(GENERATION),
            Ordering::Relaxed,
        );
        std::mem::take(&mut *lines)
    }

    pub(super) fn mark_dropped(&self) {
        if let Some(last) = self
            .lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .last_mut()
        {
            last.push_str(" DROPPED");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn concurrent_draws_only_format_reserved_slots() {
        let trace = Trace::new();
        let formatted = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..10_000 {
                        trace.record(
                            true,
                            false,
                            || {
                                formatted.fetch_add(1, Ordering::Relaxed);
                                "resource description".into()
                            },
                            |_| panic!("unrequested log"),
                        );
                    }
                });
            }
        });
        assert_eq!(formatted.load(Ordering::Relaxed), LIMIT as usize);
        assert_eq!(trace.take().len(), LIMIT as usize);
        trace.record(
            true,
            false,
            || "next frame".into(),
            |_| panic!("unrequested log"),
        );
        trace.mark_dropped();
        assert_eq!(trace.take(), ["next frame DROPPED"]);
    }

    #[test]
    fn explicitly_logged_draw_still_formats_after_frame_is_full() {
        let trace = Trace::new();
        for _ in 0..LIMIT {
            trace.record(true, false, || "draw".into(), |_| {});
        }
        let mut logged = String::new();
        trace.record(
            true,
            true,
            || "selected capture".into(),
            |line| logged.push_str(line),
        );
        assert_eq!(logged, "selected capture");
        assert_eq!(trace.take().len(), LIMIT as usize);
    }

    #[test]
    fn disabled_frame_trace_is_lazy_but_explicit_logs_are_preserved() {
        let trace = Trace::new();
        for _ in 0..80_000 {
            trace.record(
                false,
                false,
                || panic!("unused draw text"),
                |_| panic!("unused log"),
            );
        }
        let mut logged = String::new();
        trace.record(
            false,
            true,
            || "startup draw".into(),
            |line| logged.push_str(line),
        );
        assert_eq!(logged, "startup draw");
        assert!(trace.take().is_empty());
    }

    #[test]
    fn in_flight_text_does_not_leak_into_next_frame() {
        let trace = Trace::new();
        let gate = Barrier::new(2);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                trace.record(
                    true,
                    false,
                    || {
                        gate.wait();
                        gate.wait();
                        "old frame".into()
                    },
                    |_| {},
                )
            });
            gate.wait();
            assert!(trace.take().is_empty());
            trace.record(true, false, || "new frame".into(), |_| {});
            gate.wait();
        });
        assert_eq!(trace.take(), ["new frame"]);
    }
}
