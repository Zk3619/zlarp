use crate::game::{player_ped, world_position};
use crate::lang::{fmt, tr};
use crate::locate::Game;
use crate::log;
use crate::mem::read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub(crate) static KEY_OPEN: std::sync::atomic::AtomicU16 =
    std::sync::atomic::AtomicU16::new(crate::config::DEFAULT_OPEN);
pub(crate) static KEY_ACT: std::sync::atomic::AtomicU16 =
    std::sync::atomic::AtomicU16::new(crate::config::DEFAULT_ACT);

fn key_name(vk: u16) -> String {
    crate::config::key_name(vk)
}

fn close_trainer_menu() -> String {
    close();
    tr("Trainer menu closed").into()
}

fn next_key(key: &std::sync::atomic::AtomicU16, other: &std::sync::atomic::AtomicU16) -> u16 {
    let current = key.load(Ordering::Relaxed);
    let mut next = current;
    for _ in 0..0x100 {
        next = if (0x70..=0x87).contains(&next) {
            next + 1
        } else {
            0x70
        };
        if crate::config::valid_key(next) && next != other.load(Ordering::Relaxed) {
            key.store(next, Ordering::Relaxed);
            return next;
        }
    }
    current
}
const NUM: [u16; 6] = [0x68, 0x62, 0x64, 0x66, 0x65, 0];
const ARROWS: [&[u16]; 6] = [&[0x26], &[0x28], &[0x25], &[0x27], &[0x0d], &[0x08]];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    Move(usize),
    Tab,
    Esc,
    Bksp,
    Char(char),
    Jump(i32),
}

static KEYS: Mutex<std::collections::VecDeque<Key>> = Mutex::new(std::collections::VecDeque::new());
static OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TYPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static ONLINE_CAPTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct OnlineKeyboardCapture {
    keys: std::collections::VecDeque<(u16, bool)>,
}

static ONLINE_KEYS: Mutex<OnlineKeyboardCapture> = Mutex::new(OnlineKeyboardCapture {
    keys: std::collections::VecDeque::new(),
});

pub(crate) fn set_online_input_capture(enabled: bool) {
    if ONLINE_CAPTURE.swap(enabled, Ordering::AcqRel) == enabled {
        return;
    }
    ONLINE_KEYS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .keys
        .clear();
}

pub(crate) fn online_input_capture() -> bool {
    ONLINE_CAPTURE.load(Ordering::Acquire)
}

pub(crate) fn take_online_key() -> Option<(u16, bool)> {
    ONLINE_KEYS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .keys
        .pop_front()
}

pub(crate) fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

fn nav(vk: u16) -> Option<usize> {
    (0..6)
        .find(|&k| (NUM[k] == vk && vk != 0) || ARROWS[k].contains(&vk))
        .map(|k| k + 1)
}

fn key_of(vk: u16, typing: bool) -> Option<Key> {
    if typing {
        match vk {
            0x08 => return Some(Key::Bksp),
            0x1b => return Some(Key::Esc),
            0x20 => return Some(Key::Char(' ')),
            0x30..=0x39 | 0x41..=0x5a => {
                return Some(Key::Char((vk as u8).to_ascii_lowercase() as char));
            }
            _ => {}
        }
    }
    match vk {
        0x09 => Some(Key::Tab),
        0x21 => Some(Key::Jump(-10)),
        0x22 => Some(Key::Jump(10)),
        0x24 => Some(Key::Jump(i32::MIN)),
        0x23 => Some(Key::Jump(i32::MAX)),
        _ => nav(vk).map(Key::Move),
    }
}

/// Edge-detect host gameinput virtual keys into the trainer key queue.
/// Held arrows/enter also repeat (F10 settings cadence) so nav does not feel swallowed.
pub(crate) fn feed_host_keys(vks: &[u8]) {
    use std::time::{Duration, Instant};
    const REPEAT_AFTER: Duration = Duration::from_millis(350);
    const REPEAT_EVERY: Duration = Duration::from_millis(90);
    static PREV: Mutex<[bool; 256]> = Mutex::new([false; 256]);
    static REPEAT: Mutex<Option<(u16, Instant)>> = Mutex::new(None);
    let mut held = [false; 256];
    for &vk in vks {
        held[usize::from(vk)] = true;
    }
    let mut prev = PREV.lock().unwrap_or_else(|e| e.into_inner());
    let mut repeat = REPEAT.lock().unwrap_or_else(|e| e.into_inner());
    if !OPEN.load(Ordering::Relaxed) {
        *prev = held;
        *repeat = None;
        return;
    }
    let typing = TYPING.load(Ordering::Relaxed);
    let open_vk = KEY_OPEN.load(Ordering::Relaxed);
    let act_vk = KEY_ACT.load(Ordering::Relaxed);
    let mut q = KEYS.lock().unwrap_or_else(|e| e.into_inner());
    let mut edged: Option<u16> = None;
    for vk in 0u16..256 {
        let i = vk as usize;
        if !held[i] || prev[i] {
            continue;
        }
        // Open/Act/F12 are latched in blocks_input; do not also enqueue as nav.
        if vk == open_vk || vk == act_vk || vk == 0x7b {
            continue;
        }
        if let Some(key) = key_of(vk, typing) {
            if q.len() < 64 {
                q.push_back(key);
            }
            if matches!(key, Key::Move(1..=6) | Key::Jump(_)) {
                edged = Some(vk);
            }
        }
    }
    let now = Instant::now();
    if let Some(vk) = edged {
        *repeat = Some((vk, now + REPEAT_AFTER));
    } else if let Some((vk, at)) = *repeat {
        let i = usize::from(vk);
        if !held[i] {
            *repeat = None;
        } else if now >= at {
            if let Some(key) = key_of(vk, typing)
                && q.len() < 64
            {
                q.push_back(key);
            }
            *repeat = Some((vk, now + REPEAT_EVERY));
        }
    }
    *prev = held;
}

/// Apply queued nav on the host poll thread (same timing as F10).
pub(crate) fn pump_host_keys(g: &Game) {
    if !OPEN.load(Ordering::Relaxed) {
        return;
    }
    drain_host_keys(g);
}

/// Edge-detect host keys into the SixM online panel queue (same path as F10).
pub(crate) fn feed_online_host_keys(vks: &[u8]) {
    static PREV: Mutex<[bool; 256]> = Mutex::new([false; 256]);
    let mut held = [false; 256];
    for &vk in vks {
        held[usize::from(vk)] = true;
    }
    let shift = held[0x10] || held[0xa0] || held[0xa1];
    let mut prev = PREV.lock().unwrap_or_else(|e| e.into_inner());
    if !ONLINE_CAPTURE.load(Ordering::Acquire) || OPEN.load(Ordering::Relaxed) {
        *prev = held;
        return;
    }
    let mut capture = ONLINE_KEYS.lock().unwrap_or_else(|e| e.into_inner());
    for vk in 0u16..256 {
        let i = vk as usize;
        if !held[i] || prev[i] {
            continue;
        }
        if vk == 0x7b || matches!(vk, 0x10 | 0xa0 | 0xa1 | 0x5b | 0x5c) {
            continue;
        }
        if capture.keys.len() < 128 {
            capture.keys.push_back((vk, shift));
        }
    }
    *prev = held;
}
const ROWS: usize = 16;
const CLASS: &str = "zlarp_trainer_menu";

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Prop,
    Building,
    Vehicle,
    Person,
}

struct Entry {
    name: String,
    hash: u64,
    size: f32,
    path: Vec<String>,
}

#[derive(Clone)]
enum Row {
    Group(String, usize),
    Leaf(usize),
    Action(usize),
    Var(usize),
    VarGroup(&'static str, usize),
    Car(usize),
    Section(usize),
    Pick(usize, usize),
    Search,
    Slot(usize),
    Saved(usize),
    AddonRoot,
    AddonSettings,
    AddonMaster(bool),
    AddonRescan,
    AddonEntry(crate::addons::SettingView),
    AddonPage(crate::addons::PageView),
    AddonItem(crate::addons::ItemView),
    LandmarkRegion(String),
    LandmarkLocation(usize),
    ScenarioTarget,
    ScenarioMethod,
    ScenarioStop,
    ScenarioGroup(usize),
    ScenarioItem(usize),
}

#[derive(Clone)]
struct ScenarioEntry {
    hash: u32,
    group: usize,
    name: String,
    bundled: bool,
}

const SYNONYMS: [(&str, &[&str]); 21] = [
    ("defaults", &["reset"]),
    ("criminal", &["jason:", "lucia:"]),
    ("profile", &["jason:", "lucia:"]),
    ("police", &["wanted", "suspect"]),
    ("cop", &["wanted", "suspect", "police"]),
    ("cops", &["wanted", "suspect", "police"]),
    ("stars", &["wanted", "suspect"]),
    ("car", &["vehicle"]),
    ("cars", &["vehicle"]),
    ("tp", &["teleport", "waypoint", "objective"]),
    (
        "teleport",
        &["waypoint", "objective", "forward", "position"],
    ),
    ("money", &["cash", "bank"]),
    ("health", &["heal", "god"]),
    ("invincible", &["god", "proof"]),
    ("noclip", &["fly"]),
    ("jiggle", &["physics"]),
    ("upgrades", &["tuning", "max out"]),
    ("tune", &["tuning", "max out"]),
    ("skin", &["outfit", "person"]),
    ("color", &["colour", "vignette"]),
    ("colour", &["vignette"]),
];

fn rank(label: &str, section: &str, query: &str) -> Option<u8> {
    let hit = |hay: &str, w: &str| {
        hay.contains(w)
            || SYNONYMS
                .iter()
                .any(|(k, alts)| *k == w && alts.iter().any(|a| hay.contains(a)))
    };
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        None
    } else if words.iter().all(|w| hit(label, w)) {
        Some(0)
    } else if words.iter().all(|w| hit(label, w) || hit(section, w)) {
        Some(1)
    } else {
        None
    }
}

fn search_hits<'a>(index: impl Iterator<Item = (&'a str, &'a str)>, query: &str) -> Vec<usize> {
    let q = query.to_lowercase();
    let mut v: Vec<(u8, usize)> = index
        .enumerate()
        .filter_map(|(i, (l, s))| rank(l, s, &q).map(|r| (r, i)))
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

struct Found {
    section: Option<usize>,
    row: Row,
    hay: String,
    sec: String,
}

struct Search {
    text: String,
    hits: Vec<usize>,
    sel: usize,
}

fn section_name(s: Option<usize>) -> &'static str {
    s.map_or(tr("Main menu"), |k| tr(SECTIONS[k].0))
}

fn build_index(m: &Menu) -> Vec<Found> {
    let mk = |section: Option<usize>, row: Row| {
        let words = || {
            (
                row_view(row_label(m, &row)).0.to_lowercase(),
                section_name(section).to_lowercase(),
            )
        };
        let (mut hay, mut sec) = words();
        if crate::lang::active() {
            let (h, s) = crate::lang::english(words);
            hay = format!("{hay} {h}");
            sec = format!("{sec} {s}");
        }
        Found {
            section,
            row,
            hay,
            sec,
        }
    };
    let mut v: Vec<Found> = (0..TOP).map(|k| mk(None, Row::Section(k))).collect();
    v.push(mk(None, Row::AddonRoot));
    v.push(mk(None, Row::AddonSettings));
    for page in crate::addons::root_pages() {
        v.push(mk(None, Row::AddonPage(page.clone())));
        for item in crate::addons::page_items(page.addon, page.page) {
            v.push(mk(None, Row::AddonItem(item)));
        }
    }
    let in_sub = |i: usize| SECTIONS[TOP..].iter().any(|x| x.2.contains(&i));
    let mut seen = std::collections::HashSet::new();
    for (k, (_, _, rows)) in SECTIONS.iter().enumerate() {
        v.extend(
            rows.iter()
                .filter(|&&i| (k >= TOP || !in_sub(i)) && seen.insert(i))
                .map(|&i| mk(Some(k), item_row(i))),
        );
    }
    v
}

fn jump(sel: usize, n: usize, d: i32) -> usize {
    (sel as i64 + d as i64).clamp(0, n.saturating_sub(1) as i64) as usize
}

const TOGGLE: usize = 100;

const SUB: usize = 900;
const TOP: usize = 12;

const SECTIONS: [(&str, &str, &[usize]); 28] = [
    (
        "Player",
        "Invincible, damage proofs, stamina, focus, fast run, strength, no ragdoll, noclip, fly, heal, armor",
        &[
            26,
            SUB + 12,
            28,
            TOGGLE + 3,
            TOGGLE + 32,
            TOGGLE + 38,
            TOGGLE + 1,
            TOGGLE + 23,
            TOGGLE + 39,
            43,
            29,
            51,
            TOGGLE + 16,
        ],
    ),
    (
        "Weapons",
        "Give all weapons, infinite ammo, no reload, bullets, weapons anywhere",
        &[49, 102, 27, TOGGLE, SUB + 13, TOGGLE + 24],
    ),
    (
        "Vehicles",
        "My vehicles, tuning, looks, controls; spawn, bring, lock, remove",
        &[SUB + 14, SUB + 15, SUB + 16, SUB + 17, 2, 10, 3, 40, 4, 11],
    ),
    (
        "Character & body",
        "Switch character, play as someone else, your clothes, body",
        &[76, 77, SUB + 18, SUB + 19, SUB + 20],
    ),
    (
        "People",
        "Spawn people and enemies, become a model, copy someone, saved people, bodyguards, nearby",
        &[64, 81, 45, 46, 44, 88, 89, 63, 47, 66, 48, 61, 54, SUB + 27],
    ),
    (
        "World",
        "ESP, weather, time, slow motion, traffic and people, riot, anyone can die, spawn props",
        &[
            55,
            56,
            41,
            TOGGLE + 22,
            31,
            TOGGLE + 15,
            TOGGLE + 14,
            SUB + 21,
            SUB + 22,
            TOGGLE + 40,
            TOGGLE + 41,
        ],
    ),
    (
        "Police",
        "Wanted level, heat, suspect stars",
        &[23, 24, 87, 25, TOGGLE + 9, TOGGLE + 17, 52, TOGGLE + 26],
    ),
    (
        "Teleport",
        "Waypoint, mission objective, nuke, forward, up, 10 saved positions",
        &[9, 53, 74, 5, 6, 7, SUB + 25, SUB + 26],
    ),
    (
        "Money & Jason & Lucia",
        "Money; relationship status; Jason's and Lucia's criminal profile",
        &[SUB + 23, 50, 65, 79],
    ),
    (
        "Story",
        "Skip checkpoint, auto-skip on fail, skip cutscenes",
        &[62, TOGGLE + 28, TOGGLE + 27],
    ),
    (
        "Camera & GUI",
        "First person, free camera, hide HUD, see-through me, no black bars, vignette off or a colour",
        &[
            TOGGLE + 29,
            TOGGLE + 35,
            TOGGLE + 36,
            TOGGLE + 33,
            TOGGLE + 42,
            TOGGLE + 43,
            101,
        ],
    ),
    (
        "Menu",
        "Menu position, current language, keys, reset everything, close trainer menu",
        &[42, 98, SUB + 24, 80, 91],
    ),
    (
        "Damage proofs",
        "Bullets, fire, blasts, staggers, falls",
        &[
            TOGGLE + 19,
            TOGGLE + 20,
            TOGGLE + 4,
            TOGGLE + 18,
            TOGGLE + 2,
        ],
    ),
    (
        "Bullets",
        "Fire bullets, explosive bullets",
        &[TOGGLE + 37, TOGGLE + 10],
    ),
    (
        "My vehicles",
        "Your own cars: bring, claim, call, copy, remove, tracker, autopilot",
        &[71, 22, 34, 20, 21, 32, 72],
    ),
    (
        "Vehicle tuning",
        "Repair, flip, max out, boost, refuel, fuel, invincible, auto-repair, nitrous",
        &[
            30,
            36,
            33,
            37,
            38,
            TOGGLE + 21,
            TOGGLE + 11,
            TOGGLE + 12,
            TOGGLE + 7,
            99,
            100,
        ],
    ),
    (
        "Vehicle looks",
        "Clean or filthy, random looks, paint, finish, unique looks, variants, dirt colour",
        &[TOGGLE + 13, 39, 19, 14, 15, 18, 16, 17, 12],
    ),
    (
        "Controls",
        "Engine, lights, doors, hazard lights, speedometer",
        &[67, 68, 69, 70, TOGGLE + 31],
    ),
    (
        "Playable characters",
        "Browse protagonists, story characters, and NPCs by category; favorites for a quick handoff; Enter becomes them",
        &[45, 64, 81, 77, 78, 82],
    ),
    (
        "Clothes",
        "Take off / put back; outfit next, remove piece, put piece back",
        &[60, 90, 57, 58, 59],
    ),
    (
        "Body",
        "Chest and butt jiggle, muscle, weight, body type, apply",
        &[83, 84, 95, 94, 96, 97],
    ),
    (
        "Traffic",
        "Remove people, remove traffic, aggressive, kill near, clear area",
        &[TOGGLE + 5, TOGGLE + 6, TOGGLE + 34, 73, 75],
    ),
    ("Spawn", "Props and buildings", &[0, 1]),
    (
        "Money",
        "Cash, bank, wallet & bank status, no wallet limit, empty the bank",
        &[85, 13, TOGGLE + 30, 35, 86],
    ),
    ("Keys", "Rebind the menu keys", &[92, 93]),
    (
        "Landmarks",
        "Community landmark coordinates are approximate. Your vehicle comes along.",
        &[],
    ),
    (
        "Scenarios",
        "Request an ambient scenario on the selected target. The game may reject incompatible animations.",
        &[],
    ),
    (
        "Animal Controls",
        "Attack, jump, call, and take off when playing as an animal; Kerosene-compatible actions are queued asynchronously.",
        &[103, 104, 107, 108],
    ),
];

fn parent(k: usize) -> Option<usize> {
    SECTIONS.iter().position(|x| x.2.contains(&(SUB + k)))
}

fn chain(k: usize) -> Vec<usize> {
    let mut v = vec![k];
    while let Some(p) = parent(v[0]) {
        v.insert(0, p);
    }
    v
}

fn item_row(i: usize) -> Row {
    if i >= SUB {
        Row::Section(i - SUB)
    } else {
        Row::Action(i)
    }
}

const VAR_GROUPS: [&str; 4] = [
    "Designed looks",
    "Logos & decals",
    "Paint liveries",
    "Props & extras",
];

fn var_group(v: &(String, u32, bool)) -> &'static str {
    if v.2 {
        VAR_GROUPS[0]
    } else if v.0.starts_with("decal: ") {
        VAR_GROUPS[1]
    } else if v.0.starts_with("paint: ") {
        VAR_GROUPS[2]
    } else {
        VAR_GROUPS[3]
    }
}

