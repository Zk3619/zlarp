//! Kerosene 0.11.1 Mod Shop (`vshop`) and Wheels & Tires, in Rust.
//!
//! Every slot the vehicle you are in has, every part the game lists for it, the parts its other kits carry and every
//! part in the game for a slot — grouped the way a mod shop groups them and named from the game's own files.
//! Full Upgrade changes performance only, Back to Stock puts back what Kerosene changed (the last six vehicles), Random
//! Look picks a part in every look slot. A fit is the mod shop's: what is in the slot off, the new part on, checked in
//! its slot 0.4 s later, and retried once with the game's own add routine when the fit native refused it.
//!
//! Every game read here runs on the game's script thread. The pages are built on the host's input poll and the actions
//! run on a worker thread, and the game's natives are not the worker's to call: doing so is what froze the game the
//! moment the Mod Shop was opened. Reads go through one snapshot of the vehicle you are in ([`car`]), refreshed when the
//! vehicle changes or after an action, so a page of three hundred rows costs one call rather than three hundred.
use crate::lang::tr;
use crate::scriptthread::native;
use crate::vehmods::{self, Entity};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicI8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The Mod Shop's order. A slot the catalog doesn't name falls in Advanced.
pub const GROUPS: [&str; 9] = [
    "Performance",
    "Body",
    "Wheels & Tires",
    "Paint & Wraps",
    "Lights",
    "Windows & Interior",
    "Police & Emergency",
    "Plates",
    "Advanced",
];
const WHEELS: usize = 2;
const ADVANCED: usize = 8;

const GET_SLOT: u64 = 0x5F92_5840_40AF_FA8B;
const FIT: u64 = 0xF8D9_720A_B963_3C40;
const REMOVE: u64 = 0xBAF4_5734_DD93_7C4E;
const ITEM_SLOT: u64 = 0xAC7E_989C_A030_3B7A;
const ITEM_COLOUR: u64 = 0xCC96_74C5_3671_0C5C;
const TYRES_CAN_BURST: u64 = 0xCAEF_901A_142F_5B16;
const TYRE_FIXED: u64 = 0xE96D_F8FD_94B9_3678;
const ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;

// ---------------------------------------------------------------- data files

#[derive(Clone, Copy)]
pub struct SlotInfo {
    pub hash: u32,
    pub group: &'static str,
    pub name: &'static str,
}

pub struct Kit {
    pub kit: u32,
    pub name: &'static str,
    pub presets: Vec<u32>,
}

struct Data {
    slots: Vec<SlotInfo>,
    index: HashMap<u32, usize>,
    parts: HashMap<u32, &'static str>,
    kits: HashMap<String, Vec<Kit>>,
}

fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut d = Data {
            slots: Vec::new(),
            index: HashMap::new(),
            parts: HashMap::new(),
            kits: HashMap::new(),
        };
        for line in include_str!("../data/kerosene-vehicle-parts.txt").lines() {
            let f: Vec<&'static str> = line.split('|').collect();
            if f.len() < 3 {
                continue;
            }
            match f[0] {
                "P" => {
                    if let Ok(h) = u32::from_str_radix(f[1], 16) {
                        d.parts.insert(h, f[2]);
                    }
                }
                "S" => {
                    if f.len() < 4 {
                        continue;
                    }
                    let Ok(hash) = u32::from_str_radix(f[1], 16) else {
                        continue;
                    };
                    if d.index.contains_key(&hash) {
                        continue;
                    }
                    d.index.insert(hash, d.slots.len());
                    d.slots.push(SlotInfo { hash, group: f[2], name: f[3] });
                }
                "K" => {
                    if f.len() < 4 {
                        continue;
                    }
                    let Ok(kit) = u32::from_str_radix(f[2], 16) else {
                        continue;
                    };
                    let presets = f.get(4).map_or_else(Vec::new, |list| {
                        list.split(',')
                            .filter_map(|h| u32::from_str_radix(h.trim(), 16).ok())
                            .filter(|h| *h != 0)
                            .collect()
                    });
                    d.kits
                        .entry(f[1].to_ascii_lowercase())
                        .or_default()
                        .push(Kit { kit, name: f[3], presets });
                }
                _ => {}
            }
        }
        crate::log::detail(&format!(
            "mod shop: {} slots, {} part names, {} models' kits",
            d.slots.len(),
            d.parts.len(),
            d.kits.len()
        ));
        d
    })
}

/// The kits the game sells for a model, its own first (Kerosene `vshop::kitsOf`).
pub fn kits_of(model: &str) -> &'static [Kit] {
    static NONE: Vec<Kit> = Vec::new();
    data()
        .kits
        .get(&model.to_ascii_lowercase())
        .map_or(NONE.as_slice(), |k| k.as_slice())
}

fn joaat(text: &str) -> u32 {
    let mut h: u32 = 0;
    for b in text.bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

// ---------------------------------------------------------------- the game's thread

/// Runs a change where the game runs it. Inside the script tick this is the same call (the tick is already on that
/// thread); from a worker it is handed to the script thread and waited for. `None` means the game isn't hooked, or the
/// tick didn't get to it. Only actions use this: a page never waits (see [`generation`]).
fn on_game<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    crate::scriptthread::call(f)
}

/// A page never asks the game for anything. It is built on the host's input poll and drawn on the host's own thread,
/// and a read that waited there for a game tick would hold the panel while the game update waits for the panel: the
/// twenty-second freeze. So a page reads the caches below; a cache that isn't there yet is *requested*, the script
/// thread's tick fills it in, and `GEN` moves when an answer lands, which rebuilds the page. Only the tick touches
/// the game, and it never takes a lock the pages hold.
static GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static WANT_CAR: AtomicBool = AtomicBool::new(false);
static WARM: Mutex<Option<std::collections::HashSet<u32>>> = Mutex::new(None);
static PARTS_WANT: Mutex<Option<Vec<(u64, u32)>>> = Mutex::new(None);

/// Moves whenever something a page shows changed: the page rebuilds then, and not otherwise.
pub fn generation() -> u64 {
    GEN.load(Ordering::Acquire)
}

fn bump() {
    GEN.fetch_add(1, Ordering::Release);
}

