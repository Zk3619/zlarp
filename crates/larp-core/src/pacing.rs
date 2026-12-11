//! The frame rate asked for (`LARP_FRAME_RATE` and F10 `frame_rate`): one
//! parser for the title's cap, our frame clock and the display modes.
//!
//! `0` / `uncap` / `unlimited` mean no wait on our clock. `1..=1000` is a
//! rate. F10 writes the same values through [`set_settings_rate`].

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Sentinel: no F10/settings override has been applied yet.
const SETTINGS_UNSET: u32 = u32::MAX;

/// A rate asked for through `LARP_FRAME_RATE` or F10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rate {
    /// So many frames a second, 1..=1000.
    Fps(u32),
    /// As fast as frames are made: no wait of ours.
    Uncut,
}

impl Rate {
    /// The interval our frame clock ticks at: zero for no wait at all.
    pub fn interval(self) -> Duration {
        match self {
            Rate::Fps(fps) => Duration::from_nanos(1_000_000_000 / u64::from(fps)),
            Rate::Uncut => Duration::ZERO,
        }
    }

    /// The interval in microseconds, the unit `SetFrameIntervalX` takes.
    pub fn interval_us(self) -> u32 {
        match self {
            Rate::Fps(fps) => (1_000_000 / u64::from(fps)) as u32,
            Rate::Uncut => 0,
        }
    }

    /// The value written into the title's frame-rate setting: 0 is its own
    /// "no limit".
    pub fn title(self) -> u32 {
        match self {
            Rate::Fps(fps) => fps,
            Rate::Uncut => 0,
        }
    }
}

/// `60` → 60 a second; `0`, `uncap`, `unlimited` → no cap; anything else → `None`.
pub fn parse_rate(spec: &str) -> Option<Rate> {
    let spec = spec.trim();
    if spec.eq_ignore_ascii_case("uncap") || spec.eq_ignore_ascii_case("unlimited") {
        return Some(Rate::Uncut);
    }
    let fps = spec.parse::<u32>().ok()?;
    match fps {
        0 => Some(Rate::Uncut),
        1..=1000 => Some(Rate::Fps(fps)),
        _ => None,
    }
}

/// F10 / `settings.ini` applied rate. `0` = unlimited/uncut; `1..=1000` = fps.
static SETTINGS_RATE: AtomicU32 = AtomicU32::new(SETTINGS_UNSET);

/// Record the frame-rate choice from settings (live F10 or file load).
pub fn set_settings_rate(value: f64) {
    if value == 0.0 {
        SETTINGS_RATE.store(0, Ordering::Relaxed);
        return;
    }
    if (1.0..=1000.0).contains(&value) {
        SETTINGS_RATE.store(value as u32, Ordering::Relaxed);
    }
}

/// Effective rate: `LARP_FRAME_RATE` wins when set and well formed; else the
/// last F10/settings value; else `None` (title's own interval unchanged).
pub fn asked_rate() -> Option<Rate> {
    if let Some(rate) = std::env::var("LARP_FRAME_RATE")
        .ok()
        .and_then(|spec| parse_rate(&spec))
    {
        return Some(rate);
    }
    match SETTINGS_RATE.load(Ordering::Relaxed) {
        SETTINGS_UNSET => None,
        0 => Some(Rate::Uncut),
        fps => Some(Rate::Fps(fps)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_parse_and_literal_uncap_is_not_a_number() {
        assert_eq!(parse_rate("30"), Some(Rate::Fps(30)));
        assert_eq!(parse_rate(" 60 "), Some(Rate::Fps(60)));
        assert_eq!(parse_rate("120"), Some(Rate::Fps(120)));
        assert_eq!(parse_rate("0"), Some(Rate::Uncut));
        assert_eq!(parse_rate("uncap"), Some(Rate::Uncut));
        assert_eq!(parse_rate("UNLIMITED"), Some(Rate::Uncut));
        for bad in ["", "-1", "1001", "fast", "16.667"] {
            assert_eq!(parse_rate(bad), None, "{bad:?} was accepted");
        }
    }

    #[test]
    fn intervals_and_title_values_follow_the_rate() {
        assert_eq!(Rate::Fps(60).interval(), Duration::from_nanos(16_666_666));
        assert_eq!(Rate::Uncut.interval(), Duration::ZERO);
        assert_eq!(Rate::Fps(60).interval_us(), 16_666);
        assert_eq!(Rate::Uncut.interval_us(), 0);
        assert_eq!(Rate::Uncut.title(), 0);
    }

    #[test]
    fn settings_override_is_read_when_env_unset() {
        SETTINGS_RATE.store(SETTINGS_UNSET, Ordering::Relaxed);
        let _guard = EnvGuard::clear("LARP_FRAME_RATE");
        assert_eq!(asked_rate(), None);
        set_settings_rate(0.0);
        assert_eq!(asked_rate(), Some(Rate::Uncut));
        set_settings_rate(120.0);
        assert_eq!(asked_rate(), Some(Rate::Fps(120)));
        SETTINGS_RATE.store(SETTINGS_UNSET, Ordering::Relaxed);
    }

    struct EnvGuard {
        key: &'static str,
        prev: Option<std::ffi::OsString>,
    }
    impl EnvGuard {
        fn clear(key: &'static str) -> Self {
            let prev = std::env::var_os(key);
            unsafe { std::env::remove_var(key) };
            Self { key, prev }
        }
    }
    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.prev {
                Some(v) => unsafe { std::env::set_var(self.key, v) },
                None => unsafe { std::env::remove_var(self.key) },
            }
        }
    }
}
