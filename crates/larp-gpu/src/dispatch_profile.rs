//! Low overhead, opt-in per-frame command stream counters.
//!
//! Barrier counters distinguish title requests from barriers forwarded by
//! the title-list hook. Execute counters cover the host queue's centralized
//! send paths. GPU per-shader time remains in
//! `LARP_CARD_TIMES=scopes-compute`, which adds timestamp queries and is
//! intentionally a separate, perturbing pass.
#[cfg(feature = "diagnostics")]
use std::collections::BTreeMap;
#[cfg(feature = "diagnostics")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "diagnostics")]
use std::sync::Mutex;
use std::sync::OnceLock;
#[cfg(feature = "diagnostics")]
use std::time::Instant;

#[cfg(feature = "diagnostics")]
static ON: OnceLock<bool> = OnceLock::new();
#[cfg(feature = "diagnostics")]
static DISPATCHES: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static GROUPS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
#[cfg(feature = "diagnostics")]
static BARRIERS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
#[cfg(feature = "diagnostics")]
static FORWARDED_BARRIERS: [AtomicU64; 3] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
#[cfg(feature = "diagnostics")]
static SUBMITS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static SUBMIT_NS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static EXECUTES: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static EXECUTE_LISTS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static EXECUTE_NS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static WAITS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static WAIT_NS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static FENCE_WAITS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static FENCE_WAIT_NS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static TITLE_FENCE_WAITS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static TITLE_FENCE_WAIT_NS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "diagnostics")]
static SHADERS: OnceLock<Mutex<BTreeMap<String, ShaderStats>>> = OnceLock::new();

#[cfg(feature = "diagnostics")]
#[derive(Debug, Default)]
struct ShaderStats {
    dispatches: u64,
    groups: [u64; 3],
    threads_per_group: [u32; 3],
    group_size_known: bool,
    group_size_conflict: bool,
}

#[cfg(feature = "diagnostics")]
pub(crate) fn on() -> bool {
    *ON.get_or_init(|| std::env::var("LARP_DISPATCH_PROFILE").is_ok_and(|v| v == "1"))
}

/// Enables per-shader GPU timestamp attribution. This is intentionally a
/// separate, perturbing run, paired with `LARP_CARD_TIMES=scopes-compute`.
pub(crate) fn gpu_timing() -> bool {
    static GPU: OnceLock<bool> = OnceLock::new();
    *GPU.get_or_init(|| std::env::var("LARP_DISPATCH_GPU_TIMING").is_ok_and(|v| v == "1"))
}

#[cfg(feature = "diagnostics")]
pub(crate) fn dispatch(
    hash: &str,
    groups: [u32; 3],
    threads_per_group: Option<[u32; 3]>,
) {
    if !on() {
        return;
    }
    DISPATCHES.fetch_add(1, Ordering::Relaxed);
    for i in 0..3 {
        GROUPS[i].fetch_add(groups[i] as u64, Ordering::Relaxed);
    }
    let mut map = SHADERS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    // Shader hashes repeat heavily within a frame. Borrow the existing key so
    // the hot dispatch path does not allocate and copy it for every call.
    let row = match map.get_mut(hash) {
        Some(row) => row,
        None => map.entry(hash.to_owned()).or_default(),
    };
    row.dispatches += 1;
    for i in 0..3 {
        row.groups[i] += groups[i] as u64;
    }
    if let Some(size) = threads_per_group {
        if row.group_size_known && row.threads_per_group != size {
            row.group_size_conflict = true;
        } else {
            row.threads_per_group = size;
            row.group_size_known = true;
        }
    }
}

#[cfg(feature = "diagnostics")]
pub(crate) fn barriers(transition: u64, uav: u64, aliasing: u64) {
    if !on() {
        return;
    }
    for (i, n) in [transition, uav, aliasing].into_iter().enumerate() {
        BARRIERS[i].fetch_add(n, Ordering::Relaxed);
    }
}

/// Host barriers emitted while forwarding one title ResourceBarrier call.
/// This deliberately excludes internal barriers recorded by other subsystems.
#[cfg(feature = "diagnostics")]
pub(crate) fn forwarded_barriers(transition: u64, uav: u64, aliasing: u64) {
    if !on() {
        return;
    }
    for (i, n) in [transition, uav, aliasing].into_iter().enumerate() {
        FORWARDED_BARRIERS[i].fetch_add(n, Ordering::Relaxed);
    }
}

/// One host ExecuteCommandLists call and the number of lists passed to it.
#[cfg(feature = "diagnostics")]
pub(crate) fn execute<T>(list_count: usize, f: impl FnOnce() -> T) -> T {
    if !on() {
        return f();
    }
    let start = Instant::now();
    let result = f();
    EXECUTES.fetch_add(1, Ordering::Relaxed);
    EXECUTE_LISTS.fetch_add(list_count as u64, Ordering::Relaxed);
    EXECUTE_NS.fetch_add(
        start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
        Ordering::Relaxed,
    );
    result
}