/// The shortest gap between two refreshes of the snapshot, so a page that rebuilds every frame doesn't ask the game for
/// the same vehicle every frame.
const SNAPSHOT: Duration = Duration::from_millis(150);

// ---------------------------------------------------------------- the vehicle you are in

fn exists(h: Entity) -> bool {
    h != [0; 2] && native(0xd1f0_e988_2bd4_2914, &h).is_some_and(|v| v[0] & 255 != 0)
}

struct Car {
    v: Entity,
    model: u64,
    readable: bool,
    slots: Vec<u32>,
    parts: HashMap<u32, Vec<u32>>,
    /// The part in each slot as it was when the snapshot was taken, so a page never asks the game per row.
    cur: HashMap<u32, u32>,
}

impl Car {
    fn gone() -> Self {
        Self {
            v: [0; 2],
            model: 0,
            readable: false,
            slots: Vec::new(),
            parts: HashMap::new(),
            cur: HashMap::new(),
        }
    }
}

static CAR: Mutex<Option<Arc<Car>>> = Mutex::new(None);
static CAR_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// The snapshot of the vehicle you are in. On the game's script thread (the tick, or an action running inside it) it is
/// read now; anywhere else it is whatever the last tick left, with a refresh asked for when there is nothing or when the
/// caller needs the parts as they stand this instant.
fn car(fresh: bool) -> Arc<Car> {
    if crate::scriptthread::in_tick() {
        return car_here(fresh);
    }
    let cached = CAR.lock().unwrap().clone();
    if fresh || cached.is_none() {
        WANT_CAR.store(true, Ordering::Release);
    }
    cached.unwrap_or_else(|| Arc::new(Car::gone()))
}

/// Marks the snapshot as out of date: the next tick asks the game again. The last snapshot stays, so the page shows the
/// vehicle it was showing until the answer lands (an empty page for a frame reads as "not in a vehicle").
fn stale() {
    WANT_CAR.store(true, Ordering::Release);
    *CAR_AT.lock().unwrap() = None;
}

fn car_here(fresh: bool) -> Arc<Car> {
    let v = vehmods::vehicle().unwrap_or([0; 2]);
    // The clone comes out of the lock in its own statement: a guard taken in an `if let` scrutinee lives to the end of
    // the whole `if let`, and the body re-takes this same lock (`reread_current`) — a mutex is not reentrant, so the
    // script thread deadlocked inside the game update for twenty seconds and the title's watchdog ended the run.
    let cached = CAR.lock().unwrap().clone();
    if let Some(c) = cached
        && c.v == v
        && exists(v)
    {
        // The same vehicle. A plain read is answered from the snapshot; a forced one only has to look at the part in each
        // slot, because a fit changes that and nothing else — re-reading forty slots' part lists for it is what the
        // shop's own page would feel as a hitch.
        if !fresh {
            *CAR_AT.lock().unwrap() = Some(Instant::now());
            return c;
        }
        if c.readable
            && let Some(arc) = reread_current(&c)
        {
            return arc;
        }
    }
    let mut c = Car { v, ..Car::gone() };
    if exists(v) {
        c.model = native(ENTITY_MODEL, &v).map_or(0, |r| r[0]);
        if let Some(info) = vehmods::inspect(v)
            && let Some(slots) = vehmods::slot_list(info)
        {
            c.readable = true;
            for s in &slots {
                if let Some(parts) = vehmods::slot_parts(info, *s) {
                    c.parts.insert(*s, parts);
                }
                if let Some(item) = slot_in(info, v, *s) {
                    c.cur.insert(*s, item);
                }
            }
            c.slots = slots;
        }
    }
    let arc = Arc::new(c);
    // A refresh that found the same vehicle in the same state is not a change: bumping for it would rebuild the page
    // every snapshot, and a page of two hundred rows is not free.
    let changed = CAR.lock().unwrap().as_ref().is_none_or(|old| {
        old.v != arc.v || old.model != arc.model || old.readable != arc.readable || old.slots != arc.slots || old.cur != arc.cur
    });
    if changed && arc.model != 0 {
        crate::log::detail(&format!(
            "mod shop: {:016X}: {} slots, {} with parts listed, {} parts",
            arc.model,
            arc.slots.len(),
            arc.parts.values().filter(|p| !p.is_empty()).count(),
            arc.parts.values().map(Vec::len).sum::<usize>()
        ));
    }
    *CAR.lock().unwrap() = Some(arc.clone());
    *CAR_AT.lock().unwrap() = Some(Instant::now());
    if changed {
        bump();
    }
    arc
}

/// The part in each slot of the same vehicle, which is all a fit can change. `None` when the entity or its slots can't
/// be read this time, so the caller falls back to reading everything.
fn reread_current(old: &Car) -> Option<Arc<Car>> {
    let info = vehmods::inspect(old.v)?;
    let mut cur = HashMap::with_capacity(old.cur.len());
    for slot in &old.slots {
        if let Some(item) = slot_in(info, old.v, *slot) {
            cur.insert(*slot, item);
        }
    }
    if cur == old.cur {
        *CAR_AT.lock().unwrap() = Some(Instant::now());
        return CAR.lock().unwrap().clone();
    }
    let arc = Arc::new(Car {
        v: old.v,
        model: old.model,
        readable: old.readable,
        slots: old.slots.clone(),
        parts: old.parts.clone(),
        cur,
    });
    *CAR.lock().unwrap() = Some(arc.clone());
    *CAR_AT.lock().unwrap() = Some(Instant::now());
    bump();
    Some(arc)
}

/// The vehicle you are in, as the pages need it.
pub fn in_vehicle() -> bool {
    car(false).v != [0; 2]
}

pub fn readable() -> bool {
    car(false).readable
}

pub fn slot_count() -> usize {
    car(false).slots.len()
}

pub fn car_name() -> String {
    let model = car(false).model;
    if model == 0 {
        return String::new();
    }
    crate::car::vehicle_label(model).map_or_else(|| format!("{model:016X}"), |name| crate::lang::text(name))
}

/// The model hash of the vehicle you are in (`0` on foot).
pub fn model_key() -> u64 {
    car(false).model
}

