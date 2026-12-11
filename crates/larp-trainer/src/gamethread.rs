use crate::locate::Game;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send>;
static QUEUE: Mutex<Vec<Job>> = Mutex::new(Vec::new());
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
        let jobs = std::mem::take(&mut *q);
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
    QUEUE.lock().unwrap().push(Box::new(move || {
        let _ = tx.send(f());
    }));
    rx.recv_timeout(Duration::from_secs(5)).ok()
}