const ROOT: [&str; 109] = [
    "Props",
    "Buildings",
    "Spawn a vehicle",
    "Bring nearest vehicle",
    "Remove last spawn",
    "50 m forward",
    "20 m up",
    "Saved positions",
    "(retired: Go to saved position)",
    "To map waypoint",
    "Get in last spawned vehicle",
    "Remove spawned vehicles",
    "Dirt colour",
    "Give cash (fill wallet)",
    "Paint (next colour)",
    "Paint finish (next)",
    "Respawn as next variant",
    "Respawn with next upgrade",
    "Unique look (next)",
    "Randomize looks",
    "Copy an owned car to a free garage",
    "Remove an owned car",
    "Make this vehicle mine",
    "Clear wanted level and heat",
    "Wanted level +1",
    "Never wanted",
    "Invincible (god mode)",
    "Infinite ammo",
    "Infinite stamina",
    "Heal",
    "Fix vehicle",
    "Time of day",
    "Remove tracker",
    "Max out upgrades",
    "Call a vehicle from a garage",
    "Fill the bank",
    "Flip upright",
    "Boost forward",
    "Refuel",
    "Make vehicle filthy",
    "Lock",
    "Weather",
    "Menu position",
    "Fly speed",
    "Spawn person",
    "Browse people",
    "Count",
    "Bodyguards",
    "Dismiss bodyguards",
    "Give weapons",
    "Relationship status",
    "Armor",
    "Suspect stars",
    "To mission objective",
    "Nearby people",
    "ESP",
    "ESP range",
    "Outfit: next",
    "Clothes: remove next piece",
    "Clothes: put back",
    "Take off all clothes",
    "Bodyguards: no clothes",
    "Skip checkpoint",
    "Spawn enemies",
    "Favorites",
    "Jason",
    "Guards",
    "Engine on / off",
    "Lights",
    "Doors open / shut",
    "Hazard lights",
    "Bring my vehicle to me",
    "Autopilot to waypoint",
    "Kill everyone near",
    "Nuke the waypoint",
    "Clear area",
    "Switch Jason / Lucia",
    "Play as nearest person",
    "Back to yourself",
    "Lucia",
    "Reset everything",
    "Become selected person",
    "Play as Mandy",
    "Chest physics",
    "Butt physics",
    "Wallet & bank",
    "Empty the bank",
    "Max wanted level",
    "Spawn a copy of the nearest person",
    "Saved people",
    "Put your clothes back on",
    "Close trainer menu",
    "Open the menu",
    "Act on a prompt",
    "Weight",
    "Muscle",
    "Body type",
    "Apply body shape",
    "Language",
    "No Key Needed",
    "No Trackers",
    "Clean recording mode",
    "Loadouts",
    "Animal Controls",
    "Animal attack",
    "Weather level",
    "Traffic level",
    "Animal jump / take off",
    "Animal call",
];

const QUICK_PICKS: [(&str, u64); 17] = crate::people::ONLINE_MODELS;
static QUICK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub(crate) static CORNER: AtomicUsize = AtomicUsize::new(0);
const CORNERS: [&str; 4] = ["top left", "top right", "bottom left", "bottom right"];

#[allow(clippy::type_complexity)]
struct Menu {
    open: bool,
    at: Option<Kind>,
    path: Vec<String>,
    sel: Vec<usize>,
    rows: Vec<Row>,
    cats: [Vec<Entry>; 4],
    slots: bool,
    status: String,
    keys: [bool; 6],
    var: Option<(usize, Vec<(String, u32, bool)>)>,
    var_group: Option<&'static str>,
    cars: Option<(usize, Vec<(u64, String)>)>,
    section: Option<usize>,
    pick: Option<usize>,
    index: Vec<Found>,
    search: Option<Search>,
    saved: bool,
    addons_open: bool,
    addon_settings_open: bool,
    addon_page: Option<crate::addons::PageView>,
    addon_edit: Option<(crate::addons::ItemView, String)>,
    landmarks: Option<Vec<crate::locations::Location>>,
    landmark_region: Option<String>,
    scenarios: Option<Vec<ScenarioEntry>>,
    scenario_group: Option<usize>,
}

static MENU: Mutex<Menu> = Mutex::new(Menu {
    open: false,
    at: None,
    path: Vec::new(),
    sel: Vec::new(),
    rows: Vec::new(),
    cats: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
    slots: false,
    status: String::new(),
    keys: [false; 6],
    var: None,
    var_group: None,
    cars: None,
    section: None,
    pick: None,
    index: Vec::new(),
    search: None,
    saved: false,
    addons_open: false,
    addon_settings_open: false,
    addon_page: None,
    addon_edit: None,
    landmarks: None,
    landmark_region: None,
    scenarios: None,
    scenario_group: None,
});
static HWND_: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn is_overlay(h: HWND) -> bool {
    h as usize == HWND_.load(Ordering::Relaxed)
}
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn load(file: &str, kind: Kind, keep: impl Fn(&str, f32) -> bool) -> Vec<Entry> {
    let text = crate::props::data_text(file).unwrap_or_default();
    let mut v: Vec<Entry> = text
        .lines()
        .filter_map(|l| {
            let mut w = l.split(' ');
            let (h, n, s) = (w.next()?, w.next()?, w.next()?);
            let d: Vec<f32> = s.split('x').filter_map(|x| x.parse().ok()).collect();
            let size = d.iter().take(2).cloned().fold(0.0, f32::max);
            let category = w
                .next()
                .and_then(|field| field.strip_prefix("category="))
                .map(|category| category.replace('_', " "));
            if !keep(n, size) {
                return None;
            }
            let path = match kind {
                Kind::Vehicle => {
                    let mut path = category.into_iter().collect::<Vec<_>>();
                    path.push(n.chars().next()?.to_ascii_uppercase().to_string());
                    path.push(n.to_string());
                    path
                }
                _ => n.split('_').map(str::to_string).collect(),
            };
            Some(Entry {
                name: n.to_string(),
                hash: u64::from_str_radix(h, 16).ok()?,
                size,
                path,
            })
        })
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v.dedup_by(|a, b| a.hash == b.hash);
    if kind == Kind::Vehicle {
        v.extend(crate::addons::data_lines(0).into_iter().filter_map(|line| {
            let (category, model, hash) = addon_model_row(&line)?;
            let mut path = vec![category.to_owned()];
            path.push(model.chars().next()?.to_ascii_uppercase().to_string());
            path.push(model.to_owned());
            Some(Entry {
                name: model.to_owned(),
                hash,
                size: 0.0,
                path,
            })
        }));
        v.sort_by(|a, b| a.path.cmp(&b.path));
        v.dedup_by(|a, b| a.hash == b.hash);
    }
    v
}

fn addon_model_row(line: &str) -> Option<(&str, &str, u64)> {
    let mut fields = line.split('|');
    let category = fields.next()?.trim();
    let model = fields.next()?.trim();
    if category.is_empty() || model.is_empty() {
        return None;
    }
    let hash = fields
        .next()
        .and_then(|value| value.trim().strip_prefix("0x"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .unwrap_or_else(|| crate::addons::model_key(model));
    Some((category, model, hash))
}

fn load_all(m: &mut Menu) {
    let no_parts = |n: &str| {
        !["_lod", "slod", "proxy", "_shad", "decal", "gi_"]
            .iter()
            .any(|k| n.contains(k))
    };
    m.cats[0] = load("names.txt", Kind::Prop, |n, s| no_parts(n) && s > 0.05);
    m.cats[1] = load("names2.txt", Kind::Building, |n, s| no_parts(n) && s > 0.5);
    m.cats[2] = load("vehicles.txt", Kind::Vehicle, |_, _| true);
    m.cats[3] = people();
    log!(
        "menu: {} props, {} buildings, {} vehicles, {} people",
        m.cats[0].len(),
        m.cats[1].len(),
        m.cats[2].len(),
        m.cats[3].len()
    );
}

fn people() -> Vec<Entry> {
    const GROUPS: [(&str, &str); 6] = [
        ("cs_", "Story characters"),
        ("s_", "Service"),
        ("a_", "Ambient"),
        ("g_", "Gangs"),
        ("cr", "Animals"),
        ("", "Other"),
    ];
    /// Prefix so catalog folders sort ahead of legacy name-prefix groups.
    const CATALOG_BASE: usize = 0;
    const LEGACY_BASE: usize = 100;
    let mut v: Vec<(usize, Entry)> = crate::people::models()
        .iter()
        .map(|(k, n)| {
            let category = crate::people::catalog_details(*k).map(|(category, _)| category);
            let display = crate::people::catalog_details(*k).map(|(_, name)| name);
            let (gi, path, name) = if let Some(category) = category {
                let shown = display.unwrap_or(n.as_str()).to_string();
                let mut path: Vec<String> = category.split('/').map(str::to_string).collect();
                let skip_letter = category.starts_with("Animals")
                    || category.starts_with("Player & Protagonists");
                if !skip_letter {
                    let letter = shown
                        .chars()
                        .find(|c| c.is_ascii_alphabetic())
                        .unwrap_or('?')
                        .to_ascii_uppercase()
                        .to_string();
                    path.push(letter);
                }
                path.push(shown.clone());
                (
                    CATALOG_BASE + crate::people::catalog_category_rank(category),
                    path,
                    shown,
                )
            } else if n == "?" {
                (
                    LEGACY_BASE + GROUPS.len(),
                    vec!["Other".into(), format!("{k:016x}")],
                    format!("{k:016x}"),
                )
            } else {
                let gi = GROUPS
                    .iter()
                    .position(|g| n.starts_with(g.0))
                    .unwrap_or(GROUPS.len() - 1);
                let rest = n[GROUPS[gi].0.len()..].to_string();
                let letter = rest
                    .split('_')
                    .find(|t| t.len() > 1)
                    .and_then(|t| t.chars().next())
                    .unwrap_or('?')
                    .to_ascii_uppercase()
                    .to_string();
                (
                    LEGACY_BASE + gi,
                    vec![GROUPS[gi].1.into(), letter, n.clone()],
                    n.clone(),
                )
            };
            let path = if path.is_empty() {
                vec!["Unnamed".into(), name.clone()]
            } else {
                path
            };
            (
                gi,
                Entry {
                    path,
                    name,
                    hash: *k,
                    size: 0.0,
                },
            )
        })
        .collect();
    v.extend(crate::addons::data_lines(1).into_iter().filter_map(|line| {
        let (category, model, hash) = addon_model_row(&line)?;
        let letter = model
            .chars()
            .find(|c| c.is_ascii_alphabetic())
            .unwrap_or('?')
            .to_ascii_uppercase()
            .to_string();
        Some((
            CATALOG_BASE + 10_000,
            Entry {
                name: model.to_owned(),
                hash,
                size: 0.0,
                path: vec![category.to_owned(), letter, model.to_owned()],
            },
        ))
    }));
    v.sort_by(|a, b| (a.0, &a.1.path).cmp(&(b.0, &b.1.path)));
    v.into_iter().map(|x| x.1).collect()
}

const MONEY: usize = 23;
static MONEY_DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn rebuild(m: &mut Menu) {
    m.index = build_index(m);
    if m.section == Some(MONEY) {
        MONEY_DIRTY.store(true, Ordering::Relaxed);
    }
    if m.addon_settings_open {
        let (enabled, entries) = crate::addons::settings();
        m.rows = std::iter::once(Row::AddonMaster(enabled))
            .chain(std::iter::once(Row::AddonRescan))
            .chain(entries.into_iter().map(Row::AddonEntry))
            .collect();
        return;
    }
    if m.addons_open {
        m.rows = if let Some(page) = &m.addon_page {
            crate::addons::page_items(page.addon, page.page)
                .into_iter()
                .map(Row::AddonItem)
                .collect()
        } else {
            crate::addons::root_pages()
                .into_iter()
                .map(Row::AddonPage)
                .collect()
        };
        return;
    }
    if let Some(w) = m.pick {
        m.rows = (0..5).map(|k| Row::Pick(w, k)).collect();
        return;
    }
    if m.slots {
        m.rows = (0..crate::positions::COUNT).map(Row::Slot).collect();
        return;
    }
    if m.saved {
        m.rows = (0..crate::people::SAVED_COUNT).map(Row::Saved).collect();
        return;
    }
    if let Some((_, l)) = &m.cars {
        m.rows = (0..l.len()).map(Row::Car).collect();
        return;
    }
    if let Some((_, l)) = &m.var {
        m.rows = match m.var_group {
            Some(g) => (1..=l.len())
                .filter(|&k| var_group(&l[k - 1]) == g)
                .map(Row::Var)
                .collect(),
            None => std::iter::once(Row::Var(0))
                .chain(
                    VAR_GROUPS
                        .iter()
                        .map(|&g| Row::VarGroup(g, l.iter().filter(|v| var_group(v) == g).count()))
                        .filter(|r| matches!(r, Row::VarGroup(_, n) if *n > 0)),
                )
                .collect(),
        };
        return;
    }
    if m.section == Some(25) {
        let locations = m.landmarks.get_or_insert_with(landmark_rows);
        m.rows = if let Some(region) = &m.landmark_region {
            locations
                .iter()
                .enumerate()
                .filter(|(_, location)| location.region == *region)
                .map(|(index, _)| Row::LandmarkLocation(index))
                .collect()
        } else {
            let mut regions: Vec<_> = locations
                .iter()
                .map(|location| location.region.clone())
                .collect();
            regions.sort();
            regions.dedup();
            m.rows = regions.into_iter().map(Row::LandmarkRegion).collect();
            return;
        };
        return;
    }
    if m.section == Some(26) {
        let scenarios = m.scenarios.get_or_insert_with(scenario_rows);
        m.rows = if let Some(group) = m.scenario_group {
            scenarios
                .iter()
                .enumerate()
                .filter(|(_, scenario)| scenario.group == group)
                .map(|(index, _)| Row::ScenarioItem(index))
                .collect()
        } else {
            let mut rows = vec![Row::ScenarioTarget, Row::ScenarioMethod, Row::ScenarioStop];
            let mut groups: Vec<usize> = scenarios.iter().map(|scenario| scenario.group).collect();
            groups.sort_unstable();
            groups.dedup();
            rows.extend(groups.into_iter().map(Row::ScenarioGroup));
            rows
        };
        return;
    }
    let Some(kind) = m.at else {
        m.rows = match m.section {
            Some(k) => {
                let h = *HERE.lock().unwrap();
                SECTIONS[k]
                    .2
                    .iter()
                    .filter(|&&i| applies(i, &h))
                    .map(|&i| item_row(i))
                    .collect()
            }
            None => std::iter::once(Row::Search)
                .chain((0..TOP).map(Row::Section))
                .chain(TRACKED.load(Ordering::Relaxed).then_some(Row::Action(32)))
                .chain((!crate::addons::root_pages().is_empty()).then_some(Row::AddonRoot))
                .chain(std::iter::once(Row::AddonSettings))
                .collect(),
        };
        return;
    };
    let entries = &m.cats[kind as usize];
    let d = m.path.len();
    let mut groups: Vec<(String, usize, usize)> = Vec::new();
    let mut leaves = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if e.path.len() <= d || e.path[..d] != m.path[..] {
            continue;
        }
        if e.path.len() == d + 1 {
            leaves.push(i);
            continue;
        }
        match groups.last_mut() {
            Some(g) if g.0 == e.path[d] => {
                g.1 += 1;
                g.2 = i;
            }
            _ => groups.push((e.path[d].clone(), 1, i)),
        }
    }
    m.rows = groups
        .into_iter()
        .map(|(t, n, i)| {
            if n == 1 {
                Row::Leaf(i)
            } else {
                Row::Group(t, n)
            }
        })
        .chain(leaves.into_iter().map(Row::Leaf))
        .collect();
}

fn landmark_rows() -> Vec<crate::locations::Location> {
    let mut rows = crate::locations::all().to_vec();
    rows.extend(crate::locations::parse(
        &crate::addons::data_lines(3).join("\n"),
    ));
    rows.sort_by(|a, b| a.region.cmp(&b.region).then_with(|| a.name.cmp(&b.name)));
    rows.dedup_by(|a, b| a.region == b.region && a.name == b.name);
    rows
}

fn scenario_rows() -> Vec<ScenarioEntry> {
    let mut rows: Vec<_> = crate::scenarios::all()
        .iter()
        .map(|scenario| ScenarioEntry {
            hash: scenario.hash,
            group: scenario.group,
            name: scenario.name.to_owned(),
            bundled: true,
        })
        .collect();
    let mut hashes: std::collections::HashSet<_> = rows.iter().map(|row| row.hash).collect();
    for line in crate::addons::data_lines(2) {
        let Some((name, hash)) = line.split_once('|') else {
            continue;
        };
        let hash = hash.trim().trim_start_matches("0x");
        let Ok(hash) = u32::from_str_radix(hash, 16) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || !hashes.insert(hash) {
            continue;
        }
        rows.push(ScenarioEntry {
            hash,
            group: usize::MAX,
            name: name.to_owned(),
            bundled: false,
        });
    }
    rows.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.name.cmp(&b.name)));
    rows
}

