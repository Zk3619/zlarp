//! Kerosene 0.11.1 Saved Vehicles (`vsaved`): the vehicle you are in, 1:1, in a slot, and back any time.
//!
//! A slot holds the model, its key and its mod kit; the preset Kerosene put on it; every slot the game lists for it with
//! the part in it (an empty slot as 0, so a part the new car brings that the saved one didn't have comes off); and every
//! part fitted, so a part outside any slot (a police preset's light bar) is put back too.
//! Spawning uses the Spawner (its placement and its rules), then restores on the job thread: the preset, every slot as
//! saved (the mod shop's fit, the game's own add for a part the kit doesn't list), and the loose parts.
//! Slots: 10 to start, 10 more at a time, up to 200 (as Saved NPCs).
use crate::lang::tr;
use crate::locate::Game;
use std::sync::{Mutex, OnceLock};

const START: usize = 10;
const MAX: usize = 200;

#[derive(Clone, Default)]
pub struct Saved {
    pub name: String,
    pub model: String,
    pub key: u64,
    pub kit: u32,
    pub preset: u32,
    pub slots: Vec<(u32, u32)>,
    pub parts: Vec<u32>,
}

struct Store {
    count: usize,
    slots: Vec<Option<Saved>>,
    loaded: bool,
}

static STORE: Mutex<Store> = Mutex::new(Store { count: START, slots: Vec::new(), loaded: false });

fn path() -> Option<std::path::PathBuf> {
    crate::log::beside("vehicles_saved.ini")
}

