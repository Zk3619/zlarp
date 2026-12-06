//! Recording diagnostics without a shared read-modify-write on every list call.
//! A recorder owns its cache line; the reporting thread only reads it. Keep
//! completed threads registered so their final, partial batch is not lost.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Default)]
#[repr(align(64))]
struct Recorder {
    ns: AtomicU64,
    calls: AtomicU64,
}

impl Recorder {
    // Only the thread that registered this recorder may write it.
    fn record(&self, ns: u64) {
        self.ns.store(self.ns.load(Relaxed) + ns, Relaxed);
        self.calls.store(self.calls.load(Relaxed) + 1, Relaxed);
    }
}

#[derive(Default)]
struct Registry {
    entries: Mutex<Vec<(u32, Arc<Recorder>, u64, u64)>>,
}

impl Registry {
    fn register(&self, id: u32) -> Arc<Recorder> {
        let recorder = Arc::new(Recorder::default());
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((id, recorder.clone(), 0, 0));
        recorder
    }

    fn take(&self) -> Vec<(u32, u64, u64)> {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter_mut()
            .filter_map(|(id, r, last_ns, last_calls)| {
                // Approximate while recording is in flight, exact after it finishes.
                // Never reset a writer's counter: reports cannot lose an increment.
                let (ns, calls) = (r.ns.load(Relaxed), r.calls.load(Relaxed));
                let delta = (*id, ns - *last_ns, calls - *last_calls);
                (*last_ns, *last_calls) = (ns, calls);
                (delta.1 != 0 || delta.2 != 0).then_some(delta)
            })
            .collect()
    }
}

static REGISTRY: Registry = Registry {
    entries: Mutex::new(Vec::new()),
};
thread_local! {
    static MINE: Arc<Recorder> = REGISTRY.register(super::thread_id());
}

pub(super) fn record(ns: u64) {
    MINE.with(|r| r.record(ns));
}

pub(super) fn take() -> Vec<(u32, u64, u64)> {
    REGISTRY.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_during_recording_keeps_all_counts_including_finished_threads() {
        let registry = Arc::new(Registry::default());
        let threads: Vec<_> = (0..8)
            .map(|id| {
                let registry = registry.clone();
                std::thread::spawn(move || {
                    let r = registry.register(id);
                    for _ in 0..100_000 {
                        r.record(17);
                    }
                })
            })
            .collect();
        let (mut ns, mut calls) = (0, 0);
        while threads.iter().any(|t| !t.is_finished()) {
            for (_, n, c) in registry.take() {
                ns += n;
                calls += c;
            }
            std::thread::yield_now();
        }
        for t in threads {
            t.join().unwrap();
        }
        for (_, n, c) in registry.take() {
            ns += n;
            calls += c;
        }
        assert_eq!((ns, calls), (8 * 100_000 * 17, 8 * 100_000));
        assert!(registry.take().is_empty());
    }
}
