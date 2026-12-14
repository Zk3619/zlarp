//! Kerosene-compatible runtime controls for animal player models.

use crate::lang::tr;
use crate::locate::Game;
use crate::scriptthread::native;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

pub const GET_IS_ANIMAL: u64 = 0x0BAB_99D6_65EF_F0E3;
pub const GET_IS_BIRD: u64 = 0x9ED3_B656_3CB9_5AB9;
pub const TASK_COMBAT_ANIMAL_CHARGE_PED: u64 = 0x3066_0C97_11C5_5BEB;
pub const TASK_COMBAT_ANIMAL_WARN: u64 = 0x8499_F169_069F_0C2A;
pub const TASK_FLY_TO_COORD: u64 = 0x6258_DFBD_2930_3D2A;
pub const TASK_JUMP: u64 = 0xFB1F_984E_F51B_F79E;
pub const TASK_BARK: u64 = 0xC94D_0C0D_7C40_3E07;
pub const PLAY_PAIN: u64 = 0xFC75_A313_4365_1E99;
const APPLY_DAMAGE_TO_PED: u64 = 0x29C0_E72B_968E_A831;
const APPLY_FORCE_TO_ENTITY: u64 = 0xCCC0_F63B_0EA1_70A2;
const GET_ENTITY_SPEED_VECTOR: u64 = 0x95BE_623A_0D24_F67E;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const GET_GAMEPLAY_CAM_ROT: u64 = 0xA7D6_A859_FDAD_2D4A;
const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const IS_ENTITY_IN_WATER: u64 = 0x53BB_98DC_221A_3EDA;
const IS_PED_DEAD_OR_DYING: u64 = 0x7736_AFC7_CCE8_2124;
const IS_PED_JUMPING: u64 = 0xFF5F_4068_3125_43A6;
const IS_PED_RAGDOLL: u64 = 0xA7E3_A4AA_B81B_1688;
const IS_PED_SWIMMING: u64 = 0xED6A_4B3D_621C_D89C;
const SET_BLOCKING_OF_NON_TEMPORARY_EVENTS: u64 = 0x9268_240B_6075_56B2;
const SET_ENTITY_HEADING: u64 = 0xBA3B_9AE4_30D4_63F9;
const SET_ENTITY_VELOCITY: u64 = 0x9169_2E90_E366_4484;
const CLEAR_PED_TASKS: u64 = 0xE950_0D32_1E10_C3ED;
const CLEAR_PED_TASKS_IMMEDIATELY: u64 = 0x834C_DF67_555C_B075;

pub static ENABLED: AtomicBool = AtomicBool::new(true);
static IS_ANIMAL: AtomicBool = AtomicBool::new(false);
static IS_BIRD: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct Animal {
    ped: u64,
    model: u64,
    name: String,
    label: String,
    bird: bool,
    water: bool,
    dog: bool,
    size: u8,
    flying: bool,
    landing: bool,
    target: u64,
    hit: bool,
    pounce_until: Instant,
    attack_until: Instant,
    call_until: Instant,
    bite_at: [f32; 3],
    call_at: [f32; 3],
    pounce_frames: u8,
    pounce_speed: f32,
    hop_frames: u8,
    jump_check: Option<Instant>,
    fly_from: Option<Instant>,
    next_fly: Instant,
    last_input: Instant,
    stage_at: Instant,
    stage: u8,
    next_block: Instant,
    pad_prev: u32,
    key_prev: u16,
    last_pos: [f32; 3],
    last_pos_at: Instant,
}
impl Default for Animal {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            ped: 0,
            model: 0,
            name: String::new(),
            label: String::new(),
            bird: false,
            water: false,
            dog: false,
            size: 1,
            flying: false,
            landing: false,
            target: 0,
            hit: false,
            pounce_until: now,
            attack_until: now,
            call_until: now,
            bite_at: [0.0; 3],
            call_at: [0.0; 3],
            pounce_frames: 0,
            pounce_speed: 0.0,
            hop_frames: 0,
            jump_check: None,
            fly_from: None,
            next_fly: now,
            last_input: now,
            stage_at: now,
            stage: 0,
            next_block: now,
            pad_prev: 0,
            key_prev: 0,
            last_pos: [0.0; 3],
            last_pos_at: now,
        }
    }
}
static STATE: OnceLock<Mutex<Animal>> = OnceLock::new();
fn state() -> &'static Mutex<Animal> {
    STATE.get_or_init(|| Mutex::new(Animal::default()))
}
type ClassificationReceiver = Mutex<Option<mpsc::Receiver<(bool, bool)>>>;
static CLASSIFICATION: OnceLock<ClassificationReceiver> = OnceLock::new();
fn classification() -> &'static ClassificationReceiver {
    CLASSIFICATION.get_or_init(|| Mutex::new(None))
}

