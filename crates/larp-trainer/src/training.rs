//! Kerosene 0.12.0 Training Levels and Health & Fitness, native Rust port.
//!
//! Jason's and Lucia's strength, cardio and focus live in the story VM's character map (key -> scoped owner ->
//! physique record). The record is found by scanning the arena the mapped game image owns, never kept across a
//! change of arena, and every write compares the bytes it replaces first. Levels count from 0 on the game side and
//! from 1 on the menus. A lock stores an exact level / points / workouts snapshot in `training.ini` and puts it back
//! when the game moves it.
//!
//! Every entry point that touches the game runs on the script thread through `scriptthread::call`; the menu reads
//! only the cached state, so the panel never waits on the game while drawing.
use crate::{
    lang::tr,
    locate::Game,
    mem::{read, read_bytes, write_bytes},
    scriptthread::{self as st, native},
};
use std::{
    sync::{Mutex, OnceLock},
    time::Instant,
};

pub const STRENGTH: usize = 0;
pub const CARDIO: usize = 1;
pub const FOCUS: usize = 2;
pub const NAMES: [&str; 2] = ["Jason", "Lucia"];
const SKILLS: [usize; 3] = [STRENGTH, CARDIO, FOCUS];
/// The character hashes the story VM knows Jason and Lucia by.
const CHARACTERS: [u32; 2] = [0x072b_3ff4, 0xd058_819f];
const SCOPES: [u32; 2] = [0x2535_0e5c, 0xb363_4b85];
/// The highest regular level (game index): Lucia's strength index 4 is her special body, never a reward step.
const TOP_REGULAR: i32 = 3;
/// One regular strength or cardio level is one reward item: +10 to the character's maximum health or stamina.
const REWARD_PER_LEVEL: i32 = 10;

const ARENA_BASE: u64 = 0xabce_178;
const ARENA_SIZE: u64 = 0xabce_1b0;
const ARENA_MAP_TYPE: u64 = 0xabc4_750;
const CHUNK: usize = 0x10000;
const BATCHES: usize = 16;
const MAX_ARENA: u64 = 64 * 1024 * 1024;

// Native ids (GTA VI build 1.0.2.1, vicehook SDK).
const STAT_ID_IS_VALID: u64 = 0xE368_BC00_3B70_1E68;
const STAT_ID_GET_INT: u64 = 0x37FD_10C1_8980_43D5;
const STAT_ID_SET_INT: u64 = 0x6A19_A111_5B22_0A20;
const CHAR_ID: u64 = 0x0CDE_8ACB_5D22_736D;
const ATTR_GET: u64 = 0x5BEA_2E0B_9957_1F5A;
const ATTR_SET: u64 = 0xC944_1974_E6FA_0BD7;
const GET_ATTRIBUTE_RANK: u64 = 0xD6FB_F21F_5B37_1DC1;
const SET_ATTRIBUTE_BASE_RANK: u64 = 0xA2B8_2B1A_A25E_D1FD;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const GET_ENTITY_HEALTH: u64 = 0x158C_3F08_7DC9_7878;
const GET_ENTITY_MAX_HEALTH: u64 = 0x92E8_F3C3_EA28_A89F;
const IS_PLAYER_SWITCH_IN_PROGRESS: u64 = 0xAD68_86E2_12DF_34E0;
const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
const K_ATTR_WEIGHT: i32 = 14;
const K_ATTR_MUSCLE: i32 = 29;
const K_ATTR_MAX_HEALTH: i32 = 30;
const K_ATTR_MAX_STAMINA: i32 = 31;
const K_ATTR_MAX: i32 = 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Value {
    pub level: i32,
    pub points: i32,
    pub sessions: i32,
}
const _: () = assert!(size_of::<Value>() == 12);

