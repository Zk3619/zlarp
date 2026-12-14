use crate::lang::tr;

use crate::scriptthread::{PLAYER_PED_ID, native};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicUsize, Ordering};

const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const SET_VEHICLE_ENGINE_ON: u64 = 0x3465_D187_49B3_05EB;
const IS_VEHICLE_ENGINE_ON: u64 = 0xD336_13CF_E552_CF8A;
const SET_VEHICLE_LIGHTS: u64 = 0x6AD3_5182_9D60_F5F1;
const SET_VEHICLE_INDICATOR_LIGHTS: u64 = 0x1561_A233_A564_614A;
const SET_VEHICLE_DOOR_OPEN: u64 = 0x5B98_DBED_AAF3_1C6D;
const SET_VEHICLE_DOORS_SHUT: u64 = 0xA4EE_0DA5_5B00_329B;
const GET_VEHICLE_DOOR_ANGLE_RATIO: u64 = 0x098A_5D55_219F_EBD4;
const GET_ENTITY_SPEED: u64 = 0x5ACC_207E_0494_5AEF;
const GET_ENTITY_UPRIGHT_VALUE: u64 = 0xAE9F_3C41_A9C6_7419;
const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const IS_ENTITY_IN_WATER: u64 = 0x53BB_98DC_221A_3EDA;
const APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS: u64 = 0xACCB_24C8_CE25_8313;
const GET_ENTITY_SPEED_VECTOR: u64 = 0x95BE_623A_0D24_F67E;
const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const GET_PED_IN_VEHICLE_SEAT: u64 = 0x8F49_AC99_44BF_22DD;

pub const LIGHTS: [(&str, u64); 3] = [("game", 0), ("on", 2), ("off", 1)];
pub static LIGHT: AtomicUsize = AtomicUsize::new(0);
pub static HAZARDS: AtomicBool = AtomicBool::new(false);
/// Kerosene-compatible grip multiplier, 1x is the game's stock behaviour.
pub static GRIP: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
/// Kerosene-compatible vehicle jump height in metres.
pub static JUMP_HEIGHT: AtomicU32 = AtomicU32::new(3.0f32.to_bits());
pub static JUMP_REQUEST: AtomicBool = AtomicBool::new(false);
static LAST_JUMP_KEY: AtomicBool = AtomicBool::new(false);
pub static JUMP_KEY: AtomicU16 = AtomicU16::new(0);
pub static JUMP_PAD: AtomicU32 = AtomicU32::new(0);

fn f(value: f32) -> u64 {
    u64::from(value.to_bits())
}

fn with_car<R: Send + 'static>(f: impl FnOnce([u64; 2]) -> R + Send + 'static) -> Option<R> {
    crate::scriptthread::call(move || {
        let p = native(PLAYER_PED_ID, &[])?;
        let v = native(GET_VEHICLE_PED_IS_USING, &[p[0], p[1], 0]).filter(|r| r[0] != 0)?;
        Some(f([v[0], v[1]]))
    })
    .flatten()
}

const NO_CAR: &str = "get in a car first";

pub fn engine() -> String {
    with_car(|v| {
        let on = native(IS_VEHICLE_ENGINE_ON, &v).is_some_and(|r| r[0] & 0xff != 0);
        native(
            SET_VEHICLE_ENGINE_ON,
            &[v[0], v[1], u64::from(!on), 1, u64::from(on)],
        );
        if on { "engine off" } else { "engine on" }
    })
    .unwrap_or(NO_CAR)
    .into()
}

pub fn lights_label() -> String {
    format!(
        "{}: {}",
        tr("Lights"),
        match LIGHTS[LIGHT.load(Ordering::Relaxed) % LIGHTS.len()].0 {
            "game" => tr("game"),
            v => v,
        }
    )
}

