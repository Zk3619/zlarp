//! Opt-in CPU attribution in the ordinary release (`LARP_CPU_TIMES=1`).
//!
//! Hot recording calls are Bernoulli sampled (1/128, independently on each
//! thread); submission stages are measured in full. Thread cycles count running
//! work, whereas elapsed time also includes descheduling and waits. Cycles are
//! not nanoseconds and must not be converted using a nominal CPU frequency.
//! All scopes are inclusive: neither nested scopes nor parallel workers may be
//! added to infer a frame's critical path. Reports are estimates, not GPU times.

use crate::submitzones::Place;
use std::{
    cell::Cell,
    marker::PhantomData,
    rc::Rc,
    sync::{Mutex, OnceLock},
    time::Instant,
};
use windows_sys::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId};
use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;

const SAMPLE_MASK: u64 = 127;
const BASE: usize = 18;
const TITLE_BASE: usize = BASE + Place::FrameWait as usize + 1;
const COUNT: usize = TITLE_BASE + 256;

#[derive(Clone, Copy)]
pub(crate) enum Phase {
    PrepareDraw,
    BindDraw,
    BindCompute,
    TableLists,
    ByteSrv,
    ListClose,
    HostCall,
    WaitLandings,
    WaitSubmit,
    Submission,
    TableBuild,
    TableRetake,
    TableInvalidate,
    TableRead,
    TableOverrides,
    DescriptorMake,
    IndirectDraw,
    IndirectCompute,
    Submit(Place),
    Title(u8, &'static str),
}

impl Phase {
    fn index(self) -> usize {
        match self {
            Self::PrepareDraw => 0,
            Self::BindDraw => 1,
            Self::BindCompute => 2,
            Self::TableLists => 3,
            Self::ByteSrv => 4,
            Self::ListClose => 5,
            Self::HostCall => 6,
            Self::WaitLandings => 7,
            Self::WaitSubmit => 8,
            Self::Submission => 9,
            Self::TableBuild => 10,
            Self::TableRetake => 11,
            Self::TableInvalidate => 12,
            Self::TableRead => 13,
            Self::TableOverrides => 14,
            Self::DescriptorMake => 15,
            Self::IndirectDraw => 16,
            Self::IndirectCompute => 17,
            Self::Submit(p) => BASE + p as usize,
            Self::Title(id, _) => TITLE_BASE + id as usize,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::PrepareDraw => "record.prepare_draw",
            Self::BindDraw => "record.bind_draw",
            Self::BindCompute => "record.bind_compute",
            Self::TableLists => "record.table_lists",
            Self::ByteSrv => "record.byte_srv",
            Self::ListClose => "record.close",
            Self::HostCall => "submit.host_call",
            Self::WaitLandings => "submit.wait_landings",
            Self::WaitSubmit => "submit.wait_lock",
            Self::Submission => "submit.total",
            Self::TableBuild => "record.table_build",
            Self::TableRetake => "record.table_retake",
            Self::TableInvalidate => "record.table_invalidate",
            Self::TableRead => "record.table_read",
            Self::TableOverrides => "record.table_overrides",
            Self::DescriptorMake => "record.descriptor_make",
            Self::IndirectDraw => "driver.indirect_draw",
            Self::IndirectCompute => "driver.indirect_compute",
            Self::Title(_, name) => name,
            Self::Submit(p) => match p {
                Place::Lock => "submit.lock",
                Place::Plan => "submit.plan",
                Place::Blocked => "submit.blocked",
                Place::Sweep => "submit.sweep",
                Place::Begin => "submit.begin",
                Place::AskOnce => "submit.write_watch",
                Place::Steps => "submit.steps",
                Place::Preludes => "submit.preludes",
                Place::Flush => "submit.flush",
                Place::Snapshots => "submit.snapshots",
                Place::PiecesSend => "submit.pieces_send",
                Place::TextureSend => "submit.texture_send",
                Place::SmallSend => "submit.small_send",
                Place::CardBefore => "submit.card_before",
                Place::Execute => "submit.execute",
                Place::After => "submit.after",
                Place::Sync => "submit.sync",
                Place::Queue => "queue.execute",
                Place::Join => "queue.join",
                Place::Most => "queue.wait_lists",
                Place::Land => "queue.land",
                Place::Release => "queue.release",
                Place::Present => "present",
                Place::Signal => "queue.signal",
                Place::Wait => "queue.wait",
                Place::FrameWait => "frame.wait",
            },
        }
    }
}

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_CPU_TIMES").is_ok_and(|s| s.trim() == "1"))
}

