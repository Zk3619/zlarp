use crate::locate::Game;
use crate::log;
use crate::mem::read;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

pub const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
pub const IS_WAYPOINT_ACTIVE: u64 = 0x3954_A11B_DFD4_E440;
pub const GET_WAYPOINT_COORDS: u64 = 0x3C08_78C4_D64C_F2F8;
pub const GET_CLOSEST_VEHICLE: u64 = 0xC9BA_E7E4_AD0B_A2FC;
pub const GET_VEHICLE_ENGINE_HEALTH: u64 = 0xBC4D_DF7E_6F24_0053;
pub const GET_VEHICLE_PETROL_TANK_HEALTH: u64 = 0x92AF_6741_E1A5_64CA;
pub const SET_VEHICLE_FIXED: u64 = 0x562E_51A9_867E_ED7D;
pub const SET_VEHICLE_ON_GROUND_PROPERLY: u64 = 0xFE1F_80AD_8D9C_CCDA;
pub const ACTIVATE_PHYSICS: u64 = 0x0F1D_F8CF_8EFC_EE52;
pub const IS_VEHICLE_DRIVEABLE: u64 = 0xF09D_8C86_4792_D64E;
pub const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
pub const SET_ENTITY_COORDS: u64 = 0xF9F5_FD94_F97B_C258;
pub const GET_ID_OF_THIS_THREAD: u64 = 0x9410_969F_AAAD_A3CB;
/// Counts game frames. The tick hook below fires on every `PLAYER_PED_ID` call, and the game's own scripts make
/// eight to thirteen of those per frame — so this is what tells one frame from the next.
pub const GET_FRAME_COUNT: u64 = 0x030E_FF3E_8820_56A7;

const EXPECT: u64 = u64::from_le_bytes([0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x83]);
const PROLOGUE: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30];

static HANDLERS: OnceLock<HashMap<u64, u64>> = OnceLock::new();
static GAME_BASE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Set while the game's script thread runs our tick, that is while we are inside the game update on the
    /// one thread that runs both queues. A job queued from here could only be taken after this tick returns,
    /// so waiting for it would wait out the whole timeout: `call` and `call_in` run it here instead.
    static IN_TICK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn in_tick() -> bool {
    IN_TICK.try_with(|f| f.get()).unwrap_or(false)
}

/// Puts the flag back as it was, on every way out of the tick (including a panic caught by `guard`).
struct Ticking(bool);

impl Ticking {
    fn enter() -> Self {
        Self(IN_TICK.try_with(|f| f.replace(true)).unwrap_or(false))
    }
}

impl Drop for Ticking {
    fn drop(&mut self) {
        let _ = IN_TICK.try_with(|f| f.set(self.0));
    }
}

pub fn game_base() -> u64 {
    GAME_BASE.load(Ordering::SeqCst)
}

type Job = Box<dyn FnOnce() + Send>;
const MAX_QUEUED_JOBS: usize = 1024;
/// Jobs taken in the first batch of a tick, every tick.
const MAX_JOBS_PER_TICK: usize = 8;
/// Jobs a tick may take when the queue is still deep after the first batch, and the total it may run. The
/// worker loop asks for far more jobs per second than eight a frame can drain (a script thread at 25 fps drains
/// two hundred), so the queue sat near its 1024 cap and every blocking `call` queued behind it waited out its
/// five-second timeout. A tick now keeps draining while there is a backlog, within a two-millisecond budget so
/// the game's frame is not the price.
const MAX_JOBS_BURST: usize = 128;
const JOB_BUDGET: Duration = Duration::from_millis(2);
static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());

type Affine = (u64, u64, fn() -> bool, Box<dyn FnOnce(u64) + Send>);
#[allow(clippy::type_complexity)]
static AFFINE: Mutex<VecDeque<Affine>> = Mutex::new(VecDeque::new());
static NEXT_AFFINE_ID: AtomicU64 = AtomicU64::new(1);
static AT: AtomicU64 = AtomicU64::new(0);
static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static OPEN: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
static ELECTED: AtomicU64 = AtomicU64::new(u64::MAX);
static ELECTED_SEEN: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// The last game frame the pipeline ran on, so the other calls `PLAYER_PED_ID` gets in that frame can leave.
static LAST_FRAME: AtomicU64 = AtomicU64::new(0);

#[repr(C)]
struct Ctx {
    args: *mut u64,
    ret: *mut u64,
    argc: i32,
    retc: i32,
}

fn scan(base: u64) -> HashMap<u64, u64> {
    let mut ids: HashMap<u64, u64> = HashMap::new();
    let mut dup = std::collections::HashSet::new();
    let Some((t0, t1)) = crate::natives::text_range(base) else {
        return ids;
    };
    let Some(pe) = read::<u32>(base + 0x3c).map(u64::from) else {
        return ids;
    };
    let (Some(pd), Some(size)) = (
        read::<u32>(base + pe + 24 + 112 + 24),
        read::<u32>(base + pe + 24 + 112 + 28),
    ) else {
        return ids;
    };
    let Some(table) = crate::mem::read_bytes(base + u64::from(pd), size as usize) else {
        return ids;
    };
    for e in table.as_chunks::<12>().0 {
        let (b, end) = (
            base + u64::from(u32::from_le_bytes(e[0..4].try_into().unwrap())),
            base + u64::from(u32::from_le_bytes(e[4..8].try_into().unwrap())),
        );
        if b < t0 || end > t1 || end - b < 0x10 {
            continue;
        }
        let Some(f) = crate::mem::read_bytes(b, (end - b).min(0x50) as usize) else {
            continue;
        };
        let Some(q) = f.windows(4).position(|w| w == [0x83, 0x79, 0x10, 0x00]) else {
            continue;
        };
        let mut tgt = None;
        for k in q + 4..(q + 16).min(f.len().saturating_sub(6)) {
            if f[k] == 0x78 {
                tgt = Some((b + k as u64 + 2).wrapping_add(f[k + 1] as i8 as i64 as u64));
                break;
            }
            if f[k] == 0x0f && f[k + 1] == 0x88 {
                tgt = Some((b + k as u64 + 6).wrapping_add(i32::from_le_bytes(
                    f[k + 2..k + 6].try_into().unwrap(),
                ) as i64 as u64));
                break;
            }
        }
        let Some(t) = tgt.filter(|&t| t >= t0 && t + 24 <= t1) else {
            continue;
        };
        let Some(c) = crate::mem::read_bytes(t, 24) else {
            continue;
        };
        if let Some(k) =
            (0..14).find(|&k| (c[k] == 0x48 || c[k] == 0x49) && (0xb8..=0xbf).contains(&c[k + 1]))
        {
            let id = u64::from_le_bytes(c[k + 2..k + 10].try_into().unwrap());
            if ids.insert(id, b).is_some() {
                dup.insert(id);
            }
        }
    }
    for d in dup {
        ids.remove(&d);
    }
    ids
}

