//! Kerosene 0.12.0 Spawn by Hash, native Rust port.
//!
//! One box takes what you type: a 32-bit item hash (0x8AB4E6C3), a 64-bit model key (16 hex digits or a decimal),
//! a signed decimal hash, or a name. Type is Auto (the game is asked what it is) or one kind forced. What it found
//! is named before anything happens, and only the actions that kind has are offered, each through the path the rest
//! of the trainer already uses for it:
//!   Vehicle   the Vehicle Spawner's spawn (its rules: Despawn Previous, Spawn Inside, No Trackers)
//!   Ped       the Ped Spawner's spawn, or Model Changer's change
//!   Object    a prop on the ground in front of you, frozen if asked, deleted from here
//!   Clothing  the Wardrobe's own path on Jason / Lucia, the live look on anyone else
//!   Part      the Mod Shop's fit, in the slot the game names for it
//!   Weapon    the Weapons page's give
//!   Preset    a vehicle preset on the car you're in
//! Recent: the last 20 used, in `spawn_by_hash.ini` (same format as Kerosene's).
use crate::{
    lang::tr,
    locate::Game,
    mem::read,
    scriptthread::{self as st, native},
};
use std::{
    collections::BTreeMap,
    sync::Mutex,
};

pub const AUTO: i32 = 0;
pub const VEH: i32 = 1;
pub const PED: i32 = 2;
pub const OBJ: i32 = 3;
pub const CLOTH: i32 = 4;
pub const PART: i32 = 5;
pub const WEAP: i32 = 6;
pub const PRESET: i32 = 7;

pub const NAMES: [&str; 8] = [
    "Auto",
    "Vehicle",
    "Ped / Character",
    "Object / Prop",
    "Clothing & Accessory",
    "Vehicle Part",
    "Weapon",
    "Vehicle Preset",
];
pub const SHORT: [&str; 8] = [
    "",
    "Vehicle",
    "Ped",
    "Object",
    "Clothing",
    "Vehicle Part",
    "Weapon",
    "Vehicle Preset",
];

const RECENT_MOST: usize = 20;
const RESULTS_PER_LIST: usize = 40;
const LOADED_MOST: usize = 256;

const IS_MODEL_A_PED: u64 = 0x292E_8225_3C0F_6216;
const IS_MODEL_A_VEHICLE: u64 = 0xD218_24F5_CAB0_9D98;
const IS_MODEL_VALID: u64 = 0xF848_F103_C6D3_7271;
const IS_WEAPON_VALID: u64 = 0xA30C_CB4C_6C83_8EE9;
const FREEZE_ENTITY_POSITION: u64 = 0x294E_68AB_8261_0485;
const PLACE_OBJECT_ON_GROUND_PROPERLY: u64 = 0x11DF_055C_A757_AF15;

pub fn is_model(kind: i32) -> bool {
    matches!(kind, VEH | PED | OBJ)
}

// ---- what was typed ---------------------------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Empty,
    Bad,
    Number,
    Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub form: Form,
    pub value: u64,
    pub wide: bool,
    pub name: String,
}

impl Default for Parsed {
    fn default() -> Self {
        Parsed {
            form: Form::Empty,
            value: 0,
            wide: false,
            name: String::new(),
        }
    }
}

/// 0x / 0X hex; plain hex with a letter a-f; digits: 8 or 16 of them are hex (the way hashes are printed), a minus
/// sign or any other length is decimal; anything else is a name. Quotes, commas and spaces around it are dropped.
pub fn parse(s: &str) -> Parsed {
    let mut s = s.trim().to_string();
    while s
        .chars()
        .last()
        .is_some_and(|c| matches!(c, ',' | ';' | '"' | '\''))
    {
        s.pop();
    }
    while s
        .chars()
        .next()
        .is_some_and(|c| matches!(c, '"' | '\'' | '#'))
    {
        s.remove(0);
    }
    let s = s.trim();
    if s.is_empty() {
        return Parsed::default();
    }
    let hex_value = |d: &str| -> Parsed {
        if d.is_empty() || d.len() > 16 || !d.chars().all(|c| c.is_ascii_hexdigit()) {
            return Parsed {
                form: Form::Bad,
                ..Parsed::default()
            };
        }
        Parsed {
            form: Form::Number,
            value: u64::from_str_radix(d, 16).unwrap_or(0),
            wide: d.len() > 8,
            name: String::new(),
        }
    };
    if s.len() > 1 && (s.starts_with("0x") || s.starts_with("0X")) {
        return hex_value(&s[2..]);
    }
    let neg = s.starts_with('-');
    let body = if neg { &s[1..] } else { s };
    let all_hex = !body.is_empty() && body.chars().all(|c| c.is_ascii_hexdigit());
    let all_digits = !body.is_empty() && body.chars().all(|c| c.is_ascii_digit());
    if !neg && all_hex && !all_digits {
        return hex_value(body);
    }
    if !neg && all_digits && (body.len() == 8 || body.len() == 16) {
        return hex_value(body);
    }
    if all_digits && body.len() <= 20 {
        if neg {
            let Ok(v) = s.parse::<i64>() else {
                return Parsed {
                    form: Form::Bad,
                    ..Parsed::default()
                };
            };
            let wide = v < i64::from(i32::MIN);
            return Parsed {
                form: Form::Number,
                value: if wide { v as u64 } else { u64::from(v as i32 as u32) },
                wide,
                name: String::new(),
            };
        }
        let Ok(v) = s.parse::<u64>() else {
            return Parsed {
                form: Form::Bad,
                ..Parsed::default()
            };
        };
        return Parsed {
            form: Form::Number,
            value: v,
            wide: v > 0xFFFF_FFFF,
            name: String::new(),
        };
    }
    Parsed {
        form: Form::Name,
        value: 0,
        wide: false,
        name: s.to_string(),
    }
}

