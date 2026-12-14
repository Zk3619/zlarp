//! Vehicle refuelling and Kerosene's per-vehicle infinite-fuel behavior.
use crate::scriptthread::{native, self as st};
use std::{sync::{Mutex, OnceLock}, time::{Duration, Instant}};

type Entity = [u64; 2];
const SET_LEVEL: u64 = 0x27AF2B2CB362AC7B;
const SET_MINIMUM: u64 = 0x6B5AE56CDDA2D72A;
const READ: u64 = 0x9D3825FF88C2ACF0;
const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
const GET_VEHICLE: u64 = 0xE5D157829F6B52FE;
const EXISTS: u64 = 0xD1F0E9882BD42914;

#[derive(Default)]
struct State {
    infinite: bool,
    held: Option<Entity>,
    next_check: Option<Instant>,
    reassert: Option<Instant>,
}
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        let infinite = crate::log::beside("vehicle_fuel.ini")
            .and_then(|p| crate::remember::read_to_string(p).ok())
            .is_some_and(|text| text.lines().any(|l| l.trim() == "infinite=1"));
        Mutex::new(State { infinite, ..State::default() })
    })
}
fn exists(v: Entity) -> bool {
    v != [0; 2] && native(EXISTS, &v).is_some_and(|r| r[0] & 255 != 0)
}
fn player_vehicle() -> Option<Entity> {
    let p = native(PLAYER_PED_ID, &[])?;
    let v = native(GET_VEHICLE, &[p[0], p[1], 0]).map(|r| [r[0], r[1]])?;
    exists(v).then_some(v)
}
fn set_minimum(v: Entity, fraction: f32) {
    if exists(v) {
        native(SET_MINIMUM, &[v[0], v[1], u64::from(fraction.to_bits())]);
    }
}
fn persist(infinite: bool) -> bool {
    crate::log::beside("vehicle_fuel.ini").is_some_and(|p| {
        crate::remember::write(p, format!("infinite={}\n", u8::from(infinite))).is_ok()
    })
}

pub fn infinite() -> bool { state().lock().unwrap_or_else(|e| e.into_inner()).infinite }

pub fn refuel() -> String {
    st::call(move || {
        let Some(v) = player_vehicle() else { return crate::lang::text("Get in a vehicle first"); };
        if native(SET_LEVEL, &[v[0], v[1], u64::from(1.0f32.to_bits())]).is_some() {
            crate::lang::text("Applied")
        } else {
            crate::lang::text("This game build doesn't support fuel control")
        }
    }).unwrap_or_else(|| crate::lang::text("Trainer action failed"))
}

pub fn toggle() -> String {
    let enabled = {
        let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
        s.infinite = !s.infinite;
        if !s.infinite { s.next_check = Some(Instant::now()); }
        s.infinite
    };
    if !persist(enabled) { return crate::lang::text("Failed to save settings"); }
    crate::lang::text("Applied")
}

/// Called from the trainer worker; native access is serialized on the game script thread.
pub fn tick() {
    let now = Instant::now();
    {
        let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
        if !s.infinite && s.held.is_none() { return; }
        if s.next_check.is_some_and(|at| now < at) { return; }
        s.next_check = Some(now + Duration::from_millis(500));
    }
    st::call(move || {
        let current = player_vehicle();
        let (old, enabled, reassert) = {
            let s = state().lock().unwrap_or_else(|e| e.into_inner());
            (s.held, s.infinite, s.reassert.is_none_or(|at| now >= at))
        };
        if let Some(old) = old.filter(|old| !enabled || Some(*old) != current) {
            set_minimum(old, 0.0);
            let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
            if s.held == Some(old) { s.held = None; }
        }
        if !enabled { return; }
        let Some(v) = current else { return; };
        let held = state().lock().unwrap_or_else(|e| e.into_inner()).held;
        if held != Some(v) || reassert {
            set_minimum(v, 1.0);
            let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
            s.held = Some(v);
            s.reassert = Some(now + Duration::from_secs(5));
        }
    });
}

pub fn shutdown() {
    let old = {
        let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
        s.infinite = false;
        s.held.take()
    };
    if let Some(v) = old { st::call(move || set_minimum(v, 0.0)); }
}