pub fn lights() -> String {
    let k = (LIGHT.load(Ordering::Relaxed) + 1) % LIGHTS.len();
    match with_car(move |v| native(SET_VEHICLE_LIGHTS, &[v[0], v[1], LIGHTS[k].1])) {
        Some(_) => {
            LIGHT.store(k, Ordering::Relaxed);
            lights_label()
        }
        None => NO_CAR.into(),
    }
}

pub fn doors() -> String {
    with_car(|v| {
        let open = (0..6).any(|d| {
            native(GET_VEHICLE_DOOR_ANGLE_RATIO, &[v[0], v[1], d])
                .is_some_and(|r| f32::from_bits(r[0] as u32) > 0.1)
        });
        if open {
            native(SET_VEHICLE_DOORS_SHUT, &[v[0], v[1], 0]);
            "doors shut"
        } else {
            for d in 0..6 {
                native(SET_VEHICLE_DOOR_OPEN, &[v[0], v[1], d, 0, 0]);
            }
            "doors open"
        }
    })
    .unwrap_or(NO_CAR)
    .into()
}

pub fn hazards() -> String {
    let on = !HAZARDS.load(Ordering::Relaxed);
    match with_car(move |v| {
        for side in [0, 1] {
            native(
                SET_VEHICLE_INDICATOR_LIGHTS,
                &[v[0], v[1], side, u64::from(on)],
            );
        }
    }) {
        Some(()) => {
            HAZARDS.store(on, Ordering::Relaxed);
            format!(
                "{} {}",
                tr("hazard lights"),
                tr(if on { "on" } else { "off" })
            )
        }
        None => NO_CAR.into(),
    }
}

const SET_VEHICLE_ON_GROUND_PROPERLY: u64 = 0xFE1F_80AD_8D9C_CCDA;

pub fn bring_mine(g: &crate::locate::Game) -> String {
    let Ok(ped) = crate::game::player_ped(g) else {
        return "no player".into();
    };
    let (Some(p), Some(rot)) = (
        crate::game::world_position(ped),
        crate::mem::read::<[f32; 2]>(ped + 0x50),
    ) else {
        return "no player".into();
    };
    let v = match crate::garage::my_car(g, ped) {
        Ok(v) => v,
        Err(e) => return e,
    };
    if crate::game::world_position(v).is_some_and(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 8.0) {
        return "your car is right here".into();
    }
    if !crate::spawn::teleport(g, v, [p[0] + rot[0] * 5.0, p[1] + rot[1] * 5.0, p[2] + 0.5]) {
        return "could not move your car".into();
    }
    crate::scriptthread::entity_cmd(g.base, v, SET_VEHICLE_ON_GROUND_PROPERLY, &[0, 0, 0]);
    "your car is here".into()
}

pub static AUTOPILOT: AtomicBool = AtomicBool::new(false);
pub fn autopilot(g:&crate::locate::Game)->String {crate::autodrive::toggle(*g)}

pub fn grip_label() -> String {
    format!(
        "{}: {:.1}x",
        tr("Grip"),
        f32::from_bits(GRIP.load(Ordering::Relaxed))
    )
}

pub fn jump_height_label() -> String {
    format!(
        "{}: {:.1} m",
        tr("Vehicle Jump Height"),
        f32::from_bits(JUMP_HEIGHT.load(Ordering::Relaxed))
    )
}

pub fn cycle_grip() -> String {
    let values = [1.0f32, 1.5, 2.0, 3.0, 4.0, 5.0];
    let now = f32::from_bits(GRIP.load(Ordering::Relaxed));
    let next = values
        .iter()
        .copied()
        .find(|v| *v > now + 0.01)
        .unwrap_or(1.0);
    GRIP.store(next.to_bits(), Ordering::Relaxed);
    grip_label()
}