pub fn hex_of(v: u64, wide: bool) -> String {
    if wide {
        format!("0x{v:016X}")
    } else {
        format!("0x{:08X}", v as u32)
    }
}

// ---- what it is ---------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Found {
    pub kind: i32,
    pub value: u64,
    pub label: String,
    pub detail: String,
    pub why: String,
    pub known: bool,
}

impl Default for Found {
    fn default() -> Self {
        Found {
            kind: AUTO,
            value: 0,
            label: String::new(),
            detail: String::new(),
            why: String::new(),
            known: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultItem {
    pub kind: i32,
    pub value: u64,
    pub label: String,
}

#[derive(Clone)]
struct State {
    text: String,
    kind: i32,
    found: Found,
    results: Vec<ResultItem>,
    recent: Vec<ResultItem>,
    recent_loaded: bool,
    loaded_kind: BTreeMap<u64, i32>,
    objects: Vec<u64>,
    freeze: bool,
    selected: String,
    car: String,
}

const NO_FOUND: Found = Found {
    kind: AUTO,
    value: 0,
    label: String::new(),
    detail: String::new(),
    why: String::new(),
    known: true,
};

static STATE: Mutex<State> = Mutex::new(State {
    text: String::new(),
    kind: AUTO,
    found: NO_FOUND,
    results: Vec::new(),
    recent: Vec::new(),
    recent_loaded: false,
    loaded_kind: BTreeMap::new(),
    objects: Vec::new(),
    freeze: true,
    selected: String::new(),
    car: String::new(),
});

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

// ---- Recent file --------------------------------------------------------------------------------------------------
fn recent_path() -> Option<std::path::PathBuf> {
    crate::log::beside("spawn_by_hash.ini")
}

fn recent_text(recent: &[ResultItem]) -> String {
    let mut text =
        String::from("# Kerosene: Spawner > Spawn by Hash, the last ones used (type|hash|name)\n");
    for (i, r) in recent.iter().enumerate() {
        text.push_str(&format!(
            "recent.{i}={}|{}|{}\n",
            r.kind,
            hex_of(r.value, is_model(r.kind)),
            r.label
        ));
    }
    text
}

fn parse_recent(text: &str) -> Vec<ResultItem> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !key.trim().starts_with("recent.") {
            continue;
        }
        let mut parts = value.splitn(3, '|');
        let (Some(k), Some(h), Some(label)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let Ok(kind) = k.trim().parse::<i32>() else {
            continue;
        };
        if !(VEH..=PRESET).contains(&kind) {
            continue;
        }
        let p = parse(h);
        if p.form != Form::Number {
            continue;
        }
        out.push(ResultItem {
            kind,
            value: p.value,
            label: label.to_string(),
        });
        if out.len() >= RECENT_MOST {
            break;
        }
    }
    out
}

pub fn ensure_recent() {
    if lock().recent_loaded {
        return;
    }
    let items = recent_path()
        .and_then(|p| crate::remember::read_to_string(p).ok())
        .map(|t| parse_recent(&t))
        .unwrap_or_default();
    let mut s = lock();
    if !s.recent_loaded {
        s.recent_loaded = true;
        s.recent = items;
    }
}

fn save_recent(recent: &[ResultItem]) {
    if let Some(path) = recent_path()
        && let Err(e) = crate::remember::write(&path, recent_text(recent))
    {
        crate::log!("spawn by hash: could not write {}: {e}", path.display());
    }
}

fn remember(kind: i32, value: u64, label: &str) {
    ensure_recent();
    let recent = {
        let mut s = lock();
        s.recent.retain(|r| !(r.kind == kind && r.value == value));
        s.recent.insert(
            0,
            ResultItem {
                kind,
                value,
                label: label.to_string(),
            },
        );
        s.recent.truncate(RECENT_MOST);
        s.recent.clone()
    };
    save_recent(&recent);
}

// ---- model kinds ---------------------------------------------------------------------------------------------------
fn kind_by_native(key: u64) -> Option<i32> {
    st::call(move || {
        let yes = |id: u64| native(id, &[key]).is_some_and(|r| r[0] & 0xff != 0);
        if yes(IS_MODEL_A_VEHICLE) {
            Some(VEH)
        } else if yes(IS_MODEL_A_PED) {
            Some(PED)
        } else if yes(IS_MODEL_VALID) {
            Some(OBJ)
        } else {
            None
        }
    })
    .flatten()
}

fn cached_kind(key: u64) -> Option<i32> {
    lock().loaded_kind.get(&key).copied()
}

fn store_kind(key: u64, kind: i32) {
    let mut s = lock();
    if s.loaded_kind.len() >= LOADED_MOST {
        s.loaded_kind.clear();
    }
    s.loaded_kind.insert(key, kind);
}

fn name_model(f: &mut Found) {
    match f.kind {
        VEH => {
            if let Some(n) = crate::car::vehicle_label(f.value) {
                f.label = crate::lang::text(n);
                return;
            }
        }
        PED => {
            if let Some((_, model_name)) = crate::people::models().iter().find(|(k, _)| *k == f.value)
            {
                f.label = crate::people::name_of_key(f.value);
                f.detail = match crate::people::catalog_details(f.value) {
                    Some((category, _)) => format!("{} ({})", model_name, tr(category)),
                    None => model_name.clone(),
                };
                return;
            }
        }
        _ => {}
    }
    f.known = false;
    f.label = hex_of(f.value, true);
}

enum ModelOutcome {
    Resolved,
    WrongKind,
    Missing,
}

fn resolve_model(g: &Game, key: u64, want: i32, f: &mut Found, may_load: bool) -> ModelOutcome {
    let mut is = kind_by_native(key).unwrap_or(AUTO);
    if is == AUTO {
        if let Some(k) = cached_kind(key) {
            is = k;
        } else if may_load {
            let known = crate::spawn::model_by_hash(g, key);
            let k = if let Some(model) = known {
                crate::spawn::ensure_loaded(g, model);
                kind_by_native(key).unwrap_or(AUTO)
            } else {
                AUTO
            };
            store_kind(key, k);
            is = k;
        }
    }
    f.value = key;
    if is == AUTO {
        f.why = tr("The game has no model with this key.").into();
        return ModelOutcome::Missing;
    }
    if want != AUTO && want != is {
        let have = tr(SHORT[is as usize]).to_lowercase();
        let asked = tr(SHORT[want as usize]).to_lowercase();
        f.why = crate::lang::format_text(
            "That's a %s, not a %s: Type Auto takes it as what it is.",
            &[&have, &asked],
        );
        return ModelOutcome::WrongKind;
    }
    f.kind = is;
    name_model(f);
    ModelOutcome::Resolved
}

// ---- item kinds ----------------------------------------------------------------------------------------------------
fn clothing_item(h: u32) -> Option<&'static crate::wardrobe::Item> {
    crate::wardrobe::items().iter().find(|i| i.id == h)
}

fn weapon_valid(h: u32) -> bool {
    st::call(move || {
        native(IS_WEAPON_VALID, &[u64::from(h)]).is_some_and(|r| r[0] & 0xff != 0)
    })
    .unwrap_or(false)
}

fn resolve_item(g: &Game, h: u32, want: i32, f: &mut Found) -> bool {
    let clothing = |forced: bool, f: &mut Found| -> bool {
        if let Some(item) = clothing_item(h) {
            f.kind = CLOTH;
            f.known = true;
            f.label = crate::wardrobe::label(item);
            f.detail = crate::wardrobe::categories()
                .get(item.category)
                .map_or(String::new(), |c| tr(*c).to_string());
            true
        } else if forced {
            f.kind = CLOTH;
            f.known = false;
            f.label = hex_of(u64::from(h), false);
            f.why = tr("Not in Kerosene's lists: the game decides when you put it on (a piece made for the other body won't go on).").into();
            true
        } else {
            false
        }
    };
    let part = |f: &mut Found| -> bool {
        let Some(&slot) = crate::spawn::item_slots(g).get(&h) else {
            return false;
        };
        f.kind = PART;
        f.known = crate::vehicle_shop::named_part(h);
        f.label = crate::vehicle_shop::part_name(h);
        f.detail = crate::vehicle_shop::slot_name(slot);
        true
    };
    let weapon = |f: &mut Found| -> bool {
        if let Some(w) = crate::weapons::all().iter().find(|w| w.hash == h) {
            f.kind = WEAP;
            let label = crate::weapons::label(w);
            f.known = !label.is_empty();
            f.label = if f.known {
                label
            } else {
                hex_of(u64::from(h), false)
            };
            return true;
        }
        if weapon_valid(h) {
            f.kind = WEAP;
            f.known = false;
            f.label = hex_of(u64::from(h), false);
            return true;
        }
        false
    };
    f.value = u64::from(h);
    match want {
        CLOTH => clothing(true, f),
        PART => {
            if part(f) {
                true
            } else {
                f.why = tr("The game has no vehicle part with this hash.").into();
                false
            }
        }
        WEAP => {
            if weapon(f) {
                true
            } else {
                f.why = tr("The game has no weapon with this hash.").into();
                false
            }
        }
        PRESET => {
            f.kind = PRESET;
            f.known = false;
            f.label = hex_of(u64::from(h), false);
            f.why = tr("Presets are checked when applied: get in the vehicle it's for.").into();
            true
        }
        _ => {
            if clothing(false, f) || weapon(f) || part(f) {
                true
            } else {
                f.why = tr("Kerosene doesn't know this hash and the game says it's no weapon or vehicle part. Pick a Type to try it anyway (Clothing & Accessory: pieces outside Kerosene's lists still go on).").into();
                false
            }
        }
    }
}

// ---- search by name ------------------------------------------------------------------------------------------------
fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn words_match(words: &[String], fields: &[&str]) -> bool {
    !words.is_empty()
        && words.iter().all(|w| {
            fields
                .iter()
                .any(|f| f.to_lowercase().contains(w.as_str()))
        })
}

fn vehicle_catalog() -> &'static [(u64, String, String)] {
    static V: std::sync::OnceLock<Vec<(u64, String, String)>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        crate::props::data_text("vehicles.txt")
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let hash = u64::from_str_radix(l.split(' ').next()?, 16).ok()?;
                let name = l.split(' ').nth(1)?.to_string();
                let title = l
                    .split_once(" title=")
                    .map_or(name.clone(), |(_, t)| t.trim().to_string());
                Some((hash, name, title))
            })
            .collect()
    })
}

