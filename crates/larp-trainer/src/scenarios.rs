//! Kerosene's scenario catalog; localization belongs to the host catalogs.
use crate::{
    locate::Game,
    scriptthread::{self as st, native},
};
use larp_core::i18n;
use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

pub const GROUPS: [&str; 19] = [
    "Stand",
    "Sit",
    "Lean",
    "Lying Down",
    "Dance",
    "Smoke & Drink",
    "Phone & Camera",
    "Workout",
    "Work & Chores",
    "Jason",
    "Lucia",
    "Buddies",
    "Kneel & Squat",
    "Cower",
    "Props & Items",
    "Vehicles",
    "Swim",
    "Animals",
    "Other",
];
pub struct Scenario {
    pub hash: u32,
    pub group: usize,
    pub name: &'static str,
}
static TARGET: AtomicUsize = AtomicUsize::new(0);
static METHOD: AtomicUsize = AtomicUsize::new(0);
pub fn all() -> &'static [Scenario] {
    static TABLE: OnceLock<Vec<Scenario>> = OnceLock::new();
    TABLE.get_or_init(|| {
        include_str!("../data/kerosene-scenarios.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut p = l.splitn(3, '|');
                Some(Scenario {
                    hash: u32::from_str_radix(p.next()?, 16).ok()?,
                    group: p.next()?.parse().ok()?,
                    name: p.next()?,
                })
            })
            .collect()
    })
}
pub fn label(s: &Scenario) -> String {
    i18n::text(&format!("trainer.scenario.{:08x}", s.hash)).into()
}
pub fn group_label(g: usize) -> String {
    i18n::text(&format!("trainer.scenario.group.{g}")).to_string()
}
pub fn group(s: &Scenario) -> usize {
    s.group
}
pub fn target_label() -> String {
    i18n::format(
        "trainer.scenario.target",
        &[&i18n::text(&format!(
            "trainer.scenario.target.{}",
            TARGET.load(Ordering::Relaxed)
        ))],
    )
}
pub fn method_label() -> String {
    i18n::format(
        "trainer.scenario.method",
        &[&i18n::text(&format!(
            "trainer.scenario.method.{}",
            METHOD.load(Ordering::Relaxed)
        ))],
    )
}
pub fn cycle_target() {
    TARGET
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |i| Some((i + 1) % 3))
        .ok();
}
pub fn cycle_method() {
    METHOD.fetch_xor(1, Ordering::Relaxed);
}
pub fn run(g: &Game, scenario: Option<u32>) -> String {
    let target = TARGET.load(Ordering::Relaxed);
    let method = METHOD.load(Ordering::Relaxed);
    // Resolve every required handler before clearing any target's current task.
    let mut required = vec![0xD1F0E9882BD42914, 0x7736AFC7CCE82124, 0xE9500D321E10C3ED];
    if target != 0 {
        required.push(0x566D8862467FF9E2);
    }
    if scenario.is_some() {
        if method == 0 {
            required.push(0xEDD6EAB0ADB4ABC9);
        } else {
            required.extend([0x91D0AAF83DCF226A, 0xCB50C32EB2E09E03]);
        }
    }
    if !required.into_iter().all(st::has_native) {
        return i18n::text("trainer.catalog.unavailable").into();
    }
    let Some(Some(count)) = st::call({
        let g = *g;
        move || {
            // Enumerate, resolve and validate entities within the same script tick, avoiding stale pool pointers.
            let me = crate::game::player_ped(&g).ok()?;
            let pos = crate::game::world_position(me)?;
            let mut near = if target == 0 {
                vec![me]
            } else {
                crate::people::peds_near(&g, me, pos, 25.0)
            };
            near.sort_by(|a, b| {
                let distance = |e| {
                    crate::game::world_position(e).map_or(f32::MAX, |q| {
                        (q[0] - pos[0]).hypot(q[1] - pos[1]).hypot(q[2] - pos[2])
                    })
                };
                distance(*a).total_cmp(&distance(*b))
            });
            let mut n = 0;
            for e in near {
                let p = st::handle_of(g.base, e);
                let yes = |id, rest: &[u64]| {
                    native(id, &[&p[..], rest].concat()).map(|r| r[0] & 0xff != 0)
                };
                if p[0] == 0
                    || yes(0xD1F0E9882BD42914, &[]) != Some(true)
                    || yes(0x7736AFC7CCE82124, &[1]) != Some(false)
                    || (target != 0 && yes(0x566D8862467FF9E2, &[]) != Some(true))
                {
                    continue;
                }
                native(0xE9500D321E10C3ED, &[p[0], p[1], 1, 0])?;
                if let Some(hash) = scenario {
                    if method == 0 {
                        native(
                            0xEDD6EAB0ADB4ABC9,
                            &[
                                p[0],
                                p[1],
                                u64::from(hash),
                                u64::MAX,
                                1,
                                0,
                                u64::from((-1f32).to_bits()),
                                0,
                            ],
                        )?;
                    } else {
                        // Match Kerosene: use each target's own position and heading.
                        let c = st::v3(crate::game::world_position(e)?);
                        let heading = native(0x91D0AAF83DCF226A, &[p[0], p[1]])?[0];
                        native(
                            0xCB50C32EB2E09E03,
                            &[
                                p[0],
                                p[1],
                                u64::from(hash),
                                c[0],
                                c[1],
                                heading,
                                u64::MAX,
                                0,
                                1,
                                0,
                                u64::from((-1f32).to_bits()),
                                0,
                            ],
                        )?;
                    }
                }
                n += 1;
                if target == 1 || n == 32 {
                    break;
                }
            }
            Some(n)
        }
    }) else {
        return i18n::text("trainer.catalog.unavailable").into();
    };
    if count == 0 {
        i18n::text("trainer.catalog.no_target").into()
    } else {
        i18n::format(
            if scenario.is_some() {
                "trainer.scenario.requested"
            } else {
                "trainer.scenario.stopped"
            },
            &[&count.to_string()],
        )
    }
}

/// Inspector scenarios address its selected handle directly, independently of
/// the world scenario page's target/method choices.
pub fn on_selected(g:Game,hash:u32)->String {
    let Some((_,h))=crate::appearance::selected(g) else{return crate::lang::tr("That ped is gone").into()};
    let lock=crate::inspector::options().3;
    let ok=st::call(move||{if native(0xd1f0e9882bd42914,&h)?[0]&255==0{return None}if lock{native(0x9268240b607556b2,&[h[0],h[1],1]);native(0xf043fd1068e2c789,&[h[0],h[1],1]);}native(0xedd6eab0adb4abc9,&[h[0],h[1],u64::from(hash),0,1,0,u64::from((-1f32).to_bits()),0])}).flatten().is_some();
    crate::lang::tr(if ok{"Applied"}else{"Trainer action failed"}).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_scenario_has_a_unique_hash_and_valid_group() {
        assert_eq!(all().len(), 1424);
        let mut seen = std::collections::HashSet::new();
        for s in all() {
            assert!(s.group < GROUPS.len() && !s.name.is_empty());
            assert!(seen.insert(s.hash));
        }
    }
}