/// Times the parts of a tick and, when the whole tick ran long, says which parts did: a frame that costs the game
/// twenty or thirty milliseconds shows up as the car stopping dead for a moment, and the only way to know which module
/// is paying for it is to ask. One line a second at most, so a slow run cannot fill the log.
struct TickClock {
    at: std::time::Instant,
    parts: Vec<(&'static str, std::time::Duration)>,
}

/// When the tick line was last written. It has to outlive the tick: a per-tick stamp is always younger than a second,
/// so it silently swallowed every line it was meant to allow (which is why the first run of this instrument said
/// nothing at all).
static TICK_SAID: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// How long the last tick took, for the car-stop watch to quote.
pub(crate) static TICK_LAST_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// How often the hook fired, how many passes it turned into, and what those passes cost. The two ratios are the
/// whole point of the frame gate: hook calls per pass stays at eight to thirteen (the game's own scripts call
/// `PLAYER_PED_ID` that often), while passes per frame must be one. Before the gate those two were the same
/// number, which is why the pipeline did thirteen frames' work in every frame.
static HOOK_CALLS: AtomicU64 = AtomicU64::new(0);
static PASSES: AtomicU64 = AtomicU64::new(0);
static SPENT_NS: AtomicU64 = AtomicU64::new(0);
/// The script thread's job queue, as the pace line reports it: how many jobs were queued and how many the tick
/// ran, how many blocking `call`s found the queue full or waited out their five-second timeout, and the queue's
/// depth now and its peak since the last line. A worker starved by its own queue used to be invisible: the only
/// sign was that a sample "did not happen", which looked like the sampler not running at all.
static QUEUE_DEPTH: AtomicU64 = AtomicU64::new(0);
static QUEUE_PEAK: AtomicU64 = AtomicU64::new(0);
static JOBS_QUEUED: AtomicU64 = AtomicU64::new(0);
static JOBS_RUN: AtomicU64 = AtomicU64::new(0);
static CALLS_OK: AtomicU64 = AtomicU64::new(0);
static CALLS_FULL: AtomicU64 = AtomicU64::new(0);
static CALLS_TIMEOUT: AtomicU64 = AtomicU64::new(0);
static CALL_WAIT_NS: AtomicU64 = AtomicU64::new(0);
/// What the pace line needs from the worker loop, kept here so `say_pace` can print both.
pub(crate) static WORKER_LAST_MS: AtomicU64 = AtomicU64::new(0);
static WORKER_MAX_MS: AtomicU64 = AtomicU64::new(0);
static WORKER_NS: AtomicU64 = AtomicU64::new(0);
static WORKER_ITERS: AtomicU64 = AtomicU64::new(0);

/// Count one worker loop pass and how long it took, for the pace line. A worker pass that takes seconds is what
/// starves everything that runs after it in the loop — `multiplayer` is the last of them.
pub(crate) fn note_worker_pass(took: std::time::Duration) {
    let ns = took.as_nanos() as u64;
    WORKER_LAST_MS.store((ns / 1_000_000) as u64, Ordering::Relaxed);
    WORKER_MAX_MS.fetch_max(ns / 1_000_000, Ordering::Relaxed);
    WORKER_NS.fetch_add(ns, Ordering::Relaxed);
    WORKER_ITERS.fetch_add(1, Ordering::Relaxed);
}

/// The slowest worker step seen since the last pace line, when any step took over 50 ms. A worker pass that
/// stalls for seconds hides which module did it; this names it. Updated only on slow steps, so it never
/// competes for the lock in the common case.
static WORKER_BLAME: Mutex<Option<(&'static str, u64)>> = Mutex::new(None);

/// Record one step of the worker loop when it took long enough to matter (`50 ms`), keeping the slowest.
pub(crate) fn note_worker_step(name: &'static str, took: std::time::Duration) {
    let ms = took.as_millis() as u64;
    if ms < 50 {
        return;
    }
    let mut blame = WORKER_BLAME.lock().unwrap_or_else(|e| e.into_inner());
    if blame.is_none_or(|(_, was)| ms > was) {
        *blame = Some((name, ms));
    }
}

/// One snapshot of the job queue and the worker loop, for the pace line to diff against the previous one.
#[derive(Clone, Copy, Default)]
struct QueueSample {
    queued: u64,
    run: u64,
    ok: u64,
    full: u64,
    timeout: u64,
    wait_ns: u64,
    worker_passes: u64,
    worker_ns: u64,
    worker_max_ms: u64,
}

fn queue_sample() -> QueueSample {
    QueueSample {
        queued: JOBS_QUEUED.load(Ordering::Relaxed),
        run: JOBS_RUN.load(Ordering::Relaxed),
        ok: CALLS_OK.load(Ordering::Relaxed),
        full: CALLS_FULL.load(Ordering::Relaxed),
        timeout: CALLS_TIMEOUT.load(Ordering::Relaxed),
        wait_ns: CALL_WAIT_NS.load(Ordering::Relaxed),
        worker_passes: WORKER_ITERS.load(Ordering::Relaxed),
        worker_ns: WORKER_NS.load(Ordering::Relaxed),
        // Read, not swapped: this runs on every tick, and swapping here reset the peak before the pace line
        // (printed every ten seconds) could report it — which is why it always said "longest 0 ms".
        worker_max_ms: WORKER_MAX_MS.load(Ordering::Relaxed),
    }
}

static PACE: Mutex<Option<(u64, u64, u64, std::time::Instant, QueueSample)>> = Mutex::new(None);
static GATE_SAID: AtomicBool = AtomicBool::new(false);

/// Says once whether the gate is on, then every ten seconds how the frame is going: a line the log file keeps,
/// unlike the install-time `log!`, which only reaches the console.
fn say_pace() {
    let calls = HOOK_CALLS.load(Ordering::Relaxed);
    let passes = PASSES.load(Ordering::Relaxed);
    let spent = SPENT_NS.load(Ordering::Relaxed);
    let now = std::time::Instant::now();
    let mut pace = PACE.lock().unwrap_or_else(|e| e.into_inner());
    let sample = queue_sample();
    let Some((was_calls, was_passes, was_spent, at, was)) = *pace else {
        *pace = Some((calls, passes, spent, now, sample));
        return;
    };
    let secs = now.duration_since(at).as_secs_f32();
    if secs < 10.0 {
        return;
    }
    *pace = Some((calls, passes, spent, now, sample));
    let ran = (passes - was_passes).max(1) as f32;
    let each = (spent - was_spent) as f32 / ran / 1e6;
    let ok = sample.ok - was.ok;
    let avg_wait = if ok > 0 { (sample.wait_ns - was.wait_ns) as f32 / ok as f32 / 1e6 } else { 0.0 };
    let worker_passes = sample.worker_passes - was.worker_passes;
    let worker_each = if worker_passes > 0 {
        (sample.worker_ns - was.worker_ns) as f32 / worker_passes as f32 / 1e6
    } else {
        0.0
    };
    let blame = WORKER_BLAME.lock().unwrap_or_else(|e| e.into_inner()).take();
    let blame = blame.map_or_else(String::new, |(name, ms)| format!(", slowest {name} {ms} ms"));
    WORKER_MAX_MS.store(0, Ordering::Relaxed);
    crate::log::action(&format!(
        "script thread: {:.1} fps, {:.1} hook calls per pass, {:.2} ms of pipeline a frame; jobs queued {} run {}, calls {} ok ({} ms avg) {} full {} timeout, queue {} peak {}; worker {} passes, {:.0} ms each, longest {} ms{}; on the car or ped {}",
        ran / secs,
        (calls - was_calls) as f32 / ran,
        each,
        sample.queued - was.queued,
        sample.run - was.run,
        ok,
        avg_wait,
        sample.full - was.full,
        sample.timeout - was.timeout,
        QUEUE_DEPTH.load(Ordering::Relaxed),
        QUEUE_PEAK.swap(0, Ordering::Relaxed),
        worker_passes,
        worker_each,
        sample.worker_max_ms,
        blame,
        // Every ten seconds, what the modules are doing to the player's car and ped: a driving task, a steering
        // bias or a velocity write shows up here even when the car does not stop — which is the other half of the
        // report this exists for, the car being steered while the player drives it.
        touched_recent(1),
    ));
}

/// The one line that says whether the gate took: if the frame counter is not bound the pipeline still runs on
/// every `PLAYER_PED_ID` call, and that is the difference between one pass a frame and thirteen.
fn say_gate_once() {
    if GATE_SAID.swap(true, Ordering::Relaxed) {
        return;
    }
    // Kept in a binding: the line below picks between it and a literal, and a `&format!` in that position would
    // be a temporary freed at the end of the `if`.
    let narrowed = crate::narrowed_parts().map(|names| {
        format!(
            "script thread: parts.ini narrows the tick to {} — every other module is off, so a stop logged now is one of these",
            names.join(", ")
        )
    });
    let line = if crate::inert() {
        "script thread: inert (inert.ini says inert=1) — no module runs, only the car watch, so a stop logged now is not the trainer's"
    } else if let Some(narrowed) = narrowed.as_deref() {
        narrowed
    } else if native(GET_FRAME_COUNT, &[]).is_some() {
        "script thread: one pass per game frame (the hook fires on every PLAYER_PED_ID call, the pipeline runs once)"
    } else {
        "script thread: the frame counter is not bound, so every PLAYER_PED_ID call runs the whole pipeline"
    };
    crate::log::action(line);
}

impl TickClock {
    fn new() -> Self {
        Self {
            at: std::time::Instant::now(),
            parts: Vec::with_capacity(24),
        }
    }
    fn part(&mut self, name: &'static str, f: impl FnOnce()) {
        // `parts.ini` narrows the tick to the modules it names, so one module at a time can be blamed for the car
        // stopping dead (`crate::runs`). With no such file every module runs, and this costs one string compare.
        if !crate::runs(name) {
            return;
        }
        let at = std::time::Instant::now();
        f();
        self.parts.push((name, at.elapsed()));
    }
    fn done(&mut self) {
        let total = self.at.elapsed();
        TICK_LAST_MS.store(total.as_millis() as u64, Ordering::Relaxed);
        PASSES.fetch_add(1, Ordering::Relaxed);
        SPENT_NS.fetch_add(total.as_nanos() as u64, Ordering::Relaxed);
        if total < std::time::Duration::from_millis(10) {
            self.parts.clear();
            return;
        }
        {
            let mut said = TICK_SAID.lock().unwrap_or_else(|e| e.into_inner());
            if said.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(1)) {
                self.parts.clear();
                return;
            }
            *said = Some(std::time::Instant::now());
        }
        let mut parts = std::mem::take(&mut self.parts);
        parts.sort_by(|a, b| b.1.cmp(&a.1));
        let said: Vec<String> = parts
            .iter()
            .take(4)
            .filter(|(_, took)| *took >= std::time::Duration::from_millis(1))
            .map(|(name, took)| format!("{name} {} ms", took.as_millis()))
            .collect();
        crate::log::action(&format!(
            "tick: {} ms in the game update ({})",
            total.as_millis(),
            said.join(", ")
        ));
    }
}

extern "system" fn on_tick() {
    IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
    HOOK_CALLS.fetch_add(1, Ordering::Relaxed);
    // Everything this tick runs is already on the game's script thread: `call`/`call_in` and the game
    // thread's queue must run their work here rather than wait for a tick that cannot start.
    let _ticking = Ticking::enter();
    // The hook sits on `PLAYER_PED_ID`, and the game's own scripts call that eight to thirteen times in every
    // frame. Running the whole pipeline on each of those calls did thirteen frames' work per frame — thirteen
    // times the native calls, thirteen times the pool walks, all of it taken off the CPU the game needs for
    // streaming, and every "one tick" in the logs actually meaning a thirteenth of a frame. One pass per game
    // frame is what the pipeline was written for.
    //
    // The frame marker is taken only after this thread owns the tick, never before: another script thread calling
    // PLAYER_PED_ID while we are inside the tick must not be able to burn the frame and leave it unrun.
    if OPEN.load(Ordering::SeqCst)
        && BUSY
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    {
        if first_call_this_frame() {
            say_gate_once();
            crate::guard("script thread tick", || {
                let mut clock = TickClock::new();
                if crate::inert() {
                    // Nothing but the car watch: see `crate::inert` for the one comparison this is for.
                    clock.part("motion", || crate::motion::tick_watched());
                    clock.done();
                    say_pace();
                    return;
                }
                if elected() {
                    if crate::runs("jobs") {
                        // First batch as before; then keep draining while the queue is still deep, within a
                        // time budget so a backlog cannot cost the game its frame.
                        let at = std::time::Instant::now();
                        let mut ran = 0u64;
                        loop {
                            let batch = QUEUE
                                .try_lock()
                                .map(|mut q| {
                                    let limit = if ran == 0 {
                                        MAX_JOBS_PER_TICK
                                    } else {
                                        MAX_JOBS_BURST
                                    };
                                    let jobs = take_jobs(&mut q, limit);
                                    QUEUE_DEPTH.store(q.len() as u64, Ordering::Relaxed);
                                    jobs
                                })
                                .unwrap_or_default();
                            if batch.is_empty() {
                                break;
                            }
                            ran += batch.len() as u64;
                            for j in batch {
                                j();
                            }
                            if ran >= MAX_JOBS_BURST as u64 || at.elapsed() >= JOB_BUDGET {
                                break;
                            }
                        }
                        JOBS_RUN.fetch_add(ran, Ordering::Relaxed);
                    }
                    if crate::cpp_backend::enabled() {
                        if crate::runs("cpp") {
                            crate::cpp_backend::tick();
                        }
                    } else {
                        clock.part("director", || crate::director::observe());
                        clock.part("toggles", || crate::toggles::tick());
                        clock.part("abilities", || crate::abilities::tick());
                        clock.part("world", || crate::world_controls::tick());
                        clock.part("key", || crate::vehicle_key::tick());
                        clock.part("tracker", || crate::vehicle_tracker::tick());
                        clock.part("spawn", || crate::vehicle_spawn::tick());
                        clock.part("character", || crate::character::tick());
                        clock.part("progress", || crate::progress::tick());
                        clock.part("training", || crate::training::tick());
                        clock.part("weather", || crate::weather::tick());
                        clock.part("bodyshape", || crate::bodyshape::tick());
                        clock.part("teleport", || crate::teleport::tick());
                        clock.part("weapons", || crate::weapons::tick());
                        clock.part("car", || crate::car::tick());
                        clock.part("autodrive", || crate::autodrive::tick());
                        clock.part("custom", || crate::vehicle_custom::tick());
                        clock.part("motion", || crate::motion::tick_watched());
                        clock.part("shop", || crate::vehicle_shop::script_tick());
                        clock.part("map", || crate::map_reveal::tick());
                        clock.part("esp", || crate::esp::script_tick());
                    }
                }
                if crate::runs("affine") {
                    run_affine();
                }
                if !crate::cpp_backend::enabled() {
                    clock.part("people", || crate::people::tick());
                }
                clock.done();
                say_pace();
            });
        }
        BUSY.store(false, Ordering::SeqCst);
    }
    IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
}

/// True once per game frame, false for the rest of the calls the game's scripts make in that frame. When the
/// frame counter cannot be read the answer is always true: doing the work too often is the old behaviour and
/// still correct, while doing it never would switch the trainer off.
fn first_call_this_frame() -> bool {
    let frame = native(GET_FRAME_COUNT, &[]).map_or(0, |r| r[0]);
    if frame == 0 {
        return true;
    }
    LAST_FRAME.swap(frame, Ordering::Relaxed) != frame
}

fn run_affine() {
    // Affine entries are (job_id, target_thread, want, job). Match on target_thread
    // (field 1), never job_id (field 0) — otherwise call_in never runs.
    #[allow(clippy::type_complexity)]
    let mine: Vec<(u64, Box<dyn FnOnce(u64) + Send>)> = {
        let Ok(mut q) = AFFINE.try_lock() else { return };
        if q.is_empty() {
            return;
        }
        let Some(id) = native(GET_ID_OF_THIS_THREAD, &[]).map(|r| r[0] as u32 as u64) else {
            return;
        };
        let mut mine = Vec::with_capacity(MAX_JOBS_PER_TICK);
        let mut index = 0;
        while index < q.len() && mine.len() < MAX_JOBS_PER_TICK {
            let (_, thread, want, _) = &q[index];
            if *thread == id || (*thread == 0 && want()) {
                let (_, _, _, job) = q.remove(index).expect("index checked against queue length");
                mine.push((id, job));
            } else {
                index += 1;
            }
        }
        mine
    };
    for (id, j) in mine {
        j(id);
    }
}

fn take_jobs<T>(queue: &mut VecDeque<T>, limit: usize) -> Vec<T> {
    let count = queue.len().min(limit);
    queue.drain(..count).collect()
}

/// `(job_id, target_thread, want)` — `want` runs only when `target_thread == 0`.
fn affine_ready(job_id: u64, target_thread: u64, want: bool, current_thread: u64) -> bool {
    let _ = job_id;
    target_thread == current_thread || (target_thread == 0 && want)
}

#[allow(clippy::items_after_test_module)]
#[cfg(test)]
mod queue_tests {
    use super::{affine_ready, runs_here, take_jobs};
    use std::collections::VecDeque;