fn f(v: f32) -> u64 {
    u64::from(v.to_bits())
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
fn heading(a: [f32; 3], b: [f32; 3]) -> f32 {
    (-(b[0] - a[0])).atan2(b[1] - a[1])
}
fn reach(size: u8) -> f32 {
    if size == 2 {
        3.2
    } else if size == 1 {
        2.4
    } else {
        1.4
    }
}
fn pounce_range(size: u8) -> f32 {
    reach(size)
        + if size == 2 {
            4.0
        } else if size == 1 {
            3.5
        } else {
            1.6
        }
}
fn damage(size: u8) -> i32 {
    if size == 2 {
        90
    } else if size == 1 {
        45
    } else {
        10
    }
}
fn force(size: u8) -> f32 {
    if size == 2 {
        40.0
    } else if size == 1 {
        18.0
    } else {
        4.0
    }
}

fn model_name(me: u64) -> (u64, String, String) {
    let ptr = crate::mem::read::<u64>(me + 0x20)
        .filter(|&v| crate::mem::ptr_ok(v))
        .unwrap_or(0);
    let model = crate::mem::read::<u64>(ptr + 0x60).unwrap_or(0);
    let name = crate::people::models()
        .iter()
        .find(|(k, _)| *k == model)
        .map(|(_, n)| n.to_ascii_lowercase())
        .unwrap_or_default();
    let label = crate::people::catalog_details(model)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| name.clone());
    (model, name, label)
}
fn classify_name(name: &str, animal: bool, bird: bool) -> (bool, bool, bool, u8) {
    let mut b = animal
        && (bird
            || name.starts_with("crb_")
            || name.contains("parrot")
            || name.contains("goose")
            || name.contains("_bat_")
            || name.contains("fly_blow"));
    if ["chicken", "dodo", "peafowl", "turkey"]
        .iter()
        .any(|w| name.contains(w))
    {
        b = false;
    }
    let water = animal
        && (name.starts_with("crf_")
            || name.contains("whale")
            || name.contains("dolphin")
            || name.contains("manatee"));
    let dog = name.contains("_dog_");
    let large = [
        "bear",
        "panther",
        "tiger",
        "alligator",
        "crocodile",
        "caiman",
        "shark",
        "boar",
        "cattle",
        "horse",
        "whale",
        "manatee",
        "dolphin",
        "bobcat",
    ];
    let small = [
        "rat",
        "mouse",
        "squirrel",
        "frog",
        "toad",
        "crab",
        "crawfish",
        "lobster",
        "fly_",
        "tarantula",
        "chihuahua",
        "maltese",
        "yorkshire",
        "rabbit",
        "finch",
        "sparrow",
        "chickadee",
        "robin",
    ];
    let size = if large.iter().any(|w| name.contains(w)) {
        2
    } else if small.iter().any(|w| name.contains(w)) {
        0
    } else {
        1
    };
    (b, water, dog, size)
}
fn weapon(name: &str) -> u64 {
    let n = if ["alligator", "crocodile", "caiman"]
        .iter()
        .any(|w| name.contains(w))
    {
        "weapon_alligator"
    } else if name.contains("bear") {
        "weapon_bear"
    } else if ["panther", "bobcat", "tiger"]
        .iter()
        .any(|w| name.contains(w))
    {
        "weapon_cougar"
    } else if name.contains("horse") {
        "weapon_horse"
    } else if name.contains("shark") {
        "weapon_shark"
    } else if name.contains("snake") {
        "weapon_snake"
    } else {
        "weapon_animal"
    };
    crate::addons::joaat(n) as u64
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}
pub fn toggle() -> bool {
    let n = !ENABLED.load(Ordering::Relaxed);
    set_enabled(n);
    n
}
pub fn is_animal() -> bool {
    IS_ANIMAL.load(Ordering::Relaxed)
}
pub fn is_bird() -> bool {
    IS_BIRD.load(Ordering::Relaxed)
}
pub fn label() -> String {
    let s = state().lock().unwrap_or_else(|e| e.into_inner()).clone();
    format!(
        "{}: {}{}",
        tr("Animal Controls"),
        tr(if ENABLED.load(Ordering::Relaxed) {
            "on"
        } else {
            "off"
        }),
        if is_animal() {
            format!(
                " ({})",
                tr(if s.bird {
                    "bird"
                } else if s.water {
                    "water animal"
                } else {
                    "animal"
                })
            )
        } else {
            String::new()
        }
    )
}

