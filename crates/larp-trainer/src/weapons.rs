//! Kerosene's named weapon inventory transactions, executed by zlarp's script scheduler.
use crate::{
    locate::Game,
    scriptthread::{self as st, PLAYER_PED_ID, native},
};
use larp_core::i18n;
use std::{
    collections::HashSet,
    sync::{Mutex, OnceLock},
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