/// A record as the game stores it (script VM layout; checked by offsets in the const block below).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
struct Record {
    character: u32,
    body: i32,
    weight: i32,
    weight_points: i32,
    weight_change: u32,
    strength: Value,
    cardio: Value,
    focus_level: i32,
    focus_points: i32,
    update_stamp: i32,
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct MapHeader {
    ty: u64,
    count: u32,
    capacity: u32,
    stride: u64,
    flags: u64,
    descriptor: u64,
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Entry {
    bucket: u64,
    key: u64,
    owner: u64,
}
#[derive(Clone, Copy)]
#[repr(C)]
struct Owner {
    prefix: [u8; 12],
    character: u32,
    index: u32,
    scope: u32,
    other: [u8; 56],
    physique: u64,
}
const _: () = {
    assert!(size_of::<Record>() == 56);
    assert!(core::mem::offset_of!(Record, body) == 4);
    assert!(core::mem::offset_of!(Record, weight) == 8);
    assert!(core::mem::offset_of!(Record, strength) == 20);
    assert!(core::mem::offset_of!(Record, cardio) == 32);
    assert!(core::mem::offset_of!(Record, focus_level) == 44);
    assert!(core::mem::offset_of!(Record, focus_points) == 48);
    assert!(core::mem::offset_of!(Record, update_stamp) == 52);
    assert!(size_of::<MapHeader>() == 40);
    assert!(size_of::<Entry>() == 24);
    assert!(core::mem::offset_of!(Owner, character) == 12);
    assert!(core::mem::offset_of!(Owner, index) == 16);
    assert!(core::mem::offset_of!(Owner, scope) == 20);
    assert!(core::mem::offset_of!(Owner, physique) == 0x50);
    assert!(size_of::<Owner>() == 0x58);
};
const RECORD_SIZE: usize = size_of::<Record>();
const STRENGTH_OFF: usize = core::mem::offset_of!(Record, strength);
const CARDIO_OFF: usize = core::mem::offset_of!(Record, cardio);
const FOCUS_OFF: usize = core::mem::offset_of!(Record, focus_level);
const BODY_OFF: usize = core::mem::offset_of!(Record, body);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Arena {
    base: u64,
    size: u64,
    map_type: u64,
}
impl Arena {
    fn contains(&self, p: u64, n: usize) -> bool {
        p >= self.base && n > 0 && (n as u64) <= self.size && p - self.base <= self.size - n as u64
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Binding {
    map: u64,
    slot: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Fitness {
    pub max_health: i32,
    pub max_stamina: i32,
    pub muscle: i32,
    pub weight: i32,
}
impl Default for Fitness {
    fn default() -> Self {
        Fitness {
            max_health: -1,
            max_stamina: -1,
            muscle: -1,
            weight: -1,
        }
    }
}

/// What the Training page shows for one character.
#[derive(Clone, Copy, Debug, Default)]
pub struct Readout {
    pub at: Option<Instant>,
    pub fitness: Fitness,
    pub health: i32,
    pub max_health: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Setting {
    pub locked: bool,
    pub target: Value,
    pub level: i32,
    pub sessions: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub located: u32,
    pub settings: [[Setting; 3]; 2],
    pub readouts: [Readout; 2],
    /// The lead being played (0 Jason, 1 Lucia), or -1 for neither; -2 while no Training page is showing.
    pub playing: i32,
}

struct Scan {
    arena: Arena,
    bound: [Binding; 2],
    found: [Binding; 2],
    ambiguous: [bool; 2],
    scan_offset: u64,
    missed_passes: i32,
    retry_at: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Root,
    Lead(usize),
}

struct State {
    scan: Scan,
    settings: [[Setting; 3]; 2],
    located: u32,
    loaded: bool,
    next_check: f64,
    readouts: [Readout; 2],
    page: Option<Page>,
    playing: i32,
}

const NO_BINDING: Binding = Binding { map: 0, slot: 0 };
const NO_ARENA: Arena = Arena {
    base: 0,
    size: 0,
    map_type: 0,
};
const NO_SETTING: Setting = Setting {
    locked: false,
    target: Value {
        level: 0,
        points: 0,
        sessions: 0,
    },
    level: 1,
    sessions: 0,
};
const NO_READOUT: Readout = Readout {
    at: None,
    fitness: Fitness {
        max_health: -1,
        max_stamina: -1,
        muscle: -1,
        weight: -1,
    },
    health: -1,
    max_health: -1,
};
static STATE: Mutex<State> = Mutex::new(State {
    scan: Scan {
        arena: NO_ARENA,
        bound: [NO_BINDING; 2],
        found: [NO_BINDING; 2],
        ambiguous: [false; 2],
        scan_offset: 0,
        missed_passes: 0,
        retry_at: 0.0,
    },
    settings: [[NO_SETTING; 3]; 2],
    located: 0,
    loaded: false,
    next_check: 0.0,
    readouts: [NO_READOUT; 2],
    page: None,
    playing: -2,
});
static GAME: OnceLock<Game> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

fn now() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

pub fn init(g: &Game) {
    let _ = START.set(Instant::now());
    if GAME.set(*g).is_ok() {
        load_locks();
    }
}

pub fn highest(who: usize, skill: usize) -> i32 {
    if who == 1 && skill == STRENGTH { 4 } else { 3 }
}
pub fn allowed(who: usize, skill: usize, v: Value) -> bool {
    who < 2
        && skill < 3
        && v.level >= 0
        && v.level <= highest(who, skill)
        && v.points >= 0
        && v.sessions >= 0
        && v.sessions <= if skill == FOCUS { 0 } else { 3 }
}

fn skill_value(r: &Record, skill: usize) -> Value {
    match skill {
        STRENGTH => r.strength,
        CARDIO => r.cardio,
        _ => Value {
            level: r.focus_level,
            points: r.focus_points,
            sessions: 0,
        },
    }
}
fn field_offset(skill: usize) -> usize {
    match skill {
        STRENGTH => STRENGTH_OFF,
        CARDIO => CARDIO_OFF,
        _ => FOCUS_OFF,
    }
}
fn field_bytes(skill: usize) -> usize {
    if skill == FOCUS { 8 } else { 12 }
}

fn map_file() -> Option<std::path::PathBuf> {
    crate::log::beside("training.ini")
}

fn prefix(who: usize, skill: usize) -> String {
    format!(
        "{}.{}.",
        if who == 0 { "jason" } else { "lucia" },
        match skill {
            STRENGTH => "strength",
            CARDIO => "cardio",
            _ => "focus",
        }
    )
}

fn whole_number(text: &str) -> Option<i32> {
    let text = text.trim();
    let digits = text.strip_prefix('+').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i32>().ok().filter(|v| *v >= 0)
}

fn lock_text(settings: &[[Setting; 3]; 2]) -> String {
    let mut text = String::from("# Kerosene training locks\n");
    for who in 0..2 {
        for skill in SKILLS {
            let st = &settings[who][skill];
            if !st.locked {
                continue;
            }
            let k = prefix(who, skill);
            text.push_str(&format!("{}level={}\n", k, st.target.level));
            text.push_str(&format!("{}points={}\n", k, st.target.points));
            text.push_str(&format!("{}sessions={}\n", k, st.target.sessions));
        }
    }
    text
}

fn write_locks(settings: &[[Setting; 3]; 2]) {
    let text = lock_text(settings);
    if let Some(path) = map_file()
        && crate::remember::write(&path, &text).is_err()
    {
        crate::log!("training: could not write {}", path.display());
        crate::menu::notify(tr("Training locks could not be saved.").into());
    }
}

fn load_locks() {
    {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.loaded {
            return;
        }
        s.loaded = true;
    }
    let Some(path) = map_file() else { return };
    let Ok(text) = crate::remember::read_to_string(&path) else {
        return;
    };
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    for who in 0..2 {
        for skill in SKILLS {
            let k = prefix(who, skill);
            let get = |name: &str| {
                text.lines().find_map(|l| {
                    let (key, value) = l.split_once('=')?;
                    (key.trim() == format!("{k}{name}")).then(|| value.trim().to_string())
                })
            };
            let value = (|| {
                Some(Value {
                    level: whole_number(&get("level")?)?,
                    points: whole_number(&get("points")?)?,
                    sessions: whole_number(&get("sessions")?)?,
                })
            })();
            let Some(value) = value else { continue };
            if allowed(who, skill, value) {
                s.settings[who][skill].locked = true;
                s.settings[who][skill].target = value;
            }
        }
    }
}

fn current_arena(g: &Game) -> Arena {
    use windows_sys::Win32::System::Memory::{
        MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_MAPPED, MEM_PRIVATE, PAGE_READWRITE,
        PAGE_WRITECOPY, VirtualQuery,
    };
    let image = g.base;
    if image == 0 {
        return NO_ARENA;
    }
    let (Some(base), Some(size)) = (
        read::<u64>(image + ARENA_BASE),
        read::<u64>(image + ARENA_SIZE),
    ) else {
        return NO_ARENA;
    };
    if base == 0 || size < 4096 || size > MAX_ARENA || base > u64::MAX - size {
        return NO_ARENA;
    }
    // A runtime can suballocate the game heap or split it across multiple mappings. Validate the entire
    // guest-owned range before scanning or writing to it.
    let end = base + size;
    let mut cursor = base;
    while cursor < end {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe {
            VirtualQuery(
                cursor as *const _,
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        } == 0
            || mbi.State != MEM_COMMIT
            || (mbi.Type != MEM_PRIVATE && mbi.Type != MEM_MAPPED)
            || (mbi.Protect != PAGE_READWRITE && mbi.Protect != PAGE_WRITECOPY)
        {
            return NO_ARENA;
        }
        let next = mbi.BaseAddress as u64 + mbi.RegionSize as u64;
        if next <= cursor {
            return NO_ARENA;
        }
        cursor = next;
    }
    Arena {
        base,
        size,
        map_type: image + ARENA_MAP_TYPE,
    }
}

impl Scan {
    fn forget_location(&mut self) {
        self.arena = NO_ARENA;
        self.bound = [NO_BINDING; 2];
        self.found = [NO_BINDING; 2];
        self.ambiguous = [false; 2];
        self.scan_offset = 0;
        self.retry_at = 0.0;
        self.missed_passes = 0;
    }
    fn load_at<T: Copy>(&self, p: u64) -> Option<T> {
        if !self.arena.contains(p, size_of::<T>()) {
            return None;
        }
        read::<T>(p)
    }
    fn header_at(&self, p: u64) -> Option<MapHeader> {
        let h = self.load_at::<MapHeader>(p)?;
        (h.ty == self.arena.map_type
            && h.stride == size_of::<Entry>() as u64
            && h.count != 0
            && h.count <= h.capacity
            && h.capacity <= 256
            && self
                .arena
                .contains(p, size_of::<MapHeader>() + h.capacity as usize * size_of::<Entry>()))
        .then_some(h)
    }
    fn resolve(&self, b: Binding, who: usize) -> Option<(Record, u64)> {
        if b.map == 0 {
            return None;
        }
        let h = self.header_at(b.map)?;
        if b.slot >= h.capacity {
            return None;
        }
        let e = self.load_at::<Entry>(
            b.map + size_of::<MapHeader>() as u64 + u64::from(b.slot) * size_of::<Entry>() as u64,
        )?;
        if e.key != u64::from(CHARACTERS[who]) {
            return None;
        }
        let owner = self.load_at::<Owner>(e.owner)?;
        if owner.character != CHARACTERS[who]
            || owner.index != who as u32
            || owner.scope != SCOPES[who]
            || !self
                .arena
                .contains(owner.physique, size_of::<u64>() + RECORD_SIZE)
        {
            return None;
        }
        let field = owner.physique + size_of::<u64>() as u64;
        let r = self.load_at::<Record>(field)?;
        (r.character == CHARACTERS[who]
            && allowed(who, STRENGTH, r.strength)
            && allowed(who, CARDIO, r.cardio)
            && (0..=3).contains(&r.weight)
            && r.body >= 0
            && r.body <= 4 * highest(who, STRENGTH) + 3
            && (0..=3).contains(&r.focus_level)
            && r.focus_points >= 0)
            .then_some((r, field))
    }
    fn inspect_map(&mut self, p: u64) {
        let Some(h) = self.header_at(p) else {
            return;
        };
        let Some(entries) = read_bytes(
            p + size_of::<MapHeader>() as u64,
            h.capacity as usize * size_of::<Entry>(),
        ) else {
            return;
        };
        for (i, raw) in entries.chunks_exact(size_of::<Entry>()).enumerate() {
            let e = Entry {
                bucket: u64::from_le_bytes(raw[..8].try_into().unwrap()),
                key: u64::from_le_bytes(raw[8..16].try_into().unwrap()),
                owner: u64::from_le_bytes(raw[16..24].try_into().unwrap()),
            };
            let who = if e.key == u64::from(CHARACTERS[0]) {
                0
            } else if e.key == u64::from(CHARACTERS[1]) {
                1
            } else {
                continue;
            };
            let candidate = Binding {
                map: p,
                slot: i as u32,
            };
            let Some((_, address)) = self.resolve(candidate, who) else {
                continue;
            };
            if self.found[who].map != 0
                && self
                    .resolve(self.found[who], who)
                    .is_none_or(|(_, previous)| previous != address)
            {
                self.ambiguous[who] = true;
            }
            self.found[who] = candidate;
        }
    }
    fn ready(&mut self, now: f64, wanted: u32, g: &Game) -> u32 {
        let valid = g.build.name == "1.0.2.1"
            && native(st::PLAYER_PED_ID, &[]).is_some_and(|r| r[0] != 0 || r[1] != 0)
            && !native(IS_PLAYER_SWITCH_IN_PROGRESS, &[]).is_some_and(|r| r[0] & 0xff != 0)
            && !native(IS_SCREEN_FADED_OUT, &[]).is_some_and(|r| r[0] & 0xff != 0);
        if !valid {
            self.forget_location();
            return 0;
        }
        let live = current_arena(g);
        if live != self.arena {
            self.forget_location();
            self.arena = live;
        }
        if self.arena.base == 0 {
            return 0;
        }
        let mut mask = 0u32;
        for who in 0..2 {
            if self.resolve(self.bound[who], who).is_some() {
                mask |= 1 << who;
            } else {
                self.bound[who] = NO_BINDING;
            }
        }
        if (self.scan_offset == 0 && (wanted & !mask) == 0) || now < self.retry_at {
            return mask;
        }
        // Search only the current arena, with a bounded amount of work per frame.
        for _ in 0..BATCHES {
            if self.scan_offset >= self.arena.size {
                break;
            }
            let bytes = CHUNK.min((self.arena.size - self.scan_offset) as usize);
            let start = self.arena.base + self.scan_offset;
            let Some(chunk) = read_bytes(start, bytes) else {
                self.forget_location();
                return 0;
            };
            for i in 0..bytes / 8 {
                let at = i * 8;
                if u64::from_le_bytes(chunk[at..at + 8].try_into().unwrap()) == self.arena.map_type {
                    self.inspect_map(start + at as u64);
                }
            }
            self.scan_offset += bytes as u64;
        }
        if self.scan_offset < self.arena.size {
            return mask;
        }
        mask = 0;
        for who in 0..2 {
            self.bound[who] = if self.ambiguous[who] {
                NO_BINDING
            } else {
                self.found[who]
            };
            if self.resolve(self.bound[who], who).is_some() {
                mask |= 1 << who;
            }
            self.found[who] = NO_BINDING;
            self.ambiguous[who] = false;
        }
        self.scan_offset = 0;
        self.missed_passes = if (wanted & !mask) != 0 {
            (self.missed_passes + 1).min(5)
        } else {
            0
        };
        // A lead that's wanted and not found (not in this arena yet, or a lock for one who isn't loaded): 2 s
        // before the next full search, then 4, 8, 16, 30 s, so a lead who never turns up doesn't cost a 64 MiB
        // search every 2 s all session.
        self.retry_at = now + (2.0 * 2.0f64.powi((self.missed_passes - 1).max(0))).min(30.0);
        mask
    }
}

fn replace_bytes(field: u64, before: &[u8], after: &[u8]) -> bool {
    let Some(current) = read_bytes(field, before.len()) else {
        return false;
    };
    current == before && write_bytes(field, after)
}

fn value_bytes(v: &Value) -> [u8; 12] {
    let mut out = [0u8; 12];
    // SAFETY: `Value` is `#[repr(C)]` with three `i32` fields and no padding, so it is exactly 12 readable bytes.
    let raw = unsafe { std::slice::from_raw_parts((v as *const Value).cast::<u8>(), 12) };
    out.copy_from_slice(raw);
    out
}

fn sync_stat(who: usize, skill: usize, level: i32) {
    let id: [u32; 4] = [
        0x29bf_0dee,
        match skill {
            STRENGTH => 0xba36_579a,
            CARDIO => 0x151f_a137,
            _ => 0xe391_e9e5,
        },
        SCOPES[who],
        !0u32,
    ];
    let key = id.as_ptr() as u64;
    // The out cell must be 16-byte aligned: the VM reads it as an int64 there.
    #[repr(C, align(16))]
    struct Slot(i64);
    let mut old = Slot(-1);
    let slot = &mut old as *mut Slot as u64;
    if native(STAT_ID_IS_VALID, &[key]).is_some_and(|r| r[0] & 0xff != 0)
        && native(STAT_ID_GET_INT, &[key, slot]).is_some_and(|r| r[0] & 0xff != 0)
        && old.0 as i32 != level
    {
        native(STAT_ID_SET_INT, &[key, level as u32 as u64]);
    }
}

fn character_id(who: usize) -> i32 {
    if who > 1
        || !st::has_native(CHAR_ID)
        || !st::has_native(ATTR_GET)
        || !st::has_native(ATTR_SET)
    {
        return -1;
    }
    match native(CHAR_ID, &[u64::from(CHARACTERS[who])]) {
        Some(r) => {
            let id = r[0] as u32 as i32;
            if id < 0 { -1 } else { id }
        }
        None => -1,
    }
}
fn attribute(id: i32, which: i32) -> i32 {
    native(ATTR_GET, &[id as u32 as u64, which as u32 as u64])
        .map_or(-1, |r| r[0] as u32 as i32)
}
fn sane(rank: i32) -> bool {
    (0..=K_ATTR_MAX).contains(&rank)
}
fn playing(who: usize) -> bool {
    crate::character::lead() == Some(who)
}
fn set_attribute(who: usize, id: i32, which: i32, rank: i32) {
    if attribute(id, which) != rank {
        native(
            ATTR_SET,
            &[
                id as u32 as u64,
                which as u32 as u64,
                rank as u32 as u64,
            ],
        );
    }
    if playing(who) {
        let ped = native(st::PLAYER_PED_ID, &[])
            .map(|r| [r[0], r[1]])
            .unwrap_or([0, 0]);
        if (ped[0] != 0 || ped[1] != 0)
            && native(GET_ATTRIBUTE_RANK, &[ped[0], ped[1], which as u32 as u64])
                .is_none_or(|r| r[0] as u32 as i32 != rank)
        {
            native(
                SET_ATTRIBUTE_BASE_RANK,
                &[
                    ped[0],
                    ped[1],
                    which as u32 as u64,
                    rank as u32 as u64,
                ],
            );
        }
    }
}
fn sync_appearance(who: usize, level: i32) {
    const MUSCLE_LOOK: [i32; 5] = [40, 60, 80, 90, 100];
    let id = character_id(who);
    if id < 0 || !(0..=highest(who, STRENGTH)).contains(&level) {
        return;
    }
    let old = attribute(id, K_ATTR_MUSCLE);
    let target = if who == 0 && level == TOP_REGULAR {
        100
    } else {
        MUSCLE_LOOK[level as usize]
    };
    if !(0..=100).contains(&old) {
        return;
    }
    set_attribute(who, id, K_ATTR_MUSCLE, target);
}
fn sync_rewards(who: usize, skill: usize, from: i32, to: i32) {
    if skill == FOCUS {
        return;
    }
    let steps = to.min(TOP_REGULAR) - from.min(TOP_REGULAR);
    let id = if steps != 0 { character_id(who) } else { -1 };
    if id < 0 {
        return;
    }
    let which = if skill == STRENGTH {
        K_ATTR_MAX_HEALTH
    } else {
        K_ATTR_MAX_STAMINA
    };
    let old = attribute(id, which);
    if old < 1 || !sane(old) {
        return;
    }
    let target = (old + steps * REWARD_PER_LEVEL).clamp(1, K_ATTR_MAX);
    set_attribute(who, id, which, target);
    crate::log!(
        "training: {} {} reward {} -> {} ({:+} levels)",
        if who == 1 { "Lucia" } else { "Jason" },
        if skill == STRENGTH { "max health" } else { "max stamina" },
        old,
        target,
        steps
    );
}

fn write_locked(scan: &Scan, who: usize, skill: usize, desired: Value) -> bool {
    let Some(g) = GAME.get() else { return false };
    let live = current_arena(g);
    if scan.arena.base == 0
        || live != scan.arena
        || who > 1
        || skill > FOCUS
        || !allowed(who, skill, desired)
    {
        return false;
    }
    let Some((r, base)) = scan.resolve(scan.bound[who], who) else {
        return false;
    };
    let old = skill_value(&r, skill);
    let len = field_bytes(skill);
    let field = base + field_offset(skill) as u64;
    let old_raw = value_bytes(&old);
    let new_raw = value_bytes(&desired);
    if old != desired && !replace_bytes(field, &old_raw[..len], &new_raw[..len]) {
        return false;
    }
    if skill == STRENGTH {
        // Types 0..15 cover four strength and four weight grades. Lucia's fifth strength grade has just one
        // presentation, type 16, at any weight.
        let shape = (4 * desired.level + r.weight).min(16);
        if shape != r.body {
            if !replace_bytes(
                base + BODY_OFF as u64,
                &r.body.to_le_bytes(),
                &shape.to_le_bytes(),
            ) {
                if old != desired {
                    let _ = replace_bytes(field, &new_raw[..len], &old_raw[..len]);
                }
                return false;
            }
        }
    }
    if old.level != desired.level {
        sync_stat(who, skill, desired.level);
        if skill == STRENGTH {
            sync_appearance(who, desired.level);
        }
        sync_rewards(who, skill, old.level, desired.level);
    }
    scan.resolve(scan.bound[who], who)
        .is_some_and(|(now, _)| skill_value(&now, skill) == desired)
}

fn read_bound(scan: &Scan, who: usize, skill: usize) -> Option<Value> {
    let (r, _) = scan.resolve(scan.bound[who], who)?;
    Some(skill_value(&r, skill))
}

fn fitness(who: usize) -> Fitness {
    let id = character_id(who);
    if id < 0 {
        return Fitness::default();
    }
    let get = |which: i32| {
        let v = attribute(id, which);
        if sane(v) { v } else { -1 }
    };
    Fitness {
        max_health: get(K_ATTR_MAX_HEALTH),
        max_stamina: get(K_ATTR_MAX_STAMINA),
        muscle: get(K_ATTR_MUSCLE),
        weight: get(K_ATTR_WEIGHT),
    }
}
fn playing_as() -> i32 {
    match crate::character::lead() {
        Some(who) => who as i32,
        None => -1,
    }
}
fn readout_live(who: usize) -> Readout {
    let mut r = NO_READOUT;
    r.at = Some(Instant::now());
    r.fitness = fitness(who);
    if playing_as() == who as i32 {
        let ped = native(st::PLAYER_PED_ID, &[])
            .map(|r| [r[0], r[1]])
            .unwrap_or([0, 0]);
        if (ped[0] != 0 || ped[1] != 0)
            && native(DOES_ENTITY_EXIST, &ped).is_some_and(|r| r[0] & 0xff != 0)
        {
            r.health = native(GET_ENTITY_HEALTH, &ped).map_or(-1, |r| r[0] as u32 as i32);
            r.max_health = native(GET_ENTITY_MAX_HEALTH, &[ped[0], ped[1], 0])
                .map_or(-1, |r| r[0] as u32 as i32);
        }
    }
    r
}

fn log_mask(located: u32) {
    crate::log!(
        "training: available characters: Jason={} Lucia={}",
        located & 1,
        (located >> 1) & 1
    );
}

/// One script-thread tick of the training monitor, mirroring `trainingMenu::tick`.
pub fn tick() {
    let Some(g) = GAME.get() else { return };
    let now = now();
    let Ok(mut s) = STATE.try_lock() else {
        return;
    };
    if !s.loaded || now < s.next_check {
        return;
    }
    let on_page = crate::menu::is_open() && s.page.is_some();
    let playing_now = if on_page { playing_as() } else { -2 };
    if playing_now != s.playing {
        if playing_now != -2 {
            crate::feature_menu::refresh_soon();
        }
        s.playing = playing_now;
    }
    let mut wanted = 0u32;
    for who in 0..2 {
        if on_page {
            let wants = match s.page {
                Some(Page::Root) => true,
                Some(Page::Lead(w)) => w == who,
                None => false,
            };
            if wants {
                wanted |= 1 << who;
            }
        }
        for skill in SKILLS {
            if s.settings[who][skill].locked {
                wanted |= 1 << who;
            }
        }
    }
    if wanted == 0 {
        // Nothing to show or hold: no search (it reads up to 64 MiB of the game). What was found is checked
        // again, cheaply, the next time a page opens or a lock goes on.
        s.next_check = now + 0.1;
        return;
    }
    let was_ready = s.located;
    let g = *g;
    let located = s.scan.ready(now, wanted, &g);
    s.located = located;
    s.next_check = now + if (wanted & !located) != 0 { 0.03 } else { 0.75 };
    if was_ready != located {
        log_mask(located);
        if on_page {
            crate::feature_menu::refresh_soon();
        }
    }
    if located == 0 {
        return;
    }
    let mut changed = false;
    for who in 0..2 {
        let showing = on_page && matches!(s.page, Some(Page::Lead(w)) if w == who);
        for skill in SKILLS {
            let st = s.settings[who][skill];
            if !st.locked && !showing {
                continue;
            }
            let Some(mut v) = read_bound(&s.scan, who, skill) else {
                continue;
            };
            if st.locked && v != st.target && write_locked(&s.scan, who, skill, st.target) {
                v = st.target;
            }
            if showing
                && (s.settings[who][skill].level != v.level + 1
                    || s.settings[who][skill].sessions != v.sessions)
            {
                s.settings[who][skill].level = v.level + 1;
                s.settings[who][skill].sessions = v.sessions;
                changed = true;
            }
        }
    }
    // The Health & Fitness rows read the game at most twice a second while a page shows them.
    if on_page {
        for who in 0..2 {
            let shown = matches!(s.page, Some(Page::Lead(w)) if w == who);
            if shown && s.readouts[who].at.is_none_or(|t| t.elapsed().as_secs_f64() >= 0.5) {
                s.readouts[who] = readout_live(who);
                changed = true;
            }
        }
    }
    if changed {
        crate::feature_menu::refresh_soon();
    }
}

/// The menu opened the Training Levels root page.
pub fn open_root() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.page = Some(Page::Root);
    s.next_check = 0.0;
    s.playing = -2;
}
pub fn open_lead(who: usize) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.page = Some(Page::Lead(who));
    s.next_check = 0.0;
    s.playing = -2;
}
/// No Training page is showing: stop scanning unless a lock needs it.
pub fn leave() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.page = None;
    s.playing = -2;
}

/// Fills the readout cache when a page opens, so the rows show numbers on the first frame.
pub fn prime_who(who: usize) {
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        s.readouts[who] = readout_live(who);
        if s.located & (1 << who) != 0 && matches!(s.page, Some(Page::Lead(w)) if w == who) {
            for skill in SKILLS {
                if let Some(v) = read_bound(&s.scan, who, skill) {
                    s.settings[who][skill].level = v.level + 1;
                    s.settings[who][skill].sessions = v.sessions;
                }
            }
        }
    });
}

/// Everything the panel needs to build a Training page; only reads the cache.
pub fn snapshot() -> Snapshot {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    Snapshot {
        located: s.located,
        settings: s.settings,
        readouts: s.readouts,
        playing: s.playing,
    }
}

/// The located record's three skill values (strength, cardio, focus), when the character is found and readable.
pub fn current(who: usize) -> Option<[Value; 3]> {
    if who > 1 {
        return None;
    }
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.located & (1 << who) == 0 {
        return None;
    }
    let (r, _) = s.scan.resolve(s.scan.bound[who], who)?;
    Some([
        r.strength,
        r.cardio,
        Value {
            level: r.focus_level,
            points: r.focus_points,
            sessions: 0,
        },
    ])
}

/// Root page value: `str / card / focus` levels (1-based), empty until the record is located.
pub fn levels(who: usize) -> String {
    let Some(v) = current(who) else {
        return String::new();
    };
    format!("{} / {} / {}", v[0].level + 1, v[1].level + 1, v[2].level + 1)
}

/// Reads one skill's current value from the located record for the panel (e.g. the Points row value).
pub fn points_of(who: usize, skill: usize) -> Option<i32> {
    current(who).and_then(|v| v.get(skill).map(|v| v.points))
}

fn unavailable() -> String {
    crate::menu::notify(tr("Training data is not ready.").into());
    String::new()
}

/// Step a skill's level. The level change resets the workout progress to zero.
pub fn change_level(who: usize, skill: usize, dir: i32) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let st = s.settings[who][skill];
        let want = (st.level + dir).clamp(1, highest(who, skill) + 1);
        if want == st.level {
            return String::new();
        }
        s.settings[who][skill].level = want;
        let Some(mut v) = read_bound(&s.scan, who, skill) else {
            s.settings[who][skill].level = st.level;
            return unavailable();
        };
        if v.level != want - 1 {
            v = Value {
                level: want - 1,
                points: 0,
                sessions: 0,
            };
        }
        if !write_locked(&s.scan, who, skill, v) {
            s.settings[who][skill].level = st.level;
            return unavailable();
        }
        s.settings[who][skill].level = v.level + 1;
        s.settings[who][skill].sessions = v.sessions;
        if s.settings[who][skill].locked {
            s.settings[who][skill].target = v;
            write_locks(&s.settings);
        }
        s.readouts[who].at = None;
        crate::feature_menu::refresh_soon();
        String::new()
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

/// Step the completed workouts within the current level.
pub fn change_sessions(who: usize, skill: usize, dir: i32) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let st = s.settings[who][skill];
        let want = (st.sessions + dir).clamp(0, 3);
        if want == st.sessions {
            return String::new();
        }
        s.settings[who][skill].sessions = want;
        let Some(mut v) = read_bound(&s.scan, who, skill) else {
            s.settings[who][skill].sessions = st.sessions;
            return unavailable();
        };
        v.sessions = want;
        if !write_locked(&s.scan, who, skill, v) {
            s.settings[who][skill].sessions = st.sessions;
            return unavailable();
        }
        s.settings[who][skill].level = v.level + 1;
        s.settings[who][skill].sessions = v.sessions;
        if s.settings[who][skill].locked {
            s.settings[who][skill].target = v;
            write_locks(&s.settings);
        }
        s.readouts[who].at = None;
        crate::feature_menu::refresh_soon();
        String::new()
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

/// Toggle the saved lock for a character's skill. Turning a lock off is always possible.
pub fn toggle_lock(who: usize, skill: usize) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.settings[who][skill].locked {
            s.settings[who][skill].locked = false;
        } else {
            let Some(v) = read_bound(&s.scan, who, skill) else {
                return unavailable();
            };
            s.settings[who][skill].locked = true;
            s.settings[who][skill].target = v;
        }
        write_locks(&s.settings);
        crate::feature_menu::refresh_soon();
        String::new()
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

/// Set the points of a skill from the text prompt. `initial_level` guards against the game levelling up while
/// the prompt was open.
pub fn set_points(who: usize, skill: usize, initial_level: i32, text: &str) -> String {
    let text = text.trim().to_string();
    let Some(points) = whole_number(&text) else {
        return tr("Enter a non-negative whole number.").into();
    };
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut v) = read_bound(&s.scan, who, skill) else {
            return unavailable();
        };
        if v.level != initial_level {
            return unavailable();
        }
        v.points = points;
        if !write_locked(&s.scan, who, skill, v) {
            return unavailable();
        }
        s.settings[who][skill].level = v.level + 1;
        s.settings[who][skill].sessions = v.sessions;
        if s.settings[who][skill].locked {
            s.settings[who][skill].target = v;
            write_locks(&s.settings);
        }
        s.readouts[who].at = None;
        crate::feature_menu::refresh_soon();
        String::new()
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

fn any_locked(settings: &[[Setting; 3]; 2]) -> bool {
    settings.iter().flatten().any(|s| s.locked)
}

/// Max Out Training: every skill at its highest regular level (4 in the app), progress zero. A level already
/// above that (Lucia's special strength) stays.
pub fn max_out(who: usize) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let mut changed = 0;
        let mut failed = false;
        for skill in SKILLS {
            let Some(v) = read_bound(&s.scan, who, skill) else {
                failed = true;
                break;
            };
            if v.level >= TOP_REGULAR {
                continue;
            }
            let next = Value {
                level: TOP_REGULAR,
                points: 0,
                sessions: 0,
            };
            if !write_locked(&s.scan, who, skill, next) {
                failed = true;
                break;
            }
            changed += 1;
            s.settings[who][skill].level = next.level + 1;
            s.settings[who][skill].sessions = 0;
            if s.settings[who][skill].locked {
                s.settings[who][skill].target = next;
            }
        }
        if changed != 0 && any_locked(&s.settings) {
            write_locks(&s.settings);
        }
        s.readouts[who].at = None;
        if failed {
            return unavailable();
        }
        crate::feature_menu::refresh_soon();
        let name = tr(NAMES[who]);
        larp_core::i18n::format(
            if changed != 0 {
                "trainer.features.text.16e6853b3e9993d4"
            } else {
                "trainer.features.text.954348a85116f5c4"
            },
            &[&name],
        )
    })
    .unwrap_or_else(|| tr("Trainer action failed").into())
}