fn search(text: &str, want: i32) -> Vec<ResultItem> {
    let mut out = Vec::new();
    let words = words_of(text);
    if want == AUTO || want == CLOTH {
        let mut n = 0;
        for item in crate::wardrobe::items() {
            if n >= RESULTS_PER_LIST {
                break;
            }
            let shown = crate::wardrobe::label(item);
            let translated = tr(item.name);
            if words_match(&words, &[&shown, item.name, item.variant, translated]) {
                out.push(ResultItem {
                    kind: CLOTH,
                    value: u64::from(item.id),
                    label: shown,
                });
                n += 1;
            }
        }
    }
    if want == AUTO || want == WEAP {
        let mut n = 0;
        for w in crate::weapons::all() {
            if n >= RESULTS_PER_LIST {
                break;
            }
            let shown = crate::weapons::label(w);
            if words_match(&words, &[&shown, w.name]) {
                out.push(ResultItem {
                    kind: WEAP,
                    value: u64::from(w.hash),
                    label: shown,
                });
                n += 1;
            }
        }
    }
    if want == AUTO || want == PART {
        for (h, shown) in crate::vehicle_shop::find_parts(text, RESULTS_PER_LIST) {
            out.push(ResultItem {
                kind: PART,
                value: u64::from(h),
                label: shown,
            });
        }
    }
    if want == AUTO || want == VEH || want == PED {
        let mut n = 0;
        if want == AUTO || want == VEH {
            for (hash, name, title) in vehicle_catalog() {
                if n >= RESULTS_PER_LIST {
                    break;
                }
                let shown = crate::lang::text(title);
                if !words_match(&words, &[&shown, title, name]) {
                    continue;
                }
                if out.iter().any(|r| r.kind == VEH && r.value == *hash) {
                    continue;
                }
                out.push(ResultItem {
                    kind: VEH,
                    value: *hash,
                    label: shown,
                });
                n += 1;
            }
        }
        if want == AUTO || want == PED {
            let mut peds = 0;
            for (key, name) in crate::people::models() {
                if peds >= RESULTS_PER_LIST {
                    break;
                }
                if name == "?" {
                    continue;
                }
                let shown = crate::people::name_of_key(*key);
                if !words_match(&words, &[&shown, name]) {
                    continue;
                }
                if out.iter().any(|r| r.kind == PED && r.value == *key) {
                    continue;
                }
                out.push(ResultItem {
                    kind: PED,
                    value: *key,
                    label: shown,
                });
                peds += 1;
            }
        }
    }
    out
}