// SplitMix64, with distinct per-thread seeds. Sampling by every Nth draw would
// alias a repeated draw sequence; a shared RNG would add contention instead.
fn next(state: u64) -> (u64, u64) {
    let state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    (state, z ^ (z >> 31))
}

thread_local! {
    static RANDOM: Cell<u64> = Cell::new(unsafe { GetCurrentThreadId() } as u64);
}

#[derive(Clone, Copy, Default)]
struct Totals {
    name: &'static str,
    samples: u64,
    weighted_calls: u64,
    wall_ns: u64,
    weighted_wall_ns: u64,
    cycle_samples: u64,
    cycles: u64,
    weighted_cycles: u64,
}

impl Totals {
    fn add(&mut self, phase: Phase, weight: u64, ns: u64, cycles: Option<u64>) {
        self.name = phase.name();
        self.samples += 1;
        self.weighted_calls += weight;
        self.wall_ns += ns;
        self.weighted_wall_ns += ns.saturating_mul(weight);
        if let Some(cycles) = cycles {
            self.cycle_samples += 1;
            self.cycles += cycles;
            self.weighted_cycles += cycles.saturating_mul(weight);
        }
    }
}

static TOTALS: [Mutex<Totals>; COUNT] = [const {
    Mutex::new(Totals {
        name: "",
        samples: 0,
        weighted_calls: 0,
        wall_ns: 0,
        weighted_wall_ns: 0,
        cycle_samples: 0,
        cycles: 0,
        weighted_cycles: 0,
    })
}; COUNT];

fn cycles() -> Option<u64> {
    let mut value = 0;
    // SAFETY: a pseudo handle to this thread and a valid output pointer.
    (unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut value) } != 0).then_some(value)
}

#[must_use]
pub struct Scope {
    phase: Phase,
    start: Option<(Instant, Option<u64>)>,
    weight: u64,
    // QueryThreadCycleTime at both ends must refer to the same thread.
    _thread: PhantomData<Rc<()>>,
}

impl Scope {
    pub(crate) fn off() -> Self {
        Self {
            phase: Phase::PrepareDraw,
            start: None,
            weight: 0,
            _thread: PhantomData,
        }
    }
    fn start(phase: Phase, weight: u64) -> Self {
        let c = cycles();
        Self {
            phase,
            start: Some((Instant::now(), c)),
            weight,
            _thread: PhantomData,
        }
    }
}

/// Full measurement for relatively infrequent queue stages.
pub(crate) fn measure(phase: Phase) -> Scope {
    if !enabled() {
        return Scope::off();
    }
    Scope::start(phase, 1)
}

/// Sampling only; no timer, cycle query, shared counter or lock when unselected.
#[inline]
pub(crate) fn sample(phase: Phase) -> Scope {
    sample_with_mask(phase, SAMPLE_MASK)
}

/// CPU-only attribution of a native render phase. The hook supplies a stable
/// name and a bounded ID; this does not enable GPU timestamps or change queues.
/// Native phase calls are less frequent than draws, so sample one in eight.
pub fn title_phase(id: u32, name: &'static str) -> Scope {
    let Ok(id) = u8::try_from(id) else {
        return Scope::off();
    };
    sample_with_mask(Phase::Title(id, name), 7)
}

#[inline]
fn sample_with_mask(phase: Phase, mask: u64) -> Scope {
    if !enabled() {
        return Scope::off();
    }
    let selected = RANDOM.with(|r| {
        let (state, value) = next(r.get());
        r.set(state);
        value & mask == 0
    });
    if selected {
        Scope::start(phase, mask + 1)
    } else {
        Scope::off()
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let Some((start, before)) = self.start.take() else {
            return;
        };
        let ns = start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
        let delta = before.zip(cycles()).and_then(|(a, b)| b.checked_sub(a));
        // Per-phase locks only at sampled scope ends. Keep reporting/I/O outside.
        TOTALS[self.phase.index()]
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .add(self.phase, self.weight, ns, delta);
    }
}

