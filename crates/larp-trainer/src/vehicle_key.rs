use crate::scriptthread::{self, native};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub(crate) const SET_DOORS_LOCKED: u64 = 0xF8A2_AA26_6908_7595;
const CLEAR_IMMOBILIZER_A: u64 = 0xE0EF_4FFB_6A7C_23C7;
const CLEAR_IMMOBILIZER_B: u64 = 0xEF71_85CF_3B34_C7C6;
const ATTEMPTS: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_secs(1),
    Duration::from_secs(4),
];
const MAX_JOBS: usize = 64;

pub(crate) static ENABLED: AtomicBool = AtomicBool::new(true);
static MISSING_NATIVE_LOGGED: AtomicBool = AtomicBool::new(false);

struct Job {
    base: u64,
    entity: u64,
    attempt: usize,
    due: Instant,
}

static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

pub(crate) fn watch_spawn(base: u64, entity: u64) {
    if !ENABLED.load(Ordering::Relaxed) || entity == 0 {
        return;
    }
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if jobs.iter().any(|job| job.entity == entity) {
        return;
    }
    if jobs.len() == MAX_JOBS {
        jobs.remove(0);
    }
    jobs.push(Job {
        base,
        entity,
        attempt: 0,
        due: Instant::now(),
    });
}

pub(crate) fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    if !enabled {
        JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

pub(crate) fn toggle() -> bool {
    let enabled = !ENABLED.load(Ordering::Relaxed);
    set_enabled(enabled);
    enabled
}

/// The two calls that take the immobilizer off a car that wants its key: unlocking the doors alone left it unable to
/// start, which is what the "needs the key" prompt is about.
pub(crate) fn clear_immobilizer(handle: [u64; 2]) {
    for id in [CLEAR_IMMOBILIZER_A, CLEAR_IMMOBILIZER_B] {
        native(id, &[handle[0], handle[1], 0]);
    }
}

pub(crate) fn tick() {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if !ENABLED.load(Ordering::Relaxed) {
        jobs.clear();
        return;
    }
    let now = Instant::now();
    let mut index = 0;
    while index < jobs.len() {
        if jobs[index].due > now {
            index += 1;
            continue;
        }
        let job = &mut jobs[index];
        let handle = scriptthread::handle_of(job.base, job.entity);
        if handle == [0, 0] {
            job.attempt += 1;
            if job.attempt == ATTEMPTS.len() {
                jobs.remove(index);
            } else {
                job.due = now + ATTEMPTS[job.attempt] - ATTEMPTS[job.attempt - 1];
                index += 1;
            }
            continue;
        }
        let supported = [SET_DOORS_LOCKED, CLEAR_IMMOBILIZER_A, CLEAR_IMMOBILIZER_B]
            .into_iter()
            .all(scriptthread::has_native);
        if !supported {
            if !MISSING_NATIVE_LOGGED.swap(true, Ordering::Relaxed) {
                crate::log!("vehicle key: required game natives are unavailable; skipped unlock");
            }
            jobs.remove(index);
            continue;
        }
        let results = [
            native(SET_DOORS_LOCKED, &[handle[0], handle[1], 1]),
            native(CLEAR_IMMOBILIZER_A, &[handle[0], handle[1], 0]),
            native(CLEAR_IMMOBILIZER_B, &[handle[0], handle[1], 0]),
        ];
        if results.iter().any(Option::is_none) {
            crate::log!("vehicle key: an unlock native call failed");
            jobs.remove(index);
            continue;
        }
        job.attempt += 1;
        if job.attempt == ATTEMPTS.len() {
            jobs.remove(index);
        } else {
            job.due = now + ATTEMPTS[job.attempt] - ATTEMPTS[job.attempt - 1];
            index += 1;
        }
    }
}