// ---- resolution ----------------------------------------------------------------------------------------------------
fn resolve_now(g: &Game, text: &str, want: i32) -> (Found, Vec<ResultItem>) {
    let mut found = Found::default();
    let mut results = Vec::new();
    let p = parse(text);
    match p.form {
        Form::Empty => return (found, results),
        Form::Bad => {
            found.why = tr("That's not a hash: use 0x and up to 16 hex digits (0x8AB4E6C3), a decimal number, or a name.").into();
            return (found, results);
        }
        Form::Number => {
            if is_model(want) && !p.wide {
                found.why = tr("Vehicles, peds and objects use 16-digit model keys (0x...16 digits), or type the model's name.").into();
                return (found, results);
            }
            if !is_model(want) && want != AUTO && p.wide {
                found.why = tr("Clothing, parts, weapons and presets use 8-digit hashes; a 16-digit key is a model.").into();
                return (found, results);
            }
            if p.wide {
                let _ = resolve_model(g, p.value, want, &mut found, true);
            } else {
                resolve_item(g, p.value as u32, want, &mut found);
            }
            return (found, results);
        }
        Form::Name => {}
    }
    let name = p.name;
    let model_like = if name.contains(' ') {
        false
    } else {
        name.chars().any(|c| c == '_' || c.is_ascii_digit())
    };
    let mut model_missing: Option<Found> = None;
    if want == AUTO || is_model(want) {
        let mut f = Found::default();
        let key = crate::addons::model_key(&name);
        match resolve_model(g, key, want, &mut f, model_like) {
            ModelOutcome::Resolved => {
                if f.kind != AUTO && !f.known {
                    f.label = name.to_lowercase();
                }
                return (f, results);
            }
            ModelOutcome::WrongKind => return (f, results),
            ModelOutcome::Missing => model_missing = Some(f),
        }
    }
    if want == AUTO || want == CLOTH || want == PART || want == WEAP {
        let mut f = Found::default();
        let h = crate::garage::joaat(&name);
        let hit = if want == CLOTH {
            clothing_item(h).is_some() && resolve_item(g, h, CLOTH, &mut f)
        } else {
            resolve_item(g, h, want, &mut f)
        };
        if hit {
            return (f, results);
        }
    }
    results = search(&name, want);
    if results.len() == 1 {
        let r = results.remove(0);
        let mut f = Found::default();
        if is_model(r.kind) {
            let _ = resolve_model(g, r.value, r.kind, &mut f, true);
        } else {
            resolve_item(g, r.value as u32, r.kind, &mut f);
        }
        return (f, Vec::new());
    }
    if results.is_empty() {
        if is_model(want)
            && let Some(f) = model_missing
        {
            return (f, results);
        }
        found.why = tr("Nothing by that name: check the spelling, or paste its hash.").into();
    } else {
        let n = results.len().to_string();
        found.why = crate::lang::format_text("%zu matches: pick one in Search Results.", &[&n]);
    }
    (found, results)
}

