//! Kerosene's named weapon inventory transactions, executed by zlarp's script scheduler.
use crate::{
    locate::Game,
    scriptthread::{self as st, PLAYER_PED_ID, native},
};
use larp_core::i18n;
use std::{
    collections::HashSet,
    fs,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

const GET_CURRENT_PED_WEAPON: u64 = 0x465F_E2AB_C578_1BB4;
const IS_PED_SHOOTING: u64 = 0x32F8_0E5E_CB9E_97D7;
const GET_GAMEPLAY_CAM_COORD: u64 = 0xF467_A691_A6AC_DFDF;
const GET_GAMEPLAY_CAM_ROT: u64 = 0xA7D6_A859_FDAD_2D4A;
const START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE: u64 = 0x5CE1_AA79_C886_F927;
const GET_SHAPE_TEST_RESULT: u64 = 0xAEF7_04E2_1217_5383;
const ADD_EXPLOSION: u64 = 0x6256_DACF_8290_A709;
const START_SCRIPT_FIRE: u64 = 0xFBAF_C777_947C_9E81;
const SET_ENTITY_COORDS: u64 = 0xF9F5_FD94_F97B_C258;
const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1_A791_23E6_3D77;
const DELETE_ENTITY: u64 = 0x42E6_5B68_B32C_7387;
const APPLY_FORCE_TO_ENTITY: u64 = 0xCCC0_F63B_0EA1_70A2;
const SET_ENTITY_HEALTH: u64 = 0x7420_54EA_53D8_9812;
const REMOVE_ALL_PED_AMMO: u64 = 0x1434_4DEB_E47C_3F21;
const SET_PED_INFINITE_AMMO_CLIP: u64 = 0x4943_58BE_0455_E1F9;

/// Kerosene-compatible weapon switches. They are kept in atomics so the
/// elected script thread can apply them every frame without UI or worker
/// threads blocking on native calls.
pub static INFINITE_AMMO: AtomicBool = AtomicBool::new(false);
pub static NO_RELOAD: AtomicBool = AtomicBool::new(false);
pub static ONE_HIT: AtomicBool = AtomicBool::new(false);
pub static IMPACT: AtomicUsize = AtomicUsize::new(0);
pub static EXPLOSION_TYPE: AtomicUsize = AtomicUsize::new(0);
pub static EXPLOSION_SIZE_TENTHS: AtomicUsize = AtomicUsize::new(10);
pub static EXPLOSION_SOUND: AtomicBool = AtomicBool::new(true);
static NEXT_AMMO_TICK: AtomicUsize = AtomicUsize::new(0);
static NEXT_IMPACT_TICK: AtomicUsize = AtomicUsize::new(0);
static TICK_EPOCH: OnceLock<std::time::Instant> = OnceLock::new();

const IMPACT_NAMES: [&str; 6] = [
    "Off",
    "Explosive",
    "Incendiary",
    "Teleport Gun",
    "Delete Gun",
    "Force Gun",
];

pub const GROUPS: [&str; 12] = [
    "Pistols",
    "Revolvers",
    "SMGs",
    "Assault Rifles",
    "Rifles",
    "Machine Guns",
    "Shotguns",
    "Sniper Rifles",
    "Heavy & Launchers",
    "Throwables",
    "Melee",
    "Tools & Other",
];
const GROUP_HASHES: [&str; 11] = [
    "GROUP_PISTOL",
    "GROUP_REVOLVER",
    "GROUP_SMG",
    "GROUP_RIFLE",
    "GROUP_REPEATER",
    "GROUP_MG",
    "GROUP_SHOTGUN",
    "GROUP_SNIPER",
    "GROUP_HEAVY",
    "GROUP_THROWN",
    "GROUP_MELEE",
];
#[derive(Clone)]
pub struct Weapon {
    pub hash: u32,
    pub name: &'static str,
    pub group: usize,
}

/// A named set of weapons, matching Kerosene's loadouts.txt contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub name: String,
    pub weapons: Vec<u32>,
}

const PRESET_LOADOUTS: &[(&str, &[u32])] = &[
    (
        "Assault",
        &[
            0x5DD5E66D, 0x298D4E30, 0x5875B5DC, 0xA96D4140, 0x4969611C, 0xC24E18BF,
        ],
    ),
    (
        "Close Quarters",
        &[0x2E40179C, 0x9B877501, 0x5875B5DC, 0xED6E6008, 0x517AB3F0],
    ),
    (
        "Marksman",
        &[
            0xF6F083A9, 0xACBF3E81, 0x5875B5DC, 0xA96D4140, 0x6B992EEE, 0x82ACE2D4,
        ],
    ),
    (
        "Heavy",
        &[
            0xD1882243, 0x1FEF3CBD, 0x5875B5DC, 0x40C2BFB8, 0x027DF103, 0x25EAE03C,
        ],
    ),
];