    #[test]
    fn per_tick_limit_preserves_fifo_backlog() {
        let mut queue = VecDeque::from([1, 2, 3, 4]);
        assert_eq!(take_jobs(&mut queue, 2), [1, 2]);
        assert_eq!(queue, VecDeque::from([3, 4]));
        assert_eq!(take_jobs(&mut queue, 8), [3, 4]);
        assert!(queue.is_empty());
    }

    #[test]
    fn affine_matches_target_thread_not_job_id() {
        // A naive `(job_id, _, want, _)` destructure would compare job_id to the
        // script thread id and never run any call_in work.
        assert!(!affine_ready(7, 0, false, 42));
        assert!(affine_ready(7, 0, true, 42));
        assert!(affine_ready(7, 42, false, 42));
        assert!(!affine_ready(42, 7, true, 42));
    }

    /// Work asked for from inside the tick has to run there: the queue it would join is drained by that
    /// same tick, so a round trip could only time out — which is how a spawn froze the game for 20 s
    /// (four tracker retries, five seconds each, inside the game update).
    #[test]
    fn a_job_asked_for_inside_the_tick_runs_on_this_thread() {
        assert!(runs_here(true, 0, 42, true));
        assert!(runs_here(true, 42, 42, false));
        assert!(!runs_here(true, 7, 42, true));
        assert!(!runs_here(false, 0, 42, true));
        assert!(!runs_here(false, 42, 42, true));
    }
}

/// Whether a job asked for from the current thread has to run here instead of going on the queue: the
/// queue is drained by this same tick, so waiting for it could only time out. `thread == 0` means any
/// thread that satisfies `want`.
fn runs_here(in_tick: bool, thread: u64, current: u64, want: bool) -> bool {
    in_tick && (thread == current || (thread == 0 && want))
}

pub fn call_in<R: Send + 'static>(
    thread: u64,
    want: fn() -> bool,
    wait: Duration,
    f: impl FnOnce() -> R + Send + 'static,
) -> Option<(R, u64)> {
    if !OPEN.load(Ordering::SeqCst) {
        return None;
    }
    if in_tick() {
        let id = native(GET_ID_OF_THIS_THREAD, &[]).map_or(0, |r| u64::from(r[0] as u32));
        let want = thread == 0 && want();
        if runs_here(true, thread, id, want) {
            return Some((f(), id));
        }
    }
    let (tx, rx) = mpsc::channel();
    let id = NEXT_AFFINE_ID.fetch_add(1, Ordering::Relaxed);
    // Drop the queue lock before waiting — the script tick needs AFFINE to run jobs.
    {
        let Ok(mut queue) = AFFINE.lock() else {
            return None;
        };
        if !OPEN.load(Ordering::Acquire) || queue.len() >= MAX_QUEUED_JOBS {
            if OPEN.load(Ordering::Acquire) {
                CALLS_FULL.fetch_add(1, Ordering::Relaxed);
            }
            return None;
        }
        queue.push_back((
            id,
            thread,
            want,
            Box::new(move |id| {
                let _ = tx.send((f(), id));
            }),
        ));
    }
    let at = std::time::Instant::now();
    let r = rx.recv_timeout(wait).ok();
    CALL_WAIT_NS.fetch_add(at.elapsed().as_nanos() as u64, Ordering::Relaxed);
    if r.is_some() {
        CALLS_OK.fetch_add(1, Ordering::Relaxed);
    } else {
        CALLS_TIMEOUT.fetch_add(1, Ordering::Relaxed);
    }
    if r.is_none()
        && let Ok(mut queue) = AFFINE.lock()
    {
        queue.retain(|(queued_id, _, _, _)| *queued_id != id);
    }
    r
}