/// The menu's Reset Everything: drop all locks, forget the located record.
pub fn reset() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let had_locks = any_locked(&s.settings);
    for who in 0..2 {
        for skill in SKILLS {
            s.settings[who][skill].locked = false;
        }
    }
    if had_locks {
        write_locks(&s.settings);
    }
    s.located = 0;
    s.next_check = 0.0;
    s.scan.forget_location();
}

/// Locks are stored in `training.ini`, not in the main settings block.
pub fn settings() -> String {
    String::new()
}

/// Whether the running game build is the one the training record layout belongs to.
pub fn supported() -> bool {
    GAME.get().is_some_and(|g| g.build.name == "1.0.2.1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_are_non_negative_ascii_digits() {
        assert_eq!(whole_number("0"), Some(0));
        assert_eq!(whole_number("87"), Some(87));
        assert_eq!(whole_number(" 42 "), Some(42));
        assert_eq!(whole_number("+5"), Some(5));
        assert_eq!(whole_number(""), None);
        assert_eq!(whole_number("-1"), None);
        assert_eq!(whole_number("bad"), None);
        assert_eq!(whole_number("12x"), None);
        assert_eq!(whole_number("99999999999"), None);
    }

    #[test]
    fn allowed_matches_the_game_record_bounds() {
        assert!(allowed(0, STRENGTH, Value { level: 3, points: 0, sessions: 0 }));
        assert!(!allowed(0, STRENGTH, Value { level: 4, points: 0, sessions: 0 }));
        assert!(allowed(1, STRENGTH, Value { level: 4, points: 0, sessions: 3 }));
        assert!(!allowed(1, STRENGTH, Value { level: 5, points: 0, sessions: 0 }));
        assert!(allowed(1, FOCUS, Value { level: 3, points: 99, sessions: 0 }));
        assert!(!allowed(1, FOCUS, Value { level: 3, points: 99, sessions: 1 }));
        assert!(!allowed(0, CARDIO, Value { level: 0, points: -1, sessions: 0 }));
        assert!(!allowed(2, STRENGTH, Value { level: 0, points: 0, sessions: 0 }));
        assert_eq!(highest(0, STRENGTH), 3);
        assert_eq!(highest(1, STRENGTH), 4);
        assert_eq!(highest(1, CARDIO), 3);
    }

    #[test]
    fn record_layout_matches_the_script_vm() {
        assert_eq!(size_of::<Value>(), 12);
        assert_eq!(size_of::<Record>(), 56);
        assert_eq!(core::mem::offset_of!(Record, body), 4);
        assert_eq!(core::mem::offset_of!(Record, weight), 8);
        assert_eq!(core::mem::offset_of!(Record, strength), 20);
        assert_eq!(core::mem::offset_of!(Record, cardio), 32);
        assert_eq!(core::mem::offset_of!(Record, focus_level), 44);
        assert_eq!(core::mem::offset_of!(Record, focus_points), 48);
        assert_eq!(core::mem::offset_of!(Record, update_stamp), 52);
        assert_eq!(size_of::<MapHeader>(), 40);
        assert_eq!(size_of::<Entry>(), 24);
        assert_eq!(core::mem::offset_of!(Owner, physique), 0x50);
    }

    #[test]
    fn lock_file_text_round_trips() {
        let mut settings = [[NO_SETTING; 3]; 2];
        settings[0][STRENGTH] = Setting {
            locked: true,
            target: Value { level: 3, points: 17, sessions: 2 },
            level: 4,
            sessions: 2,
        };
        settings[1][CARDIO] = Setting {
            locked: true,
            target: Value { level: 3, points: 31, sessions: 1 },
            level: 4,
            sessions: 1,
        };
        let text = lock_text(&settings);
        assert!(text.starts_with("# Kerosene training locks\n"));
        assert!(text.contains("jason.strength.level=3\n"));
        assert!(text.contains("lucia.cardio.points=31\n"));
        // Parse it back the way load_locks does.
        let mut parsed = [[NO_SETTING; 3]; 2];
        for who in 0..2 {
            for skill in SKILLS {
                let k = prefix(who, skill);
                let get = |name: &str| {
                    text.lines().find_map(|l| {
                        let (key, value) = l.split_once('=')?;
                        (key.trim() == format!("{k}{name}")).then(|| value.trim().to_string())
                    })
                };
                let value = (|| {
                    Some(Value {
                        level: whole_number(&get("level")?)?,
                        points: whole_number(&get("points")?)?,
                        sessions: whole_number(&get("sessions")?)?,
                    })
                })();
                let Some(value) = value else { continue };
                if allowed(who, skill, value) {
                    parsed[who][skill].locked = true;
                    parsed[who][skill].target = value;
                }
            }
        }
        assert!(parsed[0][STRENGTH].locked);
        assert_eq!(parsed[0][STRENGTH].target, settings[0][STRENGTH].target);
        assert!(parsed[1][CARDIO].locked);
        assert_eq!(parsed[1][CARDIO].target, settings[1][CARDIO].target);
        assert!(!parsed[0][CARDIO].locked);
        assert!(!parsed[1][FOCUS].locked);
    }

    #[test]
    fn arena_contains_checks_the_full_range() {
        let a = Arena { base: 0x1000, size: 0x2000, map_type: 7 };
        assert!(a.contains(0x1000, 1));
        assert!(a.contains(0x2fff, 1));
        assert!(!a.contains(0x3000, 1));
        assert!(!a.contains(0x0fff, 1));
        assert!(!a.contains(0x2000, 0x1001));
        assert!(a.contains(0x2000, 0x1000));
        assert!(!a.contains(0x1000, 0));
    }
}
