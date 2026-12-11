//! Weather policy independent of title memory. Keep one hook owner in weather.rs.
//! Absorbs rc.3's hold/script protections while retaining zlarp's mission checks.

use std::time::{Duration, Instant};

const RECENT_WINDOW: Duration = Duration::from_secs(600);
const CLOCK_RUNNING_WINDOW: Duration = Duration::from_secs(5);
const MAX_SEASON_ASKS: u8 = 8;
const SEASON_RETRY: Duration = Duration::from_secs(3);

#[derive(Clone, Copy)]
pub(super) struct Snapshot {
    pub clock_key: i32,
    pub clock_paused: bool,
    pub mission: bool,
    pub presets: u32,
    pub manual: bool,
    pub forced: i32,
    pub frozen: bool,
    pub over: i32,
    pub hold: i32,
    pub releasing: bool,
    pub script_prev: i32,
    pub script_next: i32,
    pub active: [u32; 2],
    pub story_rank: i32,
}

impl Snapshot {
    fn held(self) -> bool {
        self.over >= 0
            || self.hold != 0
            || self.releasing
            || self.script_prev != -1
            || self.script_next != -1
    }

    fn free(self) -> bool {
        !self.manual && !self.mission && self.presets == 0 && !self.held()
    }
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Decision {
    pub sync: Option<i32>,
    pub release: Option<&'static str>,
}

pub(super) struct WatchdogState {
    last_story: Option<i32>,
    last_active: Option<[u32; 2]>,
    prev_mission: bool,
    prev_presets: u32,
    mission_ended_at: Option<Instant>,
    last_save_at: Option<Instant>,
    last_clock: Option<i32>,
    last_clock_adv_at: Option<Instant>,
    last_tick_at: Option<Instant>,
    lock_seconds: f32,
    lock: Option<(i32, bool)>,
    pending: bool,
    failed_asks: u8,
    last_ask: Option<Instant>,
}

impl Default for WatchdogState {
    fn default() -> Self {
        Self {
            last_story: None,
            last_active: None,
            prev_mission: false,
            prev_presets: 0,
            mission_ended_at: None,
            last_save_at: None,
            last_clock: None,
            last_clock_adv_at: None,
            last_tick_at: None,
            lock_seconds: 0.0,
            lock: None,
            pending: true,
            failed_asks: 0,
            last_ask: None,
        }
    }
}

impl WatchdogState {
    pub(super) fn loaded(&mut self) {
        // A previous save, lock or clock sample must not describe the loaded session.
        *self = Self::default();
    }

    pub(super) fn saved(&mut self, now: Instant) {
        // Only a save seen while this lock is tracked is evidence about that lock.
        if self.lock.is_some() {
            self.last_save_at = Some(now);
            self.lock_seconds = 0.0;
        }
    }

    pub(super) fn sync_finished(&mut self, rank: i32, success: bool) {
        if success {
            self.last_active = Some([rank as u32 / 2, rank as u32 % 2]);
            self.pending = false;
            self.failed_asks = 0;
        } else {
            self.failed_asks = self.failed_asks.saturating_add(1);
            if self.failed_asks >= MAX_SEASON_ASKS {
                self.pending = false;
            }
        }
    }