fn elected() -> bool {
    let Some(id) = native(GET_ID_OF_THIS_THREAD, &[]).map(|r| r[0] as u32 as u64) else {
        return false;
    };
    let Ok(mut seen) = ELECTED_SEEN.try_lock() else {
        return false;
    };
    let now = std::time::Instant::now();
    let cur = ELECTED.load(Ordering::SeqCst);
    if cur == id || cur == u64::MAX || seen.is_none_or(|t| now - t > Duration::from_secs(1)) {
        if cur != id {
            log!("scriptthread: running in game script thread {id}");
        }
        ELECTED.store(id, Ordering::SeqCst);
        *seen = Some(now);
        return true;
    }
    false
}

fn trampoline(back: u64) -> Vec<u8> {
    let mut c = vec![
        0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53,
    ];
    c.extend([0x48, 0x83, 0xec, 0x60]);
    for n in 0..6u8 {
        c.extend([0xf3, 0x0f, 0x7f, 0x44 | (n << 3), 0x24, n * 0x10]);
    }
    c.extend([0x48, 0x83, 0xec, 0x20]);
    c.extend([0x48, 0xb8]);
    c.extend((on_tick as extern "system" fn() as usize as u64).to_le_bytes());
    c.extend([0xff, 0xd0]);
    c.extend([0x48, 0x83, 0xc4, 0x20]);
    for n in 0..6u8 {
        c.extend([0xf3, 0x0f, 0x6f, 0x44 | (n << 3), 0x24, n * 0x10]);
    }
    c.extend([0x48, 0x83, 0xc4, 0x60]);
    c.extend([
        0x41, 0x5b, 0x41, 0x5a, 0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, 0x58,
    ]);
    c.extend(PROLOGUE);
    c.extend([0xff, 0x25, 0, 0, 0, 0]);
    c.extend(back.to_le_bytes());
    c
}

