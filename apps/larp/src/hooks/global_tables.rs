use std::sync::{Condvar, Mutex};

/// Only the rewrite owns this token. The mutex protects token handoff, not
/// title or driver work: a woken reader can check publication even while a
/// different table owns the token. All unpublished tables remain serialized,
/// including setters which bind other blocks recursively on their thread.
pub(super) struct RewriteGate {
    active: Mutex<bool>,
    changed: Condvar,
}

impl RewriteGate {
    pub(super) const fn new() -> Self {
        Self {
            active: Mutex::new(false),
            changed: Condvar::new(),
        }
    }
}

pub(super) struct RewriteGuard<'a>(&'a RewriteGate);

impl Drop for RewriteGuard<'_> {
    fn drop(&mut self) {
        *self.0.active.lock().unwrap_or_else(|e| e.into_inner()) = false;
        // Readers for every table need to recheck publication. notify_one
        // could wake a writer of an unrelated table and strand those readers.
        self.0.changed.notify_all();
    }
}

/// Serialize table rewrites; callers whose table is already published may
/// bind it without holding the rewrite lock.
pub(super) fn rewrite_guard<'a>(
    lock: &'a RewriteGate,
    written: impl Fn() -> bool,
    contended: impl FnOnce(),
) -> Option<RewriteGuard<'a>> {
    if written() {
        return None;
    }
    let mut active = lock.active.lock().unwrap_or_else(|e| e.into_inner());
    if written() {
        return None;
    }
    if *active {
        // Do not call diagnostics/user callbacks with the handoff mutex held.
        drop(active);
        contended();
        active = lock.active.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            // Check this before the token: a different table may already be
            // rewriting, but it must not delay binding our published table.
            if written() {
                return None;
            }
            if !*active {
                break;
            }
            active = lock.changed.wait(active).unwrap_or_else(|e| e.into_inner());
        }
    }
    *active = true;
    Some(RewriteGuard(lock))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn published_table_binds_without_acquiring_rewrite_lock() {
        let lock = RewriteGate::new();
        let _held = rewrite_guard(&lock, || false, || {}).unwrap();
        assert!(rewrite_guard(&lock, || true, || panic!("published table waited")).is_none());
    }

    #[test]
    fn unwritten_table_stays_protected_until_rewrite_completes() {
        let lock = RewriteGate::new();
        let held = rewrite_guard(&lock, || false, || {}).expect("rewrite needs protection");
        assert!(*lock.active.lock().unwrap());
        drop(held);
        assert!(!*lock.active.lock().unwrap());
    }

    #[test]
    fn waiting_binder_rechecks_publication_and_releases_lock_before_binding() {
        let lock = RewriteGate::new();
        let written = AtomicBool::new(false);
        let writer = rewrite_guard(&lock, || false, || {}).unwrap();
        std::thread::scope(|scope| {
            let (waiting, reached) = channel();
            let (lock, written) = (&lock, &written);
            let reader = scope.spawn(move || {
                let held = rewrite_guard(
                    &lock,
                    || written.load(Ordering::Acquire),
                    || waiting.send(()).unwrap(),
                );
                assert!(
                    held.is_none(),
                    "another thread already published this table"
                );
                assert!(
                    rewrite_guard(lock, || false, || {}).is_some(),
                    "binding a published table must run unlocked"
                );
            });
            reached.recv_timeout(Duration::from_secs(10)).unwrap();
            written.store(true, Ordering::Release);
            drop(writer);
            reader.join().unwrap();
        });
    }

    #[test]
    fn published_waiter_is_not_blocked_by_an_unrelated_rewrite() {
        let lock = RewriteGate::new();
        let written = AtomicBool::new(false);
        let writer = rewrite_guard(&lock, || false, || {}).unwrap();
        std::thread::scope(|scope| {
            let (waiting, reached) = channel();
            let (resume, resumed) = channel();
            let (finished, done) = channel();
            let (lock, written) = (&lock, &written);
            let reader = scope.spawn(move || {
                let held = rewrite_guard(
                    lock,
                    || written.load(Ordering::Acquire),
                    || {
                        waiting.send(()).unwrap();
                        resumed.recv_timeout(Duration::from_secs(10)).unwrap();
                    },
                );
                finished.send(held.is_none()).unwrap();
            });
            reached.recv_timeout(Duration::from_secs(10)).unwrap();
            written.store(true, Ordering::Release);
            drop(writer);
            // Another table starts rewriting before this waiter is scheduled.
            let unrelated = rewrite_guard(lock, || false, || {}).unwrap();
            resume.send(()).unwrap();
            let bound = done.recv_timeout(Duration::from_secs(1));
            drop(unrelated);
            reader.join().unwrap();
            assert_eq!(
                bound.ok(),
                Some(true),
                "a published table waited for another table"
            );
        });
    }

    #[test]
    fn concurrent_tables_publish_once_and_never_rewrite_together() {
        use std::sync::Barrier;
        use std::sync::atomic::AtomicUsize;
        const WORKERS: usize = 8;
        const ROUNDS: usize = 64;
        let gate = RewriteGate::new();
        let written = [const { AtomicBool::new(false) }; WORKERS];
        let publications = [const { AtomicUsize::new(0) }; WORKERS];
        let active = AtomicUsize::new(0);
        let overlaps = AtomicUsize::new(0);
        let frame = Barrier::new(WORKERS);
        std::thread::scope(|scope| {
            for worker in 0..WORKERS {
                let (gate, written, publications, active, overlaps, frame) =
                    (&gate, &written, &publications, &active, &overlaps, &frame);
                scope.spawn(move || {
                    for _ in 0..ROUNDS {
                        if worker == 0 {
                            for flag in written {
                                flag.store(false, Ordering::Release);
                            }
                        }
                        frame.wait();
                        for offset in 0..WORKERS {
                            let table = (worker + offset) % WORKERS;
                            if let Some(_held) = rewrite_guard(
                                gate,
                                || written[table].load(Ordering::Acquire),
                                || {},
                            ) {
                                if active.fetch_add(1, Ordering::SeqCst) != 0 {
                                    overlaps.fetch_add(1, Ordering::Relaxed);
                                }
                                std::thread::yield_now();
                                publications[table].fetch_add(1, Ordering::Relaxed);
                                active.fetch_sub(1, Ordering::SeqCst);
                                written[table].store(true, Ordering::Release);
                            }
                        }
                        frame.wait();
                    }
                });
            }
        });
        assert_eq!(overlaps.load(Ordering::Relaxed), 0);
        for count in publications {
            assert_eq!(count.load(Ordering::Relaxed), ROUNDS);
        }
    }

    #[test]
    fn unwinding_writer_releases_rewrite_token() {
        let gate = RewriteGate::new();
        assert!(
            std::panic::catch_unwind(|| {
                let _held = rewrite_guard(&gate, || false, || {}).unwrap();
                panic!("interrupted rewrite");
            })
            .is_err()
        );
        assert!(rewrite_guard(&gate, || false, || panic!("token leaked")).is_some());
    }
}