#[cfg(not(feature = "diagnostics"))]
pub(crate) fn execute<T>(_: usize, f: impl FnOnce() -> T) -> T {
    f()
}

/// Time spent blocked in the null-event SetEventOnCompletion implementation.
#[cfg(feature = "diagnostics")]
pub(crate) fn fence_wait(elapsed: std::time::Duration) {
    if !on() {
        return;
    }
    FENCE_WAITS.fetch_add(1, Ordering::Relaxed);
    FENCE_WAIT_NS.fetch_add(
        elapsed.as_nanos().min(u64::MAX as u128) as u64,
        Ordering::Relaxed,
    );
}

#[cfg(feature = "diagnostics")]
pub(crate) fn title_fence_wait(elapsed: std::time::Duration) {
    if !on() {
        return;
    }
    TITLE_FENCE_WAITS.fetch_add(1, Ordering::Relaxed);
    TITLE_FENCE_WAIT_NS.fetch_add(
        elapsed.as_nanos().min(u64::MAX as u128) as u64,
        Ordering::Relaxed,
    );
}

#[cfg(feature = "diagnostics")]
pub(crate) fn submit<T>(f: impl FnOnce() -> T) -> T {
    if !on() {
        return f();
    }
    let start = Instant::now();
    let result = f();
    SUBMITS.fetch_add(1, Ordering::Relaxed);
    SUBMIT_NS.fetch_add(
        start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
        Ordering::Relaxed,
    );
    result
}

#[cfg(not(feature = "diagnostics"))]
pub(crate) fn submit<T>(f: impl FnOnce() -> T) -> T {
    f()
}

#[cfg(feature = "diagnostics")]
pub(crate) fn wait<T>(f: impl FnOnce() -> T) -> T {
    if !on() {
        return f();
    }
    let start = Instant::now();
    let result = f();
    WAITS.fetch_add(1, Ordering::Relaxed);
    WAIT_NS.fetch_add(
        start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
        Ordering::Relaxed,
    );
    result
}

#[cfg(not(feature = "diagnostics"))]
pub(crate) fn wait<T>(f: impl FnOnce() -> T) -> T {
    f()
}

#[cfg(feature = "diagnostics")]
/// Called once on each presented frame; values are one frame, not a rolling window.
pub(crate) fn frame() {
    if !on() {
        return;
    }
    let shaders = std::mem::take(
        &mut *SHADERS
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    );
    tracing::info!(
        frame = crate::frame::current(),
        dispatches = DISPATCHES.swap(0, Ordering::Relaxed),
        groups_x = GROUPS[0].swap(0, Ordering::Relaxed), groups_y = GROUPS[1].swap(0, Ordering::Relaxed), groups_z = GROUPS[2].swap(0, Ordering::Relaxed),
        title_barrier_requests_transition = BARRIERS[0].swap(0, Ordering::Relaxed), title_barrier_requests_uav = BARRIERS[1].swap(0, Ordering::Relaxed), title_barrier_requests_aliasing = BARRIERS[2].swap(0, Ordering::Relaxed),
        forwarded_barriers_transition = FORWARDED_BARRIERS[0].swap(0, Ordering::Relaxed), forwarded_barriers_uav = FORWARDED_BARRIERS[1].swap(0, Ordering::Relaxed), forwarded_barriers_aliasing = FORWARDED_BARRIERS[2].swap(0, Ordering::Relaxed),
        host_submit_path_calls = SUBMITS.swap(0, Ordering::Relaxed), host_submit_path_ms = SUBMIT_NS.swap(0, Ordering::Relaxed) as f64 / 1e6,
        host_execute_command_lists_calls = EXECUTES.swap(0, Ordering::Relaxed), host_execute_command_lists_count = EXECUTE_LISTS.swap(0, Ordering::Relaxed), host_execute_api_ms = EXECUTE_NS.swap(0, Ordering::Relaxed) as f64 / 1e6,
        queue_wait_api_calls = WAITS.swap(0, Ordering::Relaxed), queue_wait_api_ms = WAIT_NS.swap(0, Ordering::Relaxed) as f64 / 1e6,
        blocking_fence_wait_calls = FENCE_WAITS.swap(0, Ordering::Relaxed), blocking_fence_wait_ms = FENCE_WAIT_NS.swap(0, Ordering::Relaxed) as f64 / 1e6,
        title_fence_wait_calls = TITLE_FENCE_WAITS.swap(0, Ordering::Relaxed), title_fence_wait_ms = TITLE_FENCE_WAIT_NS.swap(0, Ordering::Relaxed) as f64 / 1e6,
        shader_dispatches = ?shaders,
        "dispatch profile: per-frame counters; internal subsystem barriers and direct queue submissions are outside these barrier/execute counters; GPU timings require the separate perturbing LARP_CARD_TIMES=scopes-compute run"
    );
}