pub fn install(g: &Game) {
    GAME_BASE.store(g.base, Ordering::SeqCst);
    let h = HANDLERS.get_or_init(|| scan(g.base));
    let Some(&site) = h.get(&PLAYER_PED_ID) else {
        return log!(
            "scriptthread: {} commands bound, PLAYER_PED_ID not among them",
            h.len()
        );
    };
    if crate::vmhook::patch(site, EXPECT, trampoline, 2) {
        AT.store(site, Ordering::SeqCst);
        OPEN.store(true, Ordering::SeqCst);
    }
    log!(
        "scriptthread: {} commands bound, hook {}; one pass per game frame {}",
        h.len(),
        OPEN.load(Ordering::SeqCst),
        if h.contains_key(&GET_FRAME_COUNT) {
            "on"
        } else {
            "off (the frame counter is not bound, so every PLAYER_PED_ID call runs the pipeline)"
        }
    );
}

pub fn remove() {
    OPEN.store(false, Ordering::SeqCst);
    let site = AT.swap(0, Ordering::SeqCst);
    if site != 0 {
        unsafe { crate::vmhook::store_code(site, EXPECT) };
    }
    std::thread::sleep(Duration::from_millis(200));
    while IN_FLIGHT.load(Ordering::SeqCst) != 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
    QUEUE.lock().unwrap().clear();
    AFFINE.lock().unwrap().clear();
}

