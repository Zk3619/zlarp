use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const RETRIES: [Duration; 4] = [
    Duration::ZERO,
    Duration::from_millis(250),
    Duration::from_millis(1500),
    Duration::from_millis(5000),
];
const MAX_JOBS: usize = 64;

pub(crate) static ENABLED: AtomicBool = AtomicBool::new(true);

struct Job {
    game: crate::locate::Game,
    entity: u64,
    attempt: usize,
    due: Instant,
}

static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

pub(crate) fn watch_spawn(game: &crate::locate::Game, entity: u64) {
    if !ENABLED.load(Ordering::Relaxed) || entity == 0 {
        return;
    }
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if jobs.iter().any(|job| job.entity == entity) {
        return;
    }
    if jobs.len() >= MAX_JOBS {
        jobs.remove(0);
    }
    jobs.push(Job {
        game: *game,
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

pub(crate) fn tick() {
    if !ENABLED.load(Ordering::Relaxed) {
        JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
        return;
    }
    let now = Instant::now();
    let mut ready = Vec::new();
    {
        let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
        let mut index = 0;
        while index < jobs.len() {
            if jobs[index].due <= now {
                ready.push(jobs.remove(index));
            } else {
                index += 1;
            }
        }
    }
    for mut job in ready {
        if !ENABLED.load(Ordering::Relaxed) {
            break;
        }
        if crate::scriptthread::handle_of(job.game.base, job.entity) != [0, 0]
            && crate::spawn::clear_slot(&job.game, job.entity, crate::spawn::TRACKER_SLOT) > 0
        {
            continue;
        }
        job.attempt += 1;
        if job.attempt >= RETRIES.len() {
            continue;
        }
        job.due = now + RETRIES[job.attempt];
        let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
        if ENABLED.load(Ordering::Relaxed) {
            if jobs.len() >= MAX_JOBS {
                jobs.remove(0);
            }
            jobs.push(job);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_schedule_covers_late_vehicle_component_setup() {
        assert_eq!(RETRIES[0], Duration::ZERO);
        assert_eq!(RETRIES[1], Duration::from_millis(250));
        assert_eq!(RETRIES[2], Duration::from_millis(1500));
        assert_eq!(RETRIES[3], Duration::from_millis(5000));
    }
}