fn target(g: &Game, me: u64, at: [f32; 3], max: f32) -> Option<u64> {
    crate::people::peds_near(g, me, at, max)
        .into_iter()
        .filter(|&e| crate::game::world_position(e).is_some())
        .min_by(|&a, &b| {
            dist(at, crate::game::world_position(a).unwrap_or(at))
                .total_cmp(&dist(at, crate::game::world_position(b).unwrap_or(at)))
        })
}
fn bite(g: &Game, me: u64, now: Instant) {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if s.target == 0 || s.hit {
        return;
    }
    let target = s.target;
    let size = s.size;
    let name = s.name.clone();
    let base = g.base;
    s.pounce_frames = 0;
    s.pounce_until = now;
    s.attack_until = now + Duration::from_millis(700);
    s.bite_at = crate::game::world_position(me).unwrap_or([0.0; 3]);
    s.hit = true;
    drop(s);
    let _ = crate::scriptthread::try_call_async(move || {
        let mh = crate::scriptthread::handle_of(base, me);
        let th = crate::scriptthread::handle_of(base, target);
        native(
            TASK_COMBAT_ANIMAL_CHARGE_PED,
            &[mh[0], mh[1], th[0], th[1], 0, 1],
        );
        native(
            APPLY_DAMAGE_TO_PED,
            &[
                th[0],
                th[1],
                damage(size) as u64,
                0,
                mh[0],
                mh[1],
                0,
                weapon(&name),
            ],
        );
        native(PLAY_PAIN, &[th[0], th[1], 1, 0, 0]);
        let a = crate::game::world_position(me).unwrap_or([0.0; 3]);
        let b = crate::game::world_position(target).unwrap_or(a);
        let l = flat(a, b).max(0.1);
        let ff = force(size);
        let v =
            crate::scriptthread::v3([(b[0] - a[0]) / l * ff, (b[1] - a[1]) / l * ff, ff * 0.25]);
        native(
            APPLY_FORCE_TO_ENTITY,
            &[th[0], th[1], 1, v[0], v[1], 0, 0, 0, 0, 0, 1, 1, 0, 1],
        );
    });
}
fn attack_now(g: &Game, me: u64) -> String {
    let at = crate::game::world_position(me).unwrap_or([0.0; 3]);
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    if s.flying || now < s.attack_until || now < s.pounce_until {
        return tr("Animal is busy").into();
    }
    let Some(t) = target(g, me, at, pounce_range(s.size)) else {
        return tr("No ped in reach").into();
    };
    let to = crate::game::world_position(t).unwrap_or(at);
    let d = flat(at, to);
    s.target = t;
    s.hit = false;
    if d <= reach(s.size) {
        drop(s);
        bite(g, me, now);
        return tr("Animal attack").into();
    }
    s.pounce_speed = ((d - reach(s.size) * 0.6) / 0.6).clamp(3.0, 13.0);
    s.pounce_frames = 3;
    s.pounce_until = now + Duration::from_millis(850);
    tr("Animal pounce").into()
}
fn jump_now(g: &Game, me: u64) -> String {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if s.flying {
        s.landing = true;
        s.next_fly = Instant::now();
        return tr("Landing").into();
    }
    if s.bird {
        s.flying = true;
        s.landing = false;
        s.fly_from = Some(Instant::now());
        s.next_fly = Instant::now();
        drop(s);
        let base = g.base;
        let _ = crate::scriptthread::try_call_async(move || {
            let h = crate::scriptthread::handle_of(base, me);
            let p = crate::game::world_position(me).unwrap_or([0.0; 3]);
            let v = crate::scriptthread::v3([p[0], p[1], p[2] + 12.0]);
            native(TASK_FLY_TO_COORD, &[h[0], h[1], f(2.0), v[0], v[1], 0, 0]);
        });
        return tr("Take off").into();
    }
    let base = g.base;
    let h = crate::scriptthread::handle_of(base, me);
    let _ = crate::scriptthread::try_call_async(move || {
        native(TASK_JUMP, &[h[0], h[1], 1]);
    });
    s.jump_check = Some(Instant::now() + Duration::from_millis(200));
    tr("Animal jump").into()
}
fn call_now(g: &Game, me: u64) -> String {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    if now < s.attack_until || now < s.pounce_until {
        return tr("Animal is busy").into();
    }
    let at = crate::game::world_position(me).unwrap_or([0.0; 3]);
    let t = target(g, me, at, 25.0);
    let dog = s.dog;
    s.call_at = at;
    s.call_until = now + Duration::from_millis(if dog { 1200 } else { 1600 });
    drop(s);
    let base = g.base;
    let _ = crate::scriptthread::try_call_async(move || {
        let h = crate::scriptthread::handle_of(base, me);
        if dog {
            let th = crate::scriptthread::handle_of(base, t.unwrap_or(me));
            native(TASK_BARK, &[h[0], h[1], th[0], th[1], 0]);
        } else if let Some(t) = t {
            let th = crate::scriptthread::handle_of(base, t);
            native(TASK_COMBAT_ANIMAL_WARN, &[h[0], h[1], th[0], th[1], 1500]);
        } else {
            native(PLAY_PAIN, &[h[0], h[1], 1, 0, 0]);
        }
    });
    tr(if dog {
        "Bark queued"
    } else {
        "Animal call queued"
    })
    .into()
}
pub fn attack(g: &Game) -> String {
    crate::game::player_ped(g).map_or_else(|_| tr("no player").into(), |me| attack_now(g, me))
}
pub fn jump(g: &Game) -> String {
    crate::game::player_ped(g).map_or_else(|_| tr("no player").into(), |me| jump_now(g, me))
}
pub fn call(g: &Game) -> String {
    crate::game::player_ped(g).map_or_else(|_| tr("no player").into(), |me| call_now(g, me))
}