fn row_label(m: &Menu, r: &Row) -> String {
    match r {
        Row::Action(103) => crate::animals::label(),
        Row::Action(i @ (104 | 107 | 108)) => tr(ROOT[*i]).into(),
        Row::Action(99) => format!(
            "{}: {}",
            tr(ROOT[99]),
            tr(
                if crate::vehicle_key::ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
                    "on"
                } else {
                    "off"
                }
            )
        ),
        Row::Action(100) => format!(
            "{}: {}",
            tr(ROOT[100]),
            tr(
                if crate::vehicle_tracker::ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
                    "on"
                } else {
                    "off"
                }
            )
        ),
        Row::Action(101) => format!(
            "{}: {}",
            tr(ROOT[101]),
            tr(if crate::addons::clean_mode() {
                "on"
            } else {
                "off"
            })
        ),
        Row::Group(t, n) => format!("{}  \u{25b8}  ({n})", catalog_group_label(t)),
        Row::Leaf(i) => {
            m.at.and_then(|k| m.cats[k as usize].get(*i))
                .map_or(String::new(), |e| {
                    if m.at == Some(Kind::Vehicle) && crate::spawn::has_unique_variants(e.hash) {
                        format!("{}  +", e.name)
                    } else {
                        e.name.clone()
                    }
                })
        }
        Row::Var(0) => tr("Default (traffic look)").into(),
        Row::Var(k) => m
            .var
            .as_ref()
            .and_then(|v| v.1.get(k - 1))
            .map_or(String::new(), |v| {
                v.0.trim_start_matches("decal: ")
                    .trim_start_matches("paint: ")
                    .replace('_', " ")
            }),
        Row::VarGroup(g, n) => format!("{}  \u{25b8}  ({n})", tr(g)),
        Row::Section(k) => format!("{}  \u{25b8}", tr(SECTIONS[*k].0)),
        Row::Search => tr("Search").into(),
        Row::AddonRoot => format!(
            "{}  \u{25b8}  ({})",
            tr("Addons"),
            crate::addons::root_pages().len()
        ),
        Row::AddonSettings => tr("Addon Settings").into(),
        Row::AddonMaster(enabled) => format!(
            "{}: {}",
            tr("Addons enabled"),
            tr(if *enabled {
                "trainer.on"
            } else {
                "trainer.off"
            })
        ),
        Row::AddonRescan => tr("Rescan addons").into(),
        Row::AddonEntry(entry) => format!(
            "{}: {} ({})",
            entry.name,
            tr(if entry.enabled {
                "trainer.on"
            } else {
                "trainer.off"
            }),
            if entry.status == "active" {
                tr("Active")
            } else if entry.status == "off" {
                tr("off")
            } else {
                tr("Failed")
            }
        ),
        Row::AddonPage(page) => format!("{}  \u{25b8}", page.label),
        Row::AddonItem(item) => {
            if item.right.is_empty() {
                item.label.clone()
            } else {
                format!("{}: {}", item.label, item.right)
            }
        }
        Row::LandmarkRegion(region) => {
            format!("{}  \u{25b8}", crate::locations::region_label(region))
        }
        Row::LandmarkLocation(index) => m
            .landmarks
            .as_ref()
            .and_then(|locations| locations.get(*index))
            .map_or_else(String::new, |location| location.name.clone()),
        Row::ScenarioTarget => crate::scenarios::target_label(),
        Row::ScenarioMethod => crate::scenarios::method_label(),
        Row::ScenarioStop => tr("Stop scenarios").into(),
        Row::ScenarioGroup(group) => {
            let label = if *group == usize::MAX {
                tr("Addons").to_owned()
            } else {
                crate::scenarios::group_label(*group)
            };
            let count = m.scenarios.as_ref().map_or(0, |rows| {
                rows.iter().filter(|row| row.group == *group).count()
            });
            format!("{label}  \u{25b8}  ({count})")
        }
        Row::ScenarioItem(index) => m
            .scenarios
            .as_ref()
            .and_then(|scenarios| scenarios.get(*index))
            .map_or_else(String::new, |scenario| {
                if scenario.bundled {
                    crate::scenarios::all()
                        .iter()
                        .find(|entry| entry.hash == scenario.hash)
                        .map_or_else(|| scenario.name.clone(), crate::scenarios::label)
                } else {
                    scenario.name.clone()
                }
            }),
        Row::Slot(k) => crate::positions::label(*k),
        Row::Saved(k) => crate::people::saved_label(*k),
        Row::Car(k) => m
            .cars
            .as_ref()
            .and_then(|c| c.1.get(*k))
            .map_or(String::new(), |c| c.1.clone()),
        Row::Pick(w, k) => {
            let h = *HERE.lock().unwrap();
            let (name, active) = match (*w, k.checked_sub(1)) {
                (_, None) => (
                    tr("Natural (game decides)"),
                    if *w == 0 {
                        crate::character::BOND.load(Ordering::Relaxed)
                    } else {
                        crate::character::TEMPER[*w - 1].load(Ordering::Relaxed)
                    } == 0,
                ),
                (0, Some(s)) => (
                    if s == 1 && h.partners {
                        "Partners in Crime"
                    } else {
                        crate::character::STATES[s]
                    },
                    crate::character::BOND.load(Ordering::Relaxed) == *k,
                ),
                (_, Some(t)) => (
                    crate::character::TEMPERS[t],
                    crate::character::TEMPER[*w - 1].load(Ordering::Relaxed) == *k,
                ),
            };
            if active {
                format!("{name}: {}", tr("on"))
            } else {
                name.into()
            }
        }
        Row::Action(i) => match *i {
            0..=2 => format!("{}  \u{25b8}  ({})", tr(ROOT[*i]), m.cats[*i].len()),
            7 | 20 | 21 | 34 | 89 => format!("{}  \u{25b8}", tr(ROOT[*i])),
            50 => format!("{}: {}  \u{25b8}", tr(ROOT[50]), HERE.lock().unwrap().bond),
            65 | 79 => format!(
                "{}: {}  \u{25b8}",
                tr(ROOT[*i]),
                HERE.lock().unwrap().tempers[usize::from(*i == 79)]
            ),
            25 => format!(
                "{}: {}",
                tr(ROOT[25]),
                if crate::wanted::NEVER.load(std::sync::atomic::Ordering::Relaxed) {
                    tr("on")
                } else {
                    tr("off")
                }
            ),
            26..=28 => {
                let f = [
                    &crate::player::GOD,
                    &crate::player::AMMO,
                    &crate::player::STAMINA,
                ][*i - 26];
                format!(
                    "{}: {}",
                    tr(ROOT[*i]),
                    if f.load(std::sync::atomic::Ordering::Relaxed) {
                        tr("on")
                    } else {
                        tr("off")
                    }
                )
            }
            t @ (105 | 106) => crate::toggles::level_label(t - 105),
            143 => crate::toggles::vignette_label(),
            k @ TOGGLE.. => format!(
                "{}: {}",
                tr(crate::toggles::NAMES[k - TOGGLE]),
                if crate::toggles::is_on(k - TOGGLE) {
                    tr("on")
                } else {
                    tr("off")
                }
            ),
            40 => if HERE.lock().unwrap().locked {
                tr("Unlock car")
            } else {
                tr("Lock car")
            }
            .into(),
            41 => format!(
                "{}: {}",
                tr(ROOT[41]),
                tr(
                    crate::toggles::WEATHERS[crate::toggles::WEATHER.load(Ordering::Relaxed)
                        as usize
                        % crate::toggles::WEATHERS.len()]
                    .0
                )
            ),
            43 => crate::toggles::fly_label(),
            31 => format!(
                "{}: {}",
                tr(ROOT[31]),
                tr(TIMES
                    .get(TIME.load(Ordering::Relaxed).wrapping_sub(1))
                    .map_or("game", |t| t.1))
            ),
            12 => format!(
                "{}: {}",
                tr(ROOT[12]),
                tr(DIRTS
                    .get(DIRT.load(Ordering::Relaxed).wrapping_sub(1))
                    .map_or("game", |d| d.0))
            ),
            90 => tr("Put your clothes back on").into(),
            83 => crate::jiggle::label(0),
            84 => crate::jiggle::label(1),
            94..=96 => crate::body::label(*i - 94),
            92 => format!(
                "{}: {}",
                tr(ROOT[92]),
                key_name(KEY_OPEN.load(Ordering::Relaxed))
            ),
            93 => format!(
                "{}: {}",
                tr(ROOT[93]),
                key_name(KEY_ACT.load(Ordering::Relaxed))
            ),
            85 => match crate::wallet::BALANCES.lock().unwrap().as_str() {
                "" => format!("{}: {}", tr(ROOT[85]), tr("reading...")),
                b => format!("{}: {b}", tr(ROOT[85])),
            },
            68 => crate::car::lights_label(),
            72 => format!(
                "{}: {}",
                tr(ROOT[72]),
                if crate::car::AUTOPILOT.load(Ordering::Relaxed) {
                    "on"
                } else {
                    "off"
                }
            ),
            70 => format!(
                "{}: {}",
                tr(ROOT[70]),
                if crate::car::HAZARDS.load(Ordering::Relaxed) {
                    "on"
                } else {
                    "off"
                }
            ),
            52 => match HERE.lock().unwrap().crime {
                0 => format!("{}: {}", tr(ROOT[52]), tr("none")),
                n => format!("{}: {n} / 6", tr(ROOT[52])),
            },
            64 => format!(
                "{}: {}",
                tr(ROOT[64]),
                QUICK_PICKS
                    .get(QUICK.load(Ordering::Relaxed).wrapping_sub(1))
                    .map_or(tr("none"), |q| q.0)
            ),
            81 => format!("{}: {}", tr(ROOT[81]), crate::people::model_name()),
            45 => format!(
                "{}: {}  \u{25b8}  ({})",
                tr(ROOT[45]),
                crate::people::model_name(),
                m.cats[3].len()
            ),
            46 => crate::people::count_label(),
            54 => crate::people::near_label(),
            47 => crate::people::squad_label(),
            66 => crate::people::guard_count_label(),
            55 => crate::esp::label(),
            60 => format!(
                "{}: {}",
                tr(ROOT[60]),
                if crate::outfit::active() {
                    tr("on")
                } else {
                    tr("off")
                }
            ),
            61 => format!(
                "{}: {}",
                tr(ROOT[61]),
                if crate::outfit::guards_bare() {
                    tr("on")
                } else {
                    tr("off")
                }
            ),
            56 => crate::esp::range_label(),
            42 => format!(
                "{}: {}",
                tr("Menu"),
                tr(CORNERS[CORNER.load(Ordering::Relaxed) % 4])
            ),
            98 => format!("{}: {}", tr(ROOT[98]), crate::lang::name()),
            9 if !HERE.lock().unwrap().waypoint => format!("{} {}", tr(ROOT[9]), tr("(none set)")),
            32 if TRACKED.load(Ordering::Relaxed) => format!(
                "{}  \u{25cf}  {}",
                tr(ROOT[32]),
                tr("advanced tracker in this car")
            ),
            _ => tr(ROOT[*i]).to_string(),
        },
    }
}

pub(crate) fn catalog_group_label(group: &str) -> String {
    let source = match group {
        "Coupes & Sedans" => "Coupes & Sedans",
        "Emergency & Military" => "Emergency & Military",
        "Industrial & Utility" => "Industrial & Utility",
        "Motorcycles & Bicycles" => "Motorcycles & Bicycles",
        "Sports Classics" => "Sports Classics",
        "SUVs & Pickups" => "SUVs & Pickups",
        "Trailers & Trains" => "Trailers & Trains",
        "Vans & Buses" => "Vans & Buses",
        "Ambient Female" => "Ambient Female",
        "Ambient Male" => "Ambient Male",
        "Animals" => "Animals",
        "Amphibians" => "Amphibians",
        "Birds" => "Birds",
        "Crustaceans & Insects" => "Crustaceans & Insects",
        "Fish" => "Fish",
        "Mammals" => "Mammals",
        "Reptiles" => "Reptiles",
        "Gangs" => "Gangs",
        "Mission & Other" => "Mission & Other",
        "Player & Protagonists" => "Player & Protagonists",
        "Police & Law" => "Police & Law",
        "Service & Workers" => "Service & Workers",
        "Story Characters" => "Story Characters",
        "Land" => "Land",
        "Sky" => "Sky",
        "Water" => "Water",
        "Boats" => "Boats",
        "Helicopters" => "Helicopters",
        "Muscle" => "Muscle",
        "Off-Road" => "Off-Road",
        "Planes" => "Planes",
        "Sports" => "Sports",
        "Super" => "Super",
        other => return other.to_string(),
    };
    crate::lang::tr(source).to_string()
}

fn owned_cars(g: &Game) -> Vec<(u64, String)> {
    let Ok(ped) = crate::game::player_ped(g) else {
        return Vec::new();
    };
    let all = crate::garage::items(g, ped);
    let text = |f: &str| crate::props::data_text(f).unwrap_or_default();
    let models: std::collections::HashMap<u32, String> = text("vehicle-names.txt")
        .lines()
        .map(|n| {
            (
                crate::garage::joaat(&format!("vehiclespec_{n}_base_spec_item")),
                n.to_string(),
            )
        })
        .collect();
    let places: std::collections::HashMap<u32, String> = text("property-names.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(h, n)| Some((u32::from_str_radix(h, 16).ok()?, n.to_string())))
        .collect();
    let garages = crate::garage::garages(&all);
    crate::garage::cars(&all)
        .into_iter()
        .map(|c| {
            let model = models
                .get(&c.hash)
                .cloned()
                .unwrap_or_else(|| format!("{:08x}", c.hash));
            let place = garages.iter().find(|gr| gr.item == c.parent).map_or(
                "active car".to_string(),
                |gr| {
                    places
                        .get(&gr.property)
                        .cloned()
                        .unwrap_or_else(|| format!("garage {:08x}", gr.property))
                },
            );
            (c.ptr, format!("{model}  @ {place}"))
        })
        .collect()
}

fn me(g: &Game) -> Option<(u64, [f32; 3], [f32; 2])> {
    let ped = player_ped(g).ok()?;
    let (p, rot) = (world_position(ped)?, read::<[[f32; 4]; 3]>(ped + 0x40)?);
    Some((ped, p, [rot[1][0], rot[1][1]]))
}

pub(crate) fn spawn_unique(
    g: &Game,
    name: &str,
    hash: u64,
    size: f32,
    set: &str,
    item: u32,
    preset: bool,
) -> String {
    let r = spawn_entry(g, Kind::Vehicle, name, hash, size);
    if preset {
        let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
        let n = if v != 0 {
            crate::spawn::apply_vehicle_preset(g, v, item)
        } else {
            0
        };
        return if n > 0 {
            format!("{r}, {set}")
        } else {
            fmt("{0} ({1} not applied)", &[&r, &set])
        };
    }
    let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
    if v != 0 && crate::spawn::install_item(g, v, item) {
        format!("{r}, {set}")
    } else {
        fmt("{0} ({1} not installed)", &[&r, &set])
    }
}

pub(crate) fn spawn_entry(g: &Game, kind: Kind, name: &str, hash: u64, size: f32) -> String {
    let Some((_, p, f)) = me(g) else {
        return tr("no player").into();
    };
    let Some(model) = crate::spawn::model_by_hash(g, hash) else {
        return format!("{name}: {}", tr("not in this build"));
    };
    let ahead = match kind {
        Kind::Prop => 1.5 + size / 2.0,
        Kind::Building => 6.0 + size / 2.0,
        Kind::Vehicle | Kind::Person => 2.5 + size / 2.0,
    };
    let centre = [p[0] + f[0] * ahead, p[1] + f[1] * ahead];
    if kind == Kind::Vehicle {
        let bottom = crate::spawn::model_info(g, model)
            .and_then(|mi| crate::mem::read::<f32>(mi + 0x38))
            .unwrap_or(-0.5);
        let at = [centre[0], centre[1], p[2] - 1.0 - bottom + 0.05];
        let dir = [-f[1], f[0]];
        if let Some(v) = crate::spawn::spawn_vehicle_real(g, model, at, dir) {
            crate::nap(std::time::Duration::from_millis(1500));
            crate::spawn::vehicle_to_world(g, v, at, dir);
            return format!("{} {name} ({})", tr("spawned"), tr("drivable"));
        }
    }
    let dir = if kind == Kind::Vehicle {
        [-f[1], f[0]]
    } else {
        [-f[0], -f[1]]
    };
    match crate::spawn::spawn_centered(g, model, centre, p[2] - 1.0, dir) {
        Some(o) => {
            crate::props::remember(o);
            if kind == Kind::Vehicle {
                format!(
                    "{} {name} ({})",
                    tr("spawned"),
                    tr("static: the real spawn failed")
                )
            } else {
                format!("{} {name}", tr("spawned"))
            }
        }
        None => format!("{name}: {}", tr("spawn failed (see log)")),
    }
}

fn bring_nearest_vehicle(g: &Game, ped: u64, p: [f32; 3], f: [f32; 2]) -> String {
    let ptr = |a: u64| {
        read::<u64>(a)
            .filter(|&v| crate::mem::ptr_ok(v))
            .unwrap_or(0)
    };
    let pool = ptr(g.base + g.build.offsets.entity_pools + 2 * 8);
    let (storage, elem, n, flags, occ) = (
        ptr(pool),
        u64::from(read::<u32>(pool + 8).unwrap_or(0)),
        read::<u32>(pool + 0xc).unwrap_or(0),
        ptr(pool + 0x28),
        read::<u32>(pool + 0x30).unwrap_or(0),
    );
    let mut best: Option<(f32, u64)> = None;
    for i in 0..u64::from(n) {
        if read::<u32>(flags + i * 4).unwrap_or(0) & occ != occ {
            continue;
        }
        let v = storage + i * elem;
        let Some(q) = world_position(v) else { continue };
        let d = (q[0] - p[0]).hypot(q[1] - p[1]);
        if (3.0..400.0).contains(&d) && best.is_none_or(|b| d < b.0) {
            best = Some((d, v))
        }
    }
    let Some((d, v)) = best else {
        return tr("no vehicle within 400 m").into();
    };
    let name = read::<u64>(ptr(v + 0x20) + 0x60).unwrap_or(0);
    let to = [p[0] + f[0] * 4.0, p[1] + f[1] * 4.0, p[2] + 0.3];
    let ok = crate::spawn::teleport(g, v, to);
    let _ = ped;
    log!("menu: brought vehicle {v:#x} (model {name:016x}) from {d:.0} m: {ok}");
    if ok {
        fmt(
            "brought a vehicle from {distance} m (F to enter)",
            &[&format_args!("{d:.0}")],
        )
    } else {
        tr("teleport failed").into()
    }
}

pub(crate) fn run_action(g: &Game, i: usize) -> String {
    if i == 98 {
        return format!("{}: {}", tr(ROOT[98]), crate::lang::name());
    }
    if i == 99 {
        let enabled = crate::vehicle_key::toggle();
        crate::settings::save();
        return format!(
            "{}: {}",
            tr(ROOT[99]),
            tr(if enabled { "on" } else { "off" })
        );
    }
    if i == 100 {
        let enabled = crate::vehicle_tracker::toggle();
        crate::settings::save();
        return format!(
            "{}: {}",
            tr(ROOT[100]),
            tr(if enabled { "on" } else { "off" })
        );
    }
    if i == 101 {
        let enabled = crate::addons::set_clean_mode(!crate::addons::clean_mode());
        crate::settings::save();
        return format!(
            "{}: {}",
            tr(ROOT[101]),
            tr(if enabled { "on" } else { "off" })
        );
    }
    if i == 102 {
        return crate::weapons::cycle_and_apply(g);
    }
    if i == 103 {
        let enabled = crate::animals::toggle();
        crate::settings::save();
        return format!(
            "{}: {}",
            tr(ROOT[103]),
            tr(if enabled { "on" } else { "off" })
        );
    }
    if i == 104 {
        return crate::animals::attack(g);
    }
    if i == 107 {
        return crate::animals::jump(g);
    }
    if i == 108 {
        return crate::animals::call(g);
    }
    let Some((ped, p, f)) = me(g) else {
        return tr("no player").into();
    };
    match i {
        t @ (105 | 106) => crate::toggles::cycle_level(t - 105),
        143 => crate::toggles::step_vignette(true),
        t if t == TOGGLE + crate::toggles::JETPACK
            && !crate::toggles::is_on(crate::toggles::JETPACK)
            && crate::toggles::in_vehicle() =>
        {
            tr("get out of the car first").into()
        }
        k @ TOGGLE.. => format!(
            "{} {}",
            tr(crate::toggles::NAMES[k - TOGGLE]),
            if crate::toggles::toggle(k - TOGGLE) {
                tr("on")
            } else {
                tr("off")
            }
        ),
        40 => match crate::spawn::nearest_vehicle(g, 3.0) {
            Some(v) => {
                let base = g.base;
                let r = crate::scriptthread::call(move || {
                    use crate::scriptthread::native;
                    let h = crate::scriptthread::handle_of(base, v);
                    let locked = native(0xB0DB_962C_3798_02EB, &h).is_some_and(|r| r[0] as u32 > 1);
                    native(
                        0xF8A2_AA26_6908_7595,
                        &[h[0], h[1], if locked { 1 } else { 2 }],
                    );
                    native(0xB0DB_962C_3798_02EB, &h).map(|r| r[0] as u32)
                })
                .flatten();
                match r {
                    Some(s) => {
                        HERE.lock().unwrap().locked = s > 1;
                        if s > 1 {
                            fmt("car locked", &[&s])
                        } else {
                            fmt("car unlocked", &[&s])
                        }
                    }
                    None => tr("could not lock").into(),
                }
            }
            None => tr("get in or next to a car first").into(),
        },
        41 => crate::toggles::next_weather(),
        43 => crate::toggles::cycle_fly(),
        83 => crate::jiggle::cycle(g, 0),
        84 => crate::jiggle::cycle(g, 1),
        94..=96 => crate::body::step(i - 94, true),
        97 => crate::body::apply(g),
        85 => {
            crate::wallet::refresh(g);
            crate::wallet::BALANCES.lock().unwrap().clone()
        }
        86 => {
            static ARMED: Mutex<Option<std::time::Instant>> = Mutex::new(None);
            if !ARMED
                .lock()
                .unwrap()
                .take()
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3))
            {
                *ARMED.lock().unwrap() = Some(std::time::Instant::now());
                return tr("Press again to empty the bank (the money is gone for good)").into();
            }
            crate::wallet::empty_bank(g)
        }
        87 => crate::wanted::max_out(g, ped),
        88 => crate::people::copy_nearest(g),
        91 => close_trainer_menu(),
        92 => fmt("open the menu", &[&key_name(next_key(&KEY_OPEN, &KEY_ACT))]),
        93 => fmt(
            "act on a prompt",
            &[&key_name(next_key(&KEY_ACT, &KEY_OPEN))],
        ),
        89 => (0..crate::people::SAVED_COUNT)
            .map(crate::people::saved_label)
            .collect::<Vec<_>>()
            .join(" | "),
        67 => crate::car::engine(),
        68 => crate::car::lights(),
        69 => crate::car::doors(),
        70 => crate::car::hazards(),
        71 => crate::car::bring_mine(g),
        72 => crate::car::autopilot(g),
        73 => crate::world::kill_near(g),
        74 => crate::world::nuke(g),
        75 => crate::world::clear_area(g),
        76 => crate::swap::switch_lead(),
        77 => crate::swap::play_nearest(g),
        78 => crate::swap::back_to_me(),
        81 => play_as_selected(g),
        82 => crate::swap::play_as(g, 0x9546_0bfd_b390_7738, "Mandy"),
        44 => crate::people::spawn(g),
        63 => crate::people::spawn_enemies(g),
        57 => crate::outfit::next_outfit(g),
        58 => crate::outfit::remove_piece(g),
        59 => crate::outfit::put_back(g),
        60 => crate::outfit::toggle(g),
        61 => crate::outfit::toggle_guards(g),
        46 => crate::people::cycle_count(),
        47 => crate::people::bodyguards(g),
        66 => crate::people::cycle_guard_count(),
        48 => crate::people::dismiss(g),
        49 => crate::people::give_weapons(g),
        51 => crate::character::armour(g),
        52 => crate::wanted::next_crime_tier(),
        53 => match crate::spawn::route_end(&crate::spawn::MISSION_GPS_SLOTS) {
            Some([x, y, _]) => teleport_xy(g, ped, x, y, "the mission objective"),
            None => tr("no mission route on the GPS").into(),
        },
        54 => crate::people::act_on_nearby(g),
        55 => crate::esp::cycle(),
        56 => crate::esp::cycle_range(),
        62 => crate::mission::skip(),
        42 => {
            let c = (CORNER.load(Ordering::Relaxed) + 1) % 4;
            CORNER.store(c, Ordering::Relaxed);
            format!("{}: {}", tr("Menu"), tr(CORNERS[c]))
        }
        3 => bring_nearest_vehicle(g, ped, p, f),
        23 => crate::wanted::clear_all(),
        24 => {
            let n = crate::wanted::level(g, ped).unwrap_or(0) + 1;
            if !crate::wanted::set_level(g, ped, n) {
                return tr("could not set the wanted level").into();
            }
            crate::nap(std::time::Duration::from_millis(500));
            match crate::wanted::level(g, ped).unwrap_or(0) {
                0 => tr("wanted level stays 0 (never wanted or police ignore me is on)").into(),
                now => fmt("wanted level {level}", &[&now]),
            }
        }
        25 => {
            let on = !crate::wanted::NEVER.load(std::sync::atomic::Ordering::Relaxed);
            crate::wanted::set_never(g, ped, on);
            format!(
                "{} {}",
                tr("Never wanted"),
                tr(if on { "on" } else { "off" })
            )
        }
        26..=28 => {
            let f = [
                &crate::player::GOD,
                &crate::player::AMMO,
                &crate::player::STAMINA,
            ][i - 26];
            let on = !f.fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
            match i {
                26 => crate::player::set_god(g, ped, on),
                27 => crate::player::set_ammo(g, ped, on),
                _ => crate::player::set_stamina(g, ped, on),
            }
            format!("{} {}", tr(ROOT[i]), tr(if on { "on" } else { "off" }))
        }
        29 => {
            if crate::player::heal(g, ped) {
                tr("healed").into()
            } else {
                tr("could not heal").into()
            }
        }
        30 => match crate::spawn::nearest_vehicle(g, 3.0) {
            Some(v) if crate::player::fix_car(g, v) => tr("car repaired").into(),
            _ => tr("get in or next to a car first").into(),
        },
        31 => time_of_day(g, true),
        32 => match crate::spawn::nearest_vehicle(g, 3.0) {
            Some(v) => match crate::spawn::clear_slot(g, v, crate::spawn::TRACKER_SLOT) {
                0 => tr("this car has no tracker").into(),
                _ => tr("tracker removed").into(),
            },
            None => tr("get in or next to a car first").into(),
        },
        22 => match crate::spawn::nearest_vehicle(g, 3.0) {
            Some(veh) => crate::garage::make_active(g, ped, veh)
                .unwrap_or_else(|e| fmt("not made yours: {0}", &[&e])),
            None => tr("get in a car first").into(),
        },
        4 => {
            crate::props::remove_last();
            tr("removed last spawn").into()
        }
        5 | 6 => {
            let (e, car) = carried(g, ped);
            let p = if car {
                crate::game::world_position(e).unwrap_or(p)
            } else {
                p
            };
            let to = if i == 5 {
                [p[0] + f[0] * 50.0, p[1] + f[1] * 50.0, p[2]]
            } else {
                [p[0], p[1], p[2] + 20.0]
            };
            if !crate::spawn::teleport(g, e, to) {
                return tr("teleport failed").into();
            }
            if car && i == 5 {
                crate::scriptthread::entity_cmd(
                    g.base,
                    e,
                    crate::scriptthread::SET_VEHICLE_ON_GROUND_PROPERLY,
                    &[0, 0, 0],
                );
            }
            format!("{}{}", ROOT[i], if car { ", with your car" } else { "" })
        }
        80 => {
            static ARMED: Mutex<Option<std::time::Instant>> = Mutex::new(None);
            let armed = ARMED
                .lock()
                .unwrap()
                .take()
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3));
            if !armed {
                *ARMED.lock().unwrap() = Some(std::time::Instant::now());
                return tr("Press again to reset everything").into();
            }
            crate::settings::reset_all(g)
        }
        7 => (0..crate::positions::COUNT)
            .map(crate::positions::label)
            .collect::<Vec<_>>()
            .join(" | "),
        9 => teleport_waypoint(g, ped),
        10 => match crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed) {
            0 => tr("no vehicle spawned yet").into(),
            v if crate::spawn::seat_driver(g, ped, v) => tr("in the driver's seat").into(),
            _ => tr("could not seat the player").into(),
        },
        11 => {
            let count = crate::spawn::delete_spawned_vehicles(g);
            crate::lang::fmt("removed {count} spawned vehicles", &[&count])
        }
        12 => dirt_colour(g, true),
        13 => {
            let n = crate::wallet::fill_amount();
            if crate::spawn::give_cash(g, ped, n) {
                fmt("wallet: +${amount}", &[&n])
            } else {
                tr("the wallet is already full").into()
            }
        }
        64 => quick_pick(true),
        90 if !crate::outfit::active() => tr("you are dressed").into(),
        90 => crate::outfit::toggle(g),
        36..=39 => {
            if !crate::toggles::in_vehicle() {
                return tr("get in a car first").into();
            }
            let before = if i == 38 {
                crate::toggles::fuel()
            } else {
                None
            };
            crate::toggles::once(
                [
                    crate::toggles::FLIP,
                    crate::toggles::BOOST,
                    crate::toggles::REFUEL,
                    crate::toggles::FILTHY,
                ][i - 36],
            );
            if let Some(before) = before {
                crate::nap(std::time::Duration::from_millis(300));
                return crate::toggles::fuel().map_or(tr("tank full").into(), |f| {
                    fmt(
                        "tank {before} -> {after}",
                        &[&before.split(" /").next().unwrap_or(""), &f],
                    )
                });
            }
            tr(["flipped", "boost!", "tank full", "as filthy as it gets"][i - 36]).into()
        }
        35 => match crate::spawn::fill_bank(g, ped) {
            Ok((a, b)) if b > a => fmt("bank ${before} -> ${after}", &[&a, &b]),
            Ok((a, _)) => fmt("the bank is full (${amount})", &[&a]),
            Err(e) => e,
        },
        14 => {
            let v = crate::spawn::nearest_vehicle(g, 3.0).unwrap_or_else(|| {
                crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed)
            });
            if v == 0 {
                return tr("no vehicle").into();
            }
            crate::spawn::set_paint(g, v, None).map_or(tr("could not paint").into(), |h| {
                fmt("paint {0}", &[&format_args!("{h:#x}")])
            })
        }
        15 => {
            let v = crate::spawn::nearest_vehicle(g, 3.0).unwrap_or_else(|| {
                crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed)
            });
            if v == 0 {
                return tr("no vehicle").into();
            }
            crate::spawn::set_finish(g, v, None).map_or(tr("could not change finish").into(), |h| {
                fmt("finish {0}", &[&format_args!("{h:#x}")])
            })
        }
        16 => {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
            let Some(hash) = crate::mem::read::<u64>(v + 0x20)
                .and_then(|mi| crate::mem::read::<u64>(mi + 0x60))
                .filter(|_| v != 0)
            else {
                return tr("no vehicle spawned yet").into();
            };
            let presets = crate::spawn::presets_of(g, hash);
            if presets.is_empty() {
                return tr("this model has no variation presets").into();
            }
            let i = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % presets.len();
            crate::spawn::PRESET.store(presets[i], std::sync::atomic::Ordering::Relaxed);
            crate::spawn::delete_one(g, v);
            format!(
                "variant {}/{} ({:#x}): {}",
                i + 1,
                presets.len(),
                presets[i],
                spawn_entry(g, Kind::Vehicle, "variant", hash, 5.0)
            )
        }
        17 => {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
            let Some(hash) = crate::mem::read::<u64>(v + 0x20)
                .and_then(|mi| crate::mem::read::<u64>(mi + 0x60))
                .filter(|_| v != 0)
            else {
                return tr("no vehicle spawned yet").into();
            };
            let parts = crate::spawn::parts_of(g, hash);
            if parts.is_empty() {
                return tr("this model has no part presets").into();
            }
            let i = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % parts.len();
            let whole = crate::spawn::LAST_PRESET.load(std::sync::atomic::Ordering::Relaxed);
            crate::spawn::PRESET.store(whole, std::sync::atomic::Ordering::Relaxed);
            crate::spawn::HOLDER_SET
                .lock()
                .unwrap()
                .push((2, 0xffff_ffff_0000_0000 | u64::from(parts[i])));
            crate::spawn::delete_one(g, v);
            format!(
                "upgrade {}/{} ({:#x}): {}",
                i + 1,
                parts.len(),
                parts[i],
                spawn_entry(g, Kind::Vehicle, "upgrade", hash, 5.0)
            )
        }
        18 => {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
            let Some(hash) = crate::mem::read::<u64>(v + 0x20)
                .and_then(|mi| crate::mem::read::<u64>(mi + 0x60))
                .filter(|_| v != 0)
            else {
                return tr("no vehicle spawned yet").into();
            };
            let list = crate::spawn::unique_variants(g, hash);
            if list.is_empty() {
                return tr("no unique variants listed for this model").into();
            }
            let i = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % list.len();
            let (name, item, preset) = &list[i];
            crate::spawn::delete_one(g, v);
            let r = spawn_entry(g, Kind::Vehicle, "variant", hash, 5.0);
            let v = crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);
            let ok = if *preset {
                crate::spawn::apply_vehicle_preset(g, v, *item) > 0
            } else {
                crate::spawn::install_item(g, v, *item)
            };
            if ok {
                format!("{name} ({}/{}): {r}", i + 1, list.len())
            } else {
                fmt("{0}: could not install", &[name])
            }
        }
        19 | 33 => match crate::spawn::nearest_vehicle(g, 6.0) {
            Some(v) => crate::spawn::randomize(g, v, i == 33),
            None => tr("no vehicle within 6 m").into(),
        },
        _ => String::new(),
    }
}

