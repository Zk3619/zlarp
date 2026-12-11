//! Opt-in CPU-only accounting for the asynchronous Present handoff.
//! No GPU queries or per-draw instrumentation.
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| larp_core::switch::on("LARP_PRESENT_TIMES"))
}

#[derive(Default)]
struct Span {
    count: u64,
    sum_us: u64,
    max_us: u64,
}
impl Span {
    fn add(&mut self, elapsed: Duration) {
        let us = elapsed.as_micros() as u64;
        self.count += 1;
        self.sum_us += us;
        self.max_us = self.max_us.max(us);
    }
    fn mean_ms(&self) -> f64 {
        self.sum_us as f64 / self.count.max(1) as f64 / 1000.0
    }
    fn max_ms(&self) -> f64 {
        self.max_us as f64 / 1000.0
    }
}
#[derive(Default)]
struct Totals {
    queued: u64,
    skipped: u64,
    blocked: u64,
    queue: Span,
    call: Span,
    reap: Span,
    block: Span,
}
static TOTALS: Mutex<Option<Totals>> = Mutex::new(None);

fn record(f: impl FnOnce(&mut Totals)) {
    let mut totals = TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    f(totals.get_or_insert_with(Totals::default));
}
pub(super) fn queued() {
    if enabled() {
        record(|t| t.queued += 1);
    }
}
pub(super) fn skipped() {
    if enabled() {
        record(|t| t.skipped += 1);
    }
}
pub(super) fn blocked(waited: Duration) {
    if enabled() {
        record(|t| {
            t.blocked += 1;
            t.block.add(waited);
        });
    }
}
pub(super) fn begin(queued: Instant) -> Option<Instant> {
    enabled().then(|| {
        let start = Instant::now();
        record(|t| t.queue.add(start.duration_since(queued)));
        start
    })
}
pub(super) fn end(start: Option<Instant>) -> Option<Instant> {
    start.map(|start| {
        let end = Instant::now();
        record(|t| t.call.add(end.duration_since(start)));
        end
    })
}
pub(super) fn reaped(end: Option<Instant>) {
    if let Some(end) = end {
        record(|t| t.reap.add(end.elapsed()));
    }
}
pub(super) fn report() {
    if !enabled() {
        return;
    }
    let t = TOTALS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .unwrap_or_default();
    tracing::info!(
        queued = t.queued,
        skipped_pending = t.skipped,
        blocked_pending = t.blocked,
        completed = t.call.count,
        queue_ms = t.queue.mean_ms(),
        queue_max_ms = t.queue.max_ms(),
        call_ms = t.call.mean_ms(),
        call_max_ms = t.call.max_ms(),
        block_ms = t.block.mean_ms(),
        block_max_ms = t.block.max_ms(),
        reap_ms = t.reap.mean_ms(),
        reap_max_ms = t.reap.max_ms(),
        "present handoff: CPU wall times; queue / Present call / wait-for-prior / completion-to-render-poll"
    );
}
