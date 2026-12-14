//! Native Kerosene 0.11 squad behavior; attribution in KEROSENE-CREDITS.md.
use crate::{
    lang::{text, tr},
    locate::Game,
    scriptthread::{self as st, native},
};
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;
type H = [u64; 2];
fn f(v: f32) -> u64 {
    v.to_bits() as u64
}
const DOES_ENTITY_EXIST: u64 = 0xD1F0E9882BD42914;
const IS_ENTITY_DEAD: u64 = 0x18AFB44582A4E077;
const GET_ENTITY_HEALTH: u64 = 0x158C3F087DC97878;
const SET_ENTITY_HEALTH: u64 = 0x742054EA53D89812;
const SET_ENTITY_MAX_HEALTH: u64 = 0x7A68274AE9918309;
const SET_ENTITY_INVINCIBLE: u64 = 0x3BD903475A3C78C9;
const SET_ENTITY_CAN_BE_DAMAGED: u64 = 0x46F179E0F2F92ADD;
const SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP: u64 = 0x79B61FEAF10E504E;
const CLEAR_ENTITY_LAST_DAMAGE_ENTITY: u64 = 0xB23102F044E65382;
const HAS_ENTITY_BEEN_DAMAGED_BY_ANY_PED: u64 = 0xD2AD278166CB163B;
const HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY: u64 = 0xEEBC537984918413;
const IS_PED_IN_COMBAT: u64 = 0x9959D871B7A60E03;
const GET_CURRENT_TARGET_FOR_PED: u64 = 0x6BFF5F4A3299015D;
const _REMOVE_TARGET: u64 = 0xC2735C01B8F8163D;
const IS_PED_FACING_PED: u64 = 0xF5ABA55C28E9B624;
const REMOVE_PED_DEFENSIVE_AREA: u64 = 0xEF8BAF568B2B1FD7;
const GET_PED_RELATIONSHIP_GROUP_HASH: u64 = 0x9D26A0FB82422FB7;
const GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH: u64 = 0xE84E1C71BD022F0F;
const SET_PED_RELATIONSHIP_GROUP_HASH: u64 = 0x7D62226D37F58B53;
const SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH: u64 = 0xAE786617524C0DF9;
const _SET_PED_LAW_BEHAVIOUR: u64 = 0x0E8BD0B87E6522A1;
const REMOVE_PED_FROM_GROUP: u64 = 0x04EB943D128BFF80;
const SET_PED_CAN_TELEPORT_TO_GROUP_LEADER: u64 = 0x4C0DB9B8D1D0BDBF;
const TASK_FOLLOW_TO_OFFSET_OF_ENTITY: u64 = 0xCA847381CFB51BD1;
const TASK_LEAVE_ANY_VEHICLE: u64 = 0xC090DDB8AFB2AB20;
const SET_PED_INTO_VEHICLE: u64 = 0x61E3F9C208A4F29D;
const SET_PED_ACCURACY: u64 = 0xE2B62149851047A3;
const SET_PED_SHOOT_RATE: u64 = 0x66F8AD239EB25FDD;
const SET_PED_CAN_RAGDOLL: u64 = 0xA95AB1D54ED7C88F;
const SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT: u64 = 0x16F545DA2066C11A;
const SET_RAGDOLL_BLOCKING_FLAGS: u64 = 0x988D727BD996A138;
const SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE: u64 = 0xE4B883B7859ACA96;
const SET_PED_TARGET_LOSS_RESPONSE: u64 = 0x67DC25B5F8FC46F8;
const SET_PED_COMBAT_ABILITY: u64 = 0xC94D0257389DD3F2;
const SET_PED_COMBAT_MOVEMENT: u64 = 0x65042FA8B2635EFF;
const SET_PED_COMBAT_RANGE: u64 = 0x4DC1B684C39F98B8;
const SET_COMBAT_FLOAT: u64 = 0xBE1267E300BE4B4E;
const GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS: u64 = 0x4F1ED7B7E7660CD7;
const IS_ENTITY_IN_AIR: u64 = 0xB68DFF497791C813;
const IS_PED_FALLING: u64 = 0x0E3B205C046D5EFD;
const IS_PED_RAGDOLL: u64 = 0xA7E3A4AAB81B1688;
const GET_ENTITY_SPEED: u64 = 0x5ACC207E04945AEF;
const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9;
const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
const GET_PED_GROUP_INDEX: u64 = 0x4B18598A0E9D1ECC;
const IS_PED_GROUP_MEMBER: u64 = 0xCB98EE6E644FE1C7;
const SET_PED_AS_GROUP_MEMBER: u64 = 0x9A24CE4A60CB7F01;
const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1A79123E63D77;
const SET_BLOCKING_OF_NON_TEMPORARY_EVENTS: u64 = 0x9268240B607556B2;
const SET_PED_KEEP_TASK: u64 = 0xF043FD1068E2C789;
const CLEAR_PED_TASKS: u64 = 0xE9500D321E10C3ED;
const CLEAR_PED_TASKS_IMMEDIATELY: u64 = 0x834CDF67555CB075;
const TASK_STAND_STILL: u64 = 0x126CE6A66E641EC1;
const TASK_COMBAT_PED: u64 = 0xF8453B7B0E991B7B;
const REGISTER_TARGET: u64 = 0x05CB045DD0DA2651;
const IS_PED_SHOOTING: u64 = 0x32F80E5ECB9E97D7;
const IS_PED_HUMAN: u64 = 0x566D8862467FF9E2;
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D157829F6B52FE;
const IS_VEHICLE_SEAT_FREE: u64 = 0x355B131B1FAD3E4E;
const GET_PED_IN_VEHICLE_SEAT: u64 = 0x8F49AC9944BF22DD;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF;
const SET_ENTITY_COORDS: u64 = 0xF9F5FD94F97BC258;
const GET_ENTITY_MODEL: u64 = 0x6DEF2C9A2589560C;
const _GIVE_WEAPON_COLLECTION_TO_PED: u64 = 0x338DA2FB7665FB50;