pub fn cycle_jump_height() -> String {
    let values = [1.0f32, 2.0, 3.0, 4.0, 5.0, 7.5, 10.0];
    let now = f32::from_bits(JUMP_HEIGHT.load(Ordering::Relaxed));
    let next = values
        .iter()
        .copied()
        .find(|v| *v > now + 0.01)
        .unwrap_or(1.0);
    JUMP_HEIGHT.store(next.to_bits(), Ordering::Relaxed);
    jump_height_label()
}

/// Match Kerosene 0.11's mass-relative impulse, local-down grip, and bounded
/// spring compensation. Only called by the elected script thread (never st::call).
#[derive(Default)]
struct Dynamics {
    last_ms: Option<u32>,
    model: u64,
    road: bool,
    jump: Option<Jump>,
    next_jump: Option<u32>,
}
struct Jump {
    vehicle: [u64; 2],
    start: u32,
    want: f32,
    added: f32,
    rose: bool,
}
static DYNAMICS: std::sync::Mutex<Dynamics> = std::sync::Mutex::new(Dynamics {
    last_ms: None,
    model: 0,
    road: false,
    jump: None,
    next_jump: None,
});
fn impulse(v: [u64; 2], z: f32, local: bool) {
    let xyz = crate::scriptthread::v3([0.0, 0.0, z]);
    native(
        APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
        &[v[0], v[1], 1, xyz[0], xyz[1], 0, u64::from(local), 1, 0],
    );
}
pub(crate) fn road_vehicle(model: u64) -> bool {
    if model == 0
        || native(0xA48B_C4EA_8663_0383, &[model]).is_some_and(|r| r[0] != 0)
        || native(0x3E12_0E8B_03F7_3707, &[model]).is_some_and(|r| r[0] != 0)
    {
        return false;
    }
    for line in include_str!("../data/vehicles.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let mut cols = line.split_whitespace();
        if cols.next().and_then(|h| u64::from_str_radix(h, 16).ok()) != Some(model) {
            continue;
        }
        let name = cols.next().unwrap_or("");
        return !matches!(
            name,
            "buzzard"
                | "cargobob"
                | "crake"
                | "lazer"
                | "maverick"
                | "polmav"
                | "valkyrie"
                | "coastguard"
        ) && ![
            "category=Boats",
            "category=Helicopters",
            "category=Planes",
            "category=Trailers_&_Trains",
        ]
        .iter()
        .any(|c| line.contains(c));
    }
    true
}
/// The game's own English name for a vehicle model (`title=` in the catalog), else its model identifier.
pub fn vehicle_label(model: u64) -> Option<&'static str> {
    static LABELS: OnceLock<std::collections::HashMap<u64, &'static str>> = OnceLock::new();
    LABELS
        .get_or_init(|| {
            include_str!("../data/vehicles.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let hash = u64::from_str_radix(l.split(' ').next()?, 16).ok()?;
                    let name = l.split(' ').nth(1)?;
                    let label = l.split_once(" title=").map_or(name, |(_, t)| t.trim());
                    Some((hash, label))
                })
                .collect()
        })
        .get(&model)
        .copied()
}
/// The game's own English name for a model identifier (`"elegy"` -> `"Elegy (1990)"`), for rows that key on the name.
pub fn title_of_name(name: &str) -> Option<&'static str> {
    static TITLES: OnceLock<std::collections::HashMap<&'static str, &'static str>> = OnceLock::new();
    TITLES
        .get_or_init(|| {
            include_str!("../data/vehicles.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let model = l.split(' ').nth(1)?;
                    let title = l.split_once(" title=")?.1.trim();
                    Some((model, title))
                })
                .collect()
        })
        .get(name)
        .copied()
}
/// The model identifier the game's own files key a model hash by (`"elegy"` for `Elegy (1990)`'s hash).
pub fn model_key_name(model: u64) -> Option<&'static str> {
    static NAMES: OnceLock<std::collections::HashMap<u64, &'static str>> = OnceLock::new();
    NAMES
        .get_or_init(|| {
            include_str!("../data/vehicles.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let hash = u64::from_str_radix(l.split(' ').next()?, 16).ok()?;
                    Some((hash, l.split(' ').nth(1)?))
                })
                .collect()
        })
        .get(&model)
        .copied()
}
pub fn request_jump() -> String {    // The action already runs off the UI thread. Execute in script context so
    // rejection is reported to the player instead of silently discarding it.
    crate::scriptthread::call(|| {
        jump_start().map_or_else(|why| tr(why).into(), |_| tr("vehicle jump started").into())
    })
    .unwrap_or_else(|| tr("no player").into())
}
fn jump_start() -> Result<(), &'static str> {
    let p = native(PLAYER_PED_ID, &[]).ok_or("no player")?;
    let v = native(GET_VEHICLE_PED_IS_USING, &[p[0], p[1], 0])
        .filter(|v| v[0] != 0)
        .ok_or(NO_CAR)?;
    let v = [v[0], v[1]];
    let driver = native(GET_PED_IN_VEHICLE_SEAT, &[v[0], v[1], u64::MAX]);
    if driver.is_none_or(|d| d[0] != p[0] || d[1] != p[1]) {
        return Err("only the driver can jump this vehicle");
    }
    if crate::toggles::is_on(crate::toggles::NOCLIP) {
        return Err("get out of noclip first");
    }
    let model = native(GET_ENTITY_MODEL, &v).map_or(0, |r| r[0]);
    let mut d = DYNAMICS.lock().unwrap();
    if model != d.model {
        d.model = model;
        d.road = road_vehicle(model);
    }
    if !d.road {
        return Err("road vehicles only");
    }
    let ms = native(GET_GAME_TIMER, &[]).ok_or("no player")?[0] as u32;
    if d.next_jump.is_some_and(|last| ms.wrapping_sub(last) < 1000) {
        return Err("wait before jumping again");
    }
    if native(IS_ENTITY_IN_AIR, &v).is_some_and(|r| r[0] != 0) {
        return Err("vehicle is already in the air");
    }
    if native(IS_ENTITY_IN_WATER, &v).is_some_and(|r| r[0] != 0) {
        return Err("vehicle is in water");
    }
    let want = (2.0 * 9.81 * value(&JUMP_HEIGHT, 3.0, 1.0, 10.0)).sqrt();
    impulse(v, want, false);
    d.next_jump = Some(ms);
    d.jump = Some(Jump {
        vehicle: v,
        start: ms,
        want,
        added: 0.0,
        rose: false,
    });
    Ok(())
}
pub fn value(a: &AtomicU32, default: f32, min: f32, max: f32) -> f32 {
    let v = f32::from_bits(a.load(Ordering::Relaxed));
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
    }
}
pub fn poll_input() {
    let key = JUMP_KEY.load(Ordering::Relaxed);
    let down = (key != 0 && crate::pressed(key))
        || crate::hotkey::pad_held(JUMP_PAD.load(Ordering::Relaxed));
    let was = LAST_JUMP_KEY.swap(down, Ordering::AcqRel);
    if down && !was && !crate::menu::is_open() && crate::game_focused() {
        JUMP_REQUEST.store(true, Ordering::Release);
    }
}
pub fn tick() {
    if JUMP_REQUEST.swap(false, Ordering::AcqRel) {
        let _ = jump_start();
    }
    let grip = value(&GRIP, 1.0, 1.0, 5.0);
    let Ok(mut d) = DYNAMICS.try_lock() else {
        return;
    };
    if grip <= 1.01 && d.jump.is_none() {
        d.last_ms = None;
        return;
    }
    let Some(ms) = native(GET_GAME_TIMER, &[]).map(|r| r[0] as u32) else {
        return;
    };
    let step = d
        .last_ms
        .replace(ms)
        .map_or(0, |last| ms.wrapping_sub(last));
    let Some(p) = native(PLAYER_PED_ID, &[]) else {
        return;
    };
    let Some(v) = native(GET_VEHICLE_PED_IS_USING, &[p[0], p[1], 0]).filter(|v| v[0] != 0) else {
        d.jump = None;
        return;
    };
    let v = [v[0], v[1]];
    let driver = native(GET_PED_IN_VEHICLE_SEAT, &[v[0], v[1], u64::MAX]);
    if driver.is_none_or(|r| r[0] != p[0] || r[1] != p[1])
        || crate::toggles::is_on(crate::toggles::NOCLIP)
        || crate::menu::ACTION_BUSY.load(Ordering::Acquire)
    {
        d.jump = None;
        return;
    }
    if let Some(j) = &mut d.jump {
        let t = ms.wrapping_sub(j.start) as f32 / 1000.0;
        if j.vehicle != v || t > 6.0 || step > 250 {
            d.jump = None;
        } else if let Some(vel) = native(GET_ENTITY_SPEED_VECTOR, &[v[0], v[1], 0]) {
            let vz = crate::scriptthread::to_v3(&vel)[2];
            j.rose |= vz > 0.2 * j.want;
            if t <= 0.25 && j.rose {
                let missing = (j.want - 9.81 * t) - vz;
                let room = 0.5 * j.want - j.added;
                if missing > 0.25 && room > 0.0 {
                    let add = missing.min(room);
                    impulse(v, add, false);
                    j.added += add;
                }
            }
            if t > 0.25 && (!j.rose || vz < 0.0) {
                d.jump = None;
            }
        }
    }
    if grip <= 1.01 || step == 0 || step > 250 {
        return;
    }
    let speed = native(GET_ENTITY_SPEED, &v).map_or(0.0, |r| f32::from_bits(r[0] as u32));
    if speed < 1.0
        || native(IS_ENTITY_IN_AIR, &v).is_some_and(|r| r[0] != 0)
        || native(IS_ENTITY_IN_WATER, &v).is_some_and(|r| r[0] != 0)
        || native(GET_ENTITY_UPRIGHT_VALUE, &v).is_none_or(|r| f32::from_bits(r[0] as u32) < 0.35)
    {
        return;
    }
    let model = native(GET_ENTITY_MODEL, &v).map_or(0, |r| r[0]);
    if d.model != model {
        d.model = model;
        d.road = road_vehicle(model);
    }
    if d.road {
        impulse(
            v,
            -(grip - 1.0)
                * 9.81
                * (speed / 20.0).min(1.0).powi(2)
                * (step as f32 / 1000.0).min(0.1),
            true,
        );
    }
}
pub fn jump_key_label() -> String {
    format!(
        "{}: {}",
        tr("Vehicle Jump Key"),
        crate::config::key_name(JUMP_KEY.load(Ordering::Relaxed))
    )
}
pub fn jump_pad_label() -> String {
    format!(
        "{}: {}",
        tr("Vehicle Jump Pad"),
        tr(crate::hotkey::pad_name(JUMP_PAD.load(Ordering::Relaxed)))
    )
}
pub fn cycle_jump_key() -> String {
    let old = JUMP_KEY.load(Ordering::Relaxed);
    let next = (old + 1..=0x87)
        .find(|k| {
            crate::config::valid_key(*k)
                && *k != crate::menu::KEY_OPEN.load(Ordering::Relaxed)
                && *k != crate::menu::KEY_ACT.load(Ordering::Relaxed)
        })
        .unwrap_or(0);
    JUMP_KEY.store(next, Ordering::Relaxed);
    crate::settings::save();
    jump_key_label()
}
pub fn cycle_jump_pad() -> String {
    let picks = crate::hotkey::PAD_CHOICES;
    let k = picks
        .iter()
        .position(|p| p.0 == JUMP_PAD.load(Ordering::Relaxed))
        .unwrap_or(0);
    JUMP_PAD.store(picks[(k + 1) % picks.len()].0, Ordering::Relaxed);
    crate::settings::save();
    jump_pad_label()
}