pub fn tick(g: &Game) {
    let Ok(me) = crate::game::player_ped(g) else {
        return;
    };
    {
        let slot = classification();
        let mut pending = slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(rx) = pending.as_ref() {
            match rx.try_recv() {
                Ok((a, b)) => {
                    IS_ANIMAL.store(a, Ordering::Relaxed);
                    IS_BIRD.store(a && b, Ordering::Relaxed);
                    *pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => *pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if pending.is_none() {
            let base = g.base;
            if let Some(rx) = crate::scriptthread::try_call_async(move || {
                let h = crate::scriptthread::handle_of(base, me);
                (
                    native(GET_IS_ANIMAL, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0),
                    native(GET_IS_BIRD, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0),
                )
            }) {
                *pending = Some(rx);
            }
        }
    }
    if !ENABLED.load(Ordering::Relaxed) || !is_animal() {
        state().lock().unwrap_or_else(|e| e.into_inner()).pad_prev = 0;
        return;
    }
    let (model, name, label) = model_name(me);
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if s.ped != me || s.model != model {
        let (bird, water, dog, size) = classify_name(&name, is_animal(), is_bird());
        s.ped = me;
        s.model = model;
        s.name = name;
        s.label = label;
        s.bird = bird;
        s.water = water;
        s.dog = dog;
        s.size = size;
        s.flying = false;
        s.landing = false;
        s.target = 0;
        s.attack_until = Instant::now();
        s.pounce_until = Instant::now();
        s.call_until = Instant::now();
        s.stage = 0;
        s.pad_prev = 0;
        s.key_prev = 0;
        s.last_pos = crate::game::world_position(me).unwrap_or([0.0; 3]);
        s.last_pos_at = Instant::now();
        if water {
            let base = g.base;
            let h = crate::scriptthread::handle_of(base, me);
            let _ = crate::scriptthread::try_call_async(move || {
                if native(IS_ENTITY_IN_WATER, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff == 0) {}
            });
        }
    }
    let now = Instant::now();
    let pad = crate::hotkey::pad_state();
    let mut edges = 0;
    if let Some((buttons, _, _, _, _)) = pad {
        edges = buttons & !s.pad_prev;
        s.pad_prev = buttons;
    }
    let allowed = !crate::menu::is_open();
    let mut keys = 0u16;
    if crate::pressed(0x52) {
        keys |= 1;
    }
    if crate::pressed(0x20) {
        keys |= 2;
    }
    if crate::pressed(0x45) {
        keys |= 4;
    }
    let key_edges = keys & !s.key_prev;
    s.key_prev = keys;
    let want_attack = allowed && (edges & crate::hotkey::PAD_B != 0 || key_edges & 1 != 0);
    let want_jump = allowed && (edges & crate::hotkey::PAD_A != 0 || key_edges & 2 != 0);
    let land_edge =
        allowed && s.flying && ((edges & crate::hotkey::PAD_B) != 0 || (key_edges & 4) != 0);
    if land_edge {
        s.landing = true;
        s.next_fly = now;
    }
    let want_call =
        allowed && !s.flying && (edges & crate::hotkey::PAD_X != 0 || key_edges & 4 != 0);
    let input = allowed
        && (crate::pressed(0x57)
            || crate::pressed(0x41)
            || crate::pressed(0x53)
            || crate::pressed(0x44));
    let busy = s.flying
        || s.pounce_frames > 0
        || now < s.attack_until
        || now < s.call_until
        || s.hop_frames > 0;
    if input || busy {
        s.last_input = now;
    }
    if now >= s.next_block {
        s.next_block = now + Duration::from_secs(1);
        let base = g.base;
        let h = crate::scriptthread::handle_of(base, me);
        let _ = crate::scriptthread::try_call_async(move || {
            native(SET_BLOCKING_OF_NON_TEMPORARY_EVENTS, &[h[0], h[1], 1]);
        });
    }
    let flying = s.flying;
    let bird = s.bird;
    let water = s.water;
    drop(s);
    if want_attack && !flying {
        let _ = attack_now(g, me);
    }
    if want_jump && !flying {
        let _ = jump_now(g, me);
    }
    if want_call {
        let _ = call_now(g, me);
    }
    tick_attack(g, me, now, input);
    tick_flight(g, me, now);
    tick_cleanup(g, me, now, input, bird, water);
}

fn tick_attack(g: &Game, me: u64, now: Instant, input: bool) {
    let s = state().lock().unwrap_or_else(|e| e.into_inner()).clone();
    if s.pounce_frames == 0 && now >= s.attack_until {
        return;
    }
    if s.pounce_frames > 0 {
        let at = crate::game::world_position(me).unwrap_or([0.0; 3]);
        let to = crate::game::world_position(s.target).unwrap_or(at);
        let h = heading(at, to);
        let v = crate::scriptthread::v3([-h.sin() * s.pounce_speed, h.cos() * s.pounce_speed, 3.0]);
        let base = g.base;
        let _ = crate::scriptthread::try_call_async(move || {
            let mh = crate::scriptthread::handle_of(base, me);
            native(SET_ENTITY_HEADING, &[mh[0], mh[1], f(h)]);
            native(SET_ENTITY_VELOCITY, &[mh[0], mh[1], v[0], v[1]]);
        });
        let mut x = state().lock().unwrap_or_else(|e| e.into_inner());
        x.pounce_frames -= 1;
        return;
    }
    let at = crate::game::world_position(me).unwrap_or([0.0; 3]);
    let to = crate::game::world_position(s.target).unwrap_or(at);
    if s.target != 0 && dist(at, to) <= reach(s.size) {
        bite(g, me, now);
        return;
    }
    if now >= s.pounce_until {
        let mut x = state().lock().unwrap_or_else(|e| e.into_inner());
        x.target = 0;
        x.pounce_until = now;
        if input {
            x.last_input = now;
        }
    }
}
fn tick_flight(g: &Game, me: u64, now: Instant) {
    let s = state().lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !s.flying || now < s.next_fly {
        return;
    }
    let mut x = state().lock().unwrap_or_else(|e| e.into_inner());
    x.next_fly = now + Duration::from_millis(300);
    if x.landing
        && x.fly_from
            .is_some_and(|t| now.duration_since(t) > Duration::from_secs(8))
    {
        x.flying = false;
        x.landing = false;
    }
    drop(x);
    let pad = crate::hotkey::pad_state();
    let fwd = pad
        .map_or(0.0, |(_, _, ly, _, _)| ly)
        .max(if crate::pressed(0x57) { 1.0 } else { 0.0 })
        .min(1.0);
    let up = pad.map_or(0.0, |(_, _, _, lt, rt)| rt - lt)
        + (if crate::pressed(0x20) { 1.0 } else { 0.0 })
        - (if crate::pressed(0x11) { 1.0 } else { 0.0 });
    let fast =
        pad.is_some_and(|(b, _, _, _, _)| b & crate::hotkey::PAD_L3 != 0) || crate::pressed(0x10);
    let base = g.base;
    let _ = crate::scriptthread::try_call_async(move || {
        let h = crate::scriptthread::handle_of(base, me);
        let at = crate::scriptthread::to_v3(&native(
            crate::scriptthread::GET_ENTITY_COORDS,
            &[h[0], h[1], 0],
        )?);
        let cam = crate::scriptthread::to_v3(&native(GET_GAMEPLAY_CAM_ROT, &[2])?);
        let yaw = cam[2].to_radians();
        let pitch = cam[0].to_radians();
        let ahead = if fwd > 0.05 { 30.0 * fwd } else { 3.0 };
        let to = [
            at[0] - yaw.sin() * pitch.cos() * ahead,
            at[1] + yaw.cos() * pitch.cos() * ahead,
            at[2] + if fwd > 0.05 { pitch.sin() * ahead } else { 0.0 } + up * 10.0,
        ];
        let v = crate::scriptthread::v3(to);
        native(
            TASK_FLY_TO_COORD,
            &[
                h[0],
                h[1],
                f(if s.landing {
                    1.0
                } else if fast {
                    3.0
                } else {
                    2.0
                }),
                v[0],
                v[1],
                if s.landing { 1 } else { 0 },
                0,
            ],
        );
        let air = native(IS_ENTITY_IN_AIR, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0);
        if (s.landing && !air)
            || s.fly_from
                .is_some_and(|t| now.duration_since(t) > Duration::from_secs(8))
        {
            native(CLEAR_PED_TASKS, &[h[0], h[1], 0, 0]);
        }
        Some(())
    });
}
fn tick_cleanup(g: &Game, me: u64, now: Instant, input: bool, bird: bool, water: bool) {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if s.jump_check.is_some_and(|t| now >= t) {
        s.jump_check = None;
        let h = crate::scriptthread::handle_of(g.base, me);
        let _ = crate::scriptthread::try_call_async(move || {
            let air = native(IS_ENTITY_IN_AIR, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0);
            let jumping = native(IS_PED_JUMPING, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0);
            if !air && !jumping { Some(()) } else { None }
        });
        s.hop_frames = 3;
    }
    if s.hop_frames > 0 {
        let h = crate::scriptthread::handle_of(g.base, me);
        let size = s.size;
        s.hop_frames -= 1;
        let _ = crate::scriptthread::try_call_async(move || {
            let v = native(GET_ENTITY_SPEED_VECTOR, &[h[0], h[1], 0])?;
            let p = crate::scriptthread::to_v3(&v);
            let up = if size == 2 {
                4.5
            } else if size == 1 {
                5.0
            } else {
                3.5
            };
            let q = crate::scriptthread::v3([p[0] * 1.1, p[1] * 1.1, up]);
            native(SET_ENTITY_VELOCITY, &[h[0], h[1], q[0], q[1]]);
            Some(())
        });
    }
    let pos = crate::game::world_position(me).unwrap_or(s.last_pos);
    let moved = flat(pos, s.last_pos);
    let elapsed = now.saturating_duration_since(s.last_pos_at);
    s.last_pos = pos;
    s.last_pos_at = now;
    let attack_done = s.target != 0 && s.hit && now >= s.attack_until;
    let call_done = s.call_at != [0.0; 3] && now >= s.call_until;
    if attack_done || call_done {
        let h = crate::scriptthread::handle_of(g.base, me);
        let _ = crate::scriptthread::try_call_async(move || {
            native(CLEAR_PED_TASKS, &[h[0], h[1], 0, 0]);
        });
        if attack_done {
            s.target = 0;
            s.hit = false;
        }
        if call_done {
            s.call_at = [0.0; 3];
        }
    }
    if input || s.flying || bird || water {
        s.stage = 0;
        return;
    }
    if !s.flying
        && s.pounce_frames == 0
        && now >= s.attack_until
        && moved > 0.6
        && elapsed < Duration::from_millis(200)
    {
        if s.stage == 0 {
            let h = crate::scriptthread::handle_of(g.base, me);
            let _ = crate::scriptthread::try_call_async(move || {
                native(CLEAR_PED_TASKS, &[h[0], h[1], 0, 0]);
            });
            s.stage = 1;
            s.stage_at = now;
        } else if s.stage == 1
            && now.saturating_duration_since(s.stage_at) > Duration::from_millis(600)
        {
            let h = crate::scriptthread::handle_of(g.base, me);
            let _ = crate::scriptthread::try_call_async(move || {
                native(CLEAR_PED_TASKS_IMMEDIATELY, &[h[0], h[1], 0, 0]);
            });
            s.stage = 2;
        }
    } else if moved < 0.1 {
        s.stage = 0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kerosene_animal_native_contract_is_stable() {
        assert_eq!(GET_IS_ANIMAL, 0x0BAB_99D6_65EF_F0E3);
        assert_eq!(GET_IS_BIRD, 0x9ED3_B656_3CB9_5AB9);
        assert_eq!(TASK_COMBAT_ANIMAL_CHARGE_PED, 0x3066_0C97_11C5_5BEB);
        assert_eq!(TASK_COMBAT_ANIMAL_WARN, 0x8499_F169_069F_0C2A);
        assert_eq!(TASK_FLY_TO_COORD, 0x6258_DFBD_2930_3D2A);
        assert_eq!(TASK_JUMP, 0xFB1F_984E_F51B_F79E);
        assert_eq!(TASK_BARK, 0xC94D_0C0D_7C40_3E07);
        assert_eq!(PLAY_PAIN, 0xFC75_A313_4365_1E99);
    }
}
