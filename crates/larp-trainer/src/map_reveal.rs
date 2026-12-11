//! Kerosene's fog-map grid, executed in bounded slices on the elected game script thread.
use larp_core::i18n::{format, text};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const REVEAL: u64 = 0xA991_3491_8CCB_7BFD;
const UPDATE: u64 = 0x0815_AC2C_9CD5_5EF4;
const FOG_MAP: u64 = 0x3654_8962;
const COLUMNS: usize = 573;
const ROWS: usize = 733;
const TOTAL: usize = COLUMNS * ROWS;
const CONFIRM_FOR: Duration = Duration::from_secs(4);
const SLICE: Duration = Duration::from_millis(4);

struct State {
    armed: Option<Instant>,
    cursor: Option<usize>,
    notice: Option<&'static str>,
}

impl State {
    const fn new() -> Self {
        Self {
            armed: None,
            cursor: None,
            notice: None,
        }
    }

    fn request(&mut self, now: Instant) -> &'static str {
        if self.cursor.is_some() {
            return "trainer.map_reveal.started";
        }
        self.notice = None;
        if self
            .armed
            .take()
            .is_some_and(|at| now.duration_since(at) <= CONFIRM_FOR)
        {
            self.cursor = Some(0);
            "trainer.map_reveal.started"
        } else {
            self.armed = Some(now);
            "trainer.map_reveal.confirm"
        }
    }
}

static STATE: Mutex<State> = Mutex::new(State::new());

pub(crate) fn request() -> String {
    if crate::STOP.load(std::sync::atomic::Ordering::Acquire)
        || !crate::scriptthread::has_native(REVEAL)
        || !crate::scriptthread::has_native(UPDATE)
    {
        return text("trainer.map_reveal.unavailable").into();
    }
    text(STATE.lock().unwrap().request(Instant::now())).into()
}

pub(crate) fn label() -> String {
    let state = STATE.lock().unwrap();
    match state.cursor {
        Some(cursor) => format("trainer.map_reveal.busy", &[&(cursor * 100 / TOTAL)]),
        None => text("trainer.map_reveal.label").into(),
    }
}

pub(crate) fn take_notice() -> Option<String> {
    STATE
        .lock()
        .unwrap()
        .notice
        .take()
        .map(|key| text(key).into())
}

pub(crate) fn cancel() {
    *STATE.lock().unwrap() = State::new();
}

fn point(cursor: usize) -> [f32; 3] {
    [
        -10500.0 + (cursor / ROWS) as f32 * 25.0,
        -8700.0 + (cursor % ROWS) as f32 * 25.0,
        0.0,
    ]
}

// A successful point advances exactly once. A failed call aborts rather than claiming completion.
fn advance(
    cursor: &mut usize,
    mut emit: impl FnMut([f32; 3]) -> Option<()>,
    mut yield_now: impl FnMut() -> bool,
) -> Option<bool> {
    let mut batch = 0;
    while *cursor < TOTAL {
        emit(point(*cursor))?;
        *cursor += 1;
        batch += 1;
        if batch % 64 == 0 && yield_now() {
            break;
        }
    }
    Some(*cursor == TOTAL)
}

pub(crate) fn tick() {
    if crate::STOP.load(std::sync::atomic::Ordering::Acquire) {
        return;
    }
    let Ok(mut state) = STATE.try_lock() else {
        return;
    };
    let Some(mut cursor) = state.cursor else {
        return;
    };
    let start = Instant::now();
    let result = advance(
        &mut cursor,
        |p| {
            let v = crate::scriptthread::v3(p);
            crate::scriptthread::native(REVEAL, &[v[0], v[1], FOG_MAP]).map(|_| ())
        },
        || start.elapsed() >= SLICE || crate::STOP.load(std::sync::atomic::Ordering::Acquire),
    );
    state.cursor = Some(cursor);
    match result {
        Some(false) => {}
        Some(true) => {
            state.cursor = None;
            state.notice = Some(
                if crate::scriptthread::native(UPDATE, &[1, FOG_MAP]).is_some() {
                    "trainer.map_reveal.done"
                } else {
                    "trainer.map_reveal.unavailable"
                },
            );
        }
        None => {
            state.cursor = None;
            state.notice = Some("trainer.map_reveal.unavailable");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmation_expires_and_running_requests_do_not_restart() {
        let now = Instant::now();
        let mut s = State::new();
        assert_eq!(s.request(now), "trainer.map_reveal.confirm");
        assert_eq!(
            s.request(now + CONFIRM_FOR + Duration::from_millis(1)),
            "trainer.map_reveal.confirm"
        );
        assert_eq!(
            s.request(now + CONFIRM_FOR + Duration::from_secs(1)),
            "trainer.map_reveal.started"
        );
        s.cursor = Some(200);
        s.request(now + Duration::from_secs(6));
        assert_eq!(s.cursor, Some(200));
    }

    #[test]
    fn bounded_slices_cover_every_grid_point_once() {
        assert_eq!(TOTAL, 420009);
        assert_eq!(point(0), [-10500.0, -8700.0, 0.0]);
        assert_eq!(point(TOTAL - 1), [3800.0, 9600.0, 0.0]);
        let mut cursor = 0;
        let mut seen = std::collections::HashSet::new();
        loop {
            let before = cursor;
            let done = advance(
                &mut cursor,
                |p| {
                    assert!(seen.insert((p[0] as i32, p[1] as i32)));
                    Some(())
                },
                || true,
            )
            .unwrap();
            assert!(cursor - before <= 64);
            if done {
                break;
            }
        }
        assert_eq!(seen.len(), TOTAL);
    }

    #[test]
    fn failure_leaves_failed_point_unadvanced() {
        let mut cursor = 12;
        assert_eq!(advance(&mut cursor, |_| None, || false), None);
        assert_eq!(cursor, 12);
    }
}