fn step1(v: usize, n: usize, fwd: bool) -> usize {
    if fwd {
        v % n + 1
    } else if v <= 1 {
        n
    } else {
        v - 1
    }
}

const TIMES: [(i32, &str); 4] = [
    (7, "morning"),
    (12, "noon"),
    (19, "evening"),
    (0, "midnight"),
];
static TIME: AtomicUsize = AtomicUsize::new(0);

fn time_of_day(g: &Game, fwd: bool) -> String {
    let k = step1(TIME.load(Ordering::Relaxed), TIMES.len(), fwd);
    TIME.store(k, Ordering::Relaxed);
    let (h, name) = TIMES[k - 1];
    crate::player::set_time(g, h);
    fmt("time: {0} ({1}:00)", &[&name, &h])
}

const DIRTS: [(&str, [f32; 3]); 6] = [
    ("red", [0.8, 0.02, 0.02]),
    ("blue", [0.02, 0.1, 0.8]),
    ("green", [0.05, 0.6, 0.08]),
    ("gold", [0.8, 0.55, 0.1]),
    ("white", [0.9, 0.9, 0.9]),
    ("black", [0.02, 0.02, 0.02]),
];
static DIRT: AtomicUsize = AtomicUsize::new(0);

fn dirt_colour(g: &Game, fwd: bool) -> String {
    let v = crate::spawn::LAST_VEHICLE.load(Ordering::Relaxed);
    if v == 0 {
        return tr("no vehicle spawned yet").into();
    }
    let k = step1(DIRT.load(Ordering::Relaxed), DIRTS.len(), fwd);
    DIRT.store(k, Ordering::Relaxed);
    let (name, rgb) = DIRTS[k - 1];
    if crate::spawn::set_dirt_colour(g, v, rgb) {
        fmt("dirt colour {0}", &[&name])
    } else {
        tr("could not recolour").into()
    }
}

fn quick_pick(fwd: bool) -> String {
    let k = step1(QUICK.load(Ordering::Relaxed), QUICK_PICKS.len(), fwd);
    QUICK.store(k, Ordering::Relaxed);
    let (name, key) = QUICK_PICKS[k - 1];
    crate::people::choose(key, name)
}

/// Become the Favorites / Browse people selection currently chosen for single-player.
fn play_as_selected(g: &Game) -> String {
    let (key, name) = match QUICK.load(Ordering::Relaxed) {
        0 => crate::people::chosen_model(),
        k => {
            let (name, key) = QUICK_PICKS[(k - 1) % QUICK_PICKS.len()];
            crate::people::choose(key, name);
            (key, name.to_string())
        }
    };
    if key == 0 {
        return tr("pick a person first (Favorites, or Browse people)").into();
    }
    crate::swap::play_as(g, key, &name)
}

fn slider(i: usize) -> Option<(Option<usize>, usize)> {
    use crate::{esp, jiggle, people, toggles};
    let at = |v: usize, n: usize| Some((Some(v % n), n));
    let at1 = |v: usize, n: usize| Some((v.checked_sub(1), n));
    match i {
        43 => at(
            toggles::FLY_SPEED.load(Ordering::Relaxed) as usize,
            toggles::FLY.len(),
        ),
        t @ (105 | 106) => at(
            toggles::LEVEL[t - 105].load(Ordering::Relaxed) as usize,
            toggles::LEVELS.len(),
        ),
        143 => at(
            toggles::VIGNETTE.load(Ordering::Relaxed) as usize,
            toggles::VIGNETTES.len(),
        ),
        41 => at(
            toggles::WEATHER.load(Ordering::Relaxed) as usize,
            toggles::WEATHERS.len(),
        ),
        55 => at(esp::MODE.load(Ordering::Relaxed), esp::MODES.len()),
        56 => at(esp::RANGE.load(Ordering::Relaxed), 4),
        46 => at(people::COUNT.load(Ordering::Relaxed), people::COUNTS.len()),
        66 => at(
            people::GUARD_COUNT.load(Ordering::Relaxed),
            people::GUARD_SIZES.len(),
        ),
        83 | 84 => at(
            jiggle::LEVEL[i - 83].load(Ordering::Relaxed),
            jiggle::LEVELS[i - 83],
        ),
        94..=96 => Some(crate::body::slider(i - 94)),
        42 => at(CORNER.load(Ordering::Relaxed), CORNERS.len()),
        52 => at(HERE.lock().unwrap().crime, 7),
        31 => at1(TIME.load(Ordering::Relaxed), TIMES.len()),
        12 => at1(DIRT.load(Ordering::Relaxed), DIRTS.len()),
        64 => at1(QUICK.load(Ordering::Relaxed), QUICK_PICKS.len()),
        _ => None,
    }
}

fn slide_back(g: &Game, i: usize) -> String {
    use crate::{esp, jiggle, people, toggles};
    match i {
        43 => toggles::prev_fly(),
        t @ (105 | 106) => toggles::prev_level(t - 105),
        143 => toggles::step_vignette(false),
        41 => toggles::prev_weather(),
        55 => esp::prev(),
        56 => esp::prev_range(),
        46 => people::prev_count(),
        66 => people::prev_guard_count(),
        83 | 84 => jiggle::prev(g, i - 83),
        94..=96 => crate::body::step(i - 94, false),
        42 => {
            let c = (CORNER.load(Ordering::Relaxed) + CORNERS.len() - 1) % CORNERS.len();
            CORNER.store(c, Ordering::Relaxed);
            format!("{}: {}", tr("Menu"), tr(CORNERS[c]))
        }
        52 => crate::wanted::prev_crime_tier(),
        31 => time_of_day(g, false),
        12 => dirt_colour(g, false),
        64 => quick_pick(false),
        _ => String::new(),
    }
}

pub(crate) fn teleport_waypoint(g: &Game, ped: u64) -> String {
    let Some([x, y]) = crate::spawn::waypoint(g) else {
        return tr("no waypoint set on the map").into();
    };
    teleport_xy(g, ped, x, y, "the waypoint")
}

fn teleport_xy(g: &Game, ped: u64, x: f32, y: f32, what: &str) -> String {
    let z = crate::spawn::ground_z(g, x, y, 1000.0).unwrap_or(100.0);
    let (e, car) = carried(g, ped);
    if !crate::spawn::teleport(g, e, [x, y, z + 2.0]) {
        return larp_core::i18n::text("trainer.landmarks.failed").into();
    }
    let hold = |on: u64| crate::scriptthread::entity_cmd(g.base, e, 0x294E_68AB_8261_0485, &[on]);
    hold(1);
    crate::nap(std::time::Duration::from_millis(2000));
    if let Some(z2) = crate::spawn::ground_z(g, x, y, z + 50.0) {
        crate::spawn::teleport(g, e, [x, y, z2 + 1.2]);
    }
    hold(0);
    if car {
        crate::scriptthread::entity_cmd(
            g.base,
            e,
            crate::scriptthread::SET_VEHICLE_ON_GROUND_PROPERLY,
            &[0, 0, 0],
        );
    }
    log!("menu: teleport to {what} {x:.0}, {y:.0} (ground {z:.1}, car {car})");
    let destination = format!("{what} {x:.0}, {y:.0}");
    if car {
        larp_core::i18n::format("trainer.landmarks.arrived_car", &[&destination])
    } else {
        larp_core::i18n::format("trainer.landmarks.arrived", &[&destination])
    }
}

pub(crate) fn carried(g: &Game, ped: u64) -> (u64, bool) {
    match crate::toggles::in_vehicle()
        .then(|| crate::spawn::nearest_vehicle(g, 3.0))
        .flatten()
    {
        Some(v) => (v, true),
        None => (ped, false),
    }
}

static TRACKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Clone, Copy, Default, PartialEq)]
struct Here {
    car: bool,
    damaged: bool,
    flipped: bool,
    wanted: bool,
    hurt: bool,
    locked: bool,
    inside: bool,
    bond: &'static str,
    partners: bool,
    tempers: [&'static str; 2],
    crime: usize,
    waypoint: bool,
    route: bool,
}
static HERE: Mutex<Here> = Mutex::new(Here {
    car: false,
    damaged: false,
    flipped: false,
    wanted: false,
    hurt: false,
    locked: false,
    inside: false,
    bond: "",
    partners: false,
    tempers: ["", ""],
    crime: 0,
    waypoint: false,
    route: false,
});

fn sense(g: &Game) -> Option<mpsc::Receiver<(Here, bool)>> {
    let near = crate::spawn::nearest_vehicle(g, 3.0);
    let tracked =
        near.is_some_and(|v| crate::spawn::has_item(g, v, crate::spawn::ADVANCED_TRACKER));
    let base = g.base;
    crate::scriptthread::try_call_async(move || {
        use crate::scriptthread::{PLAYER_PED_ID, native};
        let lo = |r: Option<[u64; 4]>| r.map_or(0.0, |r| f32::from_bits(r[0] as u32));
        let Some(r) = native(PLAYER_PED_ID, &[]) else {
            return (Here::default(), tracked);
        };
        let p = [r[0], r[1]];
        let inside = native(0xE5D1_5782_9F6B_52FE, &[p[0], p[1], 0])
            .map(|r| [r[0], r[1]])
            .filter(|v| v[0] != 0);
        let car = inside.or(near.map(|v| crate::scriptthread::handle_of(base, v)));
        let int = |r: Option<[u64; 4]>| r.map_or(0, |r| r[0] as u32 as i32);
        let health = int(native(0x158C_3F08_7DC9_7878, &p));
        let max = int(native(0x17CD_B10C_B8FF_5BE9, &p));
        (
            Here {
                car: car.is_some(),
                damaged: car.is_some_and(|v| lo(native(0x81CC_3E91_BDEE_C47A, &v)) < 0.99),
                flipped: car.is_some_and(|v| lo(native(0xAE9F_3C41_A9C6_7419, &v)) < 0.5),
                wanted: int(native(0xF674_0262_543A_CD06, &p)) > 0 || crate::wanted::heat_left(p),
                hurt: max > 0 && health < max,
                locked: car.is_some_and(|v| {
                    native(0xB0DB_962C_3798_02EB, &v).is_some_and(|r| r[0] as u32 > 1)
                }),
                inside: inside.is_some(),
                bond: crate::character::bond_label(),
                partners: crate::character::partners(),
                tempers: [
                    crate::character::temper_label(0),
                    crate::character::temper_label(1),
                ],
                crime: crate::wanted::crime_tier(p),
                waypoint: native(crate::scriptthread::IS_WAYPOINT_ACTIVE, &[])
                    .is_some_and(|r| r[0] & 0xff != 0),
                route: crate::spawn::MISSION_GPS_SLOTS.iter().any(|&s| {
                    native(0xA622_71C0_366E_CBA9, &[s]).is_some_and(|r| r[0] & 0xff != 0)
                }),
            },
            tracked,
        )
    })
}

fn applies(i: usize, h: &Here) -> bool {
    match i {
        32 => TRACKED.load(Ordering::Relaxed),
        30 => h.car && h.damaged,
        36 => h.car && h.flipped,
        37 | 38 | 39 | 40 | 12 | 14..=19 | 33 | 121 => h.car,
        67..=70 | 72 => h.inside,
        23 => h.wanted,
        29 => h.hurt,
        9 => true,
        53 => h.route,
        74 => h.waypoint,
        78 => crate::swap::is_borrowed(),
        90 => crate::outfit::active(),
        48 => crate::people::has_guards(),
        _ => true,
    }
}

fn apply_sense(h: Here, tracked: bool) {
    let tracked_before = TRACKED.swap(tracked, Ordering::Relaxed);
    let before = std::mem::replace(&mut *HERE.lock().unwrap(), h);
    let changed = before != h;
    if !MENU.lock().unwrap().open {
        let new = if tracked && !tracked_before {
            Some(("Advanced tracker in this car", None, 32))
        } else if h.car && h.flipped && !before.flipped {
            Some(("Car on its side", Some(15), 36))
        } else if h.wanted && !before.wanted {
            Some(("Wanted: clear stars and heat", Some(6), 23))
        } else if h.locked && !h.inside && !before.locked {
            Some(("Locked car", Some(2), 40))
        } else {
            None
        };
        if let Some((text, section, action)) = new {
            *PROMPT.lock().unwrap() = Some((text, section, action, std::time::Instant::now()));
        }
        return;
    }
    let mut m = MENU.lock().unwrap();
    if changed
        && m.at.is_none()
        && m.var.is_none()
        && m.cars.is_none()
        && m.pick.is_none()
        && !m.slots
        && !m.saved
    {
        let level = m.sel.len() - 1;
        let was = m.rows.get(m.sel[level]).cloned();
        rebuild(&mut m);
        let at = was.and_then(|w| {
            m.rows.iter().position(|r| {
                std::mem::discriminant(r) == std::mem::discriminant(&w) && row_key(r) == row_key(&w)
            })
        });
        m.sel[level] = at.unwrap_or(m.sel[level].min(m.rows.len().saturating_sub(1)));
    }
}

static SENSE_PENDING: Mutex<Option<mpsc::Receiver<(Here, bool)>>> = Mutex::new(None);
static SENSE_LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn update_sense(g: &Game) {
    let pending = SENSE_PENDING.lock().unwrap().take();
    if let Some(rx) = pending {
        match rx.try_recv() {
            Ok((h, tracked)) => {
                apply_sense(h, tracked);
            }
            Err(mpsc::TryRecvError::Disconnected) => {}
            Err(mpsc::TryRecvError::Empty) => {
                *SENSE_PENDING.lock().unwrap() = Some(rx);
                return;
            }
        }
    }
    let interval = if MENU.lock().unwrap().open {
        std::time::Duration::from_secs(1)
    } else {
        std::time::Duration::from_secs(2)
    };
    {
        let mut last = SENSE_LAST.lock().unwrap();
        if last.is_some_and(|t| t.elapsed() < interval) {
            return;
        }
        *last = Some(std::time::Instant::now());
    }
    if let Some(rx) = sense(g) {
        *SENSE_PENDING.lock().unwrap() = Some(rx);
    }
}

static ACTION_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn queue_job(job: Box<dyn FnOnce() -> String + Send>) {
    if ACTION_BUSY.swap(true, Ordering::AcqRel) {
        MENU.lock().unwrap_or_else(|e| e.into_inner()).status =
            tr("Trainer action is still running").into();
        return;
    }
    MENU.lock().unwrap().status = tr("working...").into();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job))
            .unwrap_or_else(|_| tr("Trainer action failed").into());
        log!("menu: {result}");
        MENU.lock().unwrap_or_else(|e| e.into_inner()).status = result.clone();
        if !MENU.lock().unwrap_or_else(|e| e.into_inner()).open {
            *TOAST_CLOSED.lock().unwrap_or_else(|e| e.into_inner()) =
                Some((result, std::time::Instant::now()));
        }
        ACTION_BUSY.store(false, Ordering::Release);
    });
}

#[allow(clippy::type_complexity)]
static PROMPT: Mutex<Option<(&'static str, Option<usize>, usize, std::time::Instant)>> =
    Mutex::new(None);
static TOAST_CLOSED: Mutex<Option<(String, std::time::Instant)>> = Mutex::new(None);
const PROMPT_FOR: std::time::Duration = std::time::Duration::from_secs(6);

fn closed_banner() -> Option<(String, bool)> {
    if let Some((t, ..)) = prompt() {
        return Some((t.to_string(), true));
    }
    let mut r = TOAST_CLOSED.lock().unwrap();
    if r.as_ref()
        .is_some_and(|(_, t)| t.elapsed() > std::time::Duration::from_secs(3))
    {
        *r = None;
    }
    r.as_ref().map(|(s, _)| (s.clone(), false))
}

fn prompt() -> Option<(&'static str, Option<usize>, usize)> {
    let mut p = PROMPT.lock().unwrap();
    if p.is_some_and(|(.., t)| t.elapsed() > PROMPT_FOR) {
        *p = None;
    }
    p.map(|(text, s, a, _)| (text, s, a))
}

fn row_key(r: &Row) -> usize {
    match r {
        Row::Action(i) | Row::Section(i) => *i,
        Row::AddonPage(page) => page.page,
        Row::AddonItem(item) => item.item,
        Row::AddonRoot => usize::MAX,
        _ => usize::MAX,
    }
}

pub(crate) fn close() {
    let mut m = MENU.lock().unwrap_or_else(|e| e.into_inner());
    let was_open = m.open;
    m.open = false;
    m.addons_open = false;
    m.addon_page = None;
    m.addon_edit = None;
    OPEN.store(false, Ordering::Release);
    TYPING.store(false, Ordering::Release);
    end_search(&mut m);
    KEYS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    if was_open {
        crate::addons::emit(2, std::ptr::null(), 0);
    }
}

/// Toggle open/close on the host gameinput poll (same moment as F10). Catalog
/// fill stays on the worker so the 8 ms poll never runs `load_all`.
pub(crate) fn toggle_open_from_host() {
    if crate::SETTINGS_OPEN.load(Ordering::Acquire) {
        return;
    }
    let mut m = MENU.lock().unwrap_or_else(|e| e.into_inner());
    m.open = !m.open;
    OPEN.store(m.open, Ordering::Relaxed);
    if m.open {
        set_online_input_capture(false);
        crate::reset_online_toggle();
        crate::addons::emit(1, std::ptr::null(), 0);
    } else {
        crate::addons::emit(2, std::ptr::null(), 0);
    }
    end_search(&mut m);
    m.addon_edit = None;
    m.addons_open = false;
    m.addon_page = None;
    TYPING.store(false, Ordering::Relaxed);
    KEYS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    if m.open && m.rows.is_empty() {
        m.sel = vec![0];
        rebuild(&mut m);
    }
    if m.open
        && let Some((_, section, action)) = prompt()
    {
        *PROMPT.lock().unwrap() = None;
        go_to(&mut m, section, Row::Action(action));
    }
}

pub fn tick(g: &Game) {
    if crate::SETTINGS_OPEN.load(Ordering::Acquire) {
        close();
        return;
    }
    crate::outfit::note_player(g);
    update_sense(g);

    // Open/close is applied in `blocks_input` → `toggle_open_from_host` (F10-style).
    // Finish catalog load here so the host poll stays light.
    if OPEN.load(Ordering::Relaxed) {
        let mut m = MENU.lock().unwrap_or_else(|e| e.into_inner());
        if m.cats[0].is_empty() {
            load_all(&mut m);
            if m.rows.is_empty() {
                m.sel = vec![0];
                rebuild(&mut m);
            }
        }
    }

    if crate::take_act_request()
        && let Some((_, _, action)) = prompt()
    {
        *PROMPT.lock().unwrap() = None;
        let g = *g;
        queue_job(Box::new(move || run_action(&g, action)));
    }

    // Nav is pumped on the host poll (`pump_host_keys`). Drain any leftover
    // here if the poll could not (e.g. before HOST_GAME is published).
    if OPEN.load(Ordering::Relaxed) {
        drain_host_keys(g);
    }
    if MONEY_DIRTY.swap(false, Ordering::Relaxed) {
        crate::wallet::refresh(g);
    }
}

#[allow(clippy::if_same_then_else)]
fn drain_host_keys(g: &Game) {
    let pending: Vec<Key> = {
        let mut q = KEYS.lock().unwrap_or_else(|e| e.into_inner());
        q.drain(..).collect()
    };
    if pending.is_empty() {
        return;
    }
    let mut job: Option<Box<dyn FnOnce() -> String + Send>> = None;
    {
        let mut m = MENU.lock().unwrap_or_else(|e| e.into_inner());
        for press in pending {
            if let Some((item, mut text)) = m.addon_edit.take() {
                match press {
                    Key::Char(c) if text.chars().count() < 128 => {
                        text.push(c);
                        m.addon_edit = Some((item, text));
                    }
                    Key::Bksp => {
                        text.pop();
                        m.addon_edit = Some((item, text));
                    }
                    Key::Esc | Key::Move(6) => {
                        TYPING.store(false, Ordering::Relaxed);
                        m.status = tr("Cancel").into();
                    }
                    Key::Move(4 | 5) => {
                        TYPING.store(false, Ordering::Relaxed);
                        let (addon, page, item_index) = (item.addon, item.page, item.item);
                        job = Some(Box::new(move || {
                            crate::addons::set_text(addon, page, item_index, &text)
                        }));
                    }
                    _ => m.addon_edit = Some((item, text)),
                }
                if m.addon_edit.is_none() && job.is_none() && TYPING.load(Ordering::Relaxed) {
                    TYPING.store(false, Ordering::Relaxed);
                }
                continue;
            }
            if m.search.is_some() {
                if let Some(j) = search_key(g, &mut m, Some(press)) {
                    job = Some(j);
                }
                continue;
            }
            let n = m.rows.len().max(1);
            let level = m.sel.len() - 1;
            let mut edge = [false; 6];
            let mut back_key = false;
            match press {
                Key::Move(1) => edge[1] = true,
                Key::Move(2) => edge[2] = true,
                Key::Move(3) => edge[3] = true,
                Key::Move(4) => edge[4] = true,
                Key::Move(5) => edge[5] = true,
                Key::Move(6) => back_key = true,
                Key::Jump(d) => m.sel[level] = jump(m.sel[level], n, d),
                Key::Tab => start_search(&mut m),
                _ => {}
            }
            if edge[1] {
                m.sel[level] = (m.sel[level] + n - 1) % n;
            }
            if edge[2] {
                m.sel[level] = (m.sel[level] + 1) % n;
            }
            let on_slider = match m.rows.get(m.sel[level]) {
                Some(&Row::Action(i)) if m.at.is_none() && slider(i).is_some() => Some(i),
                _ => None,
            };
            let addon_step = match m.rows.get(m.sel[level]) {
                Some(Row::AddonItem(item)) if item.enabled && item.stepable => Some(item.clone()),
                _ => None,
            };
            if (edge[3] || edge[4])
                && let Some(item) = addon_step
            {
                let (addon, page, item_index) = (item.addon, item.page, item.item);
                let direction = if edge[3] { -1 } else { 1 };
                job = Some(Box::new(move || {
                    crate::addons::activate(addon, page, item_index, direction)
                }));
            } else if edge[3]
                && let Some(i) = on_slider
            {
                let g = *g;
                job = Some(Box::new(move || slide_back(&g, i)));
            } else if (edge[3] || back_key) && level > 0 {
                m.sel.pop();
                if m.pick.take().is_some()
                    || m.cars.take().is_some()
                    || std::mem::take(&mut m.slots)
                    || std::mem::take(&mut m.saved)
                {
                } else if m.var_group.take().is_some() {
                } else if m.addon_page.take().is_some() {
                    m.addons_open = true;
                } else if m.addons_open {
                    m.addons_open = false;
                } else if m.section == Some(25) && m.landmark_region.take().is_some() {
                } else if m.section == Some(26) && m.scenario_group.take().is_some() {
                } else if m.var.take().is_none() && m.path.pop().is_none() && m.at.take().is_none()
                {
                    m.section = m.section.and_then(parent);
                    if m.section != Some(25) {
                        m.landmarks = None;
                    }
                    if m.section != Some(26) {
                        m.scenarios = None;
                    }
                }
                rebuild(&mut m);
            }
            if (edge[4] || edge[5])
                && let Some(r) = m.rows.get(m.sel[level]).cloned()
            {
                job = activate(g, &mut m, r, edge[4]);
            }
        }
    }
    if let Some(job) = job {
        queue_job(job);
    }
}

fn start_search(m: &mut Menu) {
    m.search = Some(Search {
        text: String::new(),
        hits: Vec::new(),
        sel: 0,
    });
    TYPING.store(true, Ordering::Relaxed);
}

fn end_search(m: &mut Menu) {
    m.search = None;
    TYPING.store(false, Ordering::Relaxed);
}

fn set_search(m: &mut Menu, text: String) {
    let hits = search_hits(
        m.index.iter().map(|f| (f.hay.as_str(), f.sec.as_str())),
        &text,
    );
    m.search = Some(Search { text, hits, sel: 0 });
}

fn go_to(m: &mut Menu, section: Option<usize>, row: Row) {
    (m.at, m.var, m.var_group, m.cars, m.pick, m.slots, m.saved) =
        (None, None, None, None, None, false, false);
    m.path.clear();
    m.section = None;
    rebuild(m);
    m.sel = vec![0];
    let select = |m: &mut Menu, row: &Row| {
        let level = m.sel.len() - 1;
        if let Some(i) = m.rows.iter().position(|r| {
            std::mem::discriminant(r) == std::mem::discriminant(row) && row_key(r) == row_key(row)
        }) {
            m.sel[level] = i;
        }
    };
    for k in section.map(chain).unwrap_or_default() {
        select(m, &Row::Section(k));
        m.section = Some(k);
        rebuild(m);
        m.sel.push(0);
    }
    select(m, &row);
}

fn search_key(
    g: &Game,
    m: &mut Menu,
    press: Option<Key>,
) -> Option<Box<dyn FnOnce() -> String + Send>> {
    let s = m.search.as_mut()?;
    let n = s.hits.len().max(1);
    match press? {
        Key::Char(c) if s.text.len() < 40 => {
            let t = format!("{}{c}", s.text);
            set_search(m, t);
        }
        Key::Esc => end_search(m),
        Key::Bksp if s.text.is_empty() => end_search(m),
        Key::Bksp => {
            let mut t = s.text.clone();
            t.pop();
            set_search(m, t);
        }
        Key::Move(1) => s.sel = (s.sel + n - 1) % n,
        Key::Move(2) => s.sel = (s.sel + 1) % n,
        Key::Jump(d) => s.sel = jump(s.sel, n, d),
        Key::Move(k @ (4 | 5)) => {
            let f = m.index.get(*s.hits.get(s.sel)?)?;
            let (section, row) = (f.section, f.row.clone());
            let opens = matches!(
                row,
                Row::Section(_)
                    | Row::AddonRoot
                    | Row::AddonPage(_)
                    | Row::Action(0..=2 | 7 | 45 | 20 | 21 | 34 | 50 | 65 | 79 | 89)
            );
            if !opens {
                return activate(g, m, row, k == 4);
            }
            end_search(m);
            go_to(m, section, row.clone());
            return activate(g, m, row, k == 4);
        }
        _ => {}
    }
    None
}

fn activate(
    g: &Game,
    m: &mut Menu,
    row: Row,
    right: bool,
) -> Option<Box<dyn FnOnce() -> String + Send>> {
    let mut job: Option<Box<dyn FnOnce() -> String + Send>> = None;
    match row {
        Row::Search => start_search(m),
        Row::AddonRoot => {
            m.addons_open = true;
            m.addon_settings_open = false;
            m.addon_page = None;
            m.sel.push(0);
            rebuild(m);
        }
        Row::AddonSettings => {
            m.addons_open = false;
            m.addon_settings_open = true;
            m.sel.push(0);
            rebuild(m);
        }
        Row::AddonMaster(enabled) => {
            let next = !enabled;
            job = Some(Box::new(move || {
                crate::addons::set_enabled(next);
                crate::addons::rescan();
                larp_core::i18n::text(if next {
                    "trainer.addons_enabled_status"
                } else {
                    "trainer.addons_disabled_status"
                })
                .into()
            }));
            rebuild(m);
        }
        Row::AddonRescan => {
            job = Some(Box::new(|| {
                crate::addons::rescan();
                larp_core::i18n::text("trainer.addons_rescanned").into()
            }));
            rebuild(m);
        }
        Row::AddonEntry(entry) => {
            let (index, enabled, name) = (entry.index, !entry.enabled, entry.name.clone());
            job = Some(Box::new(move || {
                crate::addons::set_addon_enabled(index, enabled);
                larp_core::i18n::format(
                    if enabled {
                        "trainer.addon_enabled_status"
                    } else {
                        "trainer.addon_disabled_status"
                    },
                    &[&name],
                )
            }));
            rebuild(m);
        }
        Row::AddonPage(page) => {
            m.addons_open = true;
            m.addon_page = Some(page);
            m.sel.push(0);
            rebuild(m);
        }
        Row::AddonItem(item) if !item.enabled => {}
        Row::AddonItem(item) => {
            if let Some(page) = item.target.clone() {
                m.addon_page = Some(page);
                m.sel.push(0);
                rebuild(m);
            } else if let Some((prompt, value)) = item.text_input.clone() {
                m.status = prompt;
                m.addon_edit = Some((item, value));
                TYPING.store(true, Ordering::Relaxed);
            } else {
                let (addon, page, item_index) = (item.addon, item.page, item.item);
                let direction = i32::from(right);
                job = Some(Box::new(move || {
                    crate::addons::activate(addon, page, item_index, direction)
                }));
            }
        }
        Row::Action(i) if i < 3 || i == 45 => {
            let i = if i == 45 { 3 } else { i };
            if i == 2 {
                crate::spawn::appearance(g);
            }
            m.at = Some([Kind::Prop, Kind::Building, Kind::Vehicle, Kind::Person][i]);
            m.path.clear();
            m.sel.push(0);
            rebuild(m);
        }
        Row::Section(k) => {
            m.section = Some(k);
            if k == 25 {
                m.landmarks = Some(landmark_rows());
                m.landmark_region = None;
            } else if k == 26 {
                m.scenarios = Some(scenario_rows());
                m.scenario_group = None;
            }
            m.sel.push(0);
            rebuild(m);
        }
        Row::LandmarkRegion(region) => {
            m.landmark_region = Some(region);
            m.sel.push(0);
            rebuild(m);
        }
        Row::LandmarkLocation(index) => {
            if let Some(location) = m.landmarks.as_ref().and_then(|rows| rows.get(index)) {
                let (x, y, name) = (location.x, location.y, location.name.clone());
                let g = *g;
                job = Some(Box::new(move || {
                    let Ok(ped) = crate::game::player_ped(&g) else {
                        return larp_core::i18n::text("trainer.landmarks.no_player").into();
                    };
                    teleport_xy(&g, ped, x, y, &name)
                }));
            }
        }
        Row::ScenarioTarget => {
            crate::scenarios::cycle_target();
            rebuild(m);
        }
        Row::ScenarioMethod => {
            crate::scenarios::cycle_method();
            rebuild(m);
        }
        Row::ScenarioStop => {
            let g = *g;
            job = Some(Box::new(move || crate::scenarios::run(&g, None)));
        }
        Row::ScenarioGroup(group) => {
            m.scenario_group = Some(group);
            m.sel.push(0);
            rebuild(m);
        }
        Row::ScenarioItem(index) => {
            if let Some(scenario) = m.scenarios.as_ref().and_then(|rows| rows.get(index)) {
                let hash = scenario.hash;
                let g = *g;
                job = Some(Box::new(move || crate::scenarios::run(&g, Some(hash))));
            }
        }
        Row::Group(t, _) => {
            m.path.push(t);
            m.sel.push(0);
            rebuild(m);
        }
        Row::Leaf(i) => {
            let kind = m.at.unwrap_or(Kind::Prop);
            let e = &m.cats[kind as usize][i];
            let (name, hash, size) = (e.name.clone(), e.hash, e.size);
            if kind == Kind::Person {
                // Right: select for spawn/bodyguards. Enter: become them (single-player model swap).
                if right {
                    QUICK.store(0, Ordering::Relaxed);
                    m.status = crate::people::choose(hash, &name);
                    return None;
                }
                let g = *g;
                job = Some(Box::new(move || {
                    QUICK.store(0, Ordering::Relaxed);
                    let _ = crate::people::choose(hash, &name);
                    crate::swap::play_as(&g, hash, &name)
                }));
            } else {
                let variants = if kind == Kind::Vehicle {
                    crate::spawn::unique_variants(g, hash)
                } else {
                    vec![]
                };
                if variants.is_empty() {
                    let g = *g;
                    job = Some(Box::new(move || spawn_entry(&g, kind, &name, hash, size)));
                } else {
                    m.var = Some((i, variants));
                    m.sel.push(0);
                    rebuild(m);
                }
            }
        }
        Row::VarGroup(g, _) => {
            m.var_group = Some(g);
            m.sel.push(0);
            rebuild(m);
        }
        Row::Var(k) => {
            if let Some((i, l)) = m.var.clone() {
                let e = &m.cats[Kind::Vehicle as usize][i];
                let (name, hash, size) = (e.name.clone(), e.hash, e.size);
                let item = k.checked_sub(1).and_then(|j| l.get(j).cloned());
                let g = *g;
                job = Some(Box::new(move || match item {
                    None => spawn_entry(&g, Kind::Vehicle, &name, hash, size),
                    Some((set, item, preset)) => {
                        spawn_unique(&g, &name, hash, size, &set, item, preset)
                    }
                }));
            }
        }
        Row::Action(i @ (20 | 21 | 34)) => {
            m.cars = Some((i, owned_cars(g)));
            m.sel.push(0);
            rebuild(m);
        }
        Row::Action(i @ (50 | 65 | 79)) => {
            m.pick = Some(match i {
                50 => 0,
                65 => 1,
                _ => 2,
            });
            m.sel.push(0);
            rebuild(m);
        }
        Row::Action(7) => {
            m.slots = true;
            m.sel.push(0);
            rebuild(m);
        }
        Row::Slot(k) => {
            let g = *g;
            job = Some(Box::new(move || crate::positions::activate(&g, k, right)));
        }
        Row::Action(89) => {
            m.saved = true;
            m.sel.push(0);
            rebuild(m);
        }
        Row::Saved(k) => {
            let g = *g;
            job = Some(Box::new(move || {
                crate::people::saved_activate(&g, k, right)
            }));
        }
        Row::Pick(w, k) => {
            job = Some(Box::new(move || {
                if w == 0 {
                    crate::character::pick_bond(k)
                } else {
                    crate::character::pick_temper_for(w - 1, k)
                }
            }))
        }
        Row::Car(k) => {
            if let Some((what, l)) = m.cars.take()
                && let Some((root, label)) = l.get(k).cloned()
            {
                let g = *g;
                job = Some(Box::new(move || {
                    let Ok(ped) = crate::game::player_ped(&g) else {
                        return tr("no player").into();
                    };
                    match what {
                        21 => match crate::garage::remove_car(&g, ped, root) {
                            Ok(n) => fmt("removed {0} ({1} items)", &[&label, &n]),
                            Err(e) => fmt("remove failed: {0}", &[&e]),
                        },
                        34 => crate::garage::call_car(&g, ped, root)
                            .unwrap_or_else(|e| fmt("call failed: {0}", &[&e])),
                        _ => match crate::garage::copy_car(&g, ped, root) {
                            Ok(s) => fmt("{0}: {1}", &[&label, &s]),
                            Err(e) => fmt("copy failed: {0}", &[&e]),
                        },
                    }
                }));
                m.sel.pop();
                rebuild(m);
            }
        }
        Row::Action(54) if right => job = Some(Box::new(crate::people::cycle_near)),
        Row::Action(i)
            if FLY_KEYS.iter().any(|f| f.0 == i) && !crate::toggles::is_on(i - TOGGLE) =>
        {
            let g = *g;
            job = Some(Box::new(move || {
                let s = run_action(&g, i);
                if crate::toggles::is_on(i - TOGGLE) {
                    close_with(FLY_KEYS.iter().find(|f| f.0 == i).map_or("", |f| f.1));
                }
                s
            }));
        }
        Row::Action(47) if right => job = Some(Box::new(crate::people::cycle_squad)),
        Row::Action(i) => {
            let g = *g;
            job = Some(Box::new(move || run_action(&g, i)));
        }
    }
    job
}

const FLY_KEYS: [(usize, &str); 3] = [
    (
        TOGGLE + 35,
        "Free camera: WASD move, Space/Ctrl up/down, Shift faster, mouse look",
    ),
    (
        TOGGLE + 39,
        "Fly: WASD along the camera, Space up, Ctrl down, Shift faster",
    ),
    (
        TOGGLE + 23,
        "Noclip: WASD move, Space/Ctrl up/down, Shift faster",
    ),
];

fn close_with(hint: &'static str) {
    let mut m = MENU.lock().unwrap();
    m.open = false;
    OPEN.store(false, Ordering::Relaxed);
    end_search(&mut m);
    KEYS.lock().unwrap().clear();
    *TOAST_CLOSED.lock().unwrap() = Some((tr(hint).to_string(), std::time::Instant::now()));
}

fn help(m: &Menu, r: &Row) -> &'static str {
    tr(help_en(m, r))
}

