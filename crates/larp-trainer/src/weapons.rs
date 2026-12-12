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
        if name.is_empty() || name.len() > 64 {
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
                && l.name.len() <= 64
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

fn display_loadout_name(name: &str) -> String {
    match name {
        "Assault" => i18n::text("trainer.weapon.loadout_assault").into(),
        "Close Quarters" => i18n::text("trainer.weapon.loadout_close_quarters").into(),
        "Marksman" => i18n::text("trainer.weapon.loadout_marksman").into(),
        "Heavy" => i18n::text("trainer.weapon.loadout_heavy").into(),
        _ => name.to_owned(),
    }
}

pub fn apply_loadout(g: &Game, loadout: &Loadout) -> String {
    if loadout.weapons.is_empty() {
        return i18n::text("trainer.weapon.loadout_empty").into();
    }
    if LOADOUT_APPLYING.swap(true, Ordering::AcqRel) {
        return i18n::text("trainer.weapon.loadout_busy").into();
    }
    let game = *g;
    let name = loadout.name.clone();
    let display_name = display_loadout_name(&name);
    let queued_name = display_name.clone();
    let hashes = loadout.weapons.clone();
    std::thread::spawn(move || {
        let mut applied = 0usize;
        for hash in hashes {
            if let Some(weapon) = all().iter().find(|w| w.hash == hash).cloned()
                && give(&game, weapon).contains(i18n::text("trainer.weapon.given"))
            {
                applied += 1;
            }
        }
        let result = if applied > 0 {
            i18n::format("trainer.weapon.loadout_applied", &[&display_name, &applied])
        } else {
            i18n::format("trainer.weapon.loadout_failed", &[&display_name])
        };
        *LAST_LOADOUT_RESULT.lock().unwrap() = Some(result);
        LOADOUT_APPLYING.store(false, Ordering::Release);
    });
    i18n::format("trainer.weapon.loadout_queued", &[&queued_name])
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
