//! Kerosene 0.11.1 Brake Power (Vehicle > Performance).
//!
//! No native sets a vehicle's brake force in this build, so while you brake Kerosene takes away `(power - 1) x 8 m/s` of
//! speed per second more, on top of the car's own brakes (about 8 m/s per second from speed on a car); Instant stops it
//! dead. Braking is the pad's left trigger past a quarter, or S, while the car rolls forward faster than 1 m/s: at a
//! standstill or rolling back the same input reverses, and that is left alone. The driver only, on the ground, not in
//! water, Noclip or a teleport, not while a text box takes the keys, and not on boats, aircraft or trailers. Only the
//! ground speed changes: a car braking downhill still falls.
use crate::lang::tr;
use crate::scriptthread::native;
use std::sync::Mutex;
use std::time::Instant;

pub const NAMES: [&str; 6] = ["Stock", "2x", "3x", "5x", "10x", "Instant"];
const MULT: [f32; 6] = [1.0, 2.0, 3.0, 5.0, 10.0, 0.0];
/// m/s per second: a car's own brakes near full speed.
const STOCK_BRAKE: f32 = 8.0;

const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
const SPEED_VECTOR: u64 = 0x95BE_623A_0D24_F67E;
const FORWARD_VECTOR: u64 = 0xA44F_6468_DBED_263F;
const SET_VELOCITY: u64 = 0x9169_2E90_E366_4484;
const IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const IN_WATER: u64 = 0x53BB_98DC_221A_3EDA;
const PED_IN_SEAT: u64 = 0x8F49_AC99_44BF_22DD;
const PLAYER_PED: u64 = 0x6471_F11F_F69D_8A77;
const ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const VK_S: u16 = 0x53;

struct State {
    power: usize,
    last_ms: i32,
    last_save: Option<Instant>,
}

static STATE: Mutex<State> = Mutex::new(State { power: 0, last_ms: -1, last_save: None });

fn load() {
    let mut st = STATE.lock().unwrap();
    if st.last_save.is_some() {
        return;
    }
    st.last_save = Some(Instant::now());
    if let Some(text) = crate::log::beside("vehicle_brake.ini").and_then(|p| crate::remember::read_to_string(p).ok()) {
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=')
                && key.trim() == "brake"
            {
                st.power = value.trim().parse::<usize>().unwrap_or(0).min(NAMES.len() - 1);
            }
        }
    }
}

fn save() {
    if let Some(p) = crate::log::beside("vehicle_brake.ini") {
        let power = STATE.lock().unwrap().power;
        let _ = crate::remember::write(p, format!("brake={power}\n"));
    }
}

pub fn power() -> usize {
    load();
    STATE.lock().unwrap().power
}

pub fn label() -> &'static str {
    tr(NAMES[power()])
}

/// Steps the setting; returns the new label.
pub fn cycle(step: i32) -> String {
    load();
    let mut st = STATE.lock().unwrap();
    st.power = (st.power as i32 + step).rem_euclid(NAMES.len() as i32) as usize;
    st.last_ms = -1;
    drop(st);
    save();
    tr("Applied").into()
}

fn timer() -> i32 {
    native(GET_GAME_TIMER, &[]).map_or(0, |r| r[0] as i32)
}

pub fn tick() {
    let power = power();
    if power == 0 {
        STATE.lock().unwrap().last_ms = -1;
        return;
    }
    let Some(v) = crate::vehmods::vehicle() else {
        STATE.lock().unwrap().last_ms = -1;
        return;
    };
    let now = timer();
    let step = {
        let mut st = STATE.lock().unwrap();
        let step = if st.last_ms < 0 { 0 } else { now.wrapping_sub(st.last_ms) };
        st.last_ms = now;
        step
    };
    // Paused, or the first frame after a pause / load.
    if step <= 0 || step > 250 {
        return;
    }
    if crate::feature_menu::typing() {
        return;
    }
    let me = native(PLAYER_PED, &[]).map_or([0u64; 2], |r| [r[0], r[1]]);
    if native(PED_IN_SEAT, &[v[0], v[1], u32::MAX as u64]).map_or([0u64; 2], |r| [r[0], r[1]]) != me {
        return;
    }
    if crate::toggles::is_on(crate::toggles::NOCLIP) || crate::teleport::busy() {
        return;
    }
    if !braking() {
        return;
    }
    let air = native(IN_AIR, &[v[0], v[1]]).is_some_and(|r| r[0] & 0xff != 0);
    let water = native(IN_WATER, &[v[0], v[1]]).is_some_and(|r| r[0] & 0xff != 0);
    if air || water {
        return;
    }
    let model = native(ENTITY_MODEL, &[v[0], v[1]]).map_or(0, |r| r[0]);
    // Boats, aircraft and trailers are left alone, as the grip is (Kerosene `roadVehicle`).
    if !crate::car::road_vehicle(model) {
        return;
    }
    let Some(vel) = native(SPEED_VECTOR, &[v[0], v[1], 0]).map(|r| crate::scriptthread::to_v3(&r)) else {
        return;
    };
    let Some(fwd) = native(FORWARD_VECTOR, &[v[0], v[1]]).map(|r| crate::scriptthread::to_v3(&r)) else {
        return;
    };
    let ahead = vel[0] * fwd[0] + vel[1] * fwd[1];
    let ground = vel[0].hypot(vel[1]);
    if ahead < 1.0 || ground < 1.0 {
        return;
    }
    let keep = if MULT[power] > 0.0 {
        let dv = (MULT[power] - 1.0) * STOCK_BRAKE * (step as f32 / 1000.0).min(0.1);
        (ground - dv).max(0.0) / ground
    } else {
        0.0
    };
    let velocity = crate::scriptthread::v3([vel[0] * keep, vel[1] * keep, vel[2]]);
    crate::motion::WRITER_TAG.store(3, std::sync::atomic::Ordering::Relaxed);
    native(SET_VELOCITY, &[v[0], v[1], velocity[0], velocity[1]]);
}

/// Whether the driver is actively braking right now. The stop watch uses this to tell a script that zeroed the
/// velocity from the driver who asked the car to stop.
pub fn braking() -> bool {
    crate::input::pad().is_some_and(|p| p.lt > 64) || crate::pressed(VK_S)
}

/// Called on shutdown so a stopped car is never left with its speed held.
pub fn reset() {
    STATE.lock().unwrap().last_ms = -1;
}