pub fn call<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    if !OPEN.load(Ordering::SeqCst) {
        return None;
    }
    // Inside the tick: this is already the script thread (see `call_in`).
    if in_tick() {
        return Some(f());
    }
    let rx = try_call_async(f)?;
    let at = std::time::Instant::now();
    let out = rx.recv_timeout(Duration::from_secs(5)).ok();
    CALL_WAIT_NS.fetch_add(at.elapsed().as_nanos() as u64, Ordering::Relaxed);
    if out.is_some() {
        CALLS_OK.fetch_add(1, Ordering::Relaxed);
    } else {
        CALLS_TIMEOUT.fetch_add(1, Ordering::Relaxed);
    }
    out
}

/// Queue work for the script thread without making the caller wait for a game
/// tick. The returned receiver can be polled from a worker or UI loop.
pub fn try_call_async<R: Send + 'static>(
    f: impl FnOnce() -> R + Send + 'static,
) -> Option<mpsc::Receiver<R>> {
    if !OPEN.load(Ordering::Acquire) {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    // Blocking lock for enqueue (WorldSmith-style). Script ticks use try_lock so
    // they never deadlock against a waiting caller.
    let Ok(mut queue) = QUEUE.lock() else {
        return None;
    };
    if !OPEN.load(Ordering::Acquire) {
        return None;
    }
    if queue.len() >= MAX_QUEUED_JOBS {
        CALLS_FULL.fetch_add(1, Ordering::Relaxed);
        return None;
    }
    queue.push_back(Box::new(move || {
        let _ = tx.send(f());
    }));
    let depth = queue.len() as u64;
    QUEUE_DEPTH.store(depth, Ordering::Relaxed);
    QUEUE_PEAK.fetch_max(depth, Ordering::Relaxed);
    JOBS_QUEUED.fetch_add(1, Ordering::Relaxed);
    Some(rx)
}

/// Natives the tick's modules called **on the player's car or the player's ped**, with the tick they were called in.
///
/// This is the answer to the one question left. The car's velocity is zero at the next frame boundary, the frame
/// itself was normal, and no native the watch knows about ever wrote to the car — so whatever does it is either a
/// native nobody thought of or not a native at all. Every module's call goes through `native()`, and an entity
/// native takes its entity as the **first** word, so this ring sees all of them. `motion`'s own reads are left out
/// ([`crate::motion::watching`]): five a tick, and they say nothing.
///
/// The ped is in it as well, and that is what the steering question needs: a driving task is given to the **ped**,
/// not the car, so a ring of the car alone would never show one. An entry is marked `c` (the car) or `p` (the ped).
///
/// Only `args[0]` decides. The first version matched the handle anywhere in the arguments, to catch
/// `ATTACH_ENTITY_TO_ENTITY`; an entity handle here is a small integer, so that matched every call that passed the
/// same small number — `SET_ENTITY_VELOCITY` "six times a tick", `IS_PED_SHOOTING`, `SET_PED_INFINITE_AMMO_CLIP` —
/// and said nothing at all.
static TOUCHED: Mutex<std::collections::VecDeque<(u64, u64, char, [u64; 3])>> =
    Mutex::new(std::collections::VecDeque::new());
/// How many calls are kept: a few ticks of module work, and a stuck module cannot grow this.
const TOUCHED_KEPT: usize = 128;

fn note_touched(id: u64, args: &[u64]) {
    if crate::motion::watching() {
        return;
    }
    // The handle is two words and only the **second** names the entity (see `motion::CAR`): the first word is
    // shared by the ped and the car, so comparing it tagged every call as the car's and never as the ped's.
    let Some(&name) = args.get(1) else {
        return;
    };
    let car = crate::motion::CAR.load(Ordering::Relaxed);
    let ped = crate::motion::PED.load(Ordering::Relaxed);
    let who = if car != 0 && name == car {
        'c'
    } else if ped != 0 && name == ped {
        'p'
    } else {
        return;
    };
    // The first three arguments after the handle: a velocity write of zero, a proof flag or a steering bias is
    // named by the numbers themselves, and this is where they would be.
    let mut after = [0u64; 3];
    for (slot, arg) in after.iter_mut().zip(args.iter().skip(1)) {
        *slot = *arg;
    }
    let tick = crate::motion::ticks();
    let mut touched = TOUCHED.lock().unwrap_or_else(|e| e.into_inner());
    if touched.len() >= TOUCHED_KEPT {
        touched.pop_front();
    }
    touched.push_back((tick, id, who, after));
}

/// What the modules called on the player's car or ped in the last `back` ticks, oldest first, as
/// `0xID@tNc[a,b,c]` names (`c` the car, `p` the ped, the arguments after the handle in hex): `none` when they
/// called nothing on either, which is itself the answer.
pub(crate) fn touched_recent(back: u64) -> String {
    let now = crate::motion::ticks();
    let touched = TOUCHED.lock().unwrap_or_else(|e| e.into_inner());
    let names: Vec<String> = touched
        .iter()
        .filter(|(tick, _, _, _)| now.saturating_sub(*tick) <= back)
        .map(|(tick, id, who, after)| {
            format!("{id:#x}@{tick}{who}[{:#x},{:#x},{:#x}]", after[0], after[1], after[2])
        })
        .collect();
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(" ")
    }
}

pub fn has_native(id: u64) -> bool {
    OPEN.load(Ordering::Acquire) && HANDLERS.get().is_some_and(|h| h.contains_key(&id))
}