static LOADOUT_APPLYING: AtomicBool = AtomicBool::new(false);
static LOADOUT_NEXT: AtomicUsize = AtomicUsize::new(0);
static LAST_LOADOUT_RESULT: Mutex<Option<String>> = Mutex::new(None);

pub fn presets() -> Vec<Loadout> {
    PRESET_LOADOUTS
        .iter()
        .map(|(name, weapons)| Loadout {
            name: (*name).to_owned(),
            weapons: weapons.to_vec(),
        })
        .collect()
}

fn parse_loadouts(text: &str) -> Vec<Loadout> {
    let mut result = Vec::new();
    for line in text.lines().take(32) {
        let Some((name, list)) = line.split_once('|') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 {
            continue;
        }
        let mut weapons = Vec::new();
        let mut valid = true;
        for raw in list.split(',').take(9) {
            let raw = raw.trim().trim_start_matches("0x");
            let Ok(hash) = u32::from_str_radix(raw, 16) else {
                valid = false;
                break;
            };
            if hash == 0 || weapons.contains(&hash) {
                valid = false;
                break;
            }
            weapons.push(hash);
        }
        if valid && !weapons.is_empty() && weapons.len() <= 8 {
            result.push(Loadout {
                name: name.to_owned(),
                weapons,
            });
        }
    }
    result
}