struct Reporter {
    since: Instant,
    frames: u64,
}

/// Called once per real present, independently of GPU timestamp instrumentation.
pub(crate) fn frame() {
    if !enabled() {
        return;
    }
    static REPORT: OnceLock<Mutex<Reporter>> = OnceLock::new();
    let mut report = REPORT
        .get_or_init(|| {
            Mutex::new(Reporter {
                since: Instant::now(),
                frames: 0,
            })
        })
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    report.frames += 1;
    if report.since.elapsed().as_secs() < 5 {
        return;
    }
    let seconds = report.since.elapsed().as_secs_f64();
    let frames = report.frames;
    report.since = Instant::now();
    report.frames = 0;
    let rows = TOTALS
        .each_ref()
        .map(|m| std::mem::take(&mut *m.lock().unwrap_or_else(|e| e.into_inner())));
    drop(report);
    tracing::info!(
        seconds,
        frames,
        "cpu phases: inclusive; hot calls sampled 1/128, native phases 1/8; thread cycles are not elapsed time; do not sum nested/parallel scopes"
    );
    for t in rows.into_iter().filter(|t| t.samples > 0) {
        tracing::info!(
            phase = t.name,
            samples = t.samples,
            cycle_samples = t.cycle_samples,
            estimated_calls_per_frame = t.weighted_calls as f64 / frames as f64,
            wall_us_per_sample = t.wall_ns as f64 / t.samples as f64 / 1e3,
            thread_kcycles_per_sample = if t.cycle_samples == 0 {
                0.0
            } else {
                t.cycles as f64 / t.cycle_samples as f64 / 1e3
            },
            estimated_aggregate_wall_ms_per_frame = t.weighted_wall_ns as f64 / frames as f64 / 1e6,
            estimated_thread_mcycles_per_frame = t.weighted_cycles as f64 / frames as f64 / 1e6,
            "cpu phase"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampled_and_full_scopes_keep_cycle_failure_separate() {
        let mut t = Totals::default();
        t.add(Phase::ByteSrv, 128, 1000, Some(50));
        t.add(Phase::ByteSrv, 1, 3000, None);
        assert_eq!((t.samples, t.cycle_samples, t.weighted_calls), (2, 1, 129));
        assert_eq!((t.wall_ns, t.weighted_wall_ns), (4000, 131000));
        assert_eq!((t.cycles, t.weighted_cycles), (50, 6400));
        let taken = std::mem::take(&mut t);
        assert_eq!(taken.name, "record.byte_srv");
        assert_eq!((t.samples, t.cycles), (0, 0));
    }
    #[test]
    fn sample_selection_does_not_alias_a_periodic_draw_sequence() {
        let mut state = 42;
        let mut offsets = [0; 128];
        for i in 0..128000 {
            let (s, value) = next(state);
            state = s;
            if value & SAMPLE_MASK == 0 {
                offsets[i % 128] += 1;
            }
        }
        assert!(offsets.iter().all(|&n| n > 0));
        let count: usize = offsets.iter().sum();
        assert!((800..1200).contains(&count));
    }

    #[test]
    fn native_phase_slots_do_not_overlap_translation_or_each_other() {
        assert_eq!(Phase::Submit(Place::FrameWait).index() + 1, TITLE_BASE);
        for id in 0..=u8::MAX {
            let phase = Phase::Title(id, "title records a phase");
            assert_eq!(phase.index(), TITLE_BASE + id as usize);
            assert!(phase.index() < COUNT);
            let mut t = Totals::default();
            t.add(phase, 8, 1000, Some(50));
            assert_eq!(t.name, "title records a phase");
            assert_eq!(
                (t.weighted_calls, t.weighted_wall_ns, t.weighted_cycles),
                (8, 8000, 400)
            );
        }
        assert!(title_phase(256, "invalid").start.is_none());
    }
}