fn context(g: &Game) -> (String, String) {
    let selected = match crate::appearance::selected(*g) {
        Some((model, _)) => crate::people::name_of_key(model),
        None => tr("none").to_string(),
    };
    let car = if crate::vehicle_shop::in_vehicle() {
        let name = crate::vehicle_shop::car_name();
        if name.is_empty() {
            format!("{:016X}", crate::vehicle_shop::model_key())
        } else {
            name
        }
    } else {
        tr("not in a vehicle").to_string()
    };
    (selected, car)
}

fn refresh_context(g: &Game) {
    let (selected, car) = context(g);
    let mut s = lock();
    s.selected = selected;
    s.car = car;
}

fn resolve(g: &Game) {
    let (text, kind) = {
        let s = lock();
        (s.text.clone(), s.kind)
    };
    let (found, results) = resolve_now(g, &text, kind);
    let (selected, car) = context(g);
    let mut s = lock();
    if s.text == text && s.kind == kind {
        s.found = found;
        s.results = results;
    }
    s.selected = selected;
    s.car = car;
}

// ---- page state for the panel (cache only: no game calls) ----------------------------------------------------------
pub fn text() -> String {
    lock().text.clone()
}

pub fn kind() -> i32 {
    lock().kind
}

pub fn found_kind() -> i32 {
    lock().found.kind
}