/// The model's name in the game's files, which is how the parts catalog keys a model.
pub fn model_name() -> String {
    let model = car(false).model;
    if model == 0 {
        return String::new();
    }
    include_str!("../data/vehicles.txt")
        .lines()
        .find_map(|line| {
            let mut f = line.split_whitespace();
            let hash = u64::from_str_radix(f.next()?, 16).ok()?;
            (hash == model).then(|| f.next().unwrap_or_default().to_string())
        })
        .unwrap_or_default()
}

/// The slots the game lists for this vehicle, in the game's order.
pub fn listed(slot: u32) -> Vec<u32> {
    car(false).parts.get(&slot).cloned().unwrap_or_default()
}

/// Asks for the colours of every part on a page in one go (a paint slot lists four thousand): one ask a row would hold
/// the page for seconds, and with Show Every Slot on there are a hundred and ninety-six slots to ask for.
pub fn warm_slots(slots: &[u32]) {
    let c = car(false);
    let mut items = Vec::new();
    for s in slots {
        if let Some(parts) = c.parts.get(s) {
            items.extend_from_slice(parts);
        }
    }
    if !items.is_empty() {
        warm(&items);
    }
}

fn has_slot(slot: u32) -> bool {
    car(false).slots.contains(&slot)
}

fn group_of(slot: u32) -> usize {
    let d = data();
    d.index.get(&slot).map_or(ADVANCED, |i| {
        GROUPS.iter().position(|g| *g == d.slots[*i].group).unwrap_or(ADVANCED)
    })
}

static EVERYTHING: AtomicBool = AtomicBool::new(false);

pub fn everything() -> bool {
    EVERYTHING.load(Ordering::Relaxed)
}

pub fn set_everything(on: bool) {
    EVERYTHING.store(on, Ordering::Relaxed);
}

/// A group's slots: the vehicle's own, or every slot of the group with Show Every Slot. Slots with parts the game
/// lists come first, in the Mod Shop's order.
pub fn slots(group: usize) -> Vec<u32> {
    let c = car(false);
    let d = data();
    let mut out = Vec::new();
    for s in &d.slots {
        if group_of(s.hash) == group && (c.slots.contains(&s.hash) || everything()) {
            out.push(s.hash);
        }
    }
    if group == ADVANCED {
        for s in &c.slots {
            if !d.index.contains_key(s) {
                out.push(*s);
            }
        }
    }
    // The slots the game lists parts for first. Read from the snapshot: asking the game here, once a slot, is what
    // made "Show Every Slot" freeze the game on the page that turns it on.
    out.sort_by_key(|s| usize::from(!c.parts.get(s).is_some_and(|p| !p.is_empty())));
    out
}

pub fn slot_name(slot: u32) -> String {
    let d = data();
    d.index
        .get(&slot)
        .map_or_else(|| format!("{} {slot:08X}", tr("Slot")), |i| crate::lang::text(d.slots[*i].name))
}

pub fn part_name(item: u32) -> String {
    data()
        .parts
        .get(&item)
        .map_or_else(|| format!("{} {item:08X}", tr("Part")), |n| crate::lang::text(n))
}

pub fn named_part(item: u32) -> bool {
    named(item)
}

/// Every named part whose name matches all the words of `text` (Spawn by Hash search), up to `most`.
pub fn find_parts(text: &str, most: usize) -> Vec<(u32, String)> {
    let words: Vec<String> = text
        .to_lowercase()
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (&hash, &raw) in &data().parts {
        if out.len() >= most {
            break;
        }
        let shown = crate::lang::text(raw);
        let raw_l = raw.to_lowercase();
        let shown_l = shown.to_lowercase();
        if words
            .iter()
            .all(|w| raw_l.contains(w.as_str()) || shown_l.contains(w.as_str()))
        {
            out.push((hash, shown));
        }
    }
    out
}

fn named(item: u32) -> bool {
    data().parts.contains_key(&item)
}

// ---------------------------------------------------------------- colours and labels

static COLOURS: Mutex<Option<HashMap<u32, i32>>> = Mutex::new(None);

/// The colour the game gives an item, from the cache (`-1`: not known yet, or not a colour). On the script thread it is
/// asked now; anywhere else it is asked for and answered `-1` until the tick has it — that bumps the generation, and the
/// page rebuilds with the name in place.
fn colour_of(item: u32) -> i32 {
    if let Some(c) = COLOURS.lock().unwrap().as_ref().and_then(|m| m.get(&item)) {
        return *c;
    }
    if crate::scriptthread::in_tick() {
        let c = colour_here(item);
        COLOURS.lock().unwrap().get_or_insert_with(HashMap::new).insert(item, c);
        return c;
    }
    warm(&[item]);
    -1
}

/// Asks for a page's colours: on the script thread they are resolved now, anywhere else they wait for its tick.
fn warm(items: &[u32]) {
    let missing: Vec<u32> = {
        let guard = COLOURS.lock().unwrap();
        items
            .iter()
            .copied()
            .filter(|i| guard.as_ref().is_none_or(|m| !m.contains_key(i)))
            .collect()
    };
    if missing.is_empty() {
        return;
    }
    if crate::scriptthread::in_tick() {
        warm_here(&missing);
        return;
    }
    let mut queue = WARM.lock().unwrap();
    let queue = queue.get_or_insert_with(std::collections::HashSet::new);
    for item in missing {
        queue.insert(item);
    }
}

fn warm_here(items: &[u32]) {
    if items.is_empty() {
        return;
    }
    let mut guard = COLOURS.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    for item in items {
        map.insert(*item, colour_here(*item));
    }
    drop(guard);
    bump();
}

/// A page's worth of colours a tick, so a paint slot's four thousand fill in over a second rather than in one long
/// stall inside the game update.
fn warm_tick() {
    const BUDGET: usize = 512;
    let batch: Vec<u32> = {
        let mut queue = WARM.lock().unwrap();
        let Some(queue) = queue.as_mut() else { return };
        let batch: Vec<u32> = queue.iter().copied().take(BUDGET).collect();
        for item in &batch {
            queue.remove(item);
        }
        batch
    };
    warm_here(&batch);
}