    pub(super) fn observe(&mut self, now: Instant, s: Snapshot) -> Decision {
        let elapsed = self
            .last_tick_at
            .map(|t| now.saturating_duration_since(t).as_secs_f32().min(0.25))
            .unwrap_or(0.0);
        self.last_tick_at = Some(now);
        if self.last_clock != Some(s.clock_key) {
            self.last_clock = Some(s.clock_key);
            self.last_clock_adv_at = Some(now);
        }
        let running = !s.clock_paused
            && self
                .last_clock_adv_at
                .is_some_and(|t| now.saturating_duration_since(t) < CLOCK_RUNNING_WINDOW);
        let chapter_changed = self.last_story != Some(s.story_rank);
        if chapter_changed {
            self.pending = true;
            self.failed_asks = 0;
            self.last_ask = None;
        } else if self.last_active.is_some_and(|a| a != s.active) {
            // A script chose another season. Respect it until an actual load or chapter change.
            self.pending = false;
        }
        self.last_story = Some(s.story_rank);
        self.last_active = Some(s.active);

        if (self.prev_mission && !s.mission) || (self.prev_presets > 0 && s.presets == 0) {
            self.mission_ended_at = Some(now);
            self.lock_seconds = 0.0;
        }
        self.prev_mission = s.mission;
        self.prev_presets = s.presets;

        let mut out = Decision::default();
        let rank = s.active[0]
            .checked_mul(2)
            .and_then(|n| n.checked_add(s.active[1]));
        if self.pending {
            if rank.is_some_and(|r| i64::from(s.story_rank) <= i64::from(r)) {
                self.pending = false;
            } else if s.free()
                && s.forced < 0
                && !s.frozen
                && running
                && self
                    .last_ask
                    .is_none_or(|t| now.saturating_duration_since(t) >= SEASON_RETRY)
            {
                self.last_ask = Some(now);
                out.sync = Some(s.story_rank);
            }
        }

        let identity = (s.forced, s.frozen);
        if s.forced >= 0 || s.frozen {
            if self.lock != Some(identity) {
                self.lock = Some(identity);
                self.lock_seconds = 0.0;
                self.last_save_at = None;
            }
            if s.free() && running {
                let recent = |t: Option<Instant>| {
                    t.is_some_and(|t| now.saturating_duration_since(t) < RECENT_WINDOW)
                };
                let (seconds, why) = if recent(self.mission_ended_at) {
                    (15.0, "post-mission grace elapsed")
                } else if recent(self.last_save_at) {
                    (30.0, "post-save grace elapsed")
                } else {
                    (120.0, "free-roam timeout elapsed")
                };
                self.lock_seconds += elapsed;
                if self.lock_seconds >= seconds {
                    self.lock_seconds = 0.0;
                    self.lock = None;
                    self.last_save_at = None;
                    self.mission_ended_at = None;
                    out.release = Some(why);
                }
            } else {
                // Holds/menus/missions cannot contribute time to an orphaned lock.
                self.lock_seconds = 0.0;
            }
        } else {
            self.lock = None;
            self.lock_seconds = 0.0;
            self.last_save_at = None;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free() -> Snapshot {
        Snapshot {
            clock_key: 0,
            clock_paused: false,
            mission: false,
            presets: 0,
            manual: false,
            forced: -1,
            frozen: false,
            over: -1,
            hold: 0,
            releasing: false,
            script_prev: -1,
            script_next: -1,
            active: [0, 0],
            story_rank: 4,
        }
    }

    fn advance(
        w: &mut WatchdogState,
        now: &mut Instant,
        s: &mut Snapshot,
        seconds: u32,
    ) -> Decision {
        let mut result = Decision::default();
        for _ in 0..seconds * 4 {
            *now += Duration::from_millis(250);
            s.clock_key += 1;
            let next = w.observe(*now, *s);
            if next.release.is_some() {
                result = next;
            }
        }
        result
    }

    #[test]
    fn future_holds_even_beyond_a_day_are_preserved() {
        let mut w = WatchdogState::default();
        let mut now = Instant::now();
        let mut s = Snapshot {
            hold: 200_000,
            forced: 3,
            ..free()
        };
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 130), Decision::default());
        s.hold = 0; // The title's native expiry test owns this transition.
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 119).release, None);
        assert_eq!(
            advance(&mut w, &mut now, &mut s, 1).release,
            Some("free-roam timeout elapsed")
        );
    }

    #[test]
    fn every_script_owner_blocks_both_season_and_watchdog() {
        let mut owners = Vec::new();
        let s = free();
        owners.push(Snapshot { mission: true, ..s });
        owners.push(Snapshot { presets: 1, ..s });
        owners.push(Snapshot { manual: true, ..s });
        owners.push(Snapshot { over: 3, ..s });
        owners.push(Snapshot { hold: 200_000, ..s });
        owners.push(Snapshot {
            releasing: true,
            ..s
        });
        owners.push(Snapshot {
            script_prev: 2,
            ..s
        });
        owners.push(Snapshot {
            script_next: 2,
            ..s
        });
        for mut s in owners {
            let mut w = WatchdogState::default();
            let mut now = Instant::now();
            assert_eq!(w.observe(now, s), Decision::default());
            s.forced = 3;
            w.observe(now, s);
            assert_eq!(advance(&mut w, &mut now, &mut s, 130), Decision::default());
        }
    }

    #[test]
    fn season_retries_require_readback_and_stop_after_eight_failures() {
        let mut w = WatchdogState::default();
        let mut now = Instant::now();
        for attempt in 0..8 {
            let s = Snapshot {
                clock_key: attempt,
                ..free()
            };
            assert_eq!(w.observe(now, s).sync, Some(4));
            w.sync_finished(4, false);
            assert_eq!(w.observe(now, s).sync, None);
            now += SEASON_RETRY;
        }
        assert_eq!(w.observe(now, free()).sync, None);
        w.loaded();
        assert_eq!(w.observe(now, free()).sync, Some(4));
        w.sync_finished(4, true);
        assert_eq!(
            w.observe(
                now,
                Snapshot {
                    active: [2, 0],
                    ..free()
                }
            )
            .sync,
            None
        );
    }

    #[test]
    fn scripted_season_is_respected_until_load_or_new_chapter_and_never_demoted() {
        let now = Instant::now();
        let mut w = WatchdogState::default();
        w.observe(now, free());
        w.sync_finished(4, true);
        let s = Snapshot {
            active: [1, 0],
            ..free()
        };
        assert_eq!(w.observe(now, s).sync, None);
        assert_eq!(w.observe(now, s).sync, None);
        assert_eq!(
            w.observe(now, Snapshot { story_rank: 6, ..s }).sync,
            Some(6)
        );
        w.loaded();
        assert_eq!(w.observe(now, s).sync, Some(4));
        w.loaded();
        assert_eq!(
            w.observe(
                now,
                Snapshot {
                    active: [3, 0],
                    ..s
                }
            )
            .sync,
            None
        );
    }

    #[test]
    fn save_before_a_new_lock_or_before_load_cannot_shorten_its_timeout() {
        let mut now = Instant::now();
        let mut w = WatchdogState::default();
        w.saved(now);
        let mut s = Snapshot {
            forced: 3,
            ..free()
        };
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 31).release, None);
        w.saved(now);
        s.forced = 4;
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 31).release, None);
        w.saved(now);
        w.loaded();
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 31).release, None);
        assert_eq!(
            advance(&mut w, &mut now, &mut s, 90).release,
            Some("free-roam timeout elapsed")
        );
    }

    #[test]
    fn current_lock_save_and_mission_exit_keep_the_local_grace_periods() {
        let mut now = Instant::now();
        let mut w = WatchdogState::default();
        let mut s = Snapshot {
            forced: 3,
            ..free()
        };
        w.observe(now, s);
        w.saved(now);
        assert_eq!(advance(&mut w, &mut now, &mut s, 29).release, None);
        assert_eq!(
            advance(&mut w, &mut now, &mut s, 1).release,
            Some("post-save grace elapsed")
        );
        w.loaded();
        s.mission = true;
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 130).release, None);
        s.mission = false;
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 14).release, None);
        assert_eq!(
            advance(&mut w, &mut now, &mut s, 1).release,
            Some("post-mission grace elapsed")
        );
    }

    #[test]
    fn pauses_and_stopped_clock_cannot_trigger_cleanup() {
        let mut now = Instant::now();
        let mut w = WatchdogState::default();
        let mut s = Snapshot {
            forced: 3,
            clock_paused: true,
            ..free()
        };
        w.observe(now, s);
        assert_eq!(advance(&mut w, &mut now, &mut s, 130).release, None);
        s.clock_paused = false;
        w.loaded();
        w.observe(now, s);
        for _ in 0..520 {
            now += Duration::from_millis(250);
            assert_eq!(w.observe(now, s).release, None);
        }
    }
}