fn help_en(m: &Menu, r: &Row) -> &'static str {
    match r {
        Row::Section(k) => SECTIONS[*k].1,
        Row::AddonRoot => "Addon pages",
        Row::AddonPage(_) => "Addon page",
        Row::AddonItem(item) if item.stepable => "Left / Right: change; Enter: activate",
        Row::AddonItem(item) if item.text_input.is_some() => "Type a value; Enter or Right saves, Escape cancels",
        Row::AddonItem(_) => "Enter: activate",
        Row::Action(i) => match *i {
            143 => "Left / Right: the game's own, off, or a black, red, pink, cyan or orange edge (saved)",
            101 => "Hides the trainer overlay while recording or capturing game footage",
            102 => "Cycles through Kerosene presets and saved loadouts; application runs asynchronously",
            103 => "Turns Kerosene-compatible animal controls on or off (saved)",
            104 => "Animal attack: charge the nearest person",
            107 => "Animal jump, or take off when playing as a bird",
            108 => "Animal call: bark, warn, or cry out",
            t @ TOGGLE.. => ["The clip never runs dry", "Never fall over", "Falls do not hurt", "Focus meter always full", "Explosions do not hurt you", "People walking around: Left / Right", "Moving cars: Left / Right; parked cars stay", "Nitrous never runs out", "Retired", "The police leave you alone", "Bullets explode", "The car you drive takes no damage", "Repairs the car you drive every second", "Keeps the car you drive spotless", "Everything moves in slow motion", "The clock stops", "Health comes back quickly", "Nobody reacts to you", "Hits, bumps and blasts do not knock you over", "Bullets do not hurt you", "Fire does not hurt you", "The tank of the car you drive stays full", "Clear sky, held", "Fly through anything: WASD, Space up, Ctrl down, Shift faster", "Weapons out where the game holsters them", "Retired: Reputation > Relationship status", "Keeps the suspect stars you have now", "Holds skip while a cutscene plays", "Presses Skip on the mission failed screen (offered from the third fail)", "First-person camera, on foot and in cars", "Cash on hand has no $20,000 cap", "Your speed in km/h and mph while you drive (menu closed)", "Sprint up to half again as fast", "You turn half see-through", "Drivers around you drive fast and hard", "Fly the camera: mouse turns, WASD, Space up, Ctrl down, Shift faster", "No HUD on screen", "Bullets set people on fire (the game's own cheat)", "Your punches and kicks send people flying", "Real flight: WASD along the camera, Space up, Ctrl down, Shift faster; no key hovers", "People within 40 m arm up and fight each other; off calms them", "Story characters around you can be killed (missions may break); off protects them again"].get(t - TOGGLE).copied().unwrap_or(""),
            2 => "Pick any vehicle by name",
            10 => "Sit in the vehicle you spawned last",
            3 => "Brings the closest car to you",
            22 => "The car you sit in becomes your active car",
            34 => "Delivers one of your garage cars to you",
            20 => "Duplicates an owned car into a free garage spot",
            21 => "Deletes an owned car for good",
            32 if TRACKED.load(Ordering::Relaxed) => "This car has an advanced tracker: remove it",
            32 => "Removes a tracker from the car you are in",
            19 => "A random look for the car you are in",
            33 => "Every part slot filled (a random part in each), new paint",
            90 => "Puts back the clothes Take off all clothes took off",
            12 => "Dirt colour of the last spawned vehicle: Left / Right",
            26 => "Nothing can hurt you",
            7 => "20 slots: Enter saves an empty one or takes you to a saved one; Right saves over it",
            5 => "50 m the way you face",
            6 => "Straight up 20 m",
            9 => "Jump to the waypoint you set on the map (your car comes along)",
            53 => "Jump to the end of the mission's GPS route",
            62 => "Skips the current mission stage, as the game's own skip",
            54 => "Right: next action; Enter: everyone within 30 m",
            55 => "Left / Right: people, vehicles, loot (guns, ammo, cash, drugs) or all: police blue, hostile red, dead grey",
            56 => "How far ESP looks: Left / Right",
            30 => "Repairs the car you are in or next to",
            36 => "Puts the car back on its wheels",
            37 => "A big push forward",
            38 => "Fills the tank",
            39 => "Every dirt layer maxed: dirt, mud, inside, wet",
            40 => "Locks or unlocks the car you are in or next to",
            41 => "Left / Right: weather; Game hands it back",
            42 => "Where the menu sits on screen: Left / Right",
            80 => "Every toggle off, picks to defaults, Natural reputation, guards gone; saved positions and cars stay",
            43 => "Noclip and fly speed: Left / Right",
            83 => "Chest soft-body motion of adult bodies (everyone): Left / Right",
            84 => "Butt soft-body motion of adult bodies (everyone); above Game also more side to side: Left / Right",
            67 => "Starts or stops the engine of the car you are in",
            68 => "Headlights: game, always on, always off",
            69 => "Opens every door, hood and trunk, or shuts them",
            70 => "Both indicators blinking",
            71 => "Your active car, parked in front of you",
            73 => "Everyone within 50 m dies; not you, your bodyguards or story characters",
            74 => "Explosions at the map waypoint (at least 150 m away)",
            75 => "Removes cars and people around you (not yours); again for more",
            76 => "Play the other lead; not in missions, cutscenes or a car",
            77 => "Take over the closest person (10 m); save only as yourself",
            78 => "Back into your own character",
            81 => "Become the Favorites / Browse people selection in single-player. Health and supported weapons are restored; phone and full outfit are not guaranteed. Back to yourself restores the original ped.",
            82 => "One-click Mandy handoff. Prefer Browse people or Favorites + Become selected person.",
            72 => "The car you are in drives you to the map waypoint; again to take over",
            44 => "Spawns Count of the chosen person around you",
            63 => "Count of the chosen person, armed, attack you from ~50 m (law models won't: a local is used)",
            64 => "Left / Right: favorite protagonists and online characters for spawn, bodyguards, or Become selected person",
            45 => "Browse every protagonist, story character, and NPC by category: Right selects for spawn; Enter becomes them",
            46 => "How many Spawn person makes: Left / Right",
            66 => "How many bodyguards the Bodyguards row brings: Left / Right",
            47 => "Right: chosen person / Mandy & Vicki; Enter: the armed guards (count on the next row)",
            57 => "Next outfit: the last spawned person (10 m), else whoever is within 3 m",
            58 => "One piece off: the last spawned (10 m), else whoever is within 3 m",
            59 => "Puts back what came off (same person rule)",
            60 => "All your clothes off, or all back on",
            61 => "All clothes off the bodyguards (also new ones), or back on",
            48 => "Sends the bodyguards away",
            49 => "A full set of guns, ammo full",
            50 => "Jason & Lucia: pick a status, held until Natural",
            65 => "Jason's Criminal Profile (whoever you play): pick one, held until Natural",
            79 => "Lucia's Criminal Profile (whoever you play): pick one, held until Natural",
            51 => "Puts a vest on if you have none and fills it",
            52 => "How the law knows you (suspect stars): Left / Right",
            31 => "Morning, noon, evening, midnight: Left / Right",
            29 => "Full health",
            13 => "Tops your wallet up to $20,000, or adds $1,000,000 with No wallet limit on",
            35 => "Tops the bank account up to the game's $400,000 limit",
            85 => "Cash on hand of the two character slots, then the shared bank (Enter reads again)",
            86 => "Removes every dollar in the bank account; press twice",
            87 => "As many stars as the game allows right now",
            88 => "The closest person (10 m) again, same model and outfit, 3 m in front of you",
            91 => "Closes the trainer menu; F10 opens zlarp settings",
            92 => "Enter: the next F-key for opening and closing the menu (saved)",
            94 => "Body fat level of the character you play: Left / Right, then Apply",
            95 => "Muscle level of the character you play: Left / Right, then Apply",
            96 => "The game's 17 body types (each sets its weight and muscle): Left / Right, then Apply",
            97 => "Dresses the body now, as waking up does (in a mission: once it lets go)",
            93 => "Enter: the next F-key for doing what a prompt offers (saved)",
            98 => "Close the trainer menu; F10 opens zlarp settings",
            89 => "20 slots: Enter spawns a saved person (empty: saves the closest); Right saves over it",
            _ => "",
        },
        Row::Search => "Enter, or Tab on any page: type to find any row",
        Row::Slot(_) => "Enter: go there (empty: save here); Right: save here over it (your car comes along)",
        Row::Saved(_) => "Enter: spawn this person 3 m ahead (empty: save the closest); Right: save the closest over it",
        Row::Pick(_, 0) => "The game decides again: what it had is put back",
        Row::Pick(..) => "Forced now and put back whenever it drifts (saved)",
        _ if m.at.is_some() => "",
        _ => "",
    }
}

enum Tail {
    None,
    Toggle(bool),
    More(Option<usize>),
    Field(bool),
    Slider(String, Option<usize>, usize),
}

fn row_view(l: String) -> (String, Tail) {
    if let Some(t) = l.strip_suffix(": on") {
        return (t.into(), Tail::Toggle(true));
    }
    if let Some(t) = l.strip_suffix(": off") {
        return (t.into(), Tail::Toggle(false));
    }
    if let Some((t, rest)) = l.split_once("  \u{25b8}") {
        let n = rest
            .trim()
            .trim_start_matches('(')
            .trim_end_matches(')')
            .parse()
            .ok();
        return (t.into(), Tail::More(n));
    }
    (l, Tail::None)
}

static TOAST: Mutex<Option<(String, std::time::Instant)>> = Mutex::new(None);

const CYAN: u32 = 0x569cff;
const MAGENTA: u32 = 0x569cff;
const HOT_PINK: u32 = 0x78b4ff;
const ORANGE: u32 = 0x78b4ff;
const BAR: u32 = 0x1a202e;
const ROW: u32 = 0x101218;
const PANEL: u32 = 0x101218;
const DIM: u32 = 0x8494a8;