pub fn found_text() -> String {
    let s = lock();
    if s.found.kind == AUTO {
        if s.text.is_empty() {
            return String::new();
        }
        return tr(if s.results.is_empty() {
            "nothing"
        } else {
            "several"
        })
        .into();
    }
    format!("{}: {}", tr(SHORT[s.found.kind as usize]), s.found.label)
}

pub fn found_desc() -> String {
    let s = lock();
    if s.found.kind == AUTO {
        return if s.found.why.is_empty() {
            tr("Type or paste a hash or a name above.").into()
        } else {
            s.found.why.clone()
        };
    }
    let mut d = hex_of(s.found.value, is_model(s.found.kind));
    if !s.found.detail.is_empty() {
        d.push_str(" - ");
        d.push_str(&s.found.detail);
    }
    if !s.found.why.is_empty() {
        d.push_str(". ");
        d.push_str(&s.found.why);
    }
    d
}

pub fn results() -> Vec<ResultItem> {
    lock().results.clone()
}

pub fn results_len() -> usize {
    lock().results.len()
}

pub fn recent() -> Vec<ResultItem> {
    lock().recent.clone()
}

pub fn recent_len() -> usize {
    lock().recent.len()
}

pub fn freeze() -> bool {
    lock().freeze
}

pub fn live_objects() -> usize {
    lock().objects.len()
}

pub fn selected_label() -> String {
    lock().selected.clone()
}

pub fn car_label() -> String {
    lock().car.clone()
}

/// The help line for a Search Results / Recent row.
pub fn item_help(r: &ResultItem) -> String {
    let kind = tr(SHORT[r.kind as usize]);
    let hex = hex_of(r.value, is_model(r.kind));
    crate::lang::format_text("%s, %s. Press to load it.", &[&kind, &hex])
}

// ---- state changes -------------------------------------------------------------------------------------------------
/// Fills the cached labels, loads the Recent list and resolves whatever is in the box (page open).
pub fn prime(g: &Game) {
    ensure_recent();
    refresh_context(g);
    let need = !lock().text.trim().is_empty();
    if need {
        resolve(g);
    }
    crate::feature_menu::refresh_soon();
}

pub fn set_text(g: &Game, text: &str) {
    {
        let mut s = lock();
        s.text = text.trim().to_string();
    }
    resolve(g);
}

pub fn clear_text(g: &Game) {
    {
        let mut s = lock();
        s.text.clear();
    }
    resolve(g);
}

pub fn cycle_kind(g: &Game, step: i32) {
    {
        let mut s = lock();
        s.kind = (s.kind + step).rem_euclid(NAMES.len() as i32);
    }
    resolve(g);
}

pub fn preset_kind(g: &Game, kind: i32) {
    {
        let mut s = lock();
        s.kind = kind.clamp(AUTO, PRESET);
    }
    resolve(g);
}

pub fn load_result(g: &Game, index: usize) {
    let item = { lock().results.get(index).cloned() };
    if let Some(r) = item {
        {
            let mut s = lock();
            s.text = hex_of(r.value, is_model(r.kind));
            s.kind = r.kind;
        }
        resolve(g);
    }
}

pub fn load_recent(g: &Game, index: usize) {
    ensure_recent();
    let item = { lock().recent.get(index).cloned() };
    if let Some(r) = item {
        {
            let mut s = lock();
            s.text = hex_of(r.value, is_model(r.kind));
            s.kind = r.kind;
        }
        resolve(g);
    }
}

pub fn clear_recent() {
    {
        let mut s = lock();
        s.recent_loaded = true;
        s.recent.clear();
    }
    save_recent(&[]);
}

pub fn toggle_freeze() {
    let mut s = lock();
    s.freeze = !s.freeze;
}

fn current_found(kind: i32) -> Option<Found> {
    let s = lock();
    (s.found.kind == kind).then(|| s.found.clone())
}

// ---- actions -------------------------------------------------------------------------------------------------------
pub fn spawn_vehicle(g: &Game) -> String {
    let Some(f) = current_found(VEH) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let r = crate::vehicle_spawn::spawn(g, f.value, &f.label);
    refresh_context(g);
    r
}

