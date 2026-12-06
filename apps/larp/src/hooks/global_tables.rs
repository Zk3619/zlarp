use std::sync::{Mutex, MutexGuard, TryLockError};

/// Serialize table rewrites; callers whose table is already published may
/// bind it without holding the rewrite lock.
pub(super) fn rewrite_guard<'a>(
    lock: &'a Mutex<()>,
    written: impl Fn() -> bool,
    contended: impl FnOnce(),
) -> Option<MutexGuard<'a, ()>> {
    if written() {
        return None;
    }
    let held = match lock.try_lock() {
        Ok(held) => held,
        Err(TryLockError::Poisoned(e)) => e.into_inner(),
        Err(TryLockError::WouldBlock) => {
            contended();
            lock.lock().unwrap_or_else(|e| e.into_inner())
        }
    };
    // A preceding writer may have published this table while we waited.
    // Match the existing published-table fast path before binding it.
    if written() { None } else { Some(held) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn published_table_binds_without_acquiring_rewrite_lock() {
        let lock = Mutex::new(());
        let _held = lock.lock().unwrap();
        assert!(rewrite_guard(&lock, || true, || panic!("published table waited")).is_none());
    }

    #[test]
    fn unwritten_table_stays_protected_until_rewrite_completes() {
        let lock = Mutex::new(());
        let held = rewrite_guard(&lock, || false, || {}).expect("rewrite needs protection");
        assert!(lock.try_lock().is_err());
        drop(held);
        assert!(lock.try_lock().is_ok());
    }

    #[test]
    fn waiting_binder_rechecks_publication_and_releases_lock_before_binding() {
        let lock = Mutex::new(());
        let written = AtomicBool::new(false);
        let writer = lock.lock().unwrap();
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
                    lock.try_lock().is_ok(),
                    "binding a published table must run unlocked"
                );
            });
            reached.recv_timeout(Duration::from_secs(10)).unwrap();
            written.store(true, Ordering::Release);
            drop(writer);
            reader.join().unwrap();
        });
    }
}