fn render(client_h: i32) -> Option<(i32, i32, Vec<u32>)> {
    unsafe {
        let (title, lines, sel, total, first, win, status, hint, foot_keys) = {
            let m = MENU.lock().unwrap();
            let glow = |r: &Row| matches!(r, Row::Action(32)) && TRACKED.load(Ordering::Relaxed);
            let line = |r: &Row, is_sel: bool| match r {
                Row::Search => (is_sel, String::new(), Tail::Field(false), false),
                &Row::Action(i) if let Some((at, n)) = slider(i) => {
                    let l = row_label(&m, r);
                    let (name, value) = l
                        .rsplit_once(": ")
                        .map_or((l.clone(), String::new()), |(a, b)| {
                            (a.to_string(), b.to_string())
                        });
                    (is_sel, name, Tail::Slider(value, at, n), false)
                }
                _ => {
                    let (l, t) = row_view(row_label(&m, r));
                    (is_sel, l, t, glow(r))
                }
            };
            if let Some((item, value)) = &m.addon_edit {
                let lines = vec![(true, value.clone(), Tail::Field(true), false)];
                (
                    item.label.clone(),
                    lines,
                    0,
                    1,
                    0,
                    1,
                    m.status.clone(),
                    "",
                    0,
                )
            } else if let Some(s) = &m.search {
                let win = ROWS - 1;
                let first = s
                    .sel
                    .saturating_sub(win / 2)
                    .min(s.hits.len().saturating_sub(win));
                let mut lines = vec![(false, s.text.clone(), Tail::Field(true), false)];
                lines.extend(s.hits.iter().enumerate().skip(first).take(win).filter_map(
                    |(i, &h)| {
                        let f = m.index.get(h)?;
                        let (sel, l, t, g) = line(&f.row, i == s.sel);
                        Some((
                            sel,
                            format!("{l}  \u{00b7} {}", section_name(f.section)),
                            t,
                            g,
                        ))
                    },
                ));
                if s.hits.is_empty() && !s.text.trim().is_empty() {
                    lines.push((
                        false,
                        tr("Nothing matches. Try wanted, car, teleport").into(),
                        Tail::None,
                        false,
                    ));
                }
                let hint = s
                    .hits
                    .get(s.sel)
                    .and_then(|&h| m.index.get(h))
                    .map_or("", |f| help(&m, &f.row));
                let hint = if s.text.is_empty() {
                    tr("Type a few letters: wanted, god, car, teleport, cash")
                } else {
                    hint
                };
                (
                    tr("Search").to_string(),
                    lines,
                    s.sel,
                    s.hits.len(),
                    first,
                    win,
                    m.status.clone(),
                    hint,
                    0,
                )
            } else {
                let sel = *m.sel.last().unwrap_or(&0);
                let first = sel
                    .saturating_sub(ROWS / 2)
                    .min(m.rows.len().saturating_sub(ROWS));
                let lines: Vec<(bool, String, Tail, bool)> = m
                    .rows
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(ROWS)
                    .map(|(i, r)| line(r, i == sel))
                    .collect();
                let title = match (m.at, m.section) {
                    _ if m.slots => tr(ROOT[7]).to_string(),
                    _ if m.saved => tr(ROOT[89]).to_string(),
                    _ if m.pick.is_some() => match m.pick.unwrap_or(0) % 3 {
                        0 => tr(ROOT[50]).to_string(),
                        w => format!("{}: {}", tr("Criminal status"), ["Jason", "Lucia"][w - 1]),
                    },
                    (Some(k), _) => std::iter::once(tr(ROOT[k as usize]).to_string())
                        .chain(m.path.iter().cloned())
                        .collect::<Vec<_>>()
                        .join("  /  "),
                    (None, Some(k)) => chain(k)
                        .iter()
                        .map(|&j| tr(SECTIONS[j].0))
                        .collect::<Vec<_>>()
                        .join("  /  "),
                    _ => tr("Main menu").to_string(),
                };
                let hint = m.rows.get(sel).map_or("", |r| help(&m, r));
                let keys = if matches!(m.rows.get(sel), Some(&Row::Action(i)) if m.at.is_none() && slider(i).is_some())
                {
                    2
                } else {
                    1
                };
                (
                    title,
                    lines,
                    sel,
                    m.rows.len(),
                    first,
                    ROWS,
                    m.status.clone(),
                    hint,
                    keys,
                )
            }
        };
        let toast = {
            let mut t = TOAST.lock().unwrap();
            if t.as_ref().is_none_or(|(s, _)| *s != status) {
                *t = Some((status.clone(), std::time::Instant::now()));
            }
            t.as_ref()
                .filter(|(s, at)| {
                    !s.is_empty() && (s == "working..." || at.elapsed().as_secs() < 4)
                })
                .map(|(s, _)| s.clone())
        };

        let k = (client_h as f32 / 1080.0).clamp(0.7, 2.5);
        let s = |v: i32| (v as f32 * k).round() as i32;
        let pw = s(440);
        let (head, bar, rh, foot, gap, toast_h) = (s(4), s(34), s(28), s(28), s(8), s(36));
        let hint_h = if hint.is_empty() { 0 } else { s(30) };
        let rows_h = rh * (lines.len().max(1) as i32) + hint_h;
        let list_h = rows_h - hint_h;
        let panel_h = head + bar + rows_h + foot;
        let (w, hh) = (pw, panel_h + gap + toast_h);

        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -hh;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(dc);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old_bmp = SelectObject(dc, bmp);
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, (w * hh) as usize);
        let mut alpha: Vec<(RECT, u8)> = Vec::new();
        let rect = |l: i32, t: i32, r: i32, b: i32| RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        };
        let fill = |px: &mut [u32], r: &RECT, c: u32, c2: u32| {
            let span = (r.right - r.left).max(1) as f32;
            for x in r.left.max(0)..r.right.min(w) {
                let f = (x - r.left) as f32 / span;
                let mix = |sh: u32| {
                    let (a, b) = ((c >> sh) & 0xff, (c2 >> sh) & 0xff);
                    ((a as f32 + (b as f32 - a as f32) * f) as u32) << sh
                };
                let col = mix(16) | mix(8) | mix(0);
                for y in r.top.max(0)..r.bottom.min(hh) {
                    px[(y * w + x) as usize] = col;
                }
            }
        };

        let rh_ = rect(0, 0, w, head);
        fill(px, &rh_, BAR, BAR);
        alpha.push((rh_, 255));
        let accent = rect(0, 0, s(3), head);
        fill(px, &accent, CYAN, CYAN);
        alpha.push((accent, 255));
        let rb = rect(0, head, w, head + bar);
        fill(px, &rb, BAR, BAR);
        alpha.push((rb, 238));
        let rr = rect(0, head + bar, w, head + bar + rows_h);
        fill(px, &rr, ROW, ROW);
        alpha.push((rr, 205));
        for (i, (is_sel, _, tail, glow)) in lines.iter().enumerate() {
            let y = head + bar + rh * i as i32;
            let r = rect(0, y, w, y + rh);
            if matches!(tail, Tail::Field(_)) {
            } else if *is_sel {
                fill(px, &r, MAGENTA, ORANGE);
                alpha.push((r, 250));
            } else if *glow {
                fill(px, &r, 0x243656, 0x243656);
                alpha.push((r, 225));
            }
            if let Tail::Slider(_, at, n) = tail {
                let right = w - s(20) - if total > win { s(4) } else { 0 };
                let bx = right - s(SLIDER_VALUE) - s(8) - s(SLIDER_BAR);
                let step = s(SLIDER_BAR) as f32 / *n as f32;
                for j in 0..*n {
                    let x0 = bx + (step * j as f32).round() as i32;
                    let x1 = (bx + (step * (j + 1) as f32).round() as i32 - s(2)).max(x0 + 1);
                    let cur = *at == Some(j);
                    let hgt = if cur { s(14) } else { s(6) };
                    let c = match (cur, *is_sel) {
                        (true, true) => 0xffffff,
                        (true, false) => CYAN,
                        (false, true) => 0x243656,
                        (false, false) => 0x344052,
                    };
                    let nr = rect(x0, y + (rh - hgt) / 2, x1, y + (rh + hgt) / 2);
                    fill(px, &nr, c, c);
                    alpha.push((nr, 255));
                }
            }
        }
        if total > win {
            let track = rect(w - s(4), head + bar, w, head + bar + list_h);
            let th = (list_h as usize * win / total).max(s(16) as usize) as i32;
            let ty = head + bar + ((list_h - th) as usize * first / (total - win).max(1)) as i32;
            fill(px, &track, 0x2e3646, 0x2e3646);
            let thumb = rect(w - s(4), ty, w, ty + th);
            fill(px, &thumb, CYAN, CYAN);
            alpha.push((track, 240));
            alpha.push((thumb, 255));
        }
        if hint_h > 0 {
            let rhint = rect(0, head + bar + list_h, w, head + bar + rows_h);
            fill(px, &rhint, PANEL, PANEL);
            alpha.push((rhint, 238));
        }
        let rf = rect(0, head + bar + rows_h, w, panel_h);
        fill(px, &rf, BAR, BAR);
        alpha.push((rf, 238));
        let accent = rect(0, head + bar + rows_h, w, head + bar + rows_h + s(2));
        fill(px, &accent, MAGENTA, ORANGE);
        alpha.push((accent, 255));
        if toast.is_some() {
            let rt = rect(0, panel_h + gap, w, hh);
            fill(px, &rt, PANEL, PANEL);
            alpha.push((rt, 232));
            let st = rect(0, panel_h + gap, s(5), hh);
            fill(px, &st, MAGENTA, ORANGE);
            alpha.push((st, 255));
        }

        let bgr = |c: u32| ((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff);
        let font = |size: i32, weight: i32, italic: bool, face: &'static str| {
            let face = if face == "Segoe UI" {
                crate::lang::font(face)
            } else {
                face
            };
            CreateFontW(
                -s(size),
                0,
                0,
                0,
                weight,
                italic as u32,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                wide(face).as_ptr(),
            )
        };
        let f_bar = font(14, 700, false, "Segoe UI");
        let f_row = font(16, 500, false, "Segoe UI");
        let f_small = font(12, 600, false, "Segoe UI");
        let f_foot = font(12, 400, false, "Segoe UI");
        let f_arrow = font(24, 600, false, "Segoe UI");
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |s_: &str, mut r: RECT, col: u32, f: HFONT, fmt: u32| {
            let t = wide(s_);
            SelectObject(dc, f);
            SetTextColor(dc, bgr(col));
            DrawTextW(
                dc,
                t.as_ptr(),
                (t.len() - 1) as i32,
                &mut r,
                fmt | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
        };
        let pad = s(20);
        text(
            &title.to_uppercase(),
            rect(pad, head, w - pad - s(70), head + bar),
            CYAN,
            f_bar,
            DT_LEFT,
        );
        text(
            &format!("{} / {}", (sel + 1).min(total), total),
            rect(pad, head, w - pad, head + bar),
            DIM,
            f_bar,
            DT_RIGHT,
        );
        for (i, (is_sel, l, tail, glow)) in lines.iter().enumerate() {
            let y = head + bar + rh * i as i32;
            let (fg, dim) = if *is_sel {
                (0xffffff, 0xffe6f4)
            } else if *glow {
                (0xffffff, 0xffc0d8)
            } else {
                (0xf0eaf4, DIM)
            };
            let right = w - pad - if total > win { s(4) } else { 0 };
            let mut label_end = right;
            match tail {
                Tail::Toggle(on) => {
                    let (pw_, ph) = (s(50), s(22));
                    let (l, t) = (right - pw_, y + (rh - ph) / 2);
                    let (c, tc) = if *on {
                        (CYAN, 0x08202a)
                    } else if *is_sel {
                        (0xf0f3f8, 0x1a202e)
                    } else {
                        (0x28303c, DIM)
                    };
                    let br = CreateSolidBrush(bgr(c));
                    let pen = CreatePen(PS_NULL, 0, 0);
                    let (ob, op) = (SelectObject(dc, br), SelectObject(dc, pen));
                    RoundRect(dc, l, t, l + pw_, t + ph, ph, ph);
                    SelectObject(dc, ob);
                    SelectObject(dc, op);
                    DeleteObject(br);
                    DeleteObject(pen);
                    text(
                        if *on { tr("ON") } else { tr("OFF") },
                        rect(l, t, l + pw_, t + ph),
                        tc,
                        f_small,
                        DT_CENTER,
                    );
                    label_end = l - s(10);
                }
                Tail::More(n) => {
                    text(
                        "\u{203a}",
                        rect(right - s(16), y - s(2), right, y + rh - s(2)),
                        fg,
                        f_arrow,
                        DT_RIGHT,
                    );
                    if let Some(n) = n {
                        text(
                            &n.to_string(),
                            rect(right - s(90), y, right - s(22), y + rh),
                            dim,
                            f_small,
                            DT_RIGHT,
                        );
                    }
                    label_end = right - s(96);
                }
                Tail::Field(typing) => {
                    let active = *typing || *is_sel;
                    let (bl, bt, br_, bb) = (
                        s(10),
                        y + s(4),
                        w - s(10) - if total > win { s(4) } else { 0 },
                        y + rh - s(4),
                    );
                    let brush = CreateSolidBrush(bgr(if active { 0x141820 } else { PANEL }));
                    let pen = CreatePen(
                        PS_SOLID,
                        if active { s(2) } else { 1 },
                        bgr(if active { MAGENTA } else { 0x3a4a66 }),
                    );
                    let (ob, op) = (SelectObject(dc, brush), SelectObject(dc, pen));
                    RoundRect(dc, bl, bt, br_, bb, bb - bt, bb - bt);
                    let (cx, cy, rr) = (bl + s(20), y + rh / 2 - s(2), s(6));
                    let ring = CreatePen(PS_SOLID, s(2), bgr(if active { 0xffffff } else { DIM }));
                    SelectObject(dc, ring);
                    SelectObject(dc, GetStockObject(NULL_BRUSH));
                    Ellipse(dc, cx - rr, cy - rr, cx + rr, cy + rr);
                    MoveToEx(dc, cx + rr * 7 / 10, cy + rr * 7 / 10, std::ptr::null_mut());
                    LineTo(dc, cx + rr * 7 / 10 + s(5), cy + rr * 7 / 10 + s(5));
                    SelectObject(dc, ob);
                    SelectObject(dc, op);
                    DeleteObject(brush);
                    DeleteObject(pen);
                    DeleteObject(ring);
                    let tx = bl + s(38);
                    if *typing {
                        text(
                            &format!("{l}|"),
                            rect(tx, y, br_ - s(12), y + rh),
                            0xffffff,
                            f_row,
                            DT_LEFT,
                        );
                    } else {
                        text(
                            tr("type to find anything, e.g. wanted"),
                            rect(tx, y, br_ - s(56), y + rh),
                            DIM,
                            f_foot,
                            DT_LEFT,
                        );
                        text(
                            "Tab",
                            rect(br_ - s(52), y, br_ - s(14), y + rh),
                            if active { CYAN } else { DIM },
                            f_small,
                            DT_RIGHT,
                        );
                    }
                    continue;
                }
                Tail::Slider(v, ..) => {
                    let vr = rect(right - s(SLIDER_VALUE), y, right, y + rh);
                    if *is_sel {
                        text(
                            &format!("\u{2039} {v} \u{203a}"),
                            vr,
                            0xffffff,
                            f_small,
                            DT_RIGHT,
                        );
                    } else {
                        text(v, vr, CYAN, f_small, DT_RIGHT);
                    }
                    label_end = right - s(SLIDER_VALUE) - s(16) - s(SLIDER_BAR);
                }
                Tail::None => {}
            }
            text(l, rect(pad, y, label_end, y + rh), fg, f_row, DT_LEFT);
        }
        if hint_h > 0 {
            text(
                hint,
                rect(pad, head + bar + list_h, w - pad, head + bar + rows_h),
                0xa8b2c0,
                f_foot,
                DT_LEFT,
            );
        }
        let close = key_name(KEY_OPEN.load(Ordering::Relaxed));
        let keys = match foot_keys {
            2 => format!(
                "\u{2191}\u{2193} {}   \u{2190}\u{2192} {}   Bksp {}   Tab {}   {close} {}",
                tr("Move"),
                tr("Change"),
                tr("Back"),
                tr("Search"),
                tr("Close")
            ),
            1 => format!(
                "\u{2191}\u{2193} {}   \u{2192} {}   \u{2190} {}   Tab {}   {close} {}",
                tr("Move"),
                tr("Select"),
                tr("Back"),
                tr("Search"),
                tr("Close")
            ),
            _ => format!(
                "{}   \u{2191}\u{2193} {}   Enter {}   Esc {}",
                tr("Type to search"),
                tr("Move"),
                tr("Run"),
                tr("Cancel")
            ),
        };
        text(
            &keys,
            rect(0, head + bar + rows_h + s(2), w, panel_h),
            DIM,
            f_foot,
            DT_CENTER,
        );
        if let Some(t) = &toast {
            text(
                t,
                rect(pad, panel_h + gap, w - pad, hh),
                0xf0f0f4,
                f_row,
                DT_LEFT,
            );
        }
        GdiFlush();
        for f in [f_bar, f_row, f_small, f_foot, f_arrow] {
            DeleteObject(f);
        }

        let mut a_map = vec![0u8; (w * hh) as usize];
        for (r, a) in &alpha {
            for y in r.top.max(0)..r.bottom.min(hh) {
                for x in r.left.max(0)..r.right.min(w) {
                    a_map[(y * w + x) as usize] = *a;
                }
            }
        }
        for (p, &a) in px.iter_mut().zip(&a_map) {
            let m = |sh: u32| (((*p >> sh) & 0xff) * a as u32 / 255) << sh;
            *p = ((a as u32) << 24) | m(16) | m(8) | m(0);
        }

        let out = px.to_vec();
        SelectObject(dc, old_bmp);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        Some((w, hh, out))
    }
}

const SLIDER_VALUE: i32 = 118;
const SLIDER_BAR: i32 = 64;

fn render_prompt(client_h: i32, text: &str, keys: bool) -> Option<(i32, i32, Vec<u32>)> {
    unsafe {
        let k = (client_h as f32 / 1080.0).clamp(0.7, 2.5);
        let s = |v: i32| (v as f32 * k).round() as i32;
        let (w, h) = (s(if keys { 470 } else { 380 }), s(52));
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(dc);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old = SelectObject(dc, bmp);
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                px[(y * w + x) as usize] = if x < s(5) {
                    let f = y as f32 / h as f32;
                    let mix = |a: u32, b: u32| (a as f32 + (b as f32 - a as f32) * f) as u32;
                    let ch = |sh: u32| mix((MAGENTA >> sh) & 0xff, (ORANGE >> sh) & 0xff) << sh;
                    ch(16) | ch(8) | ch(0)
                } else {
                    PANEL
                };
            }
        }
        let badges = [
            (
                RECT {
                    left: w - s(206),
                    top: s(14),
                    right: w - s(170),
                    bottom: h - s(14),
                },
                key_name(KEY_ACT.load(Ordering::Relaxed)),
                tr("do it"),
            ),
            (
                RECT {
                    left: w - s(104),
                    top: s(14),
                    right: w - s(68),
                    bottom: h - s(14),
                },
                key_name(KEY_OPEN.load(Ordering::Relaxed)),
                tr("menu"),
            ),
        ];
        if keys {
            let br = CreateSolidBrush(0x00f4_f4f4);
            let pen = CreatePen(PS_NULL, 0, 0);
            let (ob, op) = (SelectObject(dc, br), SelectObject(dc, pen));
            for (b, ..) in &badges {
                RoundRect(dc, b.left, b.top, b.right, b.bottom, s(8), s(8));
            }
            SelectObject(dc, ob);
            SelectObject(dc, op);
            DeleteObject(br);
            DeleteObject(pen);
        }
        SetBkMode(dc, TRANSPARENT as i32);
        let font = |size: i32, weight: i32| {
            CreateFontW(
                -s(size),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                wide(crate::lang::font("Segoe UI")).as_ptr(),
            )
        };
        let (fk, ft) = (font(16, 800), font(18, 600));
        let draw_text = |t: &str, mut r: RECT, col: u32, f: HFONT, fmt: u32| {
            let t = wide(t);
            SelectObject(dc, f);
            SetTextColor(dc, col);
            DrawTextW(
                dc,
                t.as_ptr(),
                (t.len() - 1) as i32,
                &mut r,
                fmt | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
        };
        let fs = font(14, 600);
        if keys {
            for (b, key, what) in &badges {
                draw_text(key, *b, 0x0014_1010, fk, DT_CENTER);
                draw_text(
                    what,
                    RECT {
                        left: b.right + s(6),
                        top: 0,
                        right: b.right + s(64),
                        bottom: h,
                    },
                    0x00b0_aaaa,
                    fs,
                    DT_LEFT,
                );
            }
        }
        draw_text(
            text,
            RECT {
                left: s(22),
                top: 0,
                right: if keys { w - s(214) } else { w - s(14) },
                bottom: h,
            },
            0x00f4_f0f0,
            ft,
            DT_LEFT,
        );
        GdiFlush();
        DeleteObject(fk);
        DeleteObject(ft);
        DeleteObject(fs);
        for y in 0..h {
            for x in 0..w {
                let p = &mut px[(y * w + x) as usize];
                let a: u32 = if x < s(5) { 255 } else { 232 };
                let m = |sh: u32| (((*p >> sh) & 0xff) * a / 255) << sh;
                *p = (a << 24) | m(16) | m(8) | m(0);
            }
        }
        let out = px.to_vec();
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        Some((w, h, out))
    }
}