const PRESETS: &[(&str, &[&str])] = &[
    (
        "Private Security",
        &[
            "s_m_x_aa_privatesecurityhighend_00",
            "s_m_x_aa_privatesecurityhigh_00",
        ],
    ),
    (
        "Elite Coast Guard",
        &[
            "s_m_x_aa_elitecoastguardheavy_00",
            "s_m_x_aa_elitecoastguardlight_00",
            "s_m_x_aa_elitecoastguard_00",
        ],
    ),
    (
        "Penthouse Security",
        &["g_m_m_penthouse_security_00", "g_m_m_penthouse_security_01"],
    ),
    (
        "Bouncers",
        &["s_m_m_aa_bouncerhigh_00", "s_m_x_aa_bouncerlow_00"],
    ),
    (
        "Guardia",
        &[
            "g_m_m_guardia_grd_00",
            "g_m_m_guardia_00",
            "g_f_m_guardia_00",
        ],
    ),
    ("Hitman", &["cs_the_hitman", "cs_hitman"]),
    ("Valentina's Bodyguard", &["cs_valentinabodyguard"]),
    (
        "Female Security",
        &[
            "s_f_x_aa_privatesecurityhighend_00",
            "s_f_x_di_privatesecurity_00",
            "s_f_x_aa_securityguard_00",
        ],
    ),
    ("Selected Model", &[]),
];
const SLOTS: [[f32; 2]; 7] = [
    [-1.4, -1.2],
    [1.4, -1.2],
    [-2.4, -2.6],
    [2.4, -2.6],
    [0., -3.],
    [-3.4, -0.2],
    [3.4, -0.2],
];
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Options {
    preset: usize,
    weapon: usize,
    health: usize,
    count: usize,
    defend: bool,
    assist: bool,
    ride: bool,
    keep: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            preset: 0,
            weapon: 1,
            health: 1,
            count: 2,
            defend: true,
            assist: true,
            ride: true,
            keep: true,
        }
    }
}
fn options() -> &'static Mutex<Options> {
    static O: OnceLock<Mutex<Options>> = OnceLock::new();
    O.get_or_init(|| {
        let mut o = crate::log::beside("bodyguards.json")
            .and_then(|p| crate::remember::read(p).ok())
            .and_then(|b| serde_json::from_slice::<Options>(&b).ok())
            .unwrap_or_default();
        o.preset = o.preset.min(PRESETS.len() - 1);
        o.weapon = o.weapon.min(4);
        o.health = o.health.min(3);
        o.count = o.count.clamp(1, 7);
        Mutex::new(o)
    })
}
fn emit(p: H, id: u64, args: &[u64]) {
    let mut a = p.to_vec();
    a.extend_from_slice(args);
    native(id, &a);
}
fn yes(id: u64, a: &[u64]) -> bool {
    native(id, a).is_some_and(|r| r[0] & 0xff != 0)
}
fn handle(id: u64, a: &[u64]) -> H {
    native(id, a).map_or([0, 0], |r| [r[0], r[1]])
}
fn exists(p: H) -> bool {
    p[0] != 0 && yes(DOES_ENTITY_EXIST, &p)
}
fn hp(p: H) -> i32 {
    native(GET_ENTITY_HEALTH, &p).map_or(0, |r| r[0] as i32)
}
fn down(p: H) -> bool {
    !exists(p)
        || yes(IS_ENTITY_DEAD, &p)
        || hp(p) <= 20
        || (hp(p) <= 100 && yes(IS_PED_RAGDOLL, &p))
}
fn pos(p: H) -> [f32; 3] {
    native(GET_ENTITY_COORDS, &[p[0], p[1], 0]).map_or([0.; 3], |r| st::to_v3(&r))
}
fn speed(p: H) -> f32 {
    native(GET_ENTITY_SPEED, &p).map_or(0., |r| f32::from_bits(r[0] as u32))
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
fn offset(m: H, o: [f32; 2]) -> [f32; 3] {
    native(
        GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
        &[m[0], m[1], f(o[0]), f(o[1]), f(0.)],
    )
    .map_or_else(|| pos(m), |r| st::to_v3(&r))
}
fn vehicle(p: H) -> H {
    handle(GET_VEHICLE_PED_IS_USING, &[p[0], p[1], 0])
}
fn side(p: H) -> u64 {
    native(GET_PED_RELATIONSHIP_GROUP_HASH, &p).map_or(0, |r| r[0])
}
fn cop(p: H) -> bool {
    let cop = crate::garage::joaat("COP") as u64;
    yes(0xCC532654BF7AE433, &p)
        || side(p) == cop
        || native(GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH, &p).is_some_and(|r| r[0] == cop)
}
fn in_group(p: H, group: H) -> bool {
    group[0] != 0 && yes(IS_PED_GROUP_MEMBER, &[p[0], p[1], group[0], group[1], 0])
}
fn fighting(p: H, t: H) -> bool {
    yes(IS_PED_IN_COMBAT, &[p[0], p[1], t[0], t[1]])
}
fn damaged(p: H, t: H) -> bool {
    yes(
        HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY,
        &[p[0], p[1], t[0], t[1], 1, 0],
    )
}
fn clear(p: H, immediate: bool) {
    emit(
        p,
        if immediate {
            CLEAR_PED_TASKS_IMMEDIATELY
        } else {
            CLEAR_PED_TASKS
        },
        &[0, 0],
    );
}
fn remove(mut p: H) {
    native(DELETE_PED, &[p.as_mut_ptr() as u64]);
}
fn ours(p: H, m: H, join: bool) {
    emit(p, _SET_PED_LAW_BEHAVIOUR, &[0]);
    let side = side(m);
    if side != 0 {
        emit(p, SET_PED_RELATIONSHIP_GROUP_HASH, &[side]);
        emit(p, SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH, &[side]);
        emit(
            p,
            SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP,
            &[0, side],
        );
    }
    let group = handle(GET_PED_GROUP_INDEX, &m);
    if join && group[0] != 0 {
        if !in_group(p, group) {
            emit(p, SET_PED_AS_GROUP_MEMBER, &group);
        }
        emit(
            p,
            SET_PED_CAN_TELEPORT_TO_GROUP_LEADER,
            &[group[0], group[1], 0],
        );
    }
}
fn stand(p: H) {
    emit(p, SET_PED_COMBAT_ABILITY, &[2]);
    emit(p, SET_PED_COMBAT_MOVEMENT, &[0]);
    emit(p, SET_PED_COMBAT_RANGE, &[3]);
    emit(p, SET_PED_TARGET_LOSS_RESPONSE, &[1]);
    for i in [7, 23, 38, 42, 43, 48, 50, 54, 61, 75, 115, 127, 113] {
        emit(p, 0xF86A1FE660886B8C, &[i, 1]);
    }
    for i in [
        8, 15, 16, 17, 19, 25, 64, 65, 76, 78, 80, 90, 96, 102, 122, 123, 124, 144, 145, 161, 13,
        22,
    ] {
        emit(p, 0xF86A1FE660886B8C, &[i, 0]);
    }
    for (i, v) in [
        (7, 0.),
        (8, 0.),
        (12, 0.),
        (30, 100.),
        (44, 0.),
        (48, -1.),
        (50, -1.),
        (55, 250.),
        (61, 100000.),
        (62, 100000.),
        (69, 0.),
    ] {
        emit(p, SET_COMBAT_FLOAT, &[i, f(v)]);
    }
}
fn harden(p: H) {
    emit(p, SET_BLOCKING_OF_NON_TEMPORARY_EVENTS, &[1]);
    emit(p, SET_PED_KEEP_TASK, &[1]);
    emit(p, SET_PED_ACCURACY, &[100]);
    emit(p, SET_PED_SHOOT_RATE, &[400]);
    emit(p, SET_RAGDOLL_BLOCKING_FLAGS, &[17]);
    emit(p, SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE, &[1]);
    stand(p);
}
fn brace(p: H, h: usize) {
    emit(p, SET_BLOCKING_OF_NON_TEMPORARY_EVENTS, &[1]);
    emit(p, SET_ENTITY_INVINCIBLE, &[u64::from(h == 3)]);
    emit(p, SET_ENTITY_CAN_BE_DAMAGED, &[u64::from(h != 3)]);
    emit(p, SET_PED_CAN_RAGDOLL, &[u64::from(h != 3)]);
    emit(
        p,
        SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT,
        &[u64::from(h != 3)],
    );
}
fn health(p: H, h: usize) {
    let n = match h {
        1 => 400,
        2 => 800,
        _ => 200,
    };
    emit(p, SET_ENTITY_MAX_HEALTH, &[n]);
    emit(p, SET_ENTITY_HEALTH, &[n, 0, 0, 0, 0]);
    brace(p, h);
}
fn init(p: H) {
    let o = *options().lock().unwrap();
    let m = handle(PLAYER_PED_ID, &[]);
    emit(p, SET_ENTITY_AS_MISSION_ENTITY, &[1, 1]);
    ours(p, m, true);
    harden(p);
    health(p, o.health);
    clear(p, true);
    if o.weapon < 4 {
        let names = [
            "LOADOUT_CHEAT_BASIC_WEAPONS",
            "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
            "LOADOUT_CHEAT_HEAVY_WEAPONS",
            "LOADOUT_CHEAT_STEALTH_WEAPONS",
        ];
        emit(
            p,
            _GIVE_WEAPON_COLLECTION_TO_PED,
            &[
                crate::garage::joaat(names[o.weapon]) as u64,
                crate::garage::joaat("loadout") as u64,
            ],
        );
    }
}
struct Guard {
    p: H,
    name: String,
    hp: i32,
    target: H,
    dead: f64,
    task: f64,
    seat: f64,
    exit: f64,
    ride: H,
    leash: f64,
    pace: i32,
    last_dist: f32,
    stuck: f64,
    turns: Vec<f64>,
    fighting_you: u8,
    firing_you: u8,
    regroup: bool,
    step: Option<([f32; 2], f64)>,
    step_at: f64,
}
impl Guard {
    fn new(p: H, name: String) -> Self {
        Self {
            p,
            name,
            hp: 200,
            target: [0, 0],
            dead: 0.,
            task: 0.,
            seat: 0.,
            exit: 0.,
            ride: [0, 0],
            leash: 0.,
            pace: 0,
            last_dist: 0.,
            stuck: 0.,
            turns: Vec::new(),
            fighting_you: 0,
            firing_you: 0,
            regroup: false,
            step: None,
            step_at: 0.,
        }
    }
}
struct Foe {
    p: H,
    seen: f64,
    ordered: bool,
}
#[derive(Default)]
struct State {
    guards: Vec<Guard>,
    foes: Vec<Foe>,
    hold: bool,
    next: f64,
    regroup: f64,
    register: f64,
    leader: H,
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}
fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() + 1.
}
static DOWN: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(false);
fn changed() {
    DIRTY.store(true, Ordering::Relaxed);
}
pub fn worker() {
    if DOWN.swap(false, Ordering::Relaxed) {
        crate::menu::notify(tr("Bodyguard down").into());
    }
    if !DIRTY.swap(false, Ordering::Relaxed) {
        return;
    }
    let list: Vec<_> = state().lock().unwrap().guards.iter().map(|g| g.p).collect();
    let o = *options().lock().unwrap();
    if let Some(p) = crate::log::beside("bodyguards.json") {
        if let Ok(b) = serde_json::to_vec_pretty(&o) {
            let _ = crate::remember::write(p, b);
        }
    }
    if let Some(p) = crate::log::beside("bodyguards_runtime.json") {
        let _ = std::fs::write(
            p,
            serde_json::to_vec(&(crate::swap::session(), list)).unwrap_or_default(),
        );
    }
    crate::feature_menu::refresh();
}
fn restore() {
    if !exists(handle(PLAYER_PED_ID, &[])) {
        return;
    }
    static ONCE: AtomicBool = AtomicBool::new(false);
    if ONCE.swap(true, Ordering::Relaxed) {
        return;
    }
    let list = crate::log::beside("bodyguards_runtime.json")
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<(String, Vec<H>)>(&b).ok())
        .filter(|(s, _)| *s == crate::swap::session())
        .map_or(Vec::new(), |(_, p)| p);
    let m = handle(PLAYER_PED_ID, &[]);
    let mut s = state().lock().unwrap();
    for p in list.into_iter().take(7) {
        if exists(p) && !down(p) && !cop(p) && p != m {
            let model = native(GET_ENTITY_MODEL, &p).map_or(0, |r| r[0]);
            let name = crate::people::catalog_details(model)
                .map_or_else(|| format!("{model:016X}"), |(_, n)| n.to_string());
            ours(p, m, true);
            harden(p);
            s.guards.push(Guard::new(p, name));
            crate::people::register_guard(p);
        }
    }
}
pub fn rows() -> Vec<(&'static str, String)> {
    let o = *options().lock().unwrap();
    let s = state().lock().unwrap();
    let mut r = vec![
        ("Guard Type", text(PRESETS[o.preset].0)),
        (
            "Weapons",
            text(["Basic", "Gunslinger", "Heavy", "Stealth", "Unarmed"][o.weapon]),
        ),
        (
            "Toughness",
            text(["Normal", "Tough (2x)", "Tank (4x)", "Invincible"][o.health]),
        ),
        ("Squad Size", o.count.to_string()),
        ("Spawn Squad", String::new()),
        ("Spawn One Guard", String::new()),
        ("Recruit Aimed Ped", String::new()),
        ("Attack Aimed Target", String::new()),
        ("Follow Me", String::new()),
        ("Hold Position", String::new()),
        ("Bring Guards To Me", String::new()),
        ("Dismiss All Guards", String::new()),
    ];
    for (k, v) in [
        ("Defend You", o.defend),
        ("Back Up Your Shots", o.assist),
        ("Ride With You", o.ride),
        ("Keep Up", o.keep),
    ] {
        r.push((k, text(if v { "On" } else { "Off" })));
    }
    r.push((
        "Orders",
        text(if s.hold {
            "Holding position"
        } else if !s.foes.is_empty() {
            "Fighting"
        } else {
            "Following"
        }),
    ));
    for gd in &s.guards {
        r.push((
            "Bodyguard",
            format!(
                "{} · {}",
                gd.name,
                if gd.dead > 0. {
                    tr("Down").to_string()
                } else {
                    format!("{} HP", gd.hp)
                }
            ),
        ));
    }
    r
}
pub(crate) fn owns(p: H) -> bool {
    state().lock().unwrap().guards.iter().any(|g| g.p == p)
}
fn aimed(g: Game) -> Option<H> {
    crate::inspector::aimed().or_else(|| {
        crate::inspector::select_aimed(g);
        crate::appearance::selected(g).map(|(_, h)| h)
    })
}
pub fn action(g: Game, i: usize, step: i32) -> String {
    if i < 4 || (12..16).contains(&i) {
        let o = {
            let mut o = options().lock().unwrap();
            match i {
                0 => o.preset = (o.preset as i32 + step).rem_euclid(PRESETS.len() as i32) as usize,
                1 => o.weapon = (o.weapon as i32 + step).rem_euclid(5) as usize,
                2 => o.health = (o.health as i32 + step).rem_euclid(4) as usize,
                3 => o.count = (o.count as i32 + step).clamp(1, 7) as usize,
                12 => o.defend = !o.defend,
                13 => o.assist = !o.assist,
                14 => o.ride = !o.ride,
                15 => o.keep = !o.keep,
                _ => {}
            }
            *o
        };
        if i == 2 {
            let ps = crate::people::guards();
            st::call(move || {
                for p in ps {
                    health(p, o.health);
                }
            });
        }
        changed();
        return tr("Applied").into();
    }
    match i {
        4 | 5 => {
            let n = if i == 5 {
                1
            } else {
                options().lock().unwrap().count
            };
            spawn(g, n)
        }
        6 => {
            let Some(p) = aimed(g) else {
                return tr("Aim at a ped first").into();
            };
            let ok = st::call(move || {
                exists(p)
                    && !down(p)
                    && yes(IS_PED_HUMAN, &p)
                    && !cop(p)
                    && p != handle(PLAYER_PED_ID, &[])
            })
            .unwrap_or(false);
            if !ok {
                return tr("Police cannot be bodyguards").into();
            }
            if state().lock().unwrap().guards.len() >= 7 {
                return tr("Bodyguard limit reached").into();
            }
            if crate::people::guards().contains(&p) {
                return tr("That's one of your bodyguards").into();
            }
            st::call(move || init(p));
            crate::people::register_guard(p);
            state()
                .lock()
                .unwrap()
                .guards
                .push(Guard::new(p, tr("Recruited Ped").into()));
            changed();
            tr("Bodyguard ready").into()
        }
        7 => {
            let Some(p) = aimed(g) else {
                return tr("Aim at a ped first").into();
            };
            if crate::people::guards().contains(&p) {
                return tr("That's one of your bodyguards").into();
            }
            st::call(move || {
                if p != handle(PLAYER_PED_ID, &[]) && !down(p) {
                    let mut s = state().lock().unwrap();
                    mark(&mut s.foes, p, now(), true, true);
                }
            });
            tr("Attack ordered").into()
        }
        8 | 9 | 10 => {
            st::call(move || {
                let m = handle(PLAYER_PED_ID, &[]);
                let mut s = state().lock().unwrap();
                s.hold = i == 9;
                s.foes.clear();
                for (j, gd) in s.guards.iter_mut().enumerate() {
                    gd.target = [0, 0];
                    gd.task = 0.;
                    gd.pace = 0;
                    if i == 9 {
                        clear(gd.p, false);
                        emit(gd.p, REMOVE_PED_FROM_GROUP, &[]);
                        emit(gd.p, TASK_STAND_STILL, &[u64::MAX]);
                    } else {
                        ours(gd.p, m, true);
                        if i == 10 && vehicle(gd.p)[0] == 0 {
                            place(gd.p, offset(m, SLOTS[j % 7]));
                        }
                        clear(gd.p, false);
                    }
                }
            });
            tr("Applied").into()
        }
        11 => {
            st::call(|| {
                let mut s = state().lock().unwrap();
                for gd in s.guards.drain(..) {
                    remove(gd.p);
                }
                s.foes.clear();
                crate::people::replace_guards(Vec::new());
            });
            changed();
            tr("Bodyguards dismissed").into()
        }
        _ => String::new(),
    }
}
pub fn spawn(g: Game, n: usize) -> String {
    let o = *options().lock().unwrap();
    let room = 7usize.saturating_sub(state().lock().unwrap().guards.len());
    if room == 0 {
        return tr("Bodyguard limit reached").into();
    }
    let mut made = 0;
    for _ in 0..n.min(room) {
        let idx = state().lock().unwrap().guards.len();
        let (model, name) = if o.preset == PRESETS.len() - 1 {
            crate::people::chosen_model()
        } else {
            let names = PRESETS[o.preset].1;
            let name = names[idx % names.len()];
            (
                crate::people::models()
                    .iter()
                    .find(|(_, n)| n == name)
                    .map_or(0, |(h, _)| *h),
                name.to_string(),
            )
        };
        let p =
            st::call(move || offset(handle(PLAYER_PED_ID, &[]), SLOTS[idx % 7])).unwrap_or([0.; 3]);
        if let Some((p, _)) = crate::people::create(&g, model, p, 0., |_, _| {}) {
            if st::call(move || cop(p)).unwrap_or(true) {
                st::call(move || remove(p));
                continue;
            }
            st::call(move || init(p));
            crate::people::register_guard(p);
            state().lock().unwrap().guards.push(Guard::new(p, name));
            made += 1;
        }
    }
    changed();
    format!("{}: {made}", tr("Bodyguards ready"))
}
fn mark(foes: &mut Vec<Foe>, p: H, t: f64, ordered: bool, refresh: bool) {
    if let Some(f) = foes.iter_mut().find(|f| f.p == p) {
        f.ordered |= ordered;
        if refresh {
            f.seen = t;
        }
    } else {
        foes.push(Foe {
            p,
            seen: t,
            ordered,
        });
    }
}
fn follow(p: H, m: H, off: [f32; 2], pace: i32) {
    emit(
        p,
        TASK_FOLLOW_TO_OFFSET_OF_ENTITY,
        &[
            m[0],
            m[1],
            f(off[0]),
            f(off[1]),
            f(0.),
            f(pace as f32),
            u32::MAX as u64,
            f(0.75),
            1,
            0,
            0,
            0,
            0,
        ],
    );
}
fn place(p: H, at: [f32; 3]) {
    emit(
        p,
        SET_ENTITY_COORDS,
        &[f(at[0]), f(at[1]), f(at[2]), 0, 0, 0, 0],
    );
}
fn fight(g: &mut Guard, t: H, time: f64) {
    emit(g.p, TASK_COMBAT_PED, &[t[0], t[1], 0, 0, 0, 0]);
    stand(g.p);
    g.target = t;
    g.task = time;
    g.pace = 0;
}
fn seat(p: H, v: H) -> bool {
    for s in 0..8 {
        if yes(IS_VEHICLE_SEAT_FREE, &[v[0], v[1], s]) {
            emit(p, SET_PED_INTO_VEHICLE, &[v[0], v[1], s]);
            return handle(GET_PED_IN_VEHICLE_SEAT, &[v[0], v[1], s]) == p;
        }
    }
    false
}
fn in_line(a: [f32; 3], b: [f32; 3], p: [f32; 3]) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = d[0] * d[0] + d[1] * d[1];
    if len < 1. {
        return false;
    }
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len;
    t > 0.
        && t < 1.
        && (a[0] + d[0] * t - p[0]).hypot(a[1] + d[1] * t - p[1]) < 0.9
        && (a[2] + d[2] * t - p[2]).abs() < 2.
}
pub fn tick(g: &Game) {
    restore();
    let time = now();
    let o = *options().lock().unwrap();
    let Ok(mut s) = state().try_lock() else {
        return;
    };
    if time < s.next || s.guards.is_empty() {
        return;
    }
    s.next = time + 0.25;
    let m = handle(PLAYER_PED_ID, &[]);
    if !exists(m) {
        return;
    }
    let here = pos(m);
    let group = handle(GET_PED_GROUP_INDEX, &m);
    let sv = vehicle(m);
    let grounded = !yes(IS_ENTITY_IN_AIR, &m) && !yes(IS_PED_FALLING, &m);
    let mut removed = false;
    s.guards.retain_mut(|gd| {
        if !exists(gd.p) {
            removed = true;
            return false;
        }
        gd.hp = hp(gd.p);
        if gd.dead == 0. && (yes(IS_ENTITY_DEAD, &gd.p) || gd.hp <= 20) {
            gd.dead = time;
            changed();
            DOWN.store(true, Ordering::Relaxed);
        }
        if gd.dead > 0. && time - gd.dead > 10. {
            remove(gd.p);
            removed = true;
            return false;
        }
        true
    });
    let ps: Vec<H> = s
        .guards
        .iter()
        .filter(|g| g.dead == 0.)
        .map(|g| g.p)
        .collect();
    let mut hurt = vec![m];
    hurt.extend(ps.iter().copied());
    hurt.retain(|p| yes(HAS_ENTITY_BEEN_DAMAGED_BY_ANY_PED, p));
    let hurt_you: Vec<H> = ps
        .iter()
        .copied()
        .filter(|p| hurt.contains(&m) && damaged(m, *p))
        .collect();
    if o.assist && yes(IS_PED_SHOOTING, &m) {
        if let Some(p) = crate::inspector::aimed() {
            if p != m && !ps.contains(&p) && !down(p) && !in_group(p, group) {
                mark(&mut s.foes, p, time, false, true);
            }
        }
    }
    if o.defend {
        for (_, p) in crate::people::nearby_handles(g, here, 70., 64) {
            if p == m || ps.contains(&p) || down(p) {
                continue;
            }
            let attacks = fighting(p, m) || hurt.iter().any(|h| damaged(*h, p));
            let shooting = yes(IS_PED_SHOOTING, &p);
            if attacks && !in_group(p, group) {
                mark(&mut s.foes, p, time, false, true);
            } else if (shooting || ps.iter().any(|h| fighting(p, *h)))
                && side(p) != side(m)
                && !in_group(p, group)
            {
                mark(&mut s.foes, p, time, false, shooting);
            }
        }
    }
    for p in hurt {
        emit(p, CLEAR_ENTITY_LAST_DAMAGE_ENTITY, &[]);
    }
    s.foes.retain(|f| {
        !down(f.p)
            && !ps.contains(&f.p)
            && (f.ordered || (time - f.seen <= 8. && dist(pos(f.p), here) <= 105.))
    });
    s.foes.sort_by(|a, b| {
        b.ordered
            .cmp(&a.ordered)
            .then_with(|| dist(pos(a.p), here).total_cmp(&dist(pos(b.p), here)))
    });
    let foes: Vec<H> = s.foes.iter().map(|f| f.p).collect();
    let ordered = s.foes.iter().find(|f| f.ordered).map(|f| f.p);
    let hold = s.hold;
    let rejoin = s.leader != m || time >= s.regroup;
    let tell = time >= s.register;
    if rejoin {
        s.leader = m;
        s.regroup = time + 2.;
    }
    if tell {
        s.register = time + 2.;
    }
    let mut taken = Vec::new();
    for (i, gd) in s.guards.iter_mut().enumerate() {
        if gd.dead > 0. {
            continue;
        }
        let p = gd.p;
        let at = pos(p);
        let gv = vehicle(p);
        let d = dist(at, here);
        let slot = SLOTS[i % 7];
        brace(p, o.health);
        if rejoin {
            ours(p, m, !hold && foes.is_empty());
            if foes.is_empty() {
                harden(p);
            }
        }
        if !foes.contains(&gd.target) {
            gd.target = [0, 0];
        }
        let fy = fighting(p, m);
        gd.fighting_you = if fy {
            gd.fighting_you.saturating_add(1)
        } else {
            0
        };
        let firing = yes(IS_PED_SHOOTING, &p);
        let after = firing && handle(GET_CURRENT_TARGET_FOR_PED, &p) == m;
        let facing = firing
            && d < 60.
            && yes(IS_PED_FACING_PED, &[p[0], p[1], m[0], m[1], f(15.)])
            && !foes
                .iter()
                .any(|t| yes(IS_PED_FACING_PED, &[p[0], p[1], t[0], t[1], f(30.)]));
        gd.firing_you = if facing {
            gd.firing_you.saturating_add(1)
        } else {
            0
        };
        let hurt = hurt_you.contains(&p);
        if after
            || gd.firing_you >= 2
            || if gd.target[0] != 0 {
                hurt && fy
            } else {
                gd.fighting_you >= 2 || hurt
            }
        {
            gd.turns.retain(|t| time - *t <= 30.);
            gd.turns.push(time);
            if gd.turns.len() >= 3 {
                remove(p);
                removed = true;
                continue;
            }
            clear(p, gv[0] == 0);
            emit(p, _REMOVE_TARGET, &m);
            ours(p, m, !hold);
            emit(p, CLEAR_ENTITY_LAST_DAMAGE_ENTITY, &[]);
            harden(p);
            gd.target = [0, 0];
            gd.task = 0.;
            gd.pace = 0;
            gd.regroup = false;
            gd.step = None;
            gd.fighting_you = 0;
            gd.firing_you = 0;
        }
        if o.ride && !hold && sv[0] != 0 {
            if gv == sv {
                gd.seat = 0.;
                gd.ride = sv;
            } else if gv[0] == 0 {
                if gd.seat == 0. {
                    gd.seat = time
                }
                if time - gd.seat > 2.5 && d < 60. && seat(p, sv) {
                    gd.ride = sv;
                    gd.seat = 0.;
                }
            }
        } else {
            gd.seat = 0.;
        }
        if sv[0] == 0 && gv[0] != 0 && gv == gd.ride {
            if gd.exit == 0. {
                gd.exit = time;
                emit(p, TASK_LEAVE_ANY_VEHICLE, &[0, 0]);
            } else if time - gd.exit > 4. && grounded {
                place(p, offset(m, slot));
                gd.exit = 0.;
                gd.ride = [0, 0];
            }
        } else if gv[0] == 0 {
            gd.exit = 0.;
            if sv[0] == 0 {
                gd.ride = [0, 0];
            }
        }
        if tell {
            for t in &foes {
                emit(p, REGISTER_TARGET, &[t[0], t[1], 1]);
            }
        }
        let on_foot = !foes.is_empty() && !hold && sv[0] == 0 && gv[0] == 0;
        let from = dist(at, offset(m, slot));
        if !foes.is_empty() {
            emit(p, REMOVE_PED_FROM_GROUP, &[]);
            emit(p, REMOVE_PED_DEFENSIVE_AREA, &[0]);
        }
        if on_foot && !gd.regroup && from > 7. && time - gd.task > 1.5 {
            follow(p, m, slot, 3);
            gd.regroup = true;
            gd.step = None;
            gd.task = time;
        } else if gd.regroup && (!on_foot || from < 1.5 || (from < 3. && speed(m) <= 1.5)) {
            gd.regroup = false;
            gd.target = [0, 0];
            gd.task = 0.;
        }
        if gd
            .step
            .is_some_and(|(off, end)| !on_foot || time >= end || dist(at, offset(m, off)) < 0.8)
        {
            gd.step = None;
            gd.target = [0, 0];
            gd.task = 0.;
        } else if on_foot
            && gd.target[0] != 0
            && !gd.regroup
            && gd.step.is_none()
            && time - gd.step_at > 2.5
        {
            let to = pos(gd.target);
            if hurt || in_line(at, to, here) {
                let dx = to[0] - at[0];
                let dy = to[1] - at[1];
                let len = dx.hypot(dy);
                if len > 0.5 {
                    let mut nx = -dy / len;
                    let mut ny = dx / len;
                    if (here[0] - at[0]) * nx + (here[1] - at[1]) * ny > 0. {
                        nx = -nx;
                        ny = -ny;
                    }
                    let wx = at[0] + nx * 2.2 - here[0];
                    let wy = at[1] + ny * 2.2 - here[1];
                    let right = offset(m, [1., 0.]);
                    let front = offset(m, [0., 1.]);
                    let off = [
                        wx * (right[0] - here[0]) + wy * (right[1] - here[1]),
                        wx * (front[0] - here[0]) + wy * (front[1] - here[1]),
                    ];
                    follow(p, m, off, 3);
                    gd.step = Some((off, time + 2.));
                    gd.step_at = time;
                    gd.task = time;
                }
            }
        }
        let riding = sv[0] != 0 && gv == sv && speed(sv) > 3.;
        if !riding && !foes.is_empty() && !gd.regroup && gd.step.is_none() {
            let best = ordered
                .or_else(|| {
                    foes.iter()
                        .copied()
                        .find(|p| *p == gd.target && !taken.contains(p))
                })
                .or_else(|| foes.iter().copied().find(|p| !taken.contains(p)));
            if let Some(t) = best {
                taken.push(t);
                if gd.target != t || (time - gd.task >= 6. && !firing && !fighting(p, t)) {
                    fight(gd, t, time);
                }
            }
        }
        if foes.is_empty() {
            gd.regroup = false;
            gd.step = None;
            if !hold && gv[0] == 0 {
                if o.keep && grounded && d > 30. && time - gd.leash > 4. {
                    place(p, offset(m, slot));
                    gd.leash = time;
                    gd.pace = 0;
                    gd.task = 0.;
                }
                let pace = if speed(m) < 2.2 {
                    1
                } else if speed(m) < 5. {
                    2
                } else {
                    3
                };
                let pace = if d > 7. { (pace + 1).min(3) } else { pace };
                let gs = speed(p);
                if d > 6. && gs < 0.3 {
                    if gd.stuck == 0. {
                        gd.stuck = time
                    }
                } else {
                    gd.stuck = 0.
                }
                let cooled = time - gd.task > 1.;
                let bolting = d > gd.last_dist + 2.;
                if gd.pace == 0
                    || cooled && ((d > 4.5 && gs < 0.4) || bolting || gd.pace != pace)
                    || gd.stuck != 0. && time - gd.stuck > 1.5
                {
                    if bolting {
                        clear(p, true);
                    }
                    follow(p, m, slot, pace);
                    gd.pace = pace;
                    gd.task = time;
                    gd.stuck = 0.;
                }
            }
        }
        gd.last_dist = d;
    }
    if removed {
        s.guards.retain(|g| exists(g.p));
        crate::people::replace_guards(s.guards.iter().map(|g| g.p).collect());
        changed();
    }
}