fn clean(text: &str) -> String {
    text.chars()
        .map(|c| if c == '|' || c == '\r' || c == '\n' { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

fn encode(s: &Saved) -> String {
    let slots = s
        .slots
        .iter()
        .map(|(slot, part)| format!("{slot:X}:{part:X}"))
        .collect::<Vec<_>>()
        .join(",");
    let parts = s.parts.iter().map(|p| format!("{p:X}")).collect::<Vec<_>>().join(",");
    format!(
        "{}|{}|{:016X}|{:08X}|{:08X}|-1.00|{}|{}",
        clean(&s.name),
        s.model,
        s.key,
        s.kit,
        s.preset,
        slots,
        parts
    )
}

fn decode(line: &str) -> Option<Saved> {
    let f: Vec<&str> = line.split('|').collect();
    if f.len() < 3 {
        return None;
    }
    let key = u64::from_str_radix(f[2].trim(), 16).ok()?;
    if key == 0 {
        return None;
    }
    let mut s = Saved {
        name: f[0].trim().to_string(),
        model: f[1].trim().to_string(),
        key,
        ..Saved::default()
    };
    if let Some(v) = f.get(3) {
        s.kit = u32::from_str_radix(v.trim(), 16).unwrap_or(0);
    }
    if let Some(v) = f.get(4) {
        s.preset = u32::from_str_radix(v.trim(), 16).unwrap_or(0);
    }
    if let Some(v) = f.get(6) {
        for pair in v.split(',') {
            let Some((slot, part)) = pair.split_once(':') else { continue };
            let (Ok(slot), Ok(part)) =
                (u32::from_str_radix(slot.trim(), 16), u32::from_str_radix(part.trim(), 16))
            else {
                continue;
            };
            if slot != 0 {
                s.slots.push((slot, part));
            }
        }
    }
    if let Some(v) = f.get(7) {
        for part in v.split(',') {
            if let Ok(part) = u32::from_str_radix(part.trim(), 16)
                && part != 0
            {
                s.parts.push(part);
            }
        }
    }
    Some(s)
}

fn load() {
    let mut st = STORE.lock().unwrap();
    if st.loaded {
        return;
    }
    st.loaded = true;
    let Some(p) = path() else { return };
    let Ok(text) = crate::remember::read_to_string(p) else { return };
    let mut count = START;
    let mut slots: Vec<Option<Saved>> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim();
        let value = value.trim();
        if key == "count" {
            count = value.parse::<usize>().unwrap_or(START).clamp(START, MAX);
            continue;
        }
        let Some(index) = key.strip_prefix("slot.") else { continue };
        let Ok(index) = index.parse::<usize>() else { continue };
        if index == 0 || index > MAX {
            continue;
        }
        if slots.len() < index {
            slots.resize(index, None);
        }
        slots[index - 1] = decode(value);
    }
    st.count = count;
    st.slots = slots;
    st.slots.resize(count, None);
}

fn write_file() {
    let st = STORE.lock().unwrap();
    let Some(p) = path() else { return };
    let mut text = String::from(
        "# Kerosene saved vehicles (Vehicle > Saved Vehicles): slot.N = name|model|key|kit|preset|dirt|slot:part,...|part,...\n\
         # Hashes in hex. An empty slot is slot:0. count = how many slots the page shows (10 to 200).\n",
    );
    text.push_str(&format!("count={}\n", st.count));
    for (i, slot) in st.slots.iter().enumerate() {
        if let Some(s) = slot {
            text.push_str(&format!("slot.{}={}\n", i + 1, encode(s)));
        }
    }
    let _ = crate::remember::write(p, text);
}

pub fn count() -> usize {
    load();
    STORE.lock().unwrap().count
}

pub fn used() -> usize {
    load();
    STORE.lock().unwrap().slots.iter().filter(|s| s.is_some()).count()
}

pub fn get(index: usize) -> Option<Saved> {
    load();
    STORE.lock().unwrap().slots.get(index).cloned().flatten()
}

pub fn label(index: usize) -> String {
    get(index).map_or_else(|| tr("Empty").into(), |s| s.name.clone())
}

pub fn value(index: usize) -> String {
    get(index).map_or_else(String::new, |s| {
        format!("{} {} / {} {}", s.slots.len(), tr("Slots"), s.parts.len(), tr("Parts"))
    })
}

pub fn add_slots() -> String {
    load();
    let mut st = STORE.lock().unwrap();
    if st.count >= MAX {
        return format!("{} ({MAX})", tr("All slots"));
    }
    let next = (st.count + 10).min(MAX);
    st.count = next;
    st.slots.resize(next, None);
    drop(st);
    write_file();
    tr("Slots added").into()
}

/// The model name the game's catalog uses for a hash.
fn model_name(model: u64) -> Option<&'static str> {
    include_str!("../data/vehicles.txt").lines().find_map(|line| {
        let mut f = line.split_whitespace();
        let hash = u64::from_str_radix(f.next()?, 16).ok()?;
        (hash == model).then(|| f.next()).flatten()
    })
}

/// What the vehicle you are in is, every part of it.
fn capture() -> Result<Saved, String> {
    let Some(h) = crate::vehmods::vehicle() else { return Err(tr("Get in a vehicle first").into()) };
    let Some(info) = crate::vehmods::inspect(h) else {
        return Err(tr("The parts list can't be read on this game build (1.0.2.1 only)").into());
    };
    let model = crate::scriptthread::native(0x6DEF_2C9A_2589_560C, &h).map_or(0, |r| r[0]);
    let name = crate::vehicle_shop::car_name();
    let mut s = Saved {
        name: if name.is_empty() { format!("{model:016X}") } else { name },
        model: model_name(model).unwrap_or_default().to_string(),
        key: model,
        kit: info.kit,
        preset: crate::vehmods::remembered(h),
        ..Saved::default()
    };
    s.slots = crate::vehicle_shop::slot_snapshot(h).unwrap_or_default();
    s.parts = crate::vehicle_shop::fitted(h);
    Ok(s)
}

pub fn save(index: usize, name: &str) -> String {
    load();
    let mut s = match capture() {
        Ok(s) => s,
        Err(e) => return e,
    };
    if !name.trim().is_empty() {
        s.name = clean(name);
    }
    // Kerosene 0.11.1: say how much went in, not just that it did.
    let counted = format!("{} ({} {}, {} {})", tr("Vehicle saved"), s.slots.len(), tr("Slots"), s.parts.len(), tr("Parts"));
    if index == usize::MAX {
        // Save Current As: the first empty slot, or the last one when they are all taken.
        let mut st = STORE.lock().unwrap();
        let at = st.slots.iter().position(|x| x.is_none()).unwrap_or(st.count.saturating_sub(1));
        if st.slots.len() <= at {
            st.slots.resize(at + 1, None);
        }
        st.slots[at] = Some(s);
        drop(st);
        write_file();
        return counted;
    }
    let mut st = STORE.lock().unwrap();
    if index < st.slots.len() {
        st.slots[index] = Some(s);
    }
    drop(st);
    write_file();
    counted
}

pub fn rename(index: usize, name: &str) -> String {
    load();
    let mut st = STORE.lock().unwrap();
    match st.slots.get_mut(index).and_then(|s| s.as_mut()) {
        Some(s) => {
            if !name.trim().is_empty() {
                s.name = clean(name);
            }
        }
        None => return tr("Empty").into(),
    }
    drop(st);
    write_file();
    tr("Saved").into()
}

pub fn delete(index: usize) -> String {
    load();
    let mut st = STORE.lock().unwrap();
    if index >= st.slots.len() {
        return tr("Empty").into();
    }
    st.slots[index] = None;
    drop(st);
    write_file();
    tr("Deleted").into()
}

/// Puts a saved vehicle's preset and parts on a car of its model. Waits frames between the steps.
fn restore(g: &Game, v: u64, s: &Saved) -> usize {
    let base = g.base;
    let h = crate::scriptthread::call(move || crate::scriptthread::handle_of(base, v)).unwrap_or([0; 2]);
    if h == [0; 2] {
        return 0;
    }
    if s.preset != 0 {
        crate::vehmods::apply_preset(h, s.preset);
        crate::nap(std::time::Duration::from_millis(60));
    }
    let mut took = 0;
    for (slot, part) in &s.slots {
        if crate::vehicle_shop::restore_slot(h, *slot, *part) {
            took += 1;
        }
        if !crate::nap(std::time::Duration::from_millis(20)) {
            return took;
        }
    }
    // A part outside any slot (a police preset's light bar) is put back with the game's own add routine.
    let fitted = crate::vehicle_shop::fitted(h);
    for part in &s.parts {
        if !fitted.contains(part) && crate::vehicle_shop::add_loose(h, *part) {
            took += 1;
        }
    }
    took
}

pub fn spawn(g: &Game, index: usize) -> String {
    let Some(s) = get(index) else { return tr("Empty").into() };
    let msg = crate::vehicle_spawn::spawn_mode(g, s.key, &s.name, s.preset != 0);
    let v = crate::vehicle_spawn::SPAWNED_NOW.load(std::sync::atomic::Ordering::Relaxed);
    if v == 0 {
        return msg;
    }
    let took = restore(g, v, &s);
    format!("{}: {} / {}", msg, took, s.slots.len())
}

/// Puts a saved vehicle's parts on the vehicle you are in, when it is the same model.
pub fn apply_current(g: &Game, index: usize) -> String {
    let Some(s) = get(index) else { return tr("Empty").into() };
    let Some(h) = crate::vehmods::vehicle() else { return tr("Get in a vehicle first").into() };
    let Some(v) = crate::vehmods::entity(h) else { return tr("Vehicle not found").into() };
    let model = crate::scriptthread::native(0x6DEF_2C9A_2589_560C, &h).map_or(0, |r| r[0]);
    if model != s.key {
        return tr("This vehicle isn't the saved one's model").into();
    }
    let took = restore(g, v, &s);
    format!("{}: {} / {}", tr("Applied"), took, s.slots.len())
}

static UNUSED: OnceLock<()> = OnceLock::new();

/// Kept so the module keeps its own lifetime; nothing to initialise.
pub fn init() {
    UNUSED.get_or_init(|| ());
    load();
}