fn colour_here(item: u32) -> i32 {
    let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
    match native(
        ITEM_COLOUR,
        &[
            u64::from(item),
            &raw mut r as u64,
            &raw mut g as u64,
            &raw mut b as u64,
        ],
    ) {
        Some(v) if v[0] & 255 != 0 => (i32::from(r) << 16) | (i32::from(g) << 8) | i32::from(b),
        _ => -1,
    }
}

/// A colour in words, from the RGB the game gives a paint (Kerosene `vshop::colourWords`).
pub(crate) fn colour_words(r: i32, g: i32, b: i32) -> String {
    let (rf, gf, bf) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let mx = rf.max(gf).max(bf);
    let mn = rf.min(gf).min(bf);
    let l = (mx + mn) / 2.0;
    let d = mx - mn;
    let s = if d < 1e-4 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    if s < 0.12 || d < 0.06 {
        let grey = if l < 0.08 {
            "Black"
        } else if l > 0.92 {
            "White"
        } else if l < 0.3 {
            "Dark Grey"
        } else if l > 0.62 {
            "Silver"
        } else {
            "Grey"
        };
        return tr(grey).into();
    }
    let mut h = if mx == rf {
        ((gf - bf) / d).rem_euclid(6.0)
    } else if mx == gf {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }
    const HUES: [(f32, &str); 15] = [
        (12.0, "Red"),
        (40.0, "Orange"),
        (52.0, "Gold"),
        (68.0, "Yellow"),
        (90.0, "Lime"),
        (150.0, "Green"),
        (175.0, "Teal"),
        (195.0, "Cyan"),
        (215.0, "Sky Blue"),
        (245.0, "Blue"),
        (270.0, "Indigo"),
        (290.0, "Purple"),
        (320.0, "Magenta"),
        (345.0, "Pink"),
        (361.0, "Red"),
    ];
    let mut hue = "Red";
    for (to, name) in HUES {
        if h < to {
            hue = name;
            break;
        }
    }
    let mut name = hue.to_string();
    if name == "Orange" && l < 0.35 {
        name = "Brown".into();
    } else if name == "Red" && l > 0.7 {
        name = "Pink".into();
    } else if l < 0.35 {
        name = format!("Dark {name}");
    } else if l > 0.75 {
        name = format!("Pale {name}");
    } else if l > 0.6 {
        name = format!("Light {name}");
    }
    if s < 0.3 && (0.35..=0.75).contains(&l) {
        name = format!("Muted {name}");
    }
    crate::lang::text(&name)
}

/// What a part is called on a page: the game's name (a paint with its colour: "Jade #2E8B57"), a colour the game has
/// no name for by its colour ("Dark Red #8B1E1E"), a part of the model's own by its slot and place ("Spoiler 3
/// (factory)"). `unnamed` counts the factory parts on the page being built.
pub fn label(slot: u32, item: u32, unnamed: &mut usize) -> String {
    if item == 0 {
        return tr("None").into();
    }
    let colour = colour_of(item);
    let hex = if colour >= 0 { format!(" #{colour:06X}") } else { String::new() };
    if named(item) {
        return format!("{}{hex}", part_name(item));
    }
    if colour >= 0 {
        return format!(
            "{}{hex}",
            colour_words((colour >> 16) & 0xFF, (colour >> 8) & 0xFF, colour & 0xFF)
        );
    }
    *unnamed += 1;
    format!("{} {} (factory)", slot_name(slot), *unnamed)
}

/// Page order: the game's named parts first, then colours the game has no name for, then the model's own unnamed parts.
pub fn label_rank(item: u32) -> u8 {
    if item == 0 {
        return 3;
    }
    if named(item) {
        0
    } else if colour_of(item) >= 0 {
        1
    } else {
        2
    }
}

// ---------------------------------------------------------------- reading and fitting

/// The part in a slot: `Some(0)` empty, `None` unreadable.
fn read_slot(v: Entity, slot: u32) -> Option<u32> {
    if let Some(item) = vehmods::slot(v, slot) {
        return Some(item);
    }
    native(GET_SLOT, &[v[0], v[1], u64::from(slot)])
        .map(|r| r[0] as u32)
        .filter(|r| *r != slot)
}

/// The same from an `Info` already resolved, so a snapshot of forty slots resolves the entity once.
fn slot_in(info: vehmods::Info, v: Entity, slot: u32) -> Option<u32> {
    vehmods::slot_of(info, slot).or_else(|| {
        native(GET_SLOT, &[v[0], v[1], u64::from(slot)])
            .map(|r| r[0] as u32)
            .filter(|r| *r != slot)
    })
}

pub fn current(slot: u32) -> Option<u32> {
    car(false).cur.get(&slot).copied()
}

fn info_of(v: Entity) -> Option<vehmods::Info> {
    exists(v).then(|| vehmods::inspect(v)).flatten()
}

/// Puts a part on with the game's own add routine: no kit check, so a part from another version or from the catalog
/// goes on too (it may not show).
fn game_add(v: Entity, item: u32) -> bool {
    let Some(info) = info_of(v) else { return false };
    let Some(catalog) = vehmods::catalog() else { return false };
    let Some(entry) = catalog.iter().find(|i| i.hash == item) else { return false };
    entry.def != 0 && vehmods::add(info, entry.def)
}

// The parts Kerosene changed on a car, as they were before (Back to Stock). The last six cars.
struct Stock {
    v: Entity,
    items: BTreeMap<u32, u32>,
}

static STOCK: Mutex<Vec<Stock>> = Mutex::new(Vec::new());

fn remember_stock(v: Entity, slot: u32, current: Option<u32>) {
    let Some(item) = current else { return };
    let mut all = STOCK.lock().unwrap();
    let at = match all.iter().position(|s| s.v == v) {
        Some(i) => i,
        None => {
            if all.len() >= 6 {
                all.remove(0);
            }
            all.push(Stock { v, items: BTreeMap::new() });
            all.len() - 1
        }
    };
    all[at].items.entry(slot).or_insert(item);
}

/// What this vehicle had in a slot before Kerosene changed it.
pub fn stock_of(slot: u32) -> Option<u32> {
    let v = car(false).v;
    STOCK.lock().unwrap().iter().find(|s| s.v == v)?.items.get(&slot).copied()
}

