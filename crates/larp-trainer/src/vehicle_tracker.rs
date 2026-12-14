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
    fixed_preset: bool,
    fallback_applied: bool,
    attempt: usize,
    due: Instant,
}

static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

pub(crate) fn watch_spawn(game: &crate::locate::Game, entity: u64) {
    watch_spawn_mode(game, entity, false);
}

pub(crate) fn watch_spawn_mode(game: &crate::locate::Game, entity: u64, fixed_preset: bool) {
    if !ENABLED.load(Ordering::Relaxed) || entity == 0 {
        return;
    }
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(job) = jobs.iter_mut().find(|job| job.entity == entity) {
        job.fixed_preset |= fixed_preset;
        return;
    }
    if jobs.len() >= MAX_JOBS {
        jobs.remove(0);
    }
    jobs.push(Job {
        game: *game,
        entity,
        fixed_preset,
        fallback_applied: false,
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
            // Read the slot before removing anything (Kerosene's `look`): a vehicle that simply has no
            // tracker is nothing to take off. Every removal is a game call made inside the game update,
            // and the first look comes on the spawn's own tick, before the parts are set up — so this
            // stays a plain read and the retry schedule below covers the late ones.
            && crate::spawn::has_tracker(&job.game, job.entity)
        {
            let removed =
                crate::spawn::clear_slot(&job.game, job.entity, crate::spawn::TRACKER_SLOT);
            if removed > 0 {
                continue;
            }
            // A few builds ignore the remove-part call.  Ordinary spawns can
            // then move to the first clean preset of the same model; a
            // requested police/captured preset is intentionally preserved.
            if !job.fixed_preset
                && !job.fallback_applied
                && let Some(model) = crate::spawn::vehicle_model_hash(job.entity)
                && let Some(preset) = crate::spawn::tracker_free_preset(&job.game, model)
            {
                job.fallback_applied = true;
                let _ = crate::spawn::apply_vehicle_preset(&job.game, job.entity, preset);
                let _ = crate::spawn::clear_slot(&job.game, job.entity, crate::spawn::TRACKER_SLOT);
                continue;
            }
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
