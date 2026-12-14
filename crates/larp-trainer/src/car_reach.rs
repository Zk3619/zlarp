//! Which car is close enough to use F3 on, answered by the game rather than guessed from memory.
//!
//! Kerosene's `game.cpp:1334 nearbyVehicles` does two things this module copies:
//!
//! 1. ask the game for the player's own nearby-vehicle list (`GET_PED_NEARBY_VEHICLES`) and read that managed array;
//! 2. filter by a real distance and by `DOES_ENTITY_EXIST` / `IS_ENTITY_A_VEHICLE`.
//!
//! The old code walked the vehicle pool and measured to the entity origin, then subtracted a capped model radius.
//! A car's origin sits between its wheels and the radius is a bounding *sphere*, so the reach moved with the car's
//! size and with which end you stood at: the hint fired from several metres away and missed when you were at the door.
//! Here the distance is to the vehicle's box (`GET_MODEL_DIMENSIONS` + heading), so standing at the shell is distance
//! zero whichever way the car points.
//!
//! Every function here must be called from a script-thread closure: they invoke natives and read the managed array
//! while it is valid.

use crate::scriptthread::{native, to_v3};

const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const GET_MODEL_DIMENSIONS: u64 = 0x2FAB_5818_2347_222A;
const GET_PED_NEARBY_VEHICLES: u64 = 0x05DE_F27D_3007_9634;
const GET_PED_NEARBY_PEDS: u64 = 0x8173_B594_DC07_0A03;
const GET_ENTITY_COLLISION_DISABLED: u64 = 0xF0BA_5625_55D0_522C;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const IS_ENTITY_A_VEHICLE: u64 = 0xA033_13B3_3C26_950B;
const IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE: u64 = 0x201A_0973_BB2D_72A2;
const GET_VEHICLE_PED_IS_ENTERING: u64 = 0x27C8_5A03_06D9_6E51;
const IS_ENTITY_VISIBLE: u64 = 0x805B_FB35_0036_9134;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
const GET_VEHICLE_DOOR_LOCK_STATUS: u64 = 0xB0DB_962C_3798_02EB;

pub struct Reach {
    /// The handle pair the natives take.
    pub handle: [u64; 2],
    /// Metres from the player to the vehicle's shell, not to its origin.
    pub shell: f32,
    /// The model hash, so the stop log can name what it found.
    pub model: u64,
    /// Whether the game currently draws the entity. False plus an unloaded model means it can stop you but you
    /// cannot see it — the "invisible wall" the stop log needs to name.
    pub visible: bool,
    pub loaded: bool,
}

/// The game's own "this ped is at the door of a locked car" flag. This is the exact moment the hint is wanted: no
/// distance threshold can reproduce it, because being *in* the doorway already means the game has taken your hand
/// off the ped's movement and put it on the vehicle.
pub fn trying_locked() -> bool {
    let Some(p) = native(crate::scriptthread::PLAYER_PED_ID, &[]) else {
        return false;
    };
    native(IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE, &[p[0], p[1]])
        .is_some_and(|r| r[0] & 255 != 0)
}

/// The exact vehicle the game has your hand on: already entering, or trying to enter a locked door. This is the one
/// the hint should be about, even when a different (unlocked) car happens to be closer by the pool scan.
pub fn trying_vehicle() -> Option<[u64; 2]> {
    let p = native(crate::scriptthread::PLAYER_PED_ID, &[])?;
    let h = native(GET_VEHICLE_PED_IS_ENTERING, &[p[0], p[1], 1]).map(|r| [r[0], r[1]])?;
    (h[0] != 0 && native(DOES_ENTITY_EXIST, &h).is_some_and(|r| r[0] & 255 != 0)).then_some(h)
}

/// Nearest *locked* vehicle in reach, from the game's own nearby list. The old pool scan could pick an unlocked car
/// parked closer than the one you are actually at the door of, and show no hint at all.
pub fn nearest_locked(search: f32, reach: f32) -> Option<Reach> {
    nearby(search)
        .into_iter()
        .filter(|r| {
            r.shell <= reach
                && native(GET_VEHICLE_DOOR_LOCK_STATUS, &r.handle).is_some_and(|x| x[0] as u32 > 1)
        })
        .min_by(|a, b| a.shell.total_cmp(&b.shell))
}

fn dims(model: u64) -> Option<(f32, f32)> {
    let mut lo = [0f32; 3];
    let mut hi = [0f32; 3];
    native(
        GET_MODEL_DIMENSIONS,
        &[
            model,
            &raw mut lo[0] as u64,
            &raw mut hi[0] as u64,
        ],
    )?;
    let hx = ((hi[0] - lo[0]) * 0.5).abs().clamp(0.1, 8.0);
    let hy = ((hi[1] - lo[1]) * 0.5).abs().clamp(0.1, 8.0);
    Some((hx, hy))
}

/// 2-D distance from a point to the vehicle's oriented box. Both rotation signs are tried: the model's x/y axes can
/// be length/width either way round in this build, and taking the smaller answer makes the reach independent of it.
fn to_shell(v: [u64; 2], at: [f32; 3], center: [f32; 3]) -> Option<f32> {
    let model = native(GET_ENTITY_MODEL, &v).map(|r| r[0])?;
    let (hx, hy) = dims(model).unwrap_or((1.5, 1.0));
    let heading = native(GET_ENTITY_HEADING, &v)
        .map_or(0.0, |r| f32::from_bits(r[0] as u32))
        .to_radians();
    let (s, c) = heading.sin_cos();
    let (dx, dy) = (center[0] - at[0], center[1] - at[1]);
    let around = |s: f32| {
        let x = ((dx * c + dy * s).abs() - hx).max(0.0);
        let y = ((-dx * s + dy * c).abs() - hy).max(0.0);
        x.hypot(y)
    };
    Some(around(s).min(around(-s)))
}