pub fn stock_any() -> bool {
    let v = car(false).v;
    STOCK.lock().unwrap().iter().any(|s| s.v == v && !s.items.is_empty())
}

// Fits waiting for their check, and batches (Full Upgrade, Back to Stock) that say how many took when all are checked.
struct Pending {
    v: Entity,
    slot: u32,
    item: u32,
    at: Instant,
    added: bool,
    batch: i32,
}

struct Batch {
    id: i32,
    what: &'static str,
    total: i32,
    done: i32,
    took: i32,
}

struct Shop {
    pending: Vec<Pending>,
    batches: Vec<Batch>,
    next_batch: i32,
    open_batch: i32,
    said_refused: bool,
}

static SHOP: Mutex<Shop> = Mutex::new(Shop {
    pending: Vec::new(),
    batches: Vec::new(),
    next_batch: 1,
    open_batch: 0,
    said_refused: false,
});

fn begin_batch(what: &'static str) {
    let mut s = SHOP.lock().unwrap();
    s.next_batch += 1;
    let id = s.next_batch;
    s.open_batch = id;
    s.batches.push(Batch { id, what, total: 0, done: 0, took: 0 });
}

fn end_batch() -> (bool, i32) {
    let mut s = SHOP.lock().unwrap();
    let id = s.open_batch;
    s.open_batch = 0;
    let at = s.batches.iter().position(|b| b.id == id);
    match at {
        Some(i) if s.batches[i].total == 0 => {
            s.batches.remove(i);
            (false, 0)
        }
        _ => (true, 0),
    }
}

fn finish(batch: i32, took: bool) {
    if batch == 0 {
        return;
    }
    let mut s = SHOP.lock().unwrap();
    let Some(i) = s.batches.iter().position(|b| b.id == batch) else { return };
    s.batches[i].done += 1;
    s.batches[i].took += i32::from(took);
    if s.batches[i].done >= s.batches[i].total {
        let b = s.batches.remove(i);
        let msg = format!("{}: {} / {}", tr(b.what), b.took, b.total);
        drop(s);
        crate::menu::notify(msg);
    }
}

/// Fits a part: what is in the slot off, the new part on (the game's own add first for a part the kit doesn't sell).
/// The result is checked in the slot 0.4 s later by [`tick`].
fn fit_now(v: Entity, slot: u32, item: u32, any_part: bool) -> bool {
    if !exists(v) {
        return false;
    }
    let current = read_slot(v, slot);
    if current == Some(item) {
        return false;
    }
    remember_stock(v, slot, current);
    if let Some(old) = current.filter(|c| *c > 0) {
        native(REMOVE, &[v[0], v[1], u64::from(old)]);
    }
    let mut added = false;
    if item != 0 {
        if any_part {
            added = game_add(v, item);
        }
        if !added {
            native(FIT, &[v[0], v[1], u64::from(item), 0]);
        }
    }
    crate::log::detail(&format!(
        "mod shop: {} {}: {:08X} -> {item:08X}{}",
        slot_name(slot),
        if item == 0 { "off".to_string() } else { part_name(item) },
        current.unwrap_or(0),
        if added { " (the game's add)" } else { "" }
    ));
    let mut s = SHOP.lock().unwrap();
    let batch = s.open_batch;
    s.pending.push(Pending {
        v,
        slot,
        item,
        at: Instant::now() + Duration::from_millis(400),
        added: added || item == 0,
        batch,
    });
    if let Some(b) = s.batches.iter_mut().find(|b| b.id == batch) {
        b.total += 1;
    }
    true
}

/// Fits one part from the slot page.
pub fn fit(slot: u32, item: u32, any_part: bool) -> String {
    on_game(move || fit_here(slot, item, any_part)).unwrap_or_else(|| tr("Trainer action failed").into())
}

fn fit_here(slot: u32, item: u32, any_part: bool) -> String {
    let Some(v) = vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
    // A read, not the page's cache: an action can arrive before the shop page has ever been built.
    if !car(true).readable {
        return tr("The parts list can't be read on this game build (1.0.2.1 only)").into();
    }
    if !fit_now(v, slot, item, any_part) {
        return tr("Already fitted").into();
    }
    stale();
    tr("Applied").into()
}

/// A part the game lists for this vehicle, from the catalog by item hash.
fn catalog_def(item: u32) -> Option<u64> {
    vehmods::catalog()?.iter().find(|i| i.hash == item).map(|i| i.def)
}

// ---------------------------------------------------------------- Full Upgrade, Back to Stock, Random Look

/// Performance slots Full Upgrade fills: not nitrous (a button to fire), weight, drivetrain or pro builds (whole looks).
fn upgrade_slot(slot: u32) -> bool {
    const SKIP: [&str; 4] = ["boost", "weight", "drive", "probuild_presets"];
    if SKIP.iter().any(|s| joaat(s) == slot) {
        return false;
    }
    group_of(slot) == 0
}