/// Attribute a velocity write that lands on the car the stop watch is following. The car's handle is a pointer in
/// `args[0]`; entity functions pass it as the first two words. Only a near-zero write is interesting: that is the
/// shape of the "car stops dead with nothing around" symptom. The tag a module set just before its call is latched
/// so the next `car stop:` line can name the author instead of us guessing at a ten-second timer.
fn watch_zero_speed(id: u64, args: &[u64]) {
    const SET_VELOCITY: u64 = 0x9169_2E90_E366_4484;
    const SET_FORWARD_SPEED: u64 = 0x60ED_0918_0606_D50B;
    const FREEZE: u64 = 0x294E_68AB_8261_0485;
    // Anything that stops the game's own simulation clock makes a car look "frozen" without any velocity write:
    // the clock stops, the physics step does not run, and the speed reads zero next frame. Name every such call.
    const PAUSE_CLOCK: u64 = 0x6D40_C881_B2E5_A6F3;
    const SET_GAME_PAUSED: u64 = 0xD74E_21B5_0513_F772;
    const SET_TIME_SCALE: u64 = 0xAF7A_B7A9_697D_509F;
    if id == PAUSE_CLOCK || id == SET_GAME_PAUSED || id == SET_TIME_SCALE {
        crate::log::action(&format!(
            "sim clock control: native {id:#018x} args [{}]",
            args.iter().map(|a| format!("{a:#x}")).collect::<Vec<_>>().join(",")
        ));
        return;
    }
    if id != SET_VELOCITY && id != SET_FORWARD_SPEED && id != FREEZE {
        watch_stopper(id, args);
        return;
    }
    let car = crate::motion::CAR.load(std::sync::atomic::Ordering::Relaxed);
    if car == 0 || args.get(1).copied() != Some(car) {
        return;
    }
    // A Vector3 is pushed as two cells here (x|y packed, then z) but as three separate floats in `multiplayer`.
    // Accept both layouts, and record ANY zero/freeze write to the player's car unconditionally: the module tag is
    // only a hint and must never be the gate, or a writer that forgot to set it stays invisible (the old bug).
    if takes_speed_away(id, args) {
        let tag = crate::motion::WRITER_TAG.swap(0, std::sync::atomic::Ordering::Relaxed);
        // 9 = a native write we saw with no module tag: name it in the log too.
        crate::motion::LAST_ZERO_WRITER.store(if tag != 0 { tag } else { 9 }, std::sync::atomic::Ordering::Relaxed);
        crate::log::action(&format!(
            "zero write caught: native {id:#018x} target {car:#x} args [{}] tag {tag}",
            args.iter().map(|a| format!("{a:#x}")).collect::<Vec<_>>().join(",")
        ));
    }
}

/// Whether this call to a velocity or freeze native takes the car's speed away, by its arguments alone.
///
/// A Vector3 argument is two slots (x|y packed, then z) or, in some callers, three floats; both layouts count.
/// A call with **no** vector slots at all counts as zero too: the argument buffer is zeroed past what the caller
/// filled, so `SET_ENTITY_VELOCITY(handle)` is `SET_ENTITY_VELOCITY(handle, (0,0,0))` to the game. That is how the
/// multiplayer sampler's mislabelled getter stopped the car every ten seconds while this watch reported "none in
/// trainer": `args.get(2..4)` was `None` for a two-word call, so the write went unseen.
fn takes_speed_away(id: u64, args: &[u64]) -> bool {
    const SET_VELOCITY: u64 = 0x9169_2E90_E366_4484;
    const SET_FORWARD_SPEED: u64 = 0x60ED_0918_0606_D50B;
    const FREEZE: u64 = 0x294E_68AB_8261_0485;
    let zero = |bits: u64| f32::from_bits(bits as u32).abs() < 0.5;
    let at = |i: usize| args.get(i).copied().unwrap_or(0);
    match id {
        SET_VELOCITY => {
            if args.len() >= 5 {
                // Three separate float slots (x, y, z): the layout some callers use.
                (0..3).all(|i| zero(at(2 + i)))
            } else {
                // Packed (x|y, z); a two-word call leaves both slots zero, which the game reads as (0,0,0).
                zero(at(2)) && zero(at(2) >> 32) && zero(at(3))
            }
        }
        SET_FORWARD_SPEED => zero(at(2)),
        FREEZE => at(2) != 0,
        _ => false,
    }
}

#[cfg(test)]
mod speed_tests {
    use super::takes_speed_away;

    const SET_VELOCITY: u64 = 0x9169_2E90_E366_4484;
    const SET_FORWARD_SPEED: u64 = 0x60ED_0918_0606_D50B;
    const ONE: u64 = 0x3f80_0000; // 1.0f

    #[test]
    fn a_velocity_call_with_no_vector_slots_is_a_zero_write() {
        // The sampler's bug: only the two-word handle was passed, and the game read (0,0,0) from the zeroed slots.
        assert!(takes_speed_away(SET_VELOCITY, &[1, 2]));
        assert!(takes_speed_away(SET_VELOCITY, &[1, 2, 0, 0]));
        assert!(takes_speed_away(SET_VELOCITY, &[1, 2, 0, 0, 0]));
    }

    #[test]
    fn a_velocity_call_with_a_real_vector_is_not() {
        assert!(!takes_speed_away(SET_VELOCITY, &[1, 2, ONE, 0]));
        assert!(!takes_speed_away(SET_VELOCITY, &[1, 2, 0, ONE]));
        assert!(!takes_speed_away(SET_VELOCITY, &[1, 2, 0, 0, ONE]));
    }

    #[test]
    fn forward_speed_and_other_natives() {
        assert!(takes_speed_away(SET_FORWARD_SPEED, &[1, 2]));
        assert!(takes_speed_away(SET_FORWARD_SPEED, &[1, 2, 0]));
        assert!(!takes_speed_away(SET_FORWARD_SPEED, &[1, 2, ONE]));
        assert!(!takes_speed_away(0x91D0_AAF8_3DCF_226A, &[1, 2, 0, 0]));
    }
}