/// Every vehicle the game says is near the player, with the distance to its shell. `max` is only a search radius:
/// callers decide what counts as "in reach" (`2.2` m is about an arm's length from the body).
pub fn nearby(max: f32) -> Vec<Reach> {
    let Some(p) = native(crate::scriptthread::PLAYER_PED_ID, &[]) else {
        return Vec::new();
    };
    let ped = [p[0], p[1]];
    let Some(at) = native(GET_ENTITY_COORDS, &[ped[0], ped[1], 0]).map(|r| to_v3(&r)) else {
        return Vec::new();
    };

    // Kerosene's scanManaged: the native fills a small buffer whose first word points at the real array; the count
    // is at +0x10 and the handle pairs start at +0x28, 16 bytes apart.
    let mut buf = [0u64; 8];
    if native(GET_PED_NEARBY_VEHICLES, &[ped[0], ped[1], &raw mut buf as u64]).is_none() {
        return Vec::new();
    }
    let arr = buf[0];
    if !crate::mem::ptr_ok(arr) {
        return Vec::new();
    }
    let count = crate::mem::read::<u64>(arr + 0x10).unwrap_or(0);
    if count == 0 || count > 512 {
        return Vec::new();
    }

    let mut out: Vec<Reach> = Vec::new();
    for i in 0..count.min(512) {
        let a = crate::mem::read::<u64>(arr + 0x28 + i * 16).unwrap_or(0);
        let b = crate::mem::read::<u64>(arr + 0x30 + i * 16).unwrap_or(0);
        if a == 0 {
            continue;
        }
        let v = [a, b];
        if !native(DOES_ENTITY_EXIST, &v).is_some_and(|r| r[0] & 255 != 0)
            || !native(IS_ENTITY_A_VEHICLE, &v).is_some_and(|r| r[0] & 255 != 0)
        {
            continue;
        }
        let Some(center) = native(GET_ENTITY_COORDS, &[v[0], v[1], 0]).map(|r| to_v3(&r)) else {
            continue;
        };
        // Cheap rejection before the two extra natives for dimensions and heading.
        if (center[0] - at[0]).hypot(center[1] - at[1]) > max + 8.0 {
            continue;
        }
        let Some(shell) = to_shell(v, at, center) else { continue };
        if shell > max {
            continue;
        }
        let model = native(GET_ENTITY_MODEL, &v).map_or(0, |r| r[0]);
        let visible = native(IS_ENTITY_VISIBLE, &v).is_some_and(|r| r[0] & 255 != 0);
        let loaded = native(HAS_MODEL_LOADED, &[model]).is_some_and(|r| r[0] & 255 != 0);
        out.push(Reach { handle: v, shell, model, visible, loaded });
    }
    out
}

/// The closest of [`nearby`], by distance to the body.
pub fn nearest(max: f32) -> Option<Reach> {
    nearby(max).into_iter().min_by(|a, b| a.shell.total_cmp(&b.shell))
}

/// A nearby ped the stop log can name. A ped whose model has not streamed in is solid but invisible — the exact
/// "hit something that is not on screen" the user described. All natives here run on the script thread.
pub struct PedReach {
    pub handle: [u64; 2],
    pub model: u64,
    pub distance: f32,
    pub visible: bool,
    pub loaded: bool,
    pub collision_off: bool,
}

/// Every ped the game says is near the player. Same managed array shape as the vehicle list, same guards.
pub fn nearby_peds(max: f32) -> Vec<PedReach> {
    let Some(p) = native(crate::scriptthread::PLAYER_PED_ID, &[]) else {
        return Vec::new();
    };
    let ped = [p[0], p[1]];
    let Some(at) = native(GET_ENTITY_COORDS, &[ped[0], ped[1], 0]).map(|r| to_v3(&r)) else {
        return Vec::new();
    };
    let mut buf = [0u64; 8];
    if native(GET_PED_NEARBY_PEDS, &[ped[0], ped[1], &raw mut buf as u64]).is_none() {
        return Vec::new();
    }
    let arr = buf[0];
    if !crate::mem::ptr_ok(arr) {
        return Vec::new();
    }
    let count = crate::mem::read::<u64>(arr + 0x10).unwrap_or(0);
    if count == 0 || count > 512 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 0..count.min(512) {
        let a = crate::mem::read::<u64>(arr + 0x28 + i * 16).unwrap_or(0);
        let b = crate::mem::read::<u64>(arr + 0x30 + i * 16).unwrap_or(0);
        if a == 0 || a == ped[0] {
            continue;
        }
        let h = [a, b];
        if !native(DOES_ENTITY_EXIST, &h).is_some_and(|r| r[0] & 255 != 0) {
            continue;
        }
        let Some(pos) = native(GET_ENTITY_COORDS, &[h[0], h[1], 0]).map(|r| to_v3(&r)) else {
            continue;
        };
        let distance = (pos[0] - at[0]).hypot(pos[1] - at[1]);
        if distance > max {
            continue;
        }
        let model = native(GET_ENTITY_MODEL, &h).map_or(0, |r| r[0]);
        let visible = native(IS_ENTITY_VISIBLE, &h).is_some_and(|r| r[0] & 255 != 0);
        let loaded = native(HAS_MODEL_LOADED, &[model]).is_some_and(|r| r[0] & 255 != 0);
        let collision_off = native(GET_ENTITY_COLLISION_DISABLED, &h)
            .is_some_and(|r| r[0] & 255 != 0);
        out.push(PedReach { handle: h, model, distance, visible, loaded, collision_off });
    }
    out
}