/// The best of a slot's parts: the highest "Stage N" / "Level N" / "Tier N" in its name, else the last the game lists.
fn best(parts: &[u32]) -> u32 {
    let mut pick = parts.last().copied().unwrap_or(0);
    let mut top = -1;
    for p in parts {
        let name = part_name(*p).to_ascii_lowercase();
        let mut rank = -1;
        for word in ["stage ", "level ", "tier "] {
            if let Some(at) = name.find(word) {
                let digits: String = name[at + word.len()..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                rank = digits.parse::<i32>().unwrap_or(0);
            }
        }
        if rank > top {
            top = rank;
            pick = *p;
        }
    }
    pick
}

pub fn full_upgrade() -> String {
    on_game(full_upgrade_here).unwrap_or_else(|| tr("Trainer action failed").into())
}

fn full_upgrade_here() -> String {
    let Some(v) = vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
    let c = car(true);
    if !c.readable {
        return tr("The parts list can't be read on this game build (1.0.2.1 only)").into();
    }
    begin_batch("Full Upgrade");
    let mut changed = 0;
    let mut already = 0;
    for slot in c.slots.clone() {
        if !upgrade_slot(slot) {
            continue;
        }
        let parts = listed(slot);
        if parts.is_empty() {
            continue;
        }
        let item = best(&parts);
        crate::log::detail(&format!(
            "mod shop: Full Upgrade: {} ({slot:08X}): {} ({item:08X}) of {}",
            slot_name(slot),
            part_name(item),
            parts.len()
        ));
        if read_slot(v, slot) == Some(item) {
            already += 1;
            continue;
        }
        fit_now(v, slot, item, false);
        changed += 1;
    }
    let (open, _) = end_batch();
    if changed == 0 {
        return if already > 0 {
            format!("{} ({already})", tr("Already fully upgraded"))
        } else {
            tr("The game lists no upgrade parts for this vehicle").into()
        };
    }
    let _ = open;
    stale();
    tr("Vehicle changes queued").into()
}

pub fn back_to_stock() -> String {
    on_game(back_to_stock_here).unwrap_or_else(|| tr("Trainer action failed").into())
}

fn back_to_stock_here() -> String {
    let Some(v) = vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
    let items = STOCK
        .lock()
        .unwrap()
        .iter()
        .find(|s| s.v == v)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    if items.is_empty() {
        return tr("Kerosene hasn't changed this vehicle's parts").into();
    }
    begin_batch("Back to Stock");
    let mut changed = 0;
    for (slot, item) in items {
        if read_slot(v, slot) == Some(item) {
            continue;
        }
        fit_now(v, slot, item, true);
        changed += 1;
    }
    end_batch();
    if changed == 0 {
        STOCK.lock().unwrap().retain(|s| s.v != v);
        return tr("Already on its own parts").into();
    }
    stale();
    tr("Vehicle changes queued").into()
}

/// A random part in every slot of the looks (body, rims, tires, livery, lights): the performance and sizes stay.
pub fn random_look() -> String {
    on_game(random_look_here).unwrap_or_else(|| tr("Trainer action failed").into())
}

fn random_look_here() -> String {
    let Some(v) = vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
    let c = car(true);
    if !c.readable {
        return tr("The parts list can't be read on this game build (1.0.2.1 only)").into();
    }
    let looks = [
        joaat("wheels"),
        joaat("tyre_presets"),
        joaat("livery"),
        joaat("livery_layer_2"),
        joaat("tyres_sidewall_sticker"),
    ];
    begin_batch("Random Look");
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0x9E37_79B9_7F4A_7C15, |d| d.as_nanos() as u64)
        | 1;
    let mut changed = 0;
    for slot in c.slots.clone() {
        let group = group_of(slot);
        let pick = group == 1 || group == 4 || looks.contains(&slot);
        let parts = listed(slot);
        if !pick || parts.len() < 2 {
            continue;
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        fit_now(v, slot, parts[seed as usize % parts.len()], false);
        changed += 1;
    }
    end_batch();
    if changed == 0 {
        return tr("The game lists no parts to randomise on this vehicle").into();
    }
    stale();
    tr("Vehicle changes queued").into()
}

// ---------------------------------------------------------------- Parts for This Vehicle

static MODEL_PARTS: Mutex<Option<HashMap<(u64, u32), Vec<u32>>>> = Mutex::new(None);

/// The parts this model's other kits' presets carry, by the slot the game says each goes in. Not known yet: asks the
/// script thread's tick and answers nothing, so the page shows what it has and rebuilds when the answer lands.
fn model_parts(slot: u32) -> Vec<u32> {
    let model = car(false).model;
    if model == 0 {
        return Vec::new();
    }
    if let Some(hit) = MODEL_PARTS.lock().unwrap().as_ref().and_then(|m| m.get(&(model, slot))) {
        return hit.clone();
    }
    if crate::scriptthread::in_tick() {
        return model_parts_here(model, slot);
    }
    let mut queue = PARTS_WANT.lock().unwrap();
    let queue = queue.get_or_insert_with(Vec::new);
    if !queue.contains(&(model, slot)) {
        queue.push((model, slot));
    }
    Vec::new()
}

fn model_parts_here(model: u64, slot: u32) -> Vec<u32> {
    if let Some(hit) = MODEL_PARTS.lock().unwrap().as_ref().and_then(|m| m.get(&(model, slot))) {
        return hit.clone();
    }
    let Some(name) = include_str!("../data/vehicles.txt").lines().find_map(|line| {
        let mut f = line.split_whitespace();
        let hash = u64::from_str_radix(f.next()?, 16).ok()?;
        (hash == model).then(|| f.next().unwrap_or_default())
    }) else {
        return Vec::new();
    };
    let Some(line) = include_str!("../data/kerosene-vehicle-model-parts.txt")
        .lines()
        .find(|line| line.split_once('|').is_some_and(|(key, _)| key.eq_ignore_ascii_case(name)))
    else {
        return Vec::new();
    };
    let Some((_, hashes)) = line.split_once('|') else { return Vec::new() };
    let out: Vec<u32> = hashes
        .split(',')
        .filter_map(|text| u32::from_str_radix(text.trim(), 16).ok())
        .filter(|hash| *hash != slot)
        .filter(|hash| native(ITEM_SLOT, &[u64::from(*hash)]).map(|r| r[0] as u32) == Some(slot))
        .collect();
    MODEL_PARTS.lock().unwrap().get_or_insert_with(HashMap::new).insert((model, slot), out.clone());
    bump();
    out
}

/// The model part lists the pages asked for, a slot a tick.
fn parts_tick() {
    let wanted: Vec<(u64, u32)> = PARTS_WANT.lock().unwrap().take().unwrap_or_default();
    for (model, slot) in wanted {
        model_parts_here(model, slot);
    }
}

/// Parts made for this model that its kit doesn't sell here (police bars, service liveries...).
pub fn more_parts(slot: u32) -> Vec<u32> {
    let parts = listed(slot);
    let more: Vec<u32> = model_parts(slot).into_iter().filter(|p| !parts.contains(p)).collect();
    warm(&more);
    more
}

pub fn more_count(slot: u32) -> usize {
    more_parts(slot).len()
}

// ---------------------------------------------------------------- Every Part in the Game

/// 0 not read, 3 asked for by a page, 1 reading by the slot native, 2 ready, -1 unreadable.
static CATALOG_STATE: AtomicI8 = AtomicI8::new(0);
static CLASSIFY_AT: AtomicUsize = AtomicUsize::new(0);
static BY_SLOT: Mutex<Option<HashMap<u32, Vec<u32>>>> = Mutex::new(None);
static CATALOG_SIZE: AtomicUsize = AtomicUsize::new(0);

fn read_catalog() {
    if CATALOG_STATE.load(Ordering::Acquire) != 0 {
        return;
    }
    if crate::scriptthread::in_tick() {
        read_catalog_here();
        return;
    }
    // Asked for from a page: the tick reads it (it is the game's catalog, read out of memory) and the page shows the
    // progress it has. Reading it here is what froze the game on the Every Part page.
    let _ = CATALOG_STATE.compare_exchange(0, 3, Ordering::AcqRel, Ordering::Acquire);
}

fn read_catalog_here() {
    let Some(catalog) = vehmods::catalog() else {
        CATALOG_STATE.store(-1, Ordering::Release);
        return;
    };
    if catalog.is_empty() {
        CATALOG_STATE.store(-1, Ordering::Release);
        return;
    }
    CATALOG_SIZE.store(catalog.len(), Ordering::Release);
    // The meta's slot is used as it is when the game's own slot native agrees with it on a sample; otherwise every item
    // is asked, a thousand a frame (tick).
    let step = (catalog.len() / 64).max(1);
    let asked: Vec<(u32, u32)> = catalog
        .iter()
        .step_by(step)
        .take(64)
        .filter(|entry| entry.slot != 0)
        .map(|entry| (entry.hash, entry.slot))
        .collect();
    let mut agree = 0;
    for (hash, slot) in &asked {
        let actual = native(ITEM_SLOT, &[u64::from(*hash)]).map_or(0, |r| r[0] as u32);
        agree += usize::from(actual == *slot);
    }
    let sample = asked.len();
    let trust_meta = sample >= 8 && agree * 10 >= sample * 9;
    crate::log::detail(&format!(
        "mod shop: catalog {} mod items; the slot native agrees with the meta on {agree} of {sample}: {}",
        catalog.len(),
        if trust_meta { "the meta's slots" } else { "asking every item" }
    ));
    let mut by_slot: HashMap<u32, Vec<u32>> = HashMap::new();
    if trust_meta {
        for entry in catalog.iter() {
            if entry.slot != 0 {
                by_slot.entry(entry.slot).or_default().push(entry.hash);
            }
        }
        *BY_SLOT.lock().unwrap() = Some(by_slot);
        CATALOG_STATE.store(2, Ordering::Release);
    } else {
        CATALOG_STATE.store(1, Ordering::Release);
        CLASSIFY_AT.store(0, Ordering::Release);
    }
    bump();
}

/// `0` not read yet, `1` reading, `2` ready, `-1` unreadable.
pub fn catalog_state() -> i8 {
    CATALOG_STATE.load(Ordering::Acquire)
}

pub fn catalog_progress() -> usize {
    let total = CATALOG_SIZE.load(Ordering::Relaxed).max(1);
    CLASSIFY_AT.load(Ordering::Relaxed) * 100 / total
}

/// Every part the game has for a slot, from every vehicle, by name.
pub fn every_part(slot: u32, filter: &str) -> Vec<u32> {
    read_catalog();
    let guard = BY_SLOT.lock().unwrap();
    let Some(by_slot) = guard.as_ref() else { return Vec::new() };
    let Some(items) = by_slot.get(&slot) else { return Vec::new() };
    warm(items);
    let needle = filter.to_lowercase();
    let mut rows: Vec<(String, u32)> = items
        .iter()
        .filter_map(|item| {
            let name = if named(*item) {
                part_name(*item)
            } else {
                let colour = colour_of(*item);
                if colour < 0 {
                    return None;
                }
                colour_words((colour >> 16) & 0xFF, (colour >> 8) & 0xFF, colour & 0xFF)
            };
            if !needle.is_empty() && !name.to_lowercase().contains(&needle) {
                return None;
            }
            Some((name, *item))
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, item)| item).collect()
}

// ---------------------------------------------------------------- Wheels & Tires

static BULLETPROOF: AtomicBool = AtomicBool::new(false);
static BULLETPROOF_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn bulletproof() -> bool {
    BULLETPROOF.load(Ordering::Relaxed)
}

pub fn set_bulletproof(on: bool) {
    BULLETPROOF.store(on, Ordering::Relaxed);
    if !on {
        on_game(|| {
            if let Some(v) = vehmods::vehicle() {
                native(TYRES_CAN_BURST, &[v[0], v[1], 1]);
            }
        });
    }
}

pub fn fix_tyres() -> String {
    on_game(|| {
        let Some(v) = vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
        for tyre in 0..8 {
            native(TYRE_FIXED, &[v[0], v[1], tyre]);
        }
        tr("Tires fixed").into()
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

pub fn wheels_group() -> usize {
    WHEELS
}

// ---------------------------------------------------------------- the ticks

/// Messages for the menu. The script thread leaves them here rather than calling into the menu: the input thread holds
/// the menu's lock while it builds a page, and the game update waiting for that lock is the twenty-second freeze.
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note(text: String) {
    NOTES.lock().unwrap().push(text);
}

/// The script thread's tick, inside the game update: every read and every change in this module happens here, on the
/// game's own thread, and nothing here waits for another thread's lock.
pub fn script_tick() {
    tick_here();
}

/// The worker's tick: it hands the menu the messages the script thread left, and nothing else (the script thread's tick
/// does the work, so the worker never waits for a game update).
pub fn tick() {
    let notes: Vec<String> = std::mem::take(&mut *NOTES.lock().unwrap());
    for text in notes {
        crate::menu::notify(text);
    }
}

fn tick_here() {
    // The vehicle you are in: a page asked for it, or you got into another one. A read a tick at most, and only when
    // something asked for it — the shop is not read while nobody is looking at it.
    let want = WANT_CAR.swap(false, Ordering::AcqRel);
    let gap = CAR_AT.lock().unwrap().is_none_or(|t| t.elapsed() >= SNAPSHOT);
    if gap && (want || handle_changed()) {
        car_here(true);
    }
    warm_tick();
    parts_tick();
    catalog_tick();
    fits_tick();
    bulletproof_tick();
}

/// Whether the vehicle you are in is not the one the snapshot holds (getting out, into another, a spawn).
fn handle_changed() -> bool {
    let Some(v) = CAR.lock().unwrap().as_ref().map(|c| c.v) else { return false };
    vehmods::vehicle().unwrap_or([0; 2]) != v
}

/// The catalog: read once on the script thread, then classified a thousand items a frame when the game's slot native
/// and the meta disagree.
fn catalog_tick() {
    match CATALOG_STATE.load(Ordering::Acquire) {
        3 => read_catalog_here(),
        1 => classify_tick(),
        _ => {}
    }
}

fn classify_tick() {
    let Some(catalog) = vehmods::catalog() else { return };
    let at = CLASSIFY_AT.load(Ordering::Relaxed);
    if at >= catalog.len() {
        CATALOG_STATE.store(2, Ordering::Release);
        bump();
        return;
    }
    let end = (at + 1000).min(catalog.len());
    let mut add: Vec<(u32, u32)> = Vec::with_capacity(end - at);
    for entry in &catalog[at..end] {
        let slot = native(ITEM_SLOT, &[u64::from(entry.hash)]).map_or(0, |r| r[0] as u32);
        if slot != 0 && slot != entry.hash {
            add.push((slot, entry.hash));
        }
    }
    {
        let mut guard = BY_SLOT.lock().unwrap();
        let by = guard.get_or_insert_with(HashMap::new);
        for (slot, hash) in add {
            by.entry(slot).or_default().push(hash);
        }
    }
    CLASSIFY_AT.store(end, Ordering::Relaxed);
    bump();
    if end >= catalog.len() {
        CATALOG_STATE.store(2, Ordering::Release);
        bump();
    }
}

/// Checks the fits whose 0.4 s are up and retries a refused one with the game's own add.
fn fits_tick() {
    if SHOP.lock().unwrap().pending.is_empty() {
        return;
    }
    let now = Instant::now();
    let due: Vec<Pending> = {
        let mut s = SHOP.lock().unwrap();
        let mut due = Vec::new();
        let mut keep = Vec::with_capacity(s.pending.len());
        for p in s.pending.drain(..) {
            if now >= p.at { due.push(p) } else { keep.push(p) }
        }
        s.pending = keep;
        due
    };
    if due.is_empty() {
        return;
    }
    for p in due {
        if !exists(p.v) {
            finish(p.batch, false);
            continue;
        }
        let got = read_slot(p.v, p.slot).unwrap_or(0);
        let took = if p.item == 0 { got == 0 } else { got == p.item };
        if !took && p.item != 0 && !p.added && game_add(p.v, p.item) {
            let mut s = SHOP.lock().unwrap();
            s.pending.push(Pending { at: now + Duration::from_millis(400), added: true, ..p });
            continue;
        }
        if !took && p.batch == 0 {
            crate::log!(
                "mod shop: fit refused: {} ({:08X}), the slot holds {:08X}",
                slot_name(p.slot),
                p.item,
                got
            );
            let mut s = SHOP.lock().unwrap();
            if !s.said_refused {
                s.said_refused = true;
                drop(s);
                note(format!(
                    "{} {}",
                    tr("The game didn't take this part on this vehicle:"),
                    part_name(p.item)
                ));
                finish(p.batch, false);
                continue;
            }
        }
        finish(p.batch, took);
    }
    stale();
}

/// Bulletproof Tires, on whatever you drive (twice a second).
fn bulletproof_tick() {
    if !bulletproof() {
        return;
    }
    let mut at = BULLETPROOF_AT.lock().unwrap();
    let now = Instant::now();
    if at.is_none_or(|t| now >= t) {
        *at = Some(now + Duration::from_millis(500));
        if let Some(v) = vehmods::vehicle() {
            native(TYRES_CAN_BURST, &[v[0], v[1], 0]);
        }
    }
}

/// Drops the caches the pages keep, so a new vehicle's slots are read again.
pub fn forget_car() {
    *CAR.lock().unwrap() = None;
    *CAR_AT.lock().unwrap() = None;
    *COLOURS.lock().unwrap() = None;
    *BY_SLOT.lock().unwrap() = None;
    *MODEL_PARTS.lock().unwrap() = None;
    *WARM.lock().unwrap() = None;
    *PARTS_WANT.lock().unwrap() = None;
    CATALOG_STATE.store(0, Ordering::Release);
    bump();
}

/// The catalog item definition of a part, for a saved vehicle putting its loose parts back.
pub fn def_of(item: u32) -> Option<u64> {
    catalog_def(item)
}

/// The slots Kerosene changed on the vehicle you are in, as they were (Saved Vehicles and Back to Stock).
pub fn stock_items() -> Vec<(u32, u32)> {
    let v = car(false).v;
    STOCK
        .lock()
        .unwrap()
        .iter()
        .find(|s| s.v == v)
        .map(|s| s.items.iter().map(|(k, i)| (*k, *i)).collect())
        .unwrap_or_default()
}

/// Puts one saved slot back without a menu page (Saved Vehicles restores on the worker).
pub fn restore_slot(v: Entity, slot: u32, item: u32) -> bool {
    on_game(move || {
        let done = fit_now(v, slot, item, true);
        stale();
        done
    })
    .unwrap_or(false)
}

/// Every slot the game lists for a vehicle, with the part in it.
pub fn slot_snapshot(v: Entity) -> Option<Vec<(u32, u32)>> {
    on_game(move || {
        let info = vehmods::inspect(v)?;
        let slots = vehmods::slot_list(info)?;
        Some(slots.into_iter().map(|s| (s, read_slot(v, s).unwrap_or(0))).collect())
    })
    .flatten()
}

/// Every part fitted to a vehicle, including parts outside any slot.
pub fn fitted(v: Entity) -> Vec<u32> {
    on_game(move || {
        vehmods::inspect(v)
            .and_then(vehmods::parts)
            .map(|p| p.into_iter().map(|x| x.hash).collect())
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

/// Fits a part the kit doesn't sell, with the game's own add routine.
pub fn add_loose(v: Entity, item: u32) -> bool {
    on_game(move || {
        let done = game_add(v, item);
        stale();
        done
    })
    .unwrap_or(false)
}