pub fn spawn_ped(g: &Game) -> String {
    let Some(f) = current_found(PED) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let r = match crate::people::spawn_story(g, f.value) {
        Ok(p) => {
            crate::appearance::select(f.value, p);
            crate::lang::format_text("%s spawned", &[&f.label])
        }
        Err(e) => format!("{}: {}", f.label, e),
    };
    refresh_context(g);
    r
}

pub fn become_ped(g: &Game) -> String {
    let Some(f) = current_found(PED) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let r = crate::swap::play_as(g, f.value, &f.label);
    refresh_context(g);
    r
}

pub fn spawn_object(g: &Game) -> String {
    let Some(f) = current_found(OBJ) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let failed = || {
        crate::lang::format_text(
            "%s didn't load (the game has the key, but not as something it can place)",
            &[&f.label],
        )
    };
    let Some(model) = crate::spawn::model_by_hash(g, f.value) else {
        return failed();
    };
    let Ok(ped) = crate::game::player_ped(g) else {
        return tr("no player").into();
    };
    let Some(me) = crate::game::world_position(ped) else {
        return tr("no player").into();
    };
    let Some(rot) = read::<[[f32; 4]; 3]>(ped + 0x40) else {
        return tr("no player").into();
    };
    let fwd = [rot[1][0], rot[1][1]];
    let half = crate::spawn::model_info(g, model).map_or(1.0, |mi| {
        let lo = read::<[f32; 3]>(mi + 0x30).unwrap_or([0.0; 3]);
        let hi = read::<[f32; 3]>(mi + 0x40).unwrap_or([0.0; 3]);
        let h = lo[0]
            .abs()
            .max(hi[0].abs())
            .max(lo[1].abs())
            .max(hi[1].abs());
        if h.is_finite() && h > 0.0 && h < 30.0 {
            h
        } else {
            1.0
        }
    });
    let ahead = (1.5 + half).min(30.0);
    let mut pos = [me[0] + fwd[0] * ahead, me[1] + fwd[1] * ahead, me[2]];
    if let Some(z) = crate::spawn::ground_z(g, pos[0], pos[1], pos[2])
        && (z - pos[2]).abs() < 6.0
    {
        pos[2] = z;
    }
    let dir = [-fwd[0], -fwd[1]];
    let Some(obj) = crate::spawn::spawn_model(g, model, pos, dir) else {
        return failed();
    };
    let freeze = lock().freeze;
    let base = g.base;
    st::call(move || {
        let h = st::handle_of(base, obj);
        if h[0] == 0 {
            return;
        }
        native(PLACE_OBJECT_ON_GROUND_PROPERLY, &[h[0], h[1], 0, 0]);
        if freeze {
            native(FREEZE_ENTITY_POSITION, &[h[0], h[1], 1]);
        }
    });
    {
        let mut s = lock();
        s.objects.retain(|&o| crate::spawn::entity_alive(o));
        s.objects.push(obj);
    }
    refresh_context(g);
    crate::lang::format_text("%s spawned", &[&f.label])
}

pub fn delete_objects(all: bool) -> String {
    let mut n = 0usize;
    {
        let mut s = lock();
        while let Some(o) = s.objects.pop() {
            if crate::spawn::entity_alive(o) {
                crate::spawn::release(o);
                n += 1;
            }
            if !all && n > 0 {
                break;
            }
        }
    }
    if n == 0 {
        return tr("No spawned objects to delete").into();
    }
    if n == 1 {
        crate::lang::format_text("Deleted %d object", &[&n])
    } else {
        crate::lang::format_text("Deleted %d objects", &[&n])
    }
}

pub fn wear(g: &Game) -> String {
    let Some(f) = current_found(CLOTH) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let r = crate::wardrobe::wear_id(*g, false, f.value as u32);
    refresh_context(g);
    r
}

pub fn take_off(g: &Game) -> String {
    let Some(f) = current_found(CLOTH) else {
        return String::new();
    };
    let r = crate::wardrobe::remove(*g, false, f.value as u32);
    refresh_context(g);
    r
}

pub fn wear_selected(g: &Game) -> String {
    let Some(f) = current_found(CLOTH) else {
        return String::new();
    };
    if crate::appearance::selected(*g).is_none() {
        return tr("Select a ped in the NPC Inspector first (or spawn one)").into();
    }
    remember(f.kind, f.value, &f.label);
    let r = crate::wardrobe::wear_id(*g, true, f.value as u32);
    refresh_context(g);
    r
}