fn dial_colour(f: f32) -> u32 {
    let stops = [(0.0, CYAN), (0.4, MAGENTA), (0.7, HOT_PINK), (1.0, ORANGE)];
    let k = stops.windows(2).position(|w| f <= w[1].0).unwrap_or(2);
    let ((f0, a), (f1, b)) = (stops[k], stops[k + 1]);
    let t = ((f - f0) / (f1 - f0)).clamp(0.0, 1.0);
    let ch = |sh: u32| {
        (((a >> sh) & 0xff) as f32 + (((b >> sh) & 0xff) as f32 - ((a >> sh) & 0xff) as f32) * t)
            as u32
            & 0xff
    };
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

fn render_gauge(client_h: i32, speed: f32, top: f32) -> Option<(i32, i32, Vec<u32>)> {
    static NEEDLE: Mutex<f32> = Mutex::new(0.0);
    let shown = {
        let mut n = NEEDLE.lock().unwrap();
        *n += (speed.clamp(0.0, top) - *n) * 0.3;
        *n
    };
    let k = (client_h as f32 / 1080.0).clamp(0.7, 2.5);
    let s = |v: f32| v * k;
    let w = s(230.0).round() as i32;
    let (cx, cy, r0) = (w as f32 / 2.0, w as f32 / 2.0, w as f32 / 2.0 - 1.0);
    let step = if top <= 260.0 { 20.0 } else { 40.0 };
    let ang = |f: f32| (225.0 - 270.0 * f).to_radians();
    let at = |f: f32, r: f32| (cx + r * ang(f).cos(), cy - r * ang(f).sin());
    let mut cover = vec![0u32; (w * w) as usize];
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -w;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(dc);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, 0x00ff_ffff);
        let font = |size: f32, weight: i32| {
            CreateFontW(
                -(s(size).round() as i32),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                0,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                0,
                wide("Segoe UI").as_ptr(),
            )
        };
        let (big, small) = (font(46.0, 800), font(13.0, 600));
        let put = |t: &str, x: f32, y: f32, f: HFONT| {
            let t = wide(t);
            SelectObject(dc, f);
            let mut r = RECT {
                left: (x - s(60.0)) as i32,
                top: (y - s(30.0)) as i32,
                right: (x + s(60.0)) as i32,
                bottom: (y + s(30.0)) as i32,
            };
            DrawTextW(
                dc,
                t.as_ptr(),
                (t.len() - 1) as i32,
                &mut r,
                DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
            );
        };
        let mut v = 0.0;
        while v <= top + 0.1 {
            let (x, y) = at(v / top, r0 * 0.62);
            put(&format!("{v:.0}"), x, y, small);
            v += step * if top >= 320.0 { 2.0 } else { 1.0 };
        }
        put(&format!("{speed:.0}"), cx, cy + r0 * 0.30, big);
        put("km/h", cx, cy + r0 * 0.56, small);
        put(
            &format!("{:.0} mph", speed / 1.609),
            cx,
            cy + r0 * 0.74,
            small,
        );
        GdiFlush();
        let n = cover.len();
        cover.copy_from_slice(std::slice::from_raw_parts(bits as *const u32, n));
        SelectObject(dc, old);
        DeleteObject(big);
        DeleteObject(small);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
    let needle = shown / top;
    let (nx, ny) = at(needle, r0 * 0.80);
    let mut px = vec![0u32; (w * w) as usize];
    for y in 0..w {
        for x in 0..w {
            let (dx, dy) = (x as f32 + 0.5 - cx, cy - (y as f32 + 0.5));
            let r = dx.hypot(dy);
            if r > r0 + 1.0 {
                continue;
            }
            let mut u = 225.0 - dy.atan2(dx).to_degrees();
            if u < 0.0 {
                u += 360.0;
            }
            let f = u / 270.0;
            let on_dial = f <= 1.0;
            let edge = (r0 - r + 0.5).clamp(0.0, 1.0);
            let (mut c, mut a) = (BAR, 0.82 * edge);
            let mut over = |col: u32, cov: f32| {
                if cov > 0.0 {
                    let mix = |sh: u32| {
                        ((((c >> sh) & 0xff) as f32 * (1.0 - cov)
                            + ((col >> sh) & 0xff) as f32 * cov) as u32)
                            << sh
                    };
                    c = mix(16) | mix(8) | mix(0);
                    a = a + (1.0 - a) * cov;
                }
            };
            let band = |lo: f32, hi: f32| ((r - lo + 0.5).min(hi - r + 0.5)).clamp(0.0, 1.0);
            over(
                if on_dial { dial_colour(f) } else { MAGENTA },
                band(r0 - s(4.0), r0 - s(1.5)) * edge,
            );
            if on_dial {
                over(
                    if f <= needle {
                        dial_colour(f)
                    } else {
                        0x3a2a4a
                    },
                    band(r0 * 0.83, r0 * 0.88),
                );
                let along = |stp: f32| {
                    let t = f * top / stp;
                    (t - t.round()).abs() * stp / top * 270f32.to_radians() * r
                };
                let tick = |stp: f32, inner: f32, half: f32| {
                    (half + 0.5 - along(stp)).clamp(0.0, 1.0) * band(r0 * inner, r0 * 0.88)
                };
                over(0xf4f0f0, tick(step, 0.74, s(1.4)));
                over(DIM, tick(step / 2.0, 0.79, s(0.8)));
            }
            let tc = (cover[(y * w + x) as usize] >> 8 & 0xff) as f32 / 255.0;
            over(
                if dx.abs() < r0 * 0.38 && dy < -r0 * 0.05 {
                    0xffffff
                } else {
                    DIM
                },
                tc,
            );
            let (vx, vy) = (nx - cx, -(ny - cy));
            let len2 = vx * vx + vy * vy;
            let t = ((dx * vx + dy * vy) / len2).clamp(-0.12, 1.0);
            let d = (dx - vx * t).hypot(dy - vy * t);
            over(HOT_PINK, (s(2.2) + 0.5 - d).clamp(0.0, 1.0));
            over(ORANGE, (s(7.0) + 0.5 - r).clamp(0.0, 1.0));
            let a8 = (a.clamp(0.0, 1.0) * 255.0) as u32;
            let pm = |sh: u32| (((c >> sh) & 0xff) * a8 / 255) << sh;
            px[(y * w + x) as usize] = a8 << 24 | pm(16) | pm(8) | pm(0);
        }
    }
    Some((w, w, px))
}

unsafe fn draw(h: HWND, origin: POINT, client_w: i32, client_h: i32) {
    unsafe {
        if crate::addons::clean_mode() {
            return;
        }
        let open = MENU.lock().unwrap().open;
        let banner = if open { None } else { closed_banner() };
        let gauge = (!open && banner.is_none())
            .then(crate::toggles::gauge)
            .flatten();
        let frame = if open {
            render(client_h)
        } else if let Some((t, keys)) = banner {
            render_prompt(client_h, &t, keys)
        } else {
            gauge.and_then(|(v, top)| render_gauge(client_h, v, top))
        };
        let Some((w, hh, pixels)) = frame else { return };
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -hh;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if !bmp.is_null() && !bits.is_null() {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
            let old = SelectObject(dc, bmp);
            let m = (client_h as f32 / 1080.0 * 48.0) as i32;
            let c = CORNER.load(Ordering::Relaxed) % 4;
            let c = if gauge.is_some() { 3 } else { c };
            let dst = POINT {
                x: if c & 1 == 1 {
                    origin.x + client_w - w - m
                } else {
                    origin.x + m
                },
                y: if c & 2 == 2 {
                    origin.y + client_h - hh - m
                } else {
                    origin.y + m
                },
            };
            let size = SIZE { cx: w, cy: hh };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(h, screen, &dst, &size, dc, &src, 0, &blend, ULW_ALPHA);
            SelectObject(dc, old);
            DeleteObject(bmp);
        }
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
}

pub fn snapshot(name: &str, client_h: i32) -> String {
    let Some((w, h, px)) = render(client_h) else {
        return tr("render failed").into();
    };
    let mut rgb = Vec::with_capacity(px.len() * 3);
    for p in px {
        let a = p >> 24;
        let c = |sh: u32| (((p >> sh) & 0xff) + 0x50 * (255 - a) / 255) as u8;
        rgb.extend([c(16), c(8), c(0)]);
    }
    let Some(out) = crate::log::beside(&format!("{name}.png")) else {
        return tr("no log folder").into();
    };
    crate::shot::save(&out, w as usize, h as usize, &rgb);
    out.display().to_string()
}

pub fn search_remote(text: &str) -> String {
    let mut m = MENU.lock().unwrap();
    if m.index.is_empty() {
        rebuild(&mut m);
    }
    if m.sel.is_empty() {
        m.sel = vec![0];
    }
    if m.open {
        start_search(&mut m);
    }
    set_search(&mut m, text.to_string());
    let s = m.search.as_ref().unwrap();
    let out: Vec<String> = s
        .hits
        .iter()
        .enumerate()
        .filter_map(|(i, &h)| {
            m.index.get(h).map(|f| {
                format!(
                    "{}{}  \u{00b7} {}",
                    if i == s.sel { "> " } else { "" },
                    row_label(&m, &f.row),
                    section_name(f.section)
                )
            })
        })
        .collect();
    if !m.open {
        m.search = None;
    }
    if out.is_empty() {
        tr("Nothing matches. Try wanted, car, teleport").into()
    } else {
        out.join(" | ")
    }
}

pub fn remote(what: &str) -> String {
    let key = match what {
        "open" | "close" => {
            let mut m = MENU.lock().unwrap();
            m.open = what == "open";
            OPEN.store(m.open, Ordering::Relaxed);
            end_search(&mut m);
            if m.open && m.cats[0].is_empty() {
                load_all(&mut m);
            }
            if m.rows.is_empty() {
                m.sel = vec![0];
                rebuild(&mut m);
            }
            return what.into();
        }
        "prompt" => {
            *PROMPT.lock().unwrap() = Some(("Car on its side", Some(15), 36, std::time::Instant::now()));
            return tr("prompt shown").into();
        }
        "rows" => {
            let m = MENU.lock().unwrap();
            let sel = *m.sel.last().unwrap_or(&0);
            return m.rows.iter().enumerate().map(|(i, r)| format!("{}{}", if i == sel { "> " } else { "" }, row_label(&m, r))).collect::<Vec<_>>().join(" | ");
        }
        "up" => Key::Move(1),
        "down" => Key::Move(2),
        "back" => Key::Move(6),
        "left" => Key::Move(3),
        "right" => Key::Move(4),
        "enter" => Key::Move(4),
        "run" => Key::Move(5),
        "tab" => Key::Tab,
        "esc" => Key::Esc,
        "bksp" => Key::Bksp,
        "pgup" => Key::Jump(-10),
        "pgdn" => Key::Jump(10),
        "home" => Key::Jump(i32::MIN),
        "end" => Key::Jump(i32::MAX),
        _ => return tr("menu open|close|up|down|left|right|back|enter|run|tab|esc|bksp|pgup|pgdn|home|end|rows|search <text>|shot [name] [height]").into(),
    };
    KEYS.lock().unwrap().push_back(key);
    what.into()
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    crate::guard("menu window", || unsafe { wndproc_inner(h, msg, wp, lp) })
}

unsafe fn wndproc_inner(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                let open = !crate::addons::clean_mode()
                    && (MENU.lock().unwrap().open
                        || closed_banner().is_some()
                        || crate::toggles::gauge().is_some())
                    && crate::game_focused();
                if open && let Some(gw) = crate::shot::game_window() {
                    let mut r: RECT = std::mem::zeroed();
                    GetClientRect(gw, &mut r);
                    let mut o = POINT { x: 0, y: 0 };
                    ClientToScreen(gw, &mut o);
                    SetWindowPos(
                        h,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                    );
                    draw(h, o, r.right, r.bottom);
                    ShowWindow(h, SW_SHOWNOACTIVATE);
                } else {
                    ShowWindow(h, SW_HIDE);
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(h);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

pub fn install() {
    let t = std::thread::spawn(|| unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let class = wide(CLASS);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: inst,
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let ex =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let h = CreateWindowExW(
            ex,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            640,
            480,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            inst,
            std::ptr::null(),
        );
        if h.is_null() {
            return log!("menu: overlay window not created");
        }
        // 16 ms while painting keeps nav feedback close to the 8 ms host poll;
        // the worker also ticks faster while the menu is open.
        SetTimer(h, 1, 16, None);
        HWND_.store(h as usize, Ordering::Relaxed);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
        OPEN.store(false, Ordering::Relaxed);
        TYPING.store(false, Ordering::Relaxed);
        UnregisterClassW(class.as_ptr(), inst);
    });
    *THREAD.lock().unwrap() = Some(t);
    log!(
        "menu: {} opens the menu via host gameinput (arrows/numpad navigate; Enter runs; Backspace back; Tab search) — same path as F10",
        key_name(KEY_OPEN.load(Ordering::Relaxed))
    );
}

pub fn remove() {
    let h = HWND_.swap(0, Ordering::Relaxed);
    if h != 0 {
        unsafe { PostMessageW(h as HWND, WM_CLOSE, 0, 0) };
    }
    if let Some(t) = THREAD.lock().unwrap().take() {
        let _ = t.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn menu_pngs() {
        let dir = std::path::PathBuf::from(std::env::var("WS_SHOT_DIR").unwrap_or(".".into()));
        let language = std::env::var("WS_SHOT_LANG").unwrap_or_default();
        larp_core::i18n::set_language((!language.is_empty()).then_some(language.as_str()));
        for (name, section, row) in [
            ("menu-player", 0, Row::Action(26)),
            ("menu-vehicles", 2, Row::Section(14)),
            ("menu-slider", 0, Row::Action(43)),
            ("menu-world-slider", 5, Row::Action(41)),
        ] {
            go_to(&mut MENU.lock().unwrap(), Some(section), row);
            let (w, h, px) = render(1080).unwrap();
            let rgb: Vec<u8> = px
                .iter()
                .flat_map(|p| {
                    let a = p >> 24;
                    let c = |sh: u32| (((p >> sh) & 0xff) + 0x50 * (255 - a) / 255) as u8;
                    [c(16), c(8), c(0)]
                })
                .collect();
            assert!(crate::shot::save(
                &dir.join(format!("{name}.png")),
                w as usize,
                h as usize,
                &rgb
            ));
        }
    }

    #[test]
    fn sections_nest_and_keep_every_row() {
        let old = [
            26, 29, 51, 28, 103, 116, 132, 133, 129, 135, 136, 123, 43, 83, 84, 76, 77, 78, 138,
            139, 81, 82, 50, 65, 79, 119, 120, 104, 101, 118, 102, 49, 27, 100, 110, 137, 124, 23,
            24, 25, 109, 117, 52, 126, 64, 45, 46, 44, 63, 47, 66, 48, 61, 57, 58, 59, 54, 2, 10,
            3, 40, 67, 68, 69, 70, 131, 4, 11, 71, 72, 22, 34, 20, 21, 32, 30, 36, 37, 38, 121,
            111, 112, 107, 113, 39, 19, 33, 14, 15, 18, 16, 17, 12, 55, 56, 41, 122, 31, 115, 114,
            105, 106, 134, 75, 73, 74, 0, 1, 53, 62, 128, 127, 9, 5, 6, 7, 13, 130, 35, 60,
        ];
        let all: Vec<usize> = SECTIONS.iter().flat_map(|x| x.2.iter().copied()).collect();
        assert!(
            [85, 86, 87, 88, 89, 92, 93, TOGGLE + 40, TOGGLE + 41]
                .iter()
                .all(|i| all.contains(i))
        );
        assert!(
            old.iter().all(|i| all.contains(i)),
            "{:?}",
            old.iter().filter(|i| !all.contains(i)).collect::<Vec<_>>()
        );
        assert!((0..TOP).all(|k| parent(k).is_none()));
        assert!(
            (TOP..SECTIONS.len())
                .all(|k| all.iter().filter(|&&i| i == SUB + k).count() == 1 && chain(k)[0] < TOP)
        );
        assert_eq!(chain(15), [2, 15]);
        assert_eq!(SECTIONS[15].0, "Vehicle tuning");
        assert_eq!(
            (SECTIONS[MONEY].0, SECTIONS[24].0, parent(24)),
            ("Money", "Keys", Some(11))
        );
        assert_eq!((SECTIONS[2].0, SECTIONS[6].0), ("Vehicles", "Police"));
        assert!(
            [
                43, 105, 106, 143, 41, 55, 56, 46, 66, 83, 84, 52, 31, 12, 64
            ]
            .iter()
            .all(|i| all.contains(i) || *i == 42)
        );
        assert_eq!(
            (
                step1(0, 4, true),
                step1(0, 4, false),
                step1(4, 4, true),
                step1(1, 4, false),
                step1(3, 4, false)
            ),
            (1, 4, 1, 4, 2)
        );
        assert!(slider(29).is_none() && slider(31) == Some((None, 4)));
    }

    #[test]
    fn keys_cycle_and_skip_the_other() {
        use std::sync::atomic::AtomicU16;
        let (a, b) = (AtomicU16::new(0x87), AtomicU16::new(0x70));
        assert_eq!(super::next_key(&a, &b), 0x71);
        assert_eq!(super::next_key(&b, &a), 0x72);
        // F5–F10 are host shortcuts: cycling from F4 jumps to F11.
        let open = AtomicU16::new(crate::config::DEFAULT_OPEN);
        let act = AtomicU16::new(crate::config::DEFAULT_ACT);
        assert_eq!(super::next_key(&open, &act), 0x7a);
        assert_eq!(super::key_name(crate::config::DEFAULT_OPEN), "F4");
        assert_eq!(super::key_name(crate::config::DEFAULT_ACT), "F3");
    }

    #[test]
    fn search_matches_words_synonyms_and_sections() {
        let rows = [
            ("clear wanted level and heat", "police"),
            ("god mode", "player"),
            ("spawn a vehicle", "vehicles"),
            ("fix car", "car tuning"),
            ("to map waypoint", "teleport"),
        ];
        let find = |q: &str| search_hits(rows.iter().copied(), q);
        assert_eq!(find("WANTED"), [0]);
        assert_eq!(find("wanted clear"), [0]);
        assert_eq!(find("police"), [0]);
        assert_eq!(find("car"), [2, 3]);
        assert_eq!(find("tp"), [4]);
        assert_eq!(find("teleport"), [4]);
        assert!(find("xyzzy").is_empty());
        assert!(find("  ").is_empty());
        assert_eq!(jump(3, 20, 10), 13);
        assert_eq!(jump(3, 20, -10), 0);
        assert_eq!(jump(3, 20, i32::MAX), 19);
        assert_eq!(jump(3, 20, i32::MIN), 0);
    }

    fn english_keys() -> std::collections::BTreeSet<String> {
        use crate::{esp, jiggle, people, toggles};
        let mut v: Vec<&str> = Vec::new();
        v.extend(SECTIONS.iter().flat_map(|s| [s.0, s.1]));
        v.extend(
            ROOT.iter()
                .copied()
                .filter(|r| !["Jason", "Lucia"].contains(r)),
        );
        v.extend(toggles::NAMES);
        v.extend(
            VAR_GROUPS
                .iter()
                .chain(&CORNERS)
                .chain(&jiggle::NAMES)
                .chain(&jiggle::PART)
                .chain(&people::NEAR_ACTIONS),
        );
        v.extend(
            TIMES
                .iter()
                .map(|t| t.1)
                .chain(DIRTS.iter().map(|d| d.0))
                .chain(FLY_KEYS.iter().map(|f| f.1)),
        );
        v.extend(
            toggles::WEATHERS
                .iter()
                .map(|w| w.0)
                .chain(toggles::VIGNETTES.iter().map(|w| w.0))
                .chain(toggles::FLY.iter().map(|w| w.0))
                .chain(esp::MODES.iter().map(|m| m.0)),
        );
        {
            let m = MENU.lock().unwrap();
            let rows = (0..SECTIONS.len())
                .map(Row::Section)
                .chain((0..TOGGLE + toggles::NAMES.len()).map(Row::Action));
            for r in rows.chain([
                Row::Search,
                Row::Slot(0),
                Row::Saved(0),
                Row::Pick(0, 0),
                Row::Pick(0, 1),
            ]) {
                v.push(help_en(&m, &r));
            }
            TRACKED.store(true, Ordering::Relaxed);
            v.push(help_en(&m, &Row::Action(32)));
            TRACKED.store(false, Ordering::Relaxed);
        }
        let retired =
            |s: &str| s.is_empty() || s.starts_with("Retired") || s.starts_with("(retired");
        let mut keys: std::collections::BTreeSet<String> = v
            .into_iter()
            .filter(|s| !retired(s))
            .map(String::from)
            .collect();
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
            let text = std::fs::read_to_string(e.unwrap().path()).unwrap_or_default();
            let src: String = text
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .flat_map(|l| {
                    [
                        l, "
",
                    ]
                })
                .collect();
            for call in ["tr(\"", "fmt(\""] {
                for (i, _) in src.match_indices(call) {
                    if src[..i]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_')
                    {
                        continue;
                    }
                    let (mut s, mut it) = (String::new(), src[i + call.len()..].chars());
                    while let Some(c) = it.next() {
                        match c {
                            '"' => break,
                            '\\' => s.extend(it.next()),
                            c => s.push(c),
                        }
                    }
                    keys.insert(s);
                }
            }
        }
        keys
    }

    #[test]
    fn every_menu_string_uses_the_shared_translation_catalog() {
        let keys = english_keys();
        assert!(
            keys.len() > 300
                && keys.contains("Invincible (god mode)")
                && keys.contains("Language")
                && keys.contains("ON")
        );
        assert!(
            !keys.contains("Jason") && !keys.contains("Psycho") && !keys.contains("Mandy"),
            "game names are not ours to translate"
        );
        let missing: Vec<_> = keys
            .into_iter()
            .filter_map(|source| match crate::lang::message_key(&source) {
                Some(id) if larp_core::i18n::lookup(id).is_some() => None,
                Some(id) => Some((source, Some(id))),
                None => Some((source, None)),
            })
            .collect();
        assert!(
            missing.is_empty(),
            "shared trainer messages are missing: {missing:#?}"
        );
    }
}