fn serialize_loadouts(loadouts: &[Loadout]) -> String {
    loadouts
        .iter()
        .filter(|l| {
            !l.name.is_empty()
                && l.name.chars().count() <= 64
                && !l.weapons.is_empty()
                && l.weapons.len() <= 8
        })
        .map(|l| {
            let hashes = l
                .weapons
                .iter()
                .map(|h| format!("{h:08X}"))
                .collect::<Vec<_>>()
                .join(",");
            format!("{}|{hashes}", l.name.replace(['|', '\r', '\n'], "_"))
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

pub fn saved_loadouts() -> Vec<Loadout> {
    crate::log::beside("loadouts.txt")
        .and_then(|p| fs::read_to_string(p).ok())
        .map_or_else(Vec::new, |s| parse_loadouts(&s))
}

pub fn save_loadouts(loadouts: &[Loadout]) -> bool {
    let Some(path) = crate::log::beside("loadouts.txt") else {
        return false;
    };
    let temp = path.with_extension("txt.tmp");
    if fs::write(&temp, serialize_loadouts(loadouts)).is_err() {
        return false;
    }
    if fs::rename(&temp, &path).is_ok() {
        return true;
    }
    // Windows does not replace an existing destination during rename. Keep
    // the temp file on the same volume, then retry after removing the old
    // file so an existing configuration does not make saving fail outright.
    let _ = fs::remove_file(&path);
    fs::rename(&temp, path).is_ok()
}

pub fn available_loadouts() -> Vec<Loadout> {
    let mut all = presets();
    for saved in saved_loadouts() {
        if all.len() >= 32 {
            break;
        }
        if !all.iter().any(|l| l.name.eq_ignore_ascii_case(&saved.name)) {
            all.push(saved);
        }
    }
    all
}

pub fn display_loadout_name(name: &str) -> String {
    match name {
        "Assault" => i18n::text("trainer.weapon.loadout_assault").into(),
        "Close Quarters" => i18n::text("trainer.weapon.loadout_close_quarters").into(),
        "Marksman" => i18n::text("trainer.weapon.loadout_marksman").into(),
        "Heavy" => i18n::text("trainer.weapon.loadout_heavy").into(),
        _ => name.to_owned(),
    }
}

/// Loadouts use the same body places as the game: two long guns, two handguns,
/// one melee weapon and one throwable. No inventory-capacity patch is applied.
pub const CARRY_CAPS: [usize; 5] = [2, 2, 1, 1, 0];
static CLASSES: Mutex<Vec<(u32, usize, i32)>> = Mutex::new(Vec::new());

pub fn prepare_loadouts(g: &Game) -> bool {
    if !validate() {
        return false;
    }
    if !CLASSES.lock().unwrap().is_empty() {
        return true;
    }
    let base = g.base;
    let rows = validated();
    let result = st::call(move || {
        let signature = [
            0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x28, 0x85,
            0xc9, 0x0f,
        ];
        let lookup = (crate::mem::read_bytes(base + 0x81790, signature.len()).as_deref()
            == Some(&signature))
        .then(|| unsafe {
            std::mem::transmute::<usize, unsafe extern "system" fn(u32) -> u64>(
                (base + 0x81790) as usize,
            )
        });
        rows.into_iter()
            .map(|w| {
                let class = lookup
                    .and_then(|f| {
                        let def = unsafe { f(w.hash) };
                        let a = crate::mem::read::<u64>(def.checked_add(0x28)?)?;
                        let b = crate::mem::read::<u64>(a.checked_add(0x10)?)?;
                        crate::mem::read::<i32>(b.checked_add(0x30)?)
                    })
                    .unwrap_or(-1);
                let kind = match (w.group, class) {
                    (10, _) => 2,
                    (9, _) => 3,
                    (_, 3) => 0,
                    (_, 2) => 1,
                    (_, 1) => 2,
                    (0 | 1, _) => 1,
                    (11, _) => 4,
                    _ => 0,
                };
                (w.hash, kind, class)
            })
            .collect::<Vec<_>>()
    });
    if let Some(rows) = result {
        *CLASSES.lock().unwrap() = rows;
        true
    } else {
        false
    }
}
pub fn carry_kind(hash: u32) -> usize {
    CLASSES
        .lock()
        .unwrap()
        .iter()
        .find(|r| r.0 == hash)
        .map_or(4, |r| r.1)
}
fn carry_class(hash: u32) -> i32 {
    CLASSES
        .lock()
        .unwrap()
        .iter()
        .find(|r| r.0 == hash)
        .map_or(-1, |r| r.2)
}
pub fn plan_loadout(hashes: &[u32]) -> [Vec<u32>; 5] {
    let mut want: [Vec<u32>; 5] = Default::default();
    for &h in hashes {
        let kind = carry_kind(h);
        if want[kind].len() < CARRY_CAPS[kind] && !want[kind].contains(&h) {
            want[kind].push(h);
        }
    }
    want
}
fn body_weapons(p: [u64; 2]) -> Vec<u32> {
    all()
        .iter()
        .filter(|w| carried(p, w.hash) == Some(true))
        .map(|w| w.hash)
        .collect()
}
/// Called on the script thread before changing the player's body.
pub(crate) fn carried_by(p: [u64; 2]) -> Vec<u32> { body_weapons(p) }
pub(crate) fn carry_to(g: &Game,p:[u64;2],hash:u32)->bool { carry_one(g,p,hash,true) }
pub fn current_loadout(g: &Game, name: String) -> Option<Loadout> {
    if !prepare_loadouts(g) {
        return None;
    }
    let hashes = st::call(|| native(PLAYER_PED_ID, &[]).map(|r| body_weapons([r[0], r[1]])))??;
    Some(Loadout {
        name,
        weapons: plan_loadout(&hashes).into_iter().flatten().collect(),
    })
}
fn body(p: [u64; 2]) -> Vec<u32> {
    st::call(move || body_weapons(p)).unwrap_or_default()
}
fn wait_carried(p: [u64; 2], hash: u32) -> bool {
    for _ in 0..30 {
        if st::call(move || carried(p, hash)).flatten() == Some(true) {
            return true;
        }
        if !crate::nap(Duration::from_millis(16)) {
            return false;
        }
    }
    st::call(move || carried(p, hash)).flatten() == Some(true)
}
fn carry_one(g: &Game, p: [u64; 2], hash: u32, replace: bool) -> bool {
    if st::call(move || carried(p, hash)).flatten() == Some(true) {
        return true;
    }
    for fit in [0, 0x00000002_00000001]
        .into_iter()
        .take(if replace { 2 } else { 1 })
    {
        if crate::scriptspawn::run_task(
            g,
            task_available,
            crate::scriptspawn::VEHICLE_TASK,
            0xF6B90B9A3B4F8493,
            move |token| give_cells(p, hash, fit, token),
        )
        .is_some()
            && wait_carried(p, hash)
        {
            return true;
        }
    }
    false
}
fn clear_kind(g: &Game, p: [u64; 2], kind: usize) -> bool {
    for _ in 0..6 {
        let before = body(p);
        let mine: Vec<_> = before
            .iter()
            .copied()
            .filter(|h| carry_kind(*h) == kind)
            .collect();
        if mine.is_empty() {
            return true;
        }
        let class = mine
            .iter()
            .map(|h| carry_class(*h))
            .find(|c| (1..=3).contains(c));
        let Some(class) = class else {
            return false;
        };
        if st::call(move || native(0xEA2BB98924C11E6C, &[p[0], p[1], class as u64]))
            .flatten()
            .is_none()
        {
            return false;
        }
        let mut after = before.clone();
        for _ in 0..45 {
            if !crate::nap(Duration::from_millis(16)) {
                return false;
            }
            after = body(p);
            if before.iter().any(|h| !after.contains(h)) {
                break;
            }
        }
        let collateral: Vec<_> = before
            .into_iter()
            .filter(|h| !after.contains(h) && carry_kind(*h) != kind)
            .collect();
        if !collateral.is_empty() {
            for h in collateral {
                carry_one(g, p, h, false);
            }
            return false;
        }
    }
    !body(p).iter().any(|h| carry_kind(*h) == kind)
}
/// Called by the menu's worker. It stays busy until every inventory transaction
/// has completed; only the elected script thread invokes the game's natives.
pub fn apply_loadout(g: &Game, loadout: &Loadout) -> String {
    apply_loadout_keep(g, loadout, false)
}
pub fn apply_loadout_keep(g: &Game, loadout: &Loadout, keep_rest: bool) -> String {
    if LOADOUT_APPLYING.swap(true, Ordering::AcqRel) {
        return i18n::text("trainer.weapon.loadout_busy").into();
    }
    struct Applying;
    impl Drop for Applying {
        fn drop(&mut self) {
            LOADOUT_APPLYING.store(false, Ordering::Release);
        }
    }
    let _applying = Applying;
    if !prepare_loadouts(g) {
        return i18n::text("trainer.catalog.unavailable").into();
    }
    let Some(Some(p)) = st::call(|| {
        native(PLAYER_PED_ID, &[])
            .map(|r| [r[0], r[1]])
            .filter(|p| p[0] != 0)
    }) else {
        return i18n::text("trainer.weapon.no_player").into();
    };
    let want = plan_loadout(&loadout.weapons);
    if want.iter().all(Vec::is_empty) {
        return i18n::text("trainer.weapon.loadout_empty").into();
    }
    let mut failed = Vec::new();
    let mut applied = 0;
    for kind in 0..4 {
        if want[kind].is_empty() {
            continue;
        }
        let have: Vec<_> = body(p)
            .into_iter()
            .filter(|h| carry_kind(*h) == kind)
            .collect();
        let mut fin = want[kind].clone();
        if keep_rest {
            for h in &have {
                if fin.len() < CARRY_CAPS[kind] && !fin.contains(h) {
                    fin.push(*h);
                }
            }
        }
        if kind != 3 && have.iter().any(|h| !fin.contains(h)) {
            clear_kind(g, p, kind);
        }
        for hash in fin {
            if carry_one(g, p, hash, true) {
                applied += 1;
                st::call(move || refill_current(p, hash));
            } else {
                failed.push(weapon_name(hash));
            }
        }
    }
    if let Some(&hash) = want[0].first().or_else(|| want[1].first()) {
        st::call(move || {
            if carried(p, hash) == Some(true) {
                native(
                    0xAB6883F352096D4D,
                    &[p[0], p[1], u64::from(hash), 1, 0, 0, 0, 0],
                );
            }
        });
    }
    let mut result = i18n::format(
        "trainer.weapon.loadout_applied",
        &[&display_loadout_name(&loadout.name), &applied],
    );
    if !failed.is_empty() {
        result.push_str(&i18n::format(
            "trainer.weapon.loadout_partial",
            &[&failed.join(", ")],
        ));
    }
    let planned: usize = want.iter().map(Vec::len).sum();
    let requested = loadout
        .weapons
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .len();
    if requested > planned {
        result.push_str(&i18n::format(
            "trainer.weapon.loadout_skipped",
            &[&(requested - planned)],
        ));
    }
    result
}
pub fn weapon_name(hash: u32) -> String {
    all()
        .iter()
        .find(|w| w.hash == hash)
        .map_or_else(|| format!("{hash:08X}"), label)
}

pub fn cycle_and_apply(g: &Game) -> String {
    if let Some(result) = LAST_LOADOUT_RESULT.lock().unwrap().take() {
        return result;
    }
    let loadouts = available_loadouts();
    if loadouts.is_empty() {
        return i18n::text("trainer.weapon.loadout_empty").into();
    }
    let index = LOADOUT_NEXT.fetch_add(1, Ordering::Relaxed) % loadouts.len();
    apply_loadout(g, &loadouts[index])
}

pub fn save_current_loadout() -> String {
    let Some(Some(ped)) = st::call(|| {
        native(PLAYER_PED_ID, &[])
            .map(|r| [r[0], r[1]])
            .filter(|p| p[0] != 0)
    }) else {
        return i18n::text("trainer.weapon.no_player").into();
    };
    let Some(Some(weapons)) = st::call(move || {
        Some(
            all()
                .iter()
                .filter(|w| carried(ped, w.hash) == Some(true))
                .map(|w| w.hash)
                .collect::<Vec<_>>(),
        )
    }) else {
        return i18n::text("trainer.weapon.loadout_read_failed").into();
    };
    if weapons.is_empty() {
        return i18n::text("trainer.weapon.loadout_no_weapons").into();
    }
    let mut saved = saved_loadouts();
    let name = format!("Loadout {}", saved.len() + 1);
    saved.retain(|l| !l.name.eq_ignore_ascii_case(&name));
    saved.push(Loadout {
        name: name.clone(),
        weapons,
    });
    if saved.len() > 32 {
        saved.remove(0);
    }
    if save_loadouts(&saved) {
        i18n::format("trainer.weapon.loadout_saved", &[&name])
    } else {
        i18n::text("trainer.weapon.loadout_save_failed").into()
    }
}

pub fn loadout_status() -> String {
    let saved = saved_loadouts().len();
    i18n::format("trainer.weapon.loadout_count", &[&saved])
}

pub fn refill_all() -> String {
    let Some(Some(ped)) = st::call(|| native(PLAYER_PED_ID, &[]).map(|r| [r[0], r[1]])) else {
        return i18n::text("trainer.weapon.no_player").into();
    };
    let count =
        st::call(move || all().iter().filter(|w| refill_current(ped, w.hash)).count()).unwrap_or(0);
    i18n::format("trainer.weapon.ammo_refilled", &[&count])
}

pub fn remove_all_ammo() -> String {
    let ok = st::call(|| {
        native(PLAYER_PED_ID, &[])
            .map(|r| native(REMOVE_ALL_PED_AMMO, &[r[0], r[1]]).is_some())
            .unwrap_or(false)
    })
    .unwrap_or(false);
    i18n::text(if ok {
        "trainer.weapon.ammo_removed"
    } else {
        "trainer.weapon.no_player"
    })
    .into()
}

pub fn toggle_infinite_ammo() -> bool {
    INFINITE_AMMO.fetch_xor(true, Ordering::Relaxed);
    INFINITE_AMMO.load(Ordering::Relaxed)
}

pub fn toggle_no_reload() -> bool {
    NO_RELOAD.fetch_xor(true, Ordering::Relaxed);
    let on = NO_RELOAD.load(Ordering::Relaxed);
    if !on {
        let _ = st::call(|| {
            if let Some(p) = native(PLAYER_PED_ID, &[]).map(|r| [r[0], r[1]]) {
                native(SET_PED_INFINITE_AMMO_CLIP, &[p[0], p[1], 0]);
            }
        });
    }
    on
}

pub fn toggle_one_hit() -> bool {
    ONE_HIT.fetch_xor(true, Ordering::Relaxed);
    ONE_HIT.load(Ordering::Relaxed)
}

pub fn step_impact(forward: bool) -> String {
    let old = IMPACT.load(Ordering::Relaxed) % IMPACT_NAMES.len();
    let next = (old + if forward { 1 } else { IMPACT_NAMES.len() - 1 }) % IMPACT_NAMES.len();
    IMPACT.store(next, Ordering::Relaxed);
    i18n::format(
        "trainer.weapon.impact_mode",
        &[&i18n::text(&format!("trainer.weapon.impact.{next}"))],
    )
}

pub fn step_explosion_size(forward: bool) -> String {
    let old = EXPLOSION_SIZE_TENTHS.load(Ordering::Relaxed).clamp(1, 100);
    let next = if forward {
        (old + 1).min(100)
    } else {
        old.saturating_sub(1).max(1)
    };
    EXPLOSION_SIZE_TENTHS.store(next, Ordering::Relaxed);
    i18n::format(
        "trainer.weapon.explosion_size",
        &[&format!("{:.1}x", next as f32 / 10.0)],
    )
}

pub fn step_explosion_type(forward: bool) -> String {
    let old = EXPLOSION_TYPE.load(Ordering::Relaxed).min(80);
    let next = if forward {
        (old + 1).min(80)
    } else {
        old.saturating_sub(1)
    };
    EXPLOSION_TYPE.store(next, Ordering::Relaxed);
    format!("{}: {next}", crate::lang::tr("Explosion Type"))
}

pub fn toggle_explosion_sound() -> String {
    let enabled = !EXPLOSION_SOUND.fetch_xor(true, Ordering::Relaxed);
    format!(
        "{}: {}",
        crate::lang::tr("Explosion Sound"),
        crate::lang::tr(if enabled { "on" } else { "off" })
    )
}

pub fn drop_current() -> String {
    let done = st::call(|| {
        let ped = native(PLAYER_PED_ID, &[])?;
        native(0x1AFD2C98310B39A2, &[ped[0], ped[1], 1, 0, 0, 0])
    })
    .flatten()
    .is_some();
    crate::lang::tr(if done {
        "Drop Current Weapon"
    } else {
        "no player"
    })
    .into()
}

pub fn impact_label() -> String {
    let mode = IMPACT.load(Ordering::Relaxed) % IMPACT_NAMES.len();
    i18n::text(&format!("trainer.weapon.impact.{mode}")).into()
}

pub fn state_label(which: usize) -> String {
    let on = match which {
        0 => INFINITE_AMMO.load(Ordering::Relaxed),
        1 => NO_RELOAD.load(Ordering::Relaxed),
        2 => ONE_HIT.load(Ordering::Relaxed),
        _ => false,
    };
    i18n::text(if on {
        "menu.choice.on"
    } else {
        "menu.choice.off"
    })
    .into()
}

fn current_weapon(ped: [u64; 2]) -> u32 {
    let mut out = [0u64; 2];
    native(
        GET_CURRENT_PED_WEAPON,
        &[ped[0], ped[1], out.as_mut_ptr() as u64, 0, 0],
    );
    out[0] as u32
}

fn impact_tick(ped: [u64; 2]) {
    if native(IS_PED_SHOOTING, &ped).is_none_or(|r| r[0] & 0xff == 0) {
        return;
    }
    let Some(cam) = native(GET_GAMEPLAY_CAM_COORD, &[]).map(|r| st::to_v3(&r)) else {
        return;
    };
    let Some(rot) = native(GET_GAMEPLAY_CAM_ROT, &[2]).map(|r| st::to_v3(&r)) else {
        return;
    };
    let (pitch, yaw) = (rot[0].to_radians(), rot[2].to_radians());
    let dir = [
        -yaw.sin() * pitch.cos().abs(),
        yaw.cos() * pitch.cos().abs(),
        pitch.sin(),
    ];
    let to = [
        cam[0] + dir[0] * 1000.0,
        cam[1] + dir[1] * 1000.0,
        cam[2] + dir[2] * 1000.0,
    ];
    let a = st::v3(cam);
    let b = st::v3(to);
    let Some(test) = native(
        START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE,
        &[
            a[0],
            a[1],
            b[0],
            b[1],
            u64::from(u32::MAX),
            ped[0],
            ped[1],
            7,
        ],
    ) else {
        return;
    };
    let mut hit = 0u64;
    let mut end = [0u64; 2];
    let mut normal = [0u64; 2];
    let mut entity = [0u64; 2];
    let result = native(
        GET_SHAPE_TEST_RESULT,
        &[
            test[0],
            &mut hit as *mut u64 as u64,
            end.as_mut_ptr() as u64,
            normal.as_mut_ptr() as u64,
            entity.as_mut_ptr() as u64,
            0,
        ],
    );
    if result.is_none_or(|r| r[0] != 2) || hit & 0xff == 0 {
        return;
    }
    let at = st::to_v3(&end);
    if ONE_HIT.load(Ordering::Relaxed) && entity[0] != 0 {
        native(
            SET_ENTITY_HEALTH,
            &[entity[0], entity[1], 0, ped[0], ped[1], 0, 0],
        );
    }
    let mode = IMPACT.load(Ordering::Relaxed) % IMPACT_NAMES.len();
    match mode {
        1 => {
            let v = st::v3(at);
            let size = EXPLOSION_SIZE_TENTHS.load(Ordering::Relaxed) as f32 / 10.0;
            native(
                ADD_EXPLOSION,
                &[
                    v[0],
                    v[1],
                    EXPLOSION_TYPE.load(Ordering::Relaxed) as u64,
                    size.to_bits() as u64,
                    u64::from(EXPLOSION_SOUND.load(Ordering::Relaxed)),
                    0,
                    0,
                ],
            );
        }
        2 => {
            let v = st::v3(at);
            native(
                START_SCRIPT_FIRE,
                &[
                    v[0],
                    v[1],
                    25.0f32.to_bits() as u64,
                    0,
                    1.0f32.to_bits() as u64,
                    0,
                ],
            );
        }
        3 => {
            let v = st::v3([at[0], at[1], at[2] + 1.0]);
            native(
                SET_ENTITY_COORDS,
                &[ped[0], ped[1], v[0], v[1], 0, 0, 0, 0, 0],
            );
        }
        4 if entity[0] != 0 && entity != ped => {
            native(SET_ENTITY_AS_MISSION_ENTITY, &[entity[0], entity[1], 1, 1]);
            native(DELETE_ENTITY, &[entity[0], entity[1]]);
        }
        5 if entity[0] != 0 && entity != ped => {
            let dx = at[0] - cam[0];
            let dy = at[1] - cam[1];
            let dz = at[2] - cam[2];
            let len = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
            let v = st::v3([dx * 60.0 / len, dy * 60.0 / len, dz * 60.0 / len + 10.0]);
            native(
                APPLY_FORCE_TO_ENTITY,
                &[
                    entity[0], entity[1], 1, v[0], v[1], 0, 0, 0, 0, 0, 1, 1, 0, 1,
                ],
            );
        }
        _ => {}
    }
}

pub fn tick() {
    let Some(ped) = native(PLAYER_PED_ID, &[]).map(|r| [r[0], r[1]]) else {
        return;
    };
    if NO_RELOAD.load(Ordering::Relaxed) {
        native(SET_PED_INFINITE_AMMO_CLIP, &[ped[0], ped[1], 1]);
    }
    let now = TICK_EPOCH
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as usize;
    if INFINITE_AMMO.load(Ordering::Relaxed) && now >= NEXT_AMMO_TICK.load(Ordering::Relaxed) {
        NEXT_AMMO_TICK.store(now + 250, Ordering::Relaxed);
        let w = current_weapon(ped);
        if w != 0 && w != 0xA271_9263 {
            let _ = refill_current(ped, w);
        }
    }
    if (IMPACT.load(Ordering::Relaxed) != 0 || ONE_HIT.load(Ordering::Relaxed))
        && now >= NEXT_IMPACT_TICK.load(Ordering::Relaxed)
    {
        NEXT_IMPACT_TICK.store(now + 80, Ordering::Relaxed);
        impact_tick(ped);
    }
}

fn refill_current(ped: [u64; 2], hash: u32) -> bool {
    let ty =
        native(0xCD94608B80152C74, &[ped[0], ped[1], u64::from(hash)]).map_or(0, |r| r[0] as u32);
    if ty == 0 {
        return false;
    }
    let mut max = 0u64;
    native(
        0x85DF36CC23E9EDD3,
        &[ped[0], ped[1], &mut max as *mut u64 as u64, u64::from(hash)],
    );
    native(
        0xEE189281A02E1E0F,
        &[
            ped[0],
            ped[1],
            u64::from(ty),
            if max as u32 as i32 > 0 {
                max & 0xffff_ffff
            } else {
                9999
            },
            0,
        ],
    )
    .is_some()
}
static VALID: Mutex<Option<Vec<Weapon>>> = Mutex::new(None);

pub fn all() -> &'static [Weapon] {
    static TABLE: OnceLock<Vec<Weapon>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut seen = HashSet::new();
        include_str!("../data/kerosene-weapons.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let (hash, name) = l.split_once('|')?;
                let hash = u32::from_str_radix(hash.trim_start_matches("0x"), 16).ok()?;
                (hash != 0x5595784f && seen.insert(hash)).then_some(Weapon {
                    hash,
                    name,
                    group: 11,
                })
            })
            .collect()
    })
}
pub fn label(w: &Weapon) -> String {
    i18n::text(&format!("trainer.weapon.{:08x}", w.hash)).to_string()
}
pub fn group_label(g: usize) -> String {
    i18n::text(&format!("trainer.weapon.group.{g}")).to_string()
}
pub fn group(w: &Weapon) -> usize {
    w.group
}
pub fn validated() -> Vec<Weapon> {
    VALID.lock().unwrap().clone().unwrap_or_default()
}
pub fn validate() -> bool {
    if VALID.lock().unwrap().is_some() {
        return true;
    }
    let Some(Some(rows)) = st::call(|| {
        let mut rows = Vec::new();
        for w in all() {
            if native(0xA30CCB4C6C838EE9, &[u64::from(w.hash)])?[0] & 0xff == 0 {
                continue;
            }
            let hash = native(0xAE6600DA1235EB35, &[u64::from(w.hash)])?[0] as u32;
            let group = GROUP_HASHES
                .iter()
                .position(|s| crate::garage::joaat(s) == hash)
                .unwrap_or(11);
            rows.push(Weapon { group, ..w.clone() });
        }
        Some(rows)
    }) else {
        return false;
    };
    *VALID.lock().unwrap() = Some(rows);
    true
}
fn task_available() -> bool {
    crate::scriptspawn::owns(crate::scriptspawn::VEHICLE_TASK)
}
fn carried(p: [u64; 2], w: u32) -> Option<bool> {
    native(0x2BD74AAD0D65E791, &[p[0], p[1], u64::from(w)]).map(|r| r[0] & 0xff != 0)
}
fn give_cells(p: [u64; 2], w: u32, fit: u64, token: u32) -> Vec<u64> {
    vec![
        p[0],
        p[1],
        0,
        0,
        u64::from(w),
        0xffff_ffff_0000_0001,
        0xE4DF46D5_00000000,
        fit,
        0,
        u64::from(token),
    ]
}
pub fn give(g: &Game, w: Weapon) -> String {
    const REQUIRED_HANDLERS: [u64; 7] = [
        PLAYER_PED_ID,
        0x2BD74AAD0D65E791, // carrying weapon
        0xCD94608B80152C74, // ammo type
        0x85DF36CC23E9EDD3, // max ammo
        0xEE189281A02E1E0F, // set ammo
        0xAB6883F352096D4D, // equip weapon
        0xF6B90B9A3B4F8493, // inventory task
    ];
    if !task_available() || !REQUIRED_HANDLERS.into_iter().all(st::has_native) {
        return i18n::text("trainer.catalog.unavailable").into();
    }
    let Some(Some(p)) = st::call(|| {
        native(PLAYER_PED_ID, &[])
            .map(|r| [r[0], r[1]])
            .filter(|p| p[0] != 0)
    }) else {
        return i18n::text("trainer.catalog.no_target").into();
    };
    // First keep existing carried weapons. If no room, remove the replaced weapon instead of dropping a pickup.
    for fit in [0, 0x00000002_00000001] {
        if st::call(move || carried(p, w.hash)).flatten() == Some(true) {
            break;
        }
        let hash = w.hash;
        if crate::scriptspawn::run_task(
            g,
            task_available,
            crate::scriptspawn::VEHICLE_TASK,
            0xF6B90B9A3B4F8493,
            move |token| give_cells(p, hash, fit, token),
        )
        .is_none()
        {
            continue;
        }
        for _ in 0..30 {
            if st::call(move || carried(p, hash)).flatten() == Some(true) {
                break;
            }
            if !crate::nap(Duration::from_millis(16)) {
                return i18n::text("trainer.catalog.unavailable").into();
            }
        }
    }
    let hash = w.hash;
    let ok = st::call(move || {
        if carried(p, hash) != Some(true) {
            return false;
        }
        let ty =
            native(0xCD94608B80152C74, &[p[0], p[1], u64::from(hash)]).map_or(0, |r| r[0] as u32);
        let mut max = 0u64;
        native(
            0x85DF36CC23E9EDD3,
            &[p[0], p[1], &raw mut max as u64, u64::from(hash)],
        );
        if ty != 0 && max as u32 as i32 > 0 {
            native(
                0xEE189281A02E1E0F,
                &[p[0], p[1], u64::from(ty), max & 0xffff_ffff, 0],
            );
        }
        native(
            0xAB6883F352096D4D,
            &[p[0], p[1], u64::from(hash), 1, 0, 0, 0, 0],
        )
        .is_some()
    }) == Some(true);
    i18n::format(
        if ok {
            "trainer.weapon.given"
        } else {
            "trainer.weapon.failed"
        },
        &[&label(&w)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kerosene_presets_match_the_010_contract() {
        let loadouts = presets();
        assert_eq!(loadouts.len(), 4);
        assert_eq!(loadouts[0].name, "Assault");
        assert_eq!(
            loadouts[0].weapons,
            vec![
                0x5DD5E66D, 0x298D4E30, 0x5875B5DC, 0xA96D4140, 0x4969611C, 0xC24E18BF,
            ]
        );
        assert_eq!(loadouts[1].name, "Close Quarters");
        assert_eq!(loadouts[2].name, "Marksman");
        assert_eq!(loadouts[3].name, "Heavy");
    }

    #[test]
    fn loadouts_parser_is_bounded_and_rejects_invalid_entries() {
        let parsed = parse_loadouts(
            "Saved|0x5DD5E66D,298D4E30\n\
             Duplicate|5DD5E66D,5DD5E66D\n\
             Empty|\n\
             Bad|not-a-hash\n\
             TooMany|1,2,3,4,5,6,7,8,9",
        );
        assert_eq!(
            parsed,
            vec![Loadout {
                name: "Saved".to_owned(),
                weapons: vec![0x5DD5E66D, 0x298D4E30],
            }]
        );
    }

    #[test]
    fn loadouts_serialization_is_stable_and_sanitizes_names() {
        let text = serialize_loadouts(&[
            Loadout {
                name: "My|Loadout".to_owned(),
                weapons: vec![0x5DD5E66D, 0x298D4E30],
            },
            Loadout {
                name: "invalid".to_owned(),
                weapons: Vec::new(),
            },
        ]);
        assert_eq!(text, "My_Loadout|5DD5E66D,298D4E30\n");
    }

    #[test]
    fn inventory_transaction_cells_preserve_packed_halves() {
        assert_eq!(
            give_cells([7, 8], 0x5875B5DC, 0x200000001, 42),
            [
                7,
                8,
                0,
                0,
                0x5875B5DC,
                0xffffffff00000001,
                0xe4df46d500000000,
                0x200000001,
                0,
                42
            ]
        );
        assert!(all().iter().any(|w| w.hash == 0x5875B5DC));
        assert_eq!(
            all().iter().map(|w| w.hash).collect::<HashSet<_>>().len(),
            all().len()
        );
    }
}