pub fn fit_part(g: &Game) -> String {
    let Some(f) = current_found(PART) else {
        return String::new();
    };
    if !crate::vehicle_shop::in_vehicle() {
        return tr("Get in a vehicle first").into();
    }
    let Some(&slot) = crate::spawn::item_slots(g).get(&(f.value as u32)) else {
        return crate::lang::format_text(
            "The game says %s isn't a vehicle part",
            &[&f.label],
        );
    };
    let r = crate::vehicle_shop::fit(slot, f.value as u32, true);
    if r == tr("Applied") {
        remember(f.kind, f.value, &f.label);
    }
    refresh_context(g);
    r
}

pub fn give_weapon(g: &Game) -> String {
    let Some(f) = current_found(WEAP) else {
        return String::new();
    };
    remember(f.kind, f.value, &f.label);
    let hash = f.value as u32;
    let w = crate::weapons::all()
        .iter()
        .find(|w| w.hash == hash)
        .cloned()
        .unwrap_or(crate::weapons::Weapon {
            hash,
            name: "",
            group: 0,
        });
    let r = crate::weapons::give(g, w);
    refresh_context(g);
    r
}

pub fn apply_preset(g: &Game) -> String {
    let Some(f) = current_found(PRESET) else {
        return String::new();
    };
    let Some(h) = crate::vehmods::vehicle() else {
        return tr("Get in a vehicle first").into();
    };
    let r = if crate::vehmods::apply_preset(h, f.value as u32) {
        crate::vehicle_shop::forget_car();
        remember(f.kind, f.value, &f.label);
        crate::lang::format_text("%s applied", &[&f.label])
    } else {
        crate::lang::format_text(
            "The game didn't apply %s to this vehicle (a preset only fits its own model's kits)",
            &[&f.label],
        )
    };
    refresh_context(g);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(s: &str) -> String {
        let p = parse(s);
        match p.form {
            Form::Empty => "empty".into(),
            Form::Bad => "bad".into(),
            Form::Name => format!("name:{}", p.name),
            Form::Number => hex_of(p.value, p.wide),
        }
    }

    #[test]
    fn parsing_matches_the_kerosene_rules() {
        assert_eq!(shown("0x8AB4E6C3"), "0x8AB4E6C3");
        assert_eq!(shown("8ab4e6c3"), "0x8AB4E6C3");
        assert_eq!(shown("12345678"), "0x12345678");
        assert_eq!(shown("305419896"), "0x12345678");
        assert_eq!(shown("-1"), "0xFFFFFFFF");
        assert_eq!(shown("-1950266816"), format!("0x{:08X}", -1950266816i32 as u32));
        assert_eq!(shown("0x99B4D5245434442A"), "0x99B4D5245434442A");
        assert_eq!(shown("18446744073709551615"), "0xFFFFFFFFFFFFFFFF");
        assert_eq!(shown("\"0x8AB4E6C3\","), "0x8AB4E6C3");
        assert_eq!(shown("#8AB4E6C3"), "0x8AB4E6C3");
        assert_eq!(shown("banshee"), "name:banshee");
        assert_eq!(shown("0xZZ"), "bad");
        assert_eq!(shown("0x"), "bad");
        assert_eq!(shown("0x12345678901234567"), "bad");
        assert_eq!(shown("   "), "empty");
    }

    #[test]
    fn recent_file_round_trips_and_keeps_a_bar_in_a_name() {
        let items = vec![
            ResultItem {
                kind: VEH,
                value: 0x99B4D5245434442A,
                label: "Banshee".into(),
            },
            ResultItem {
                kind: WEAP,
                value: 0x5875B5DC,
                label: "Klose | K17".into(),
            },
            ResultItem {
                kind: CLOTH,
                value: 0x63EEBFA8,
                label: "Aviators".into(),
            },
        ];
        let text = recent_text(&items);
        assert!(text.starts_with("# Kerosene: Spawner > Spawn by Hash"));
        assert_eq!(parse_recent(&text), items);
        assert!(parse_recent("recent.0=9|0x1|x").is_empty());
        assert!(parse_recent("recent.0=1|nothex|x").is_empty());
    }

    #[test]
    fn hex_format_matches_the_kerosene_printed_widths() {
        assert_eq!(hex_of(0x8AB4E6C3, false), "0x8AB4E6C3");
        assert_eq!(hex_of(0x99B4D5245434442A, true), "0x99B4D5245434442A");
        assert!(is_model(VEH) && is_model(PED) && is_model(OBJ));
        assert!(!is_model(CLOTH) && !is_model(PART) && !is_model(WEAP) && !is_model(PRESET));
    }
}
