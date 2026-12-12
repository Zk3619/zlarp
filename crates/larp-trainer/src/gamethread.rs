use crate::locate::Game;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send>;
const MAX_QUEUED_JOBS: usize = 1024;
const MAX_JOBS_PER_TICK: usize = 8;
static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());
static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static OPEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn on_tick() {
    IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
    if OPEN.load(Ordering::SeqCst) && crate::toggles::FIRST_PERSON_ON.load(Ordering::Relaxed) {
        crate::guard("first person", || crate::toggles::request_view(2));
    }
    if OPEN.load(Ordering::SeqCst)
        && let Ok(mut q) = QUEUE.try_lock()
        && !q.is_empty()
    {
        let jobs = take_jobs(&mut q, MAX_JOBS_PER_TICK);
        drop(q);
        crate::guard("game thread tick", || {
            for j in jobs {
                j();
            }
        });
    }
    IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
}

pub fn install(_: &Game) {
    OPEN.store(true, Ordering::SeqCst);
}

pub fn remove() {
    OPEN.store(false, Ordering::SeqCst);
    while IN_FLIGHT.load(Ordering::SeqCst) != 0 {
        std::thread::yield_now();
    }
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

pub fn call<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    if !OPEN.load(Ordering::SeqCst) {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    let mut queue = QUEUE.try_lock().ok()?;
    if !OPEN.load(Ordering::Acquire) || queue.len() >= MAX_QUEUED_JOBS {
        return None;
    }
    queue.push_back(Box::new(move || {
        let _ = tx.send(f());
    }));
    rx.recv_timeout(Duration::from_secs(5)).ok()
}

fn take_jobs<T>(queue: &mut VecDeque<T>, limit: usize) -> Vec<T> {
    let count = queue.len().min(limit);
    queue.drain(..count).collect()
}

#[cfg(test)]
mod tests {
    use super::take_jobs;
    use std::collections::VecDeque;

    #[test]
    fn per_tick_limit_preserves_fifo_backlog() {
        let mut queue = VecDeque::from([1, 2, 3]);
        assert_eq!(take_jobs(&mut queue, 2), [1, 2]);
        assert_eq!(queue, VecDeque::from([3]));
    }
}