/// Natives that take a car's speed away without ever touching `SET_ENTITY_VELOCITY`, so the watch above cannot see
/// them. `SET_VEHICLE_ON_GROUND_PROPERLY` drops the velocity outright — it re-seats the car on the ground — and the
/// rest take away its ability to move. The stop being chased leaves the car exactly where a frame's travel would put
/// it, with no damage, no obstacle and a streamed-in road, so one of these landing on the player's car is the only
/// thing left that can name it. Tag numbers 11..21 match `motion`'s writer table.
///
/// The last four are the one way left that nothing has looked at: **placing the car where it already is**. A
/// `SET_ENTITY_COORDS` at the car's own position, a rotation or a heading written back, all re-seat the body, and
/// the engine drops the velocity it had — the car keeps the travel of the frame it happened in and stops dead, which
/// is exactly the signature. A script that re-applies a part, a livery or a stance every so often (ten seconds is
/// the period the stops came at) would do it, and none of them looks like a velocity write from outside.
const STOPPERS: [(u64, &str, u64); 11] = [
    (0xFE1F_80AD_8D9C_CCDA, "SET_VEHICLE_ON_GROUND_PROPERLY", 11),
    (0x3B16_68EF_6E41_AE51, "SET_VEHICLE_HANDBRAKE", 12),
    (0x0993_1CBB_0403_BB8C, "SET_ENTITY_DYNAMIC", 13),
    (0x8EC5_D56B_9177_B454, "SET_VEHICLE_UNDRIVEABLE", 14),
    (0x6F3C_6EA7_5E7D_4D13, "SET_VEHICLE_OUT_OF_CONTROL", 15),
    (0x9268_5101_D5F8_B3BF, "SET_ENTITY_MAX_SPEED", 16),
    (0x3465_D187_49B3_05EB, "SET_VEHICLE_ENGINE_ON", 17),
    (0xF9F5_FD94_F97B_C258, "SET_ENTITY_COORDS", 18),
    (0x53E2_5C7A_DC65_CCAE, "SET_ENTITY_COORDS_NO_OFFSET", 19),
    (0x0121_BBE1_6337_CEB2, "SET_ENTITY_ROTATION", 20),
    (0xBA3B_9AE4_30D4_63F9, "SET_ENTITY_HEADING", 21),
];

/// Whether this call actually takes the car's speed away. The arguments are what decides: a handbrake set to false,
/// a car made dynamic again, a max speed of 300 — none of those stop anything, and logging them would drown the one
/// call that matters.
///
/// The flag is the **last** argument, not the second: an entity native is called with the handle as two words
/// (`handle_of`), so `args[1]` is the high half of the handle — always zero — and reading it there made the
/// handbrake look unset, a max speed look like 0.0 and `SET_VEHICLE_ENGINE_ON` look off on every call.
fn stops_the_car(id: u64, args: &[u64]) -> bool {
    let flag = args.last().copied().unwrap_or(0);
    match id {
        0xFE1F_80AD_8D9C_CCDA => true,
        0x3B16_68EF_6E41_AE51 => flag != 0,
        0x0993_1CBB_0403_BB8C => flag == 0,
        0x8EC5_D56B_9177_B454 => flag != 0,
        0x6F3C_6EA7_5E7D_4D13 => flag != 0,
        0x9268_5101_D5F8_B3BF => f32::from_bits(flag as u32) < 1.0,
        0x3465_D187_49B3_05EB => flag == 0,
        // Placing, turning or heading the body where it already is: always worth a line, and there is no flag to
        // read (the arguments are the position or the angle).
        0xF9F5_FD94_F97B_C258 | 0x53E2_5C7A_DC65_CCAE | 0x0121_BBE1_6337_CEB2 | 0xBA3B_9AE4_30D4_63F9 => true,
        _ => false,
    }
}

fn watch_stopper(id: u64, args: &[u64]) {
    let Some((_, name, tag)) = STOPPERS.iter().find(|(native, _, _)| *native == id) else {
        return;
    };
    let car = crate::motion::CAR.load(std::sync::atomic::Ordering::Relaxed);
    if car == 0 || args.get(1).copied() != Some(car) || !stops_the_car(id, args) {
        return;
    }
    crate::motion::LAST_ZERO_WRITER.store(*tag, std::sync::atomic::Ordering::Relaxed);
    static SAID: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
        return;
    }
    *said = Some(std::time::Instant::now());
    crate::log::action(&format!(
        "car state write: {name} on the player's car, args [{}]",
        args.iter().map(|a| format!("{a:#x}")).collect::<Vec<_>>().join(",")
    ));
}

pub fn native(id: u64, args: &[u64]) -> Option<[u64; 4]> {
    watch_zero_speed(id, args);
    note_touched(id, args);
    let &h = HANDLERS.get()?.get(&id)?;
    let mut a = [0u64; 32];
    a[..args.len()].copy_from_slice(args);
    let mut ret = [0u64; 16];
    let mut ctx = Ctx {
        args: a.as_mut_ptr(),
        ret: ret.as_mut_ptr(),
        argc: args.len() as i32,
        retc: 4,
    };
    let f: unsafe extern "system" fn(*mut Ctx) = unsafe { std::mem::transmute(h) };
    unsafe { f(&mut ctx) };
    Some([ret[0], ret[1], ret[2], ret[3]])
}

pub fn cmd(id: u64, args: &[u64]) -> Option<[u64; 4]> {
    let args = args.to_vec();
    call(move || native(id, &args)).flatten()
}

pub fn entity_cmd(base: u64, ent: u64, id: u64, rest: &[u64]) -> Option<[u64; 4]> {
    let rest = rest.to_vec();
    call(move || {
        let h = handle_of(base, ent);
        native(id, &[&h[..], &rest].concat())
    })
    .flatten()
}

pub fn v3(p: [f32; 3]) -> [u64; 2] {
    [
        u64::from(p[0].to_bits()) | (u64::from(p[1].to_bits()) << 32),
        u64::from(p[2].to_bits()),
    ]
}

pub fn to_v3(r: &[u64]) -> [f32; 3] {
    [
        f32::from_bits(r[0] as u32),
        f32::from_bits((r[0] >> 32) as u32),
        f32::from_bits(r[1] as u32),
    ]
}

pub fn handle_of(base: u64, ent: u64) -> [u64; 2] {
    let mut h = [0u64; 2];
    let f: unsafe extern "system" fn(u64, *mut [u64; 2], i32) =
        unsafe { std::mem::transmute(base + 0x002a_6520) };
    unsafe { f(ent, &mut h, 2) };
    h
}

pub const SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER: u64 = 0x12C6_863A_44A5_C057;
pub const SET_VEHICLE_DOORS_LOCKED: u64 = 0xF8A2_AA26_6908_7595;
pub const SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS: u64 = 0x56B7_0723_DC7E_6882;
pub const SET_VEHICLE_TINT_RGB: u64 = 0xF572_D40E_6E37_C972;
pub const IS_PED_IN_VEHICLE: u64 = 0xD864_4624_5C11_B5F8;
pub const IS_PED_SITTING_IN_ANY_VEHICLE: u64 = 0x1246_0107_7D95_5A79;
