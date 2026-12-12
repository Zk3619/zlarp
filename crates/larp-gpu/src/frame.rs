//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
//!
//! `LARP_FRAME_RATE` / F10 `frame_rate` (`larp_core::pacing`) meet the
//! title's interval: `0`/`uncap`/`unlimited` and a rate above 60 put ours
//! in place of the title's (zero interval = no wait); 1..=60 is a floor
//! under the title's interval. Unset, the title's own interval paces.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);
/// Final spin-wait margin before a frame-wait deadline (`1.5 ms`), absorbing
/// Windows `sleep()` timer overshoot (~0.5–1.5 ms) for smooth capped frame pacing.
const SPIN_MARGIN: Duration = Duration::from_micros(1500);

/// Splits a wait duration into `(coarse_sleep, spin_tail)`.
fn sleep_spin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Hybrid sleep + [`SPIN_MARGIN`] spin tail; returns immediately when `wait` is zero.
fn sleep_then_spin(wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return;
    };
    let (coarse, _) = sleep_spin_split(wait);
    if !coarse.is_zero() {
        std::thread::sleep(coarse);
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);
static FRAME: AtomicU64 = AtomicU64::new(0);

fn clock() -> std::sync::MutexGuard<'static, Option<Clock>> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// What `LARP_FRAME_RATE` / F10 does to the title's interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// Ours in place of the title's: no cap, and a rate above 60.
    Replace(Duration),
    /// A floor under the title's: a rate of 1..=60.
    Floor(Duration),
}

impl Asked {
    fn or_sixtieth(self) -> Duration {
        match self {
            Asked::Replace(interval) => interval,
            Asked::Floor(floor) => SIXTIETH.max(floor),
        }
    }
}

fn interval_of(rate: larp_core::pacing::Rate) -> Asked {
    use larp_core::pacing::Rate;
    let asked = match rate {
        Rate::Uncut | Rate::Fps(61..) => Asked::Replace(rate.interval()),
        Rate::Fps(_) => Asked::Floor(Duration::from_micros(u64::from(rate.interval_us()))),
    };
    static LOGGED: std::sync::Once = std::sync::Once::new();
    LOGGED.call_once(|| {
        let interval = match asked {
            Asked::Replace(interval) | Asked::Floor(interval) => interval,
        };
        match asked {
            Asked::Replace(_) => tracing::info!(
                ?interval,
                asked = ?rate,
                "frame interval of ours in place of the title's (LARP_FRAME_RATE / F10)"
            ),
            Asked::Floor(_) => tracing::info!(
                ?interval,
                asked = ?rate,
                "frame interval of ours as a floor under the title's (LARP_FRAME_RATE / F10)"
            ),
        }
    });
    asked
}

fn asked() -> Option<Asked> {
    larp_core::pacing::asked_rate().map(interval_of)
}

fn interval_for(length: u32, asked: Option<Asked>) -> Duration {
    let title = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    match asked {
        Some(Asked::Replace(interval)) => interval,
        Some(Asked::Floor(floor)) => title.max(floor),
        None => title,
    }
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let asked_by_title = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    let interval = interval_for(length, asked());
    tracing::info!(?interval, title = ?asked_by_title, "frame interval");
    // A new interval starts from now, after the last tick handed out.
    let first = LAST
        .iter()
        .map(|t| t.load(Ordering::Relaxed))
        .max()
        .unwrap_or(0);
    *clock() = Some(Clock {
        start: Instant::now(),
        interval,
        first,
    });
    S_OK
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after `last` a wait for its kind ended on, and how long
/// until it.
fn next_tick_in(c: &Clock, last: u64) -> (u64, Duration, Duration) {
    if c.interval.is_zero() {
        return (last + 1, Duration::ZERO, Duration::ZERO);
    }
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval;
    let interval_ns = interval.as_nanos().max(1);
    let tick = (c.first + (elapsed / interval_ns + 1) as u64).max(last + 1);
    let at = u128::from(tick - c.first) * interval_ns;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
        interval,
    )
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on, and how long until it.
fn next_tick(kind: u32) -> (u64, Duration, Duration) {
    let mut clock = clock();
    let c = clock.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: asked().map_or(SIXTIETH, Asked::or_sixtieth),
        first: 0,
    });
    next_tick_in(c, last(kind).load(Ordering::Relaxed))
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait, interval) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let _timed = crate::framewaits::call(if limit < interval {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    if limit >= wait && tick > last(kind).load(Ordering::Relaxed) + 1 {
        tick -= 1;
        wait = Duration::ZERO;
    }
    crate::framewaits::slept(wait.min(limit).as_micros() as u64);
    // Windows `Sleep(0)` still yields the timeslice. A late frame already sets
    // `wait` to zero (§10.6 / #3350); sleeping then costs the title thread for
    // nothing. Same for a zero timeout poll.
    let hr = if wait > limit {
        sleep_then_spin(limit);
        TIMEOUT
    } else {
        sleep_then_spin(wait);
        last(kind).fetch_max(tick, Ordering::Relaxed);
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept. The GDK reports unavailable records with S_FALSE.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_FALSE
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_core::pacing::Rate;

    #[test]
    fn missing_frame_statistics_are_unavailable_and_leave_output_untouched() {
        let mut count = 1;
        let mut out = [0xa5; 64];
        let status = statistics(std::ptr::null(), 1, 0x11100, &mut count, out.as_mut_ptr());
        assert_eq!(status, S_FALSE);
        assert_eq!(count, 0);
        assert_eq!(out, [0xa5; 64]);
    }

    #[test]
    fn the_switch_sets_the_interval_and_zero_is_no_wait() {
        assert_eq!(interval_for(0, None), SIXTIETH);
        assert_eq!(interval_for(16_667, None), Duration::from_micros(16_667));
        assert_eq!(
            interval_for(0, Some(interval_of(Rate::Fps(120)))),
            Duration::from_nanos(8_333_333)
        );
        assert_eq!(
            interval_for(33_333, Some(interval_of(Rate::Uncut))),
            Duration::ZERO
        );
    }

    #[test]
    fn a_rate_of_sixty_or_below_is_a_floor_under_the_title_interval() {
        assert_eq!(
            interval_for(0, Some(interval_of(Rate::Fps(40)))),
            Duration::from_millis(25)
        );
        assert_eq!(
            interval_for(33_333, Some(interval_of(Rate::Fps(60)))),
            Duration::from_micros(33_333)
        );
        assert_eq!(interval_for(0, Some(interval_of(Rate::Fps(60)))), SIXTIETH);
        assert_eq!(interval_of(Rate::Uncut), Asked::Replace(Duration::ZERO));
    }

    #[test]
    fn a_zero_interval_never_waits() {
        let zero = Clock {
            start: Instant::now(),
            interval: Duration::ZERO,
            first: 0,
        };
        let (tick, wait, interval) = next_tick_in(&zero, 7);
        assert_eq!(wait, Duration::ZERO);
        assert_eq!(interval, Duration::ZERO);
        assert_eq!(tick, 8);
    }

    #[test]
    fn sleep_spin_split_keeps_a_1500us_tail() {
        assert_eq!(
            sleep_spin_split(Duration::ZERO),
            (Duration::ZERO, Duration::ZERO)
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_millis(16)),
            (Duration::from_millis(16) - SPIN_MARGIN, SPIN_MARGIN)
        );
    }
}
