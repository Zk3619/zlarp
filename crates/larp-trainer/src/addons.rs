//! Kerosene addon API 1.1 bridge.
//!
//! Addons are native code and therefore remain opt-in. The bridge keeps their
//! pages in the trainer menu, runs callbacks on the trainer worker, and keeps
//! each module loaded until shutdown.

use std::collections::{HashSet, VecDeque};
use std::ffi::{CStr, c_char, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::lang::{fmt, tr};

pub const OK: i32 = 0;
const BAD_ARG: i32 = 2;
const QUEUE_FULL: i32 = 4;
const LIMIT: i32 = 7;
const NOT_ACTIVE: i32 = 8;
const ABI_MAJOR: u32 = 1;
const ABI_MINOR: u32 = 1;
const MAX_ID: usize = 64;
const MAX_LABEL: usize = 96;
const MAX_DESCRIPTION: usize = 512;
const MAX_OPTION: usize = 96;
const MAX_OPTIONS: usize = 128;
const MAX_ADDON_DATA_FILE_BYTES: u64 = 1 << 20;
const MAX_GLOBAL_JOBS: usize = 24;
const MAX_ADDON_JOBS_PER_TICK: usize = 8;
const MAX_ADDON_RESTORES_PER_TICK: usize = 8;
const MAX_TEXT: usize = 128;
const MAX_EVENT_PAYLOAD: usize = 64 * 1024;

#[derive(Clone, Copy)]
struct Limits {
    jobs: usize,
    items: usize,
    pages: usize,
    subscriptions: usize,
    events: usize,
    notify_ms: u64,
    data: usize,
    log_lines: usize,
    fault_count: usize,
    fault_window: u64,
    slow_ms: u64,
    save_values: bool,
}
impl Default for Limits {
    fn default() -> Self {
        Self { jobs: 8, items: 128, pages: 32, subscriptions: 32, events: 64,
            notify_ms: 400, data: 2000, log_lines: 40, fault_count: 3,
            fault_window: 30, slow_ms: 5, save_values: true }
    }
}
impl Limits {
    fn get(self, i: usize) -> i64 {
        match i { 0=>self.jobs as i64,1=>self.items as i64,2=>self.pages as i64,
            3=>self.subscriptions as i64,4=>self.events as i64,5=>self.notify_ms as i64,
            6=>self.data as i64,7=>self.log_lines as i64,8=>self.fault_count as i64,
            9=>self.fault_window as i64,10=>self.slow_ms as i64,11=>i64::from(self.save_values),_=>0 }
    }
    fn set(&mut self, i: usize, value: i64) {
        match i { 0=>self.jobs=value.clamp(1,16) as usize,1=>self.items=value.clamp(8,512) as usize,
            2=>self.pages=value.clamp(1,64) as usize,3=>self.subscriptions=value.clamp(1,128) as usize,
            4=>self.events=value.clamp(16,512) as usize,5=>self.notify_ms=value.clamp(0,5000) as u64,
            6=>self.data=value.clamp(100,10000) as usize,7=>self.log_lines=value.clamp(5,500) as usize,
            8=>self.fault_count=value.clamp(1,10) as usize,9=>self.fault_window=value.clamp(5,120) as u64,
            10=>self.slow_ms=value.clamp(0,50) as u64,11=>self.save_values=value!=0,_=>{} }
    }
}
const LIMIT_NAMES: [&str; 12] = ["Max Pending Jobs","Max Items Per Page","Max Pages Per Addon",
    "Max Event Subscriptions","Max Queued Events","Notification Interval","Max Data Entries",
    "Log Lines Per 10 s","Fault Limit","Fault Window","Slow Callback Warning","Save Addon Values"];

type EventFn = unsafe extern "C" fn(*mut c_void, *const Event);
type TickFn = unsafe extern "C" fn(*mut c_void, f64);
type ActionFn = unsafe extern "C" fn(*mut c_void);
type ToggleFn = unsafe extern "C" fn(*mut c_void, i32);
type IntFn = unsafe extern "C" fn(*mut c_void, i32);
type FloatFn = unsafe extern "C" fn(*mut c_void, f32);
type StringFn = unsafe extern "C" fn(*mut c_void, *const c_char);
type TextFn = unsafe extern "C" fn(*mut c_void, *mut c_char, u32);
type JobFn = unsafe extern "C" fn(*mut c_void);

#[repr(C)]
struct Event {
    size: u32,
    kind: u32,
    time: f64,
    data: *const c_void,
    data_size: u32,
}

#[repr(C)]
struct Info {
    size: u32,
    abi_major: u32,
    abi_minor: u32,
    flags: u32,
    id: [c_char; 65],
    name: [c_char; 97],
    version: [c_char; 33],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Api {
    size: u32,
    abi_major: u32,
    abi_minor: u32,
    init_reason: u32,
    kerosene_major: u32,
    kerosene_minor: u32,
    kerosene_patch: u32,
    game_build: u32,
    kerosene_version: *const c_char,
    context: *mut c_void,
    register_tick: unsafe extern "C" fn(*mut c_void, Option<TickFn>, *mut c_void) -> i32,
    unregister_addon: unsafe extern "C" fn(*mut c_void) -> i32,
    post_job: unsafe extern "C" fn(*mut c_void, *const c_char, Option<JobFn>, *mut c_void) -> i32,
    menu_create: unsafe extern "C" fn(*mut c_void, *const c_char) -> u32,
    menu_set_visible: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    add_action: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        Option<ActionFn>,
        *mut c_void,
    ) -> u32,
    add_toggle: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        i32,
        Option<ToggleFn>,
        *mut c_void,
    ) -> u32,
    add_int: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        i32,
        i32,
        i32,
        i32,
        *const c_char,
        Option<IntFn>,
        *mut c_void,
    ) -> u32,
    add_float: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        f32,
        f32,
        f32,
        f32,
        *const c_char,
        Option<FloatFn>,
        *mut c_void,
    ) -> u32,
    add_list: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        *const *const c_char,
        u32,
        i32,
        Option<IntFn>,
        *mut c_void,
    ) -> u32,
    add_link: unsafe extern "C" fn(*mut c_void, u32, *const c_char, *const c_char, u32) -> u32,
    add_info: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        Option<TextFn>,
        *mut c_void,
    ) -> u32,
    item_set_label: unsafe extern "C" fn(*mut c_void, u32, *const c_char) -> i32,
    item_set_badge: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    item_set_toggle: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    item_set_int: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    item_set_float: unsafe extern "C" fn(*mut c_void, u32, f32) -> i32,
    item_set_list: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    item_remove: unsafe extern "C" fn(*mut c_void, u32) -> i32,
    notify: unsafe extern "C" fn(*mut c_void, *const c_char),
    log: unsafe extern "C" fn(*mut c_void, i32, *const c_char),
    subscribe: unsafe extern "C" fn(*mut c_void, u32, Option<EventFn>, *mut c_void) -> i32,
    unsubscribe: unsafe extern "C" fn(*mut c_void, i32) -> i32,
    menu_clear: unsafe extern "C" fn(*mut c_void, u32) -> i32,
    item_set_visible: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
    item_set_description: unsafe extern "C" fn(*mut c_void, u32, *const c_char) -> i32,
    get_data_dir: unsafe extern "C" fn(*mut c_void, *mut c_char, u32) -> i32,
    get_state: unsafe extern "C" fn(*mut c_void) -> u32,
    add_data: unsafe extern "C" fn(*mut c_void, i32, *const c_char, *const c_char, u64) -> i32,
    add_location: unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        f32,
        f32,
        f32,
        *const c_char,
        *const c_char,
        *const c_char,
    ) -> i32,
    add_header: unsafe extern "C" fn(*mut c_void, u32, *const c_char) -> u32,
    add_text_input: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
        Option<StringFn>,
        *mut c_void,
    ) -> u32,
    item_set_text: unsafe extern "C" fn(*mut c_void, u32, *const c_char) -> i32,
    item_set_saved: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32,
}

type InfoFn = unsafe extern "C" fn(*mut Info) -> i32;
type InitFn = unsafe extern "C" fn(*const Api) -> i32;
type ShutdownFn = unsafe extern "C" fn();

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Active,
    Disabled,
    Failed,
}

impl State {
    fn is_active(self) -> bool {
        self == Self::Active
    }
}

#[derive(Clone)]
pub(crate) struct PageView {
    pub addon: usize,
    pub page: usize,
    pub label: String,
}

#[derive(Clone)]
pub(crate) struct ItemView {
    pub addon: usize,
    pub page: usize,
    pub item: usize,
    pub label: String,
    pub right: String,
    pub enabled: bool,
    pub stepable: bool,
    pub target: Option<PageView>,
    pub text_input: Option<(String, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemKind {
    Action,
    Toggle,
    Int,
    Float,
    List,
    Link,
    Info,
    Header,
    Text,
}

struct Item {
    handle: u32,
    kind: ItemKind,
    label: String,
    description: String,
    right: String,
    visible: bool,
    badge: i32,
    value: Value,
    action: Callback,
    callback: *mut c_void,
    target: u32,
    text: Option<TextFn>,
    saved: bool,
    prompt: String,
}

#[derive(Clone, Copy)]
enum Callback {
    None,
    Action(ActionFn),
    Toggle(ToggleFn),
    Int(IntFn),
    Float(FloatFn),
    Text(StringFn),
}

#[derive(Clone)]
enum Value {
    None,
    Toggle(i32),
    Int(i32, i32, i32, i32),
    Float(f32, f32, f32, f32),
    List(Vec<String>, i32),
    Text(String),
}

struct Page {
    handle: u32,
    title: String,
    visible: bool,
    items: Vec<Item>,
    slots_added: usize,
}

struct Job {
    callback: JobFn,
    user: *mut c_void,
}

struct Subscription {
    handle: i32,
    kind: u32,
    callback: EventFn,
    user: *mut c_void,
}

unsafe impl Send for Subscription {}

struct Addon {
    module: HMODULE,
    info: Info,
    id: String,
    name: String,
    version: String,
    init: InitFn,
    shutdown: Option<ShutdownFn>,
    api: Api,
    state: State,
    last_error: String,
    faults: Vec<Instant>,
    last_slow: Option<Instant>,
    pages: Vec<Page>,
    tick: Option<(TickFn, *mut c_void)>,
    jobs: Vec<Job>,
    next_handle: u32,
    data_dir: PathBuf,
    last_tick: Instant,
    subscriptions: Vec<Subscription>,
    next_subscription: i32,
    restore: Vec<Invocation>,
    data_files: [Vec<String>; 4],
    data: [Vec<String>; 4],
    next_location: u32,
    path: PathBuf,
    limits: Limits,
    limit_messages: HashSet<&'static str>,
    notify_at: Option<Instant>,
    log_window: Instant,
    log_count: usize,
    log_dropped: usize,
}

unsafe impl Send for Addon {}
unsafe impl Send for Job {}

#[allow(clippy::vec_box)]
struct Manager {
    addons: Vec<Box<Addon>>,
    roots: Vec<PathBuf>,
    data_dir: PathBuf,
    enabled: bool,
    disabled: HashSet<String>,
    limits: Limits,
}

#[derive(Clone)]
pub(crate) struct SettingView {
    pub index: usize,
    pub name: String,
    pub status: String,
    pub enabled: bool,
}
#[derive(Clone)]
pub(crate) struct LimitView { pub index: usize, pub label: String, pub value: String }
static MANAGER: Mutex<Option<Manager>> = Mutex::new(None);
static PENDING_JOBS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn release_jobs(count: usize) { if count > 0 { PENDING_JOBS.fetch_sub(count, Ordering::AcqRel); } }
struct OwnedEvent { kind: u32, time: f64, data: Vec<u8> }
static PENDING_EVENTS: Mutex<VecDeque<OwnedEvent>> = Mutex::new(VecDeque::new());
static CLEAN_MODE: AtomicBool = AtomicBool::new(false);

const STATE_MENU_OPEN: u32 = 1;
const STATE_CLEAN_MODE: u32 = 2;
const EVENT_MENU_OPENED: u32 = 1;
const EVENT_MENU_CLOSED: u32 = 2;
const EVENT_ENTITY_SPAWNED: u32 = 3;
const EVENT_PLAYER_MODEL_CHANGED: u32 = 4;
const EVENT_EFFECTS_OFF: u32 = 5;
const EVENT_DATA_RELOADED: u32 = 6;
const EVENT_CLEAN_MODE_CHANGED: u32 = 8;
const EVENT_TELEPORTED: u32 = 7;

#[repr(C)]
struct EntitySpawnedV1 {
    kind: u32,
    model: u64,
    entity: [u64; 2],
}

#[repr(C)]
struct ModelChangedV1 {
    old_model: u64,
    new_model: u64,
}

#[repr(C)]
struct TeleportedV1 {
    x: f32,
    y: f32,
    z: f32,
    water: u32,
}

pub(crate) fn entity_spawned(kind: u32, model: u64, entity: [u64; 2]) {
    let event = EntitySpawnedV1 { kind, model, entity };
    emit(EVENT_ENTITY_SPAWNED, (&event as *const EntitySpawnedV1).cast(), std::mem::size_of::<EntitySpawnedV1>() as u32);
}

pub(crate) fn menu_opened() { emit(EVENT_MENU_OPENED, std::ptr::null(), 0); }
pub(crate) fn menu_closed() { emit(EVENT_MENU_CLOSED, std::ptr::null(), 0); }
pub(crate) fn effects_off() { emit(EVENT_EFFECTS_OFF, std::ptr::null(), 0); }

pub(crate) fn reload_data_files() {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(manager) = lock.as_mut() {
        for addon in manager.addons.iter_mut().filter(|a| a.state == State::Active) {
            load_data_files(addon);
        }
    }
    drop(lock);
    emit(EVENT_DATA_RELOADED, std::ptr::null(), 0);
}

pub(crate) fn player_model_changed(old_model: u64, new_model: u64) {
    if old_model == new_model { return; }
    let event = ModelChangedV1 { old_model, new_model };
    emit(EVENT_PLAYER_MODEL_CHANGED, (&event as *const ModelChangedV1).cast(), std::mem::size_of::<ModelChangedV1>() as u32);
}

pub(crate) fn teleported(at: [f32; 3], water: bool) {
    if !at.iter().all(|v| v.is_finite()) { return; }
    let event = TeleportedV1 { x: at[0], y: at[1], z: at[2], water: u32::from(water) };
    emit(EVENT_TELEPORTED, (&event as *const TeleportedV1).cast(), std::mem::size_of::<TeleportedV1>() as u32);
}

#[repr(C)]
struct CleanModeChangedV1 {
    on: u32,
}

pub(crate) fn clean_mode() -> bool {
    CLEAN_MODE.load(Ordering::Relaxed)
}

pub(crate) fn set_clean_mode(enabled: bool) -> bool {
    let previous = CLEAN_MODE.swap(enabled, Ordering::Relaxed);
    if previous != enabled {
        let event = CleanModeChangedV1 {
            on: u32::from(enabled),
        };
        emit(
            EVENT_CLEAN_MODE_CHANGED,
            (&event as *const CleanModeChangedV1).cast(),
            std::mem::size_of::<CleanModeChangedV1>() as u32,
        );
    }
    enabled
}

pub(crate) fn load_clean_mode(enabled: bool) {
    CLEAN_MODE.store(enabled, Ordering::Relaxed);
}

fn state_flags(menu_open: bool, clean_mode: bool) -> u32 {
    (u32::from(menu_open) * STATE_MENU_OPEN) | (u32::from(clean_mode) * STATE_CLEAN_MODE)
}

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() }
}
// The native addon ABI limits strings by UTF-8 bytes, clipping at a character boundary.
fn clip(p: *const c_char, max_bytes: usize) -> String {
    let value = cstr(p);
    let mut end = value.len().min(max_bytes);
    while !value.is_char_boundary(end) { end -= 1; }
    value[..end].to_owned()
}
unsafe fn catalog_text(p: *const c_char, max: usize, required: bool) -> Result<String, ()> {
    if p.is_null() {
        return if required { Err(()) } else { Ok(String::new()) };
    }
    let bytes = unsafe { CStr::from_ptr(p) }.to_bytes();
    if bytes.is_empty() {
        return if required { Err(()) } else { Ok(String::new()) };
    }
    if bytes.len() > max || bytes.iter().any(|b| *b < 32 || *b == b'|' || *b == 127) {
        return Err(());
    }
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| ())
}

pub(crate) fn joaat(text: &str) -> u32 {
    let mut hash = 0u32;
    for byte in text.bytes() {
        hash = hash.wrapping_add(u32::from(byte.to_ascii_lowercase()));
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

pub(crate) fn model_key(name: &str) -> u64 {
    fn rotl(x: u64, n: u32) -> u64 {
        x.rotate_left(n)
    }
    fn fmix(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
        k ^= k >> 33;
        k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^ (k >> 33)
    }
    let lower = name.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut h1 = 0u64;
    let mut h2 = 0u64;
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    for block in bytes.as_chunks::<16>().0 {
        let mut k1 = u64::from_le_bytes(block[..8].try_into().unwrap());
        let mut k2 = u64::from_le_bytes(block[8..16].try_into().unwrap());
        k1 = k1.wrapping_mul(C1);
        k1 = rotl(k1, 31).wrapping_mul(C2);
        h1 ^= k1;
        h1 = rotl(h1, 27)
            .wrapping_add(h2)
            .wrapping_mul(5)
            .wrapping_add(0x52dc_e729);
        k2 = k2.wrapping_mul(C2);
        k2 = rotl(k2, 33).wrapping_mul(C1);
        h2 ^= k2;
        h2 = rotl(h2, 31)
            .wrapping_add(h1)
            .wrapping_mul(5)
            .wrapping_add(0x3849_5ab5);
    }
    let tail = &bytes[bytes.len() / 16 * 16..];
    let mut k1 = 0u64;
    let mut k2 = 0u64;
    for (i, byte) in tail.iter().enumerate() {
        if i < 8 {
            k1 |= u64::from(*byte) << (i * 8);
        } else {
            k2 |= u64::from(*byte) << ((i - 8) * 8);
        }
    }
    if tail.len() > 8 {
        k2 = k2.wrapping_mul(C2);
        k2 = rotl(k2, 33).wrapping_mul(C1);
        h2 ^= k2;
    }
    if !tail.is_empty() {
        k1 = k1.wrapping_mul(C1);
        k1 = rotl(k1, 31).wrapping_mul(C2);
        h1 ^= k1;
    }
    h1 ^= bytes.len() as u64;
    h2 ^= bytes.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

fn catalog_row(kind: i32, category: &str, name: &str, key: u64) -> String {
    if kind == 2 {
        let key = if key == 0 {
            u64::from(joaat(name))
        } else {
            key
        };
        format!("{name}|0x{key:X}")
    } else {
        let category = if category.is_empty() {
            "Other"
        } else {
            category
        };
        let key = if key == 0 { model_key(name) } else { key };
        format!("{category}|{name}|0x{key:016X}")
    }
}

#[allow(clippy::too_many_arguments)]
fn location_row(
    id: u32,
    x: f32,
    y: f32,
    z: f32,
    region: &str,
    district: &str,
    category: &str,
    name: &str,
) -> String {
    format!("{id}|{x:.2}|{y:.2}|{z:.2}|{region}|{district}|{category}||{name}|")
}
fn cbytes(a: &[c_char]) -> String {
    let n = a.iter().position(|&x| x == 0).unwrap_or(a.len());
    let bytes = a[..n].iter().map(|&x| x as u8).collect::<Vec<_>>();
    String::from_utf8_lossy(&bytes).into_owned()
}
fn cpath(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect()
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && !id.starts_with('.')
        && !id.ends_with('.')
        && id != ".."
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn write_c(out: *mut c_char, cap: u32, value: &str) -> i32 {
    if out.is_null() || cap == 0 {
        return BAD_ARG;
    }
    let bytes = value.as_bytes();
    if bytes.len() + 1 > cap as usize {
        return LIMIT;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast(), out, bytes.len());
        *out.add(bytes.len()) = 0;
    }
    OK
}

pub(crate) fn load(trainer_dir: &Path, mods_dir: Option<&Path>) {
    let mut manager = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    if manager.is_some() {
        return;
    }
    let data_dir = trainer_dir.join("kerosene").join("addons");
    let mut roots = vec![trainer_dir.join("addons")];
    if let Some(path) = mods_dir {
        roots.push(path.to_owned());
    }
    let mut m = Manager {
        addons: Vec::new(),
        roots,
        data_dir,
        enabled: true,
        disabled: HashSet::new(),
        limits: Limits::default(),
    };
    load_settings(&mut m);
    for root in m.roots.clone() {
        scan_root(&mut m, &root);
    }
    if !m.addons.is_empty() {
        crate::log!("addons: loaded {} addon(s)", m.addons.len());
    }
    *manager = Some(m);
}

fn scan_root(m: &mut Manager, root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|x| x.to_str())
            .is_none_or(|x| !x.eq_ignore_ascii_case("asi"))
        {
            continue;
        }
        load_one(m, &path);
    }
}

fn load_one(m: &mut Manager, path: &Path) {
    let wide = cpath(path);
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        return;
    }
    let sym = |name: &[u8]| unsafe { GetProcAddress(module, name.as_ptr()) };
    let Some(init_ptr) = sym(b"kerosene_addon_init\0") else {
        unsafe { FreeLibrary(module) };
        return;
    };
    let Some(info_ptr) = sym(b"kerosene_addon_info\0") else {
        unsafe { FreeLibrary(module) };
        return;
    };
    let init: InitFn = unsafe { std::mem::transmute(init_ptr) };
    let info_fn: InfoFn = unsafe { std::mem::transmute(info_ptr) };
    let shutdown = sym(b"kerosene_addon_shutdown\0")
        .map(|p| unsafe { std::mem::transmute::<_, ShutdownFn>(p) });
    let mut info: Info = unsafe { std::mem::zeroed() };
    info.size = std::mem::size_of::<Info>() as u32;
    let result = crate::foreign::guarded(|| unsafe { info_fn(&mut info) });
    let id = cbytes(&info.id);
    if result != Some(OK)
        || info.abi_major != ABI_MAJOR
        || info.abi_minor > ABI_MINOR
        || !valid_id(&id)
        || m.addons.iter().any(|a| a.id == id)
    {
        unsafe { FreeLibrary(module) };
        return;
    }
    let name = cbytes(&info.name);
    let version = cbytes(&info.version);
    let dir = m.data_dir.join(&id);
    let _ = fs::create_dir_all(&dir);
    let mut addon = Box::new(Addon {
        module,
        info,
        id,
        name,
        version,
        init,
        shutdown,
        api: api(std::ptr::null_mut()),
        state: State::Disabled,
        last_error: String::new(),
        faults: Vec::new(),
        last_slow: None,
        pages: Vec::new(),
        tick: None,
        jobs: Vec::new(),
        next_handle: 1,
        data_dir: dir,
        last_tick: Instant::now(),
        subscriptions: Vec::new(),
        next_subscription: 1,
        restore: Vec::new(),
        data_files: std::array::from_fn(|_| Vec::new()),
        data: std::array::from_fn(|_| Vec::new()),
        next_location: 1,
        path: path.to_owned(),
        limits: m.limits,
        limit_messages: HashSet::new(),
        notify_at: None,
        log_window: Instant::now(),
        log_count: 0,
        log_dropped: 0,
    });
    if m.enabled && !m.disabled.contains(&addon.id) {
        activate_addon(&mut addon, 0);
    }
    load_data_files(&mut addon);
    m.addons.push(addon);
}

fn load_settings(manager: &mut Manager) {
    let Ok(text) = fs::read_to_string(manager.data_dir.join("settings.ini")) else {
        return;
    };
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(value) = line.strip_prefix("enabled=") {
            manager.enabled = value != "0" && !value.eq_ignore_ascii_case("false");
        } else if let Some(id) = line.strip_prefix("disabled=")
            && valid_id(id)
        {
            manager.disabled.insert(id.to_owned());
        } else if let Some((key, value)) = line.split_once('=') {
            let i = match key { "addon_job_cap"=>Some(0),"addon_max_items"=>Some(1),
                "addon_max_pages"=>Some(2),"addon_max_subscriptions"=>Some(3),
                "addon_max_events"=>Some(4),"addon_notify_ms"=>Some(5),"addon_max_data"=>Some(6),
                "addon_log_lines"=>Some(7),"addon_fault_limit"=>Some(8),
                "addon_fault_window"=>Some(9),"addon_slow_ms"=>Some(10),
                "addon_save_values"=>Some(11),_=>None };
            if let (Some(i), Ok(value)) = (i, value.parse::<i64>()) {
                manager.limits.set(i, value);
            }
        }
    }
}

fn persist_settings(manager: &Manager) {
    let _ = fs::create_dir_all(&manager.data_dir);
    let limits = manager.limits;
    let mut lines = vec![format!("enabled={}", u8::from(manager.enabled)),
        format!("addon_job_cap={}", limits.jobs),format!("addon_max_items={}",limits.items),
        format!("addon_max_pages={}",limits.pages),format!("addon_max_subscriptions={}",limits.subscriptions),
        format!("addon_max_events={}",limits.events),format!("addon_notify_ms={}",limits.notify_ms),
        format!("addon_max_data={}",limits.data),format!("addon_log_lines={}",limits.log_lines),
        format!("addon_fault_limit={}",limits.fault_count),format!("addon_fault_window={}",limits.fault_window),
        format!("addon_slow_ms={}",limits.slow_ms),format!("addon_save_values={}",u8::from(limits.save_values))];
    let mut disabled: Vec<_> = manager.disabled.iter().collect();
    disabled.sort();
    lines.extend(disabled.into_iter().map(|id| format!("disabled={id}")));
    let path = manager.data_dir.join("settings.ini");
    let _ = fs::write(path, lines.join("\n"));
}

fn activate_addon(addon: &mut Addon, init_reason: u32) {
    addon.pages.clear();
    addon.tick = None;
    release_jobs(addon.jobs.len());
    addon.jobs.clear();
    addon.subscriptions.clear();
    addon.restore.clear();
    addon.data = std::array::from_fn(|_| Vec::new());
    addon.next_handle = 1;
    addon.next_subscription = 1;
    addon.next_location = 1;
    addon.last_tick = Instant::now();
    addon.state = State::Active;
    addon.last_error.clear();
    addon.faults.clear();
    addon.api = api((addon as *mut Addon).cast());
    addon.api.init_reason = init_reason;
    let f = addon.init;
    let api = addon.api;
    let result = guarded(addon, "init", || unsafe { f(&api) });
    if result != Some(OK) {
        addon.state = State::Failed;
        release_jobs(addon.jobs.len());
        addon.jobs.clear();
        addon.last_error = result.map_or_else(
            || tr("init panicked").into(),
            |code| fmt("addon init returned", &[&code]),
        );
    }
}

fn deactivate_addon(addon: &mut Addon) {
    if addon.state != State::Active {
        return;
    }
    if let Some(shutdown) = addon.shutdown {
        guarded(addon, "shutdown", || unsafe { shutdown() });
    }
    addon.state = State::Disabled;
    addon.pages.clear();
    addon.tick = None;
    release_jobs(addon.jobs.len());
    addon.jobs.clear();
    addon.subscriptions.clear();
    addon.restore.clear();
    addon.data = std::array::from_fn(|_| Vec::new());
}

pub(crate) fn settings() -> (bool, Vec<SettingView>) {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_ref() else {
        return (true, Vec::new());
    };
    (
        manager.enabled,
        manager
            .addons
            .iter()
            .enumerate()
            .map(|(index, addon)| SettingView {
                index,
                name: addon.name.clone(),
                status: if !manager.enabled || addon.state == State::Disabled {
                    "off".into()
                } else if addon.state == State::Failed {
                    addon.last_error.clone()
                } else {
                    "active".into()
                },
                enabled: manager.enabled && addon.state == State::Active,
            })
            .collect(),
    )
}

fn limit_step(i: usize) -> i64 { match i { 1|4=>8, 5=>50, 6|7=>100, 9=>5, _=>1 } }
fn limit_key(i: usize) -> &'static str { LIMIT_NAMES.get(i).copied().unwrap_or("Addon limit") }
pub(crate) fn limits() -> Vec<LimitView> {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_ref() else { return Vec::new() };
    (0..LIMIT_NAMES.len()).map(|i| {
        let value = manager.limits.get(i);
        let shown = if i == 11 { tr(if value != 0 { "On" } else { "Off" }).to_string() }
            else if i == 5 { fmt("{} ms", &[&value.to_string()]) }
            else if i == 9 { fmt("{} s", &[&value.to_string()]) }
            else { value.to_string() };
        LimitView { index:i, label:tr(limit_key(i)).into(), value:shown }
    }).collect()
}
pub(crate) fn adjust_limit(index: usize, direction: i32) {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_mut() else { return };
    if index >= LIMIT_NAMES.len() { return; }
    let mut value = manager.limits.get(index);
    value = if index == 11 { 1 - value } else { value.saturating_add(limit_step(index) * i64::from(direction.signum())) };
    manager.limits.set(index, value);
    for addon in &mut manager.addons {
        addon.limits = manager.limits;
        if index == 6 { load_data_files(addon); }
    }
    persist_settings(manager);
}

pub(crate) fn set_enabled(enabled: bool) {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_mut() else { return };
    if manager.enabled == enabled {
        return;
    }
    manager.enabled = enabled;
    if enabled {
        for addon in &mut manager.addons {
            if !manager.disabled.contains(&addon.id) && addon.state != State::Active {
                activate_addon(addon, 3);
            }
        }
    } else {
        for addon in &mut manager.addons {
            deactivate_addon(addon);
        }
    }
    persist_settings(manager);
}

pub(crate) fn set_addon_enabled(index: usize, enabled: bool) {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_mut() else { return };
    let Some(addon) = manager.addons.get_mut(index) else {
        return;
    };
    if enabled {
        manager.disabled.remove(&addon.id);
        if manager.enabled && addon.state != State::Active {
            activate_addon(addon, 3);
        }
    } else {
        manager.disabled.insert(addon.id.clone());
        deactivate_addon(addon);
    }
    persist_settings(manager);
}

pub(crate) fn rescan() {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_mut() else { return };
    for root in manager.roots.clone() {
        scan_root(manager, &root);
    }
    persist_settings(manager);
}

fn load_data_files(addon: &mut Addon) {
    const FILES: [&str; 4] = ["vehicles.txt", "peds.txt", "scenarios.txt", "locations.txt"];
    addon.data_files = std::array::from_fn(|_| Vec::new());
    for (kind, file) in FILES.iter().enumerate() {
        let path = addon.data_dir.join(file);
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if !metadata.is_file() || metadata.len() > MAX_ADDON_DATA_FILE_BYTES {
            crate::log!(
                "addon {}: ignoring oversized or non-file catalog {}",
                addon.id,
                path.display()
            );
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        addon.data_files[kind] = text
            .lines()
            .filter(|line| line.len() <= 512)
            .take(addon.limits.data)
            .map(str::to_owned)
            .collect();
    }
}

/// Kerosene's normalized addon rows, including cached text catalogs and API registrations.
pub(crate) fn data_lines(kind: i32) -> Vec<String> {
    if !(0..=3).contains(&kind) {
        return Vec::new();
    }
    let manager = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = manager.as_ref() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for addon in manager
        .addons
        .iter()
        .filter(|addon| addon.state == State::Active)
    {
        let rows = addon.data_files[kind as usize]
            .iter()
            .chain(addon.data[kind as usize].iter());
        let mut count = 0;
        for raw in rows {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            count += 1;
            if count > addon.limits.data {
                break;
            }
            if kind == 2 {
                out.push(line.to_owned());
                continue;
            }
            let fields: Vec<_> = line.split('|').collect();
            if kind == 3 {
                if fields.len() < 9 || fields[0].trim().is_empty() {
                    continue;
                }
                let mut fields: Vec<String> = fields.into_iter().map(str::to_owned).collect();
                fields[0] = format!("{}:{}", addon.id, fields[0].trim());
                fields[6] = format!(
                    "{}: {}",
                    addon.name,
                    if fields[6].trim().is_empty() {
                        "Other"
                    } else {
                        fields[6].trim()
                    }
                );
                out.push(fields.join("|"));
                continue;
            }
            let (category, name) = if fields.len() > 1 {
                (fields[0].trim(), fields[1].trim())
            } else {
                ("Other", fields[0].trim())
            };
            if name.is_empty() {
                continue;
            }
            let key = fields.get(2).map(|s| s.trim()).filter(|s| !s.is_empty());
            let category = if category.is_empty() {
                "Other"
            } else {
                category
            };
            out.push(format!(
                "{}: {}|{}{}",
                addon.name,
                category,
                name,
                key.map_or(String::new(), |key| format!("|{key}"))
            ));
        }
    }
    out
}

fn api(ctx: *mut Addon) -> Api {
    Api {
        size: std::mem::size_of::<Api>() as u32,
        abi_major: ABI_MAJOR,
        abi_minor: ABI_MINOR,
        init_reason: 0,
        kerosene_major: 0,
        kerosene_minor: 11,
        kerosene_patch: 0,
        game_build: 0,
        kerosene_version: c"0.11.0-alpha".as_ptr(),
        context: ctx.cast(),
        register_tick,
        unregister_addon,
        post_job,
        menu_create,
        menu_set_visible,
        add_action,
        add_toggle,
        add_int,
        add_float,
        add_list,
        add_link,
        add_info,
        item_set_label,
        item_set_badge,
        item_set_toggle,
        item_set_int,
        item_set_float,
        item_set_list,
        item_remove,
        notify,
        log: log_message,
        subscribe,
        unsubscribe,
        menu_clear,
        item_set_visible,
        item_set_description,
        get_data_dir,
        get_state,
        add_data,
        add_location,
        add_header,
        add_text_input,
        item_set_text,
        item_set_saved,
    }
}

unsafe fn addon(ctx: *mut c_void) -> Option<&'static mut Addon> {
    let addon = unsafe { (ctx as *mut Addon).as_mut() }?;
    (addon.state == State::Active).then_some(addon)
}
fn page(a: &mut Addon, handle: u32) -> Option<&mut Page> {
    a.pages.iter_mut().find(|p| p.handle == handle)
}
fn item_mut(a: &mut Addon, handle: u32) -> Option<&mut Item> {
    a.pages
        .iter_mut()
        .flat_map(|p| p.items.iter_mut())
        .find(|i| i.handle == handle)
}
fn new_item(a: &mut Addon, menu: u32, item: Item) -> u32 {
    let h = a.next_handle;
    a.next_handle = a.next_handle.wrapping_add(1).max(1);
    let Some(p) = a.pages.iter().find(|p| p.handle == menu) else { return 0 };
    let limit = if p.items.len() >= a.limits.items { Some("items") }
        else if p.slots_added >= 4096 { Some("page_slots") } else { None };
    if let Some(limit) = limit {
        if a.limit_messages.insert(limit) { crate::log!("addon {}: item limit reached ({limit})", a.id); }
        return 0;
    }
    let p = page(a, menu).expect("page checked above");
    p.items.push(Item { handle: h, ..item });
    p.slots_added += 1;
    h
}
// Every foreign entry point, including read-only labels, uses the same fault policy.
fn guarded<R>(a: *mut Addon, what: &str, f: impl FnMut() -> R) -> Option<R> {
    if !a.is_null() && unsafe { (*a).state } != State::Active && what != "shutdown" {
        return None;
    }
    let begin = Instant::now();
    let result = crate::foreign::guarded(f);
    if let Some(a) = unsafe { a.as_mut() } {
        if result.is_none() {
            a.faults.retain(|t| t.elapsed() < Duration::from_secs(a.limits.fault_window));
            a.faults.push(Instant::now());
            a.last_error = format!("{what}: {}", tr("addon callback faulted"));
            crate::log!(
                "addon {}: {}, {} faults in {} seconds",
                a.id,
                a.last_error,
                a.faults.len(),
                a.limits.fault_window
            );
            if a.faults.len() >= a.limits.fault_count {
                a.state = State::Failed;
                a.tick = None;
                release_jobs(a.jobs.len());
                a.jobs.clear();
                a.restore.clear();
                a.subscriptions.clear();
                a.data = std::array::from_fn(|_| Vec::new());
            }
        } else if a.limits.slow_ms > 0 && begin.elapsed() >= Duration::from_millis(a.limits.slow_ms)
            && a.last_slow
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(10))
        {
            a.last_slow = Some(Instant::now());
            crate::log!(
                "addon {}: {what} took {} ms",
                a.id,
                begin.elapsed().as_millis()
            );
        }
    }
    result
}
fn owner(index: usize) -> *mut Addon {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    lock.as_ref()
        .and_then(|m| m.addons.get(index))
        .map_or(std::ptr::null_mut(), |a| {
            (&**a) as *const Addon as *mut Addon
        })
}
fn text_value(a: *mut Addon, f: Option<TextFn>, user: *mut c_void) -> String {
    let Some(f) = f else {
        return String::new();
    };
    let mut out = [0i8; MAX_TEXT + 1];
    guarded(a, "info", || unsafe {
        f(user, out.as_mut_ptr(), out.len() as u32)
    });
    cbytes(&out)
}

unsafe extern "C" fn register_tick(ctx: *mut c_void, f: Option<TickFn>, user: *mut c_void) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            a.tick = f.map(|f| (f, user));
            OK
        })
    }
}
unsafe extern "C" fn unregister_addon(ctx: *mut c_void) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            a.tick = None;
            OK
        })
    }
}
unsafe extern "C" fn post_job(
    ctx: *mut c_void,
    _label: *const c_char,
    f: Option<JobFn>,
    user: *mut c_void,
) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            let Some(f) = f else { return BAD_ARG };
            let reserved = PENDING_JOBS.fetch_update(Ordering::AcqRel, Ordering::Acquire,
                |n| (n < MAX_GLOBAL_JOBS).then_some(n + 1)).is_ok();
            if a.jobs.len() >= a.limits.jobs || !reserved {
                if reserved { release_jobs(1); }
                QUEUE_FULL
            } else {
                a.jobs.push(Job { callback: f, user });
                OK
            }
        })
    }
}
unsafe extern "C" fn menu_create(ctx: *mut c_void, title: *const c_char) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            if a.pages.len() >= a.limits.pages {
                return 0;
            };
            let h = a.next_handle;
            a.next_handle = a.next_handle.wrapping_add(1).max(1);
            a.pages.push(Page {
                handle: h,
                title: clip(title, MAX_LABEL),
                visible: true,
                items: Vec::new(),
                slots_added: 0,
            });
            h
        })
    }
}
unsafe extern "C" fn menu_set_visible(ctx: *mut c_void, menu: u32, visible: i32) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            page(a, menu).map_or(BAD_ARG, |p| {
                p.visible = visible != 0;
                OK
            })
        })
    }
}
unsafe extern "C" fn add_action(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    f: Option<ActionFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Action,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: String::new(),
                    visible: true,
                    badge: 0,
                    value: Value::None,
                    action: f.map_or(Callback::None, Callback::Action),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_toggle(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    initial: i32,
    f: Option<ToggleFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Toggle,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: if initial != 0 { "on" } else { "off" }.into(),
                    visible: true,
                    badge: 0,
                    value: Value::Toggle(initial),
                    action: f.map_or(Callback::None, Callback::Toggle),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_int(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    initial: i32,
    min: i32,
    max: i32,
    step: i32,
    _fmt: *const c_char,
    f: Option<IntFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            if min > max || step <= 0 { return 0; }
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Int,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: initial.to_string(),
                    visible: true,
                    badge: 0,
                    value: Value::Int(initial.clamp(min, max), min, max, step.max(1)),
                    action: f.map_or(Callback::None, Callback::Int),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_float(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    initial: f32,
    min: f32,
    max: f32,
    step: f32,
    _fmt: *const c_char,
    f: Option<FloatFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            if !initial.is_finite() || !min.is_finite() || !max.is_finite() || !step.is_finite()
                || min > max || step <= 0.0 { return 0; }
            let initial = initial.clamp(min, max);
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Float,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: format!("{initial:.2}"),
                    visible: true,
                    badge: 0,
                    value: Value::Float(initial, min, max, step.max(f32::EPSILON)),
                    action: f.map_or(Callback::None, Callback::Float),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_list(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    opts: *const *const c_char,
    count: u32,
    initial: i32,
    f: Option<IntFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            if count == 0 || count > MAX_OPTIONS as u32 || opts.is_null() {
                return 0;
            }
            let options = if count == 0 {
                Vec::new()
            } else {
                (0..count)
                    .map(|i| clip(*opts.add(i as usize), MAX_OPTION))
                    .collect()
            };
            let value = if options.is_empty() {
                0
            } else {
                initial.clamp(0, options.len() as i32 - 1)
            };
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::List,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: options.get(value as usize).cloned().unwrap_or_default(),
                    visible: true,
                    badge: 0,
                    value: Value::List(options, value),
                    action: f.map_or(Callback::None, Callback::Int),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_link(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    target: u32,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Link,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: String::new(),
                    visible: true,
                    badge: 0,
                    value: Value::None,
                    action: Callback::None,
                    callback: std::ptr::null_mut(),
                    target,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_info(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    f: Option<TextFn>,
    user: *mut c_void,
) -> u32 {
    if ctx.is_null() {
        return 0;
    }
    let ptr = ctx as *mut Addon;
    unsafe {
        new_item(
            &mut *ptr,
            menu,
            Item {
                handle: 0,
                kind: ItemKind::Info,
                label: clip(label, MAX_LABEL),
                description: clip(desc, MAX_DESCRIPTION),
                right: String::new(),
                visible: true,
                badge: 0,
                value: Value::None,
                action: Callback::None,
                callback: user,
                target: 0,
                text: f,
                saved: false,
                prompt: String::new(),
            },
        )
    }
}
unsafe extern "C" fn item_set_label(ctx: *mut c_void, item: u32, label: *const c_char) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                i.label = clip(label, MAX_LABEL);
                OK
            })
    }
}
unsafe extern "C" fn item_set_badge(ctx: *mut c_void, item: u32, badge: i32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                i.badge = badge;
                OK
            })
    }
}
unsafe extern "C" fn item_set_toggle(ctx: *mut c_void, item: u32, value: i32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                if !matches!(i.value, Value::Toggle(_)) { return BAD_ARG; }
                let value = i32::from(value != 0);
                i.value = Value::Toggle(value);
                i.right = if value != 0 { "on" } else { "off" }.into();
                OK
            })
    }
}
unsafe extern "C" fn item_set_int(ctx: *mut c_void, item: u32, value: i32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                if let Value::Int(_, lo, hi, step) = i.value {
                    let value = value.clamp(lo, hi);
                    i.value = Value::Int(value, lo, hi, step);
                    i.right = value.to_string();
                    OK
                } else {
                    BAD_ARG
                }
            })
    }
}
unsafe extern "C" fn item_set_float(ctx: *mut c_void, item: u32, value: f32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                if !value.is_finite() { return BAD_ARG; }
                if let Value::Float(_, lo, hi, step) = i.value {
                    let v = value.clamp(lo, hi);
                    i.value = Value::Float(v, lo, hi, step);
                    i.right = format!("{v:.2}");
                    OK
                } else {
                    BAD_ARG
                }
            })
    }
}
unsafe extern "C" fn item_set_list(ctx: *mut c_void, item: u32, value: i32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                if let Value::List(options, _) = &i.value {
                    let v = value.clamp(0, options.len().saturating_sub(1) as i32);
                    let options = options.clone();
                    i.value = Value::List(options.clone(), v);
                    i.right = options.get(v as usize).cloned().unwrap_or_default();
                    OK
                } else {
                    BAD_ARG
                }
            })
    }
}
unsafe extern "C" fn item_remove(ctx: *mut c_void, item: u32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                i.visible = false;
                OK
            })
    }
}
unsafe extern "C" fn notify(ctx: *mut c_void, text: *const c_char) {
    unsafe {
        if let Some(a) = addon(ctx) {
            if a.notify_at.is_none_or(|last| last.elapsed() >= Duration::from_millis(a.limits.notify_ms)) {
                a.notify_at = Some(Instant::now());
                crate::menu::notify(format!("{}: {}", a.name, cstr(text)));
            }
        }
    }
}
unsafe extern "C" fn log_message(ctx: *mut c_void, level: i32, text: *const c_char) {
    unsafe {
        if let Some(a) = addon(ctx) {
            if a.log_window.elapsed() >= Duration::from_secs(10) {
                if a.log_dropped > 0 { crate::log!("addon {}: suppressed {} log lines", a.id, a.log_dropped); }
                a.log_window = Instant::now();
                a.log_count = 0;
                a.log_dropped = 0;
            }
            if a.log_count >= a.limits.log_lines { a.log_dropped += 1; return; }
            a.log_count += 1;
            let message = cstr(text);
            match level { 0 => crate::log!("addon {}: {}", a.id, message),
                1 => crate::log!("addon {} warning: {}", a.id, message),
                _ => crate::log!("addon {} error: {}", a.id, message) }
        }
    }
}
unsafe extern "C" fn subscribe(
    ctx: *mut c_void,
    kind: u32,
    f: Option<EventFn>,
    user: *mut c_void,
) -> i32 {
    unsafe {
        let Some(a) = addon(ctx) else { return BAD_ARG };
        let Some(callback) = f else { return BAD_ARG };
        if !(1..=8).contains(&kind) {
            return BAD_ARG;
        }
        if a.subscriptions.len() >= a.limits.subscriptions {
            return LIMIT;
        }
        let handle = a.next_subscription.max(1);
        a.next_subscription = handle.wrapping_add(1).max(1);
        a.subscriptions.push(Subscription {
            handle,
            kind,
            callback,
            user,
        });
        handle
    }
}
unsafe extern "C" fn unsubscribe(ctx: *mut c_void, handle: i32) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            let Some(pos) = a.subscriptions.iter().position(|s| s.handle == handle) else {
                return BAD_ARG;
            };
            a.subscriptions.remove(pos);
            OK
        })
    }
}

pub(crate) fn emit(kind: u32, data: *const c_void, data_size: u32) {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(manager) = lock.as_ref() else { return };
    if !manager.addons.iter().any(|a| a.state == State::Active && a.subscriptions.iter().any(|s| s.kind == kind)) { return; }
    if data_size as usize > MAX_EVENT_PAYLOAD || (data_size > 0 && data.is_null()) { return; }
    let cap = manager.limits.events;
    let bytes = if data_size == 0 { Vec::new() }
        else { unsafe { std::slice::from_raw_parts(data.cast::<u8>(), data_size as usize) }.to_vec() };
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let mut queue = PENDING_EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    if queue.len() < cap { queue.push_back(OwnedEvent { kind, time, data: bytes }); }
}
fn dispatch_event(owned: &OwnedEvent) {
    let callbacks = {
        let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(m) = lock.as_ref() else { return };
        m.addons.iter().filter(|a| a.state == State::Active).flat_map(|a| a.subscriptions.iter()
            .filter(move |s| s.kind == owned.kind)
            .map(move |s| ((&**a) as *const Addon as *mut Addon, s.callback, s.user))).collect::<Vec<_>>()
    };
    let event = Event { size:std::mem::size_of::<Event>() as u32, kind:owned.kind, time:owned.time,
        data:if owned.data.is_empty(){std::ptr::null()}else{owned.data.as_ptr().cast()}, data_size:owned.data.len().min(u32::MAX as usize) as u32 };
    for (ptr, callback, user) in callbacks { guarded(ptr, "event", || unsafe { callback(user, &event) }); }
}
unsafe extern "C" fn menu_clear(ctx: *mut c_void, menu: u32) -> i32 {
    unsafe {
        addon(ctx).and_then(|a| page(a, menu)).map_or(BAD_ARG, |p| {
            p.items.clear();
            OK
        })
    }
}
unsafe extern "C" fn item_set_visible(ctx: *mut c_void, item: u32, visible: i32) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                i.visible = visible != 0;
                OK
            })
    }
}
unsafe extern "C" fn item_set_description(ctx: *mut c_void, item: u32, desc: *const c_char) -> i32 {
    unsafe {
        addon(ctx)
            .and_then(|a| item_mut(a, item))
            .map_or(BAD_ARG, |i| {
                i.description = clip(desc, MAX_DESCRIPTION);
                OK
            })
    }
}
unsafe extern "C" fn get_data_dir(ctx: *mut c_void, out: *mut c_char, cap: u32) -> i32 {
    unsafe {
        addon(ctx).map_or(BAD_ARG, |a| {
            write_c(out, cap, &format!("{}\\", a.data_dir.display()))
        })
    }
}
unsafe extern "C" fn get_state(_ctx: *mut c_void) -> u32 {
    state_flags(crate::menu::is_open(), clean_mode())
}
unsafe extern "C" fn add_data(
    ctx: *mut c_void,
    kind: i32,
    category: *const c_char,
    name: *const c_char,
    key: u64,
) -> i32 {
    let Some(addon) = (unsafe { addon(ctx) }) else {
        return NOT_ACTIVE;
    };
    if !(0..=2).contains(&kind) {
        return BAD_ARG;
    }
    let name = match unsafe { catalog_text(name, 64, true) } {
        Ok(name) => name,
        Err(()) => return BAD_ARG,
    };
    let category = match unsafe { catalog_text(category, 48, false) } {
        Ok(category) => category,
        Err(()) => return BAD_ARG,
    };
    let rows = &mut addon.data[kind as usize];
    if rows.len() >= addon.limits.data {
        return LIMIT;
    }
    let line = catalog_row(kind, &category, &name, key);
    rows.push(line);
    OK
}
unsafe extern "C" fn add_location(
    ctx: *mut c_void,
    name: *const c_char,
    x: f32,
    y: f32,
    z: f32,
    region: *const c_char,
    district: *const c_char,
    category: *const c_char,
) -> i32 {
    let Some(addon) = (unsafe { addon(ctx) }) else {
        return NOT_ACTIVE;
    };
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return BAD_ARG;
    }
    let name = match unsafe { catalog_text(name, 64, true) } {
        Ok(name) => name,
        Err(()) => return BAD_ARG,
    };
    let region = match unsafe { catalog_text(region, 48, false) } {
        Ok(value) => value,
        Err(()) => return BAD_ARG,
    };
    let district = match unsafe { catalog_text(district, 48, false) } {
        Ok(value) => value,
        Err(()) => return BAD_ARG,
    };
    let category = match unsafe { catalog_text(category, 48, false) } {
        Ok(value) => value,
        Err(()) => return BAD_ARG,
    };
    let rows = &mut addon.data[3];
    if rows.len() >= addon.limits.data {
        return LIMIT;
    }
    let id = addon.next_location;
    addon.next_location = addon.next_location.wrapping_add(1).max(1);
    rows.push(location_row(
        id, x, y, z, &region, &district, &category, &name,
    ));
    OK
}
unsafe extern "C" fn add_header(ctx: *mut c_void, menu: u32, label: *const c_char) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Header,
                    label: clip(label, MAX_LABEL),
                    description: String::new(),
                    right: String::new(),
                    visible: true,
                    badge: 0,
                    value: Value::None,
                    action: Callback::None,
                    callback: std::ptr::null_mut(),
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: String::new(),
                },
            )
        })
    }
}
unsafe extern "C" fn add_text_input(
    ctx: *mut c_void,
    menu: u32,
    label: *const c_char,
    desc: *const c_char,
    prompt: *const c_char,
    initial: *const c_char,
    f: Option<StringFn>,
    user: *mut c_void,
) -> u32 {
    unsafe {
        addon(ctx).map_or(0, |a| {
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Text,
                    label: clip(label, MAX_LABEL),
                    description: clip(desc, MAX_DESCRIPTION),
                    right: cstr(initial),
                    visible: true,
                    badge: 0,
                    value: Value::Text(cstr(initial)),
                    action: f.map_or(Callback::None, Callback::Text),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: clip(prompt, MAX_LABEL),
                },
            )
        })
    }
}
fn persist_saved(a: &Addon, page_index: usize, item_index: usize) {
    if !a.limits.save_values { return; }
    let (Some(p), Some(i)) = (
        a.pages.get(page_index),
        a.pages
            .get(page_index)
            .and_then(|p| p.items.get(item_index)),
    ) else {
        return;
    };
    if !i.saved {
        return;
    }
    let value = match &i.value {
        Value::Toggle(v) | Value::Int(v, _, _, _) | Value::List(_, v) => v.to_string(),
        Value::Float(v, _, _, _) => v.to_string(),
        Value::Text(v) => v.clone(),
        Value::None => return,
    }
    .replace(['\r', '\n'], " ");
    let key = format!(
        "{}/{}",
        p.title.replace(['\r', '\n'], " "),
        i.label.replace(['\r', '\n'], " ")
    );
    let path = a.data_dir.join("values.ini");
    let mut lines = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|line| line.split_once('=').is_none_or(|(k, _)| k.trim() != key))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    lines.push(format!("{key}={value}"));
    let _ = fs::write(path, lines.join("\n"));
}

fn restore_saved(i: &mut Item, saved: &str) -> Option<Invocation> {
    let callback = i.callback;
    match &i.value {
        Value::Toggle(_) => {
            let v = saved.parse::<i32>().ok()?;
            let v = i32::from(v != 0);
            i.value = Value::Toggle(v);
            i.right = if v != 0 { "on" } else { "off" }.into();
            if let Callback::Toggle(f) = i.action {
                Some(Invocation::Toggle(f, callback, v))
            } else {
                None
            }
        }
        Value::Int(_, lo, hi, step) => {
            let (lo, hi, step) = (*lo, *hi, *step);
            let v = saved.parse::<i32>().ok()?.clamp(lo, hi);
            i.value = Value::Int(v, lo, hi, step);
            i.right = v.to_string();
            if let Callback::Int(f) = i.action {
                Some(Invocation::Int(f, callback, v))
            } else {
                None
            }
        }
        Value::Float(_, lo, hi, step) => {
            let (lo, hi, step) = (*lo, *hi, *step);
            let v = saved.parse::<f32>().ok()?.clamp(lo, hi);
            i.value = Value::Float(v, lo, hi, step);
            i.right = format!("{v:.2}");
            if let Callback::Float(f) = i.action {
                Some(Invocation::Float(f, callback, v))
            } else {
                None
            }
        }
        Value::List(options, _) => {
            let v = saved.parse::<i32>().ok()?;
            let options = options.clone();
            if options.is_empty() {
                return None;
            }
            let v = v.clamp(0, options.len() as i32 - 1);
            i.value = Value::List(options.clone(), v);
            i.right = options[v as usize].clone();
            if let Callback::Int(f) = i.action {
                Some(Invocation::Int(f, callback, v))
            } else {
                None
            }
        }
        Value::Text(_) => {
            let value = saved.to_owned();
            i.value = Value::Text(value.clone());
            i.right = value.clone();
            if let Callback::Text(f) = i.action {
                Some(Invocation::Text(f, callback, value))
            } else {
                None
            }
        }
        Value::None => None,
    }
}

unsafe extern "C" fn item_set_text(ctx: *mut c_void, item: u32, text: *const c_char) -> i32 {
    unsafe {
        let Some(a) = addon(ctx) else { return BAD_ARG };
        let Some((page_index, item_index)) = a.pages.iter().enumerate().find_map(|(pi, p)| {
            p.items
                .iter()
                .position(|i| i.handle == item)
                .map(|ii| (pi, ii))
        }) else {
            return BAD_ARG;
        };
        let Some(i) = a
            .pages
            .get_mut(page_index)
            .and_then(|p| p.items.get_mut(item_index))
        else {
            return BAD_ARG;
        };
        if !matches!(i.value, Value::Text(_)) {
            return BAD_ARG;
        }
        let value = clip(text, MAX_TEXT);
        i.value = Value::Text(value.clone());
        i.right = value;
        persist_saved(a, page_index, item_index);
        OK
    }
}
pub(crate) fn set_text(
    addon_index: usize,
    page_index: usize,
    item_index: usize,
    value: &str,
) -> String {
    let (invocation, addon_name, label) = {
        let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(a) = lock.as_mut().and_then(|m| m.addons.get_mut(addon_index)) else {
            return tr("addon unavailable").into();
        };
        let (invocation, label) = {
            let Some(i) = a
                .pages
                .get_mut(page_index)
                .and_then(|p| p.items.get_mut(item_index))
            else {
                return tr("addon item unavailable").into();
            };
            let value = value.chars().take(MAX_TEXT).collect::<String>();
            i.value = Value::Text(value.clone());
            i.right = value.clone();
            let invocation = if let Callback::Text(f) = i.action {
                Some(Invocation::Text(f, i.callback, value))
            } else {
                None
            };
            (invocation, i.label.clone())
        };
        persist_saved(a, page_index, item_index);
        (invocation, a.name.clone(), label)
    };
    if invocation
        .as_ref()
        .is_some_and(|i| !i.call(owner(addon_index)))
    {
        return format!("{addon_name}: {}", tr("addon callback faulted"));
    }
    format!("{addon_name}: {label}")
}
unsafe extern "C" fn item_set_saved(ctx: *mut c_void, item: u32, saved: i32) -> i32 {
    unsafe {
        let Some(a) = addon(ctx) else { return BAD_ARG };
        let Some((page_index, item_index)) = a.pages.iter().enumerate().find_map(|(pi, p)| {
            p.items
                .iter()
                .position(|i| i.handle == item)
                .map(|ii| (pi, ii))
        }) else {
            return BAD_ARG;
        };
        if saved == 0 {
            let Some(i) = a
                .pages
                .get_mut(page_index)
                .and_then(|p| p.items.get_mut(item_index))
            else {
                return BAD_ARG;
            };
            i.saved = false;
            return OK;
        }
        let title = a.pages[page_index].title.clone();
        let label = a.pages[page_index].items[item_index].label.clone();
        let key = format!("{title}/{label}");
        let stored = a.limits.save_values.then(|| fs::read_to_string(a.data_dir.join("values.ini"))
            .ok()
            .and_then(|text| {
                text.lines()
                    .filter_map(|line| line.split_once('='))
                    .find(|(k, _)| k.trim() == key)
                    .map(|(_, v)| v.trim().to_owned())
            })).flatten();
        let invocation = {
            let Some(i) = a
                .pages
                .get_mut(page_index)
                .and_then(|p| p.items.get_mut(item_index))
            else {
                return BAD_ARG;
            };
            i.saved = saved != 0;
            stored.as_deref().and_then(|value| restore_saved(i, value))
        };
        if let Some(invocation) = invocation {
            a.restore.push(invocation);
        } else {
            persist_saved(a, page_index, item_index);
        }
        OK
    }
}

pub(crate) fn tick() {
    let events = {
        let mut queue = PENDING_EVENTS.lock().unwrap_or_else(|e| e.into_inner());
        queue.drain(..).collect::<Vec<_>>()
    };
    for event in &events { dispatch_event(event); }
    {
        let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = lock.as_mut() {
            let mut dirty = false;
            for a in &m.addons {
                if a.state == State::Failed && a.faults.len() >= a.limits.fault_count {
                    dirty |= m.disabled.insert(a.id.clone());
                }
            }
            if dirty {
                persist_settings(m);
            }
        }
    }
    let addons = {
        let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(m) = lock.as_ref() else { return };
        m.addons
            .iter()
            .filter(|a| matches!(a.state, State::Active))
            .map(|a| (&**a) as *const Addon as *mut Addon)
            .collect::<Vec<_>>()
    };
    let (mut jobs_left, mut restores_left) = (MAX_ADDON_JOBS_PER_TICK, MAX_ADDON_RESTORES_PER_TICK);
    for ptr in addons {
        let (tick, jobs, restore) = unsafe {
            let a = &mut *ptr;
            let tick = a.tick.map(|(f, user)| {
                let dt = a.last_tick.elapsed().as_secs_f64();
                a.last_tick = Instant::now();
                (f, user, dt)
            });
            let jobs_count = a.jobs.len().min(jobs_left);
            let jobs = a.jobs.drain(..jobs_count).collect::<Vec<_>>();
            release_jobs(jobs_count);
            jobs_left -= jobs_count;
            let restore_count = a.restore.len().min(restores_left);
            let restore = a.restore.drain(..restore_count).collect::<Vec<_>>();
            restores_left -= restore_count;
            (tick, jobs, restore)
        };
        for invocation in restore {
            invocation.call(ptr);
        }
        if let Some((f, user, dt)) = tick {
            guarded(ptr, "tick", || unsafe { f(user, dt) });
        }
        for job in jobs {
            guarded(ptr, "job", || unsafe { (job.callback)(job.user) });
        }
    }
}

pub(crate) fn shutdown() {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut m) = lock.take() else { return };
    for a in m.addons.drain(..) {
        release_jobs(a.jobs.len());
        if let Some(f) = a.shutdown {
            guarded((&*a) as *const Addon as *mut Addon, "shutdown", || unsafe {
                f()
            });
        }
        unsafe { FreeLibrary(a.module) };
    }
}

pub(crate) fn root_pages() -> Vec<PageView> {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = lock.as_ref() else {
        return Vec::new();
    };
    m.addons
        .iter()
        .enumerate()
        .flat_map(|(a, x)| {
            x.pages
                .iter()
                .enumerate()
                .filter(|(_, p)| x.state.is_active() && p.visible)
                .map(move |(p, page)| PageView {
                    addon: a,
                    page: p,
                    label: format!("{}: {}", x.name, page.title),
                })
        })
        .collect()
}
pub(crate) fn page_items(addon: usize, page: usize) -> Vec<ItemView> {
    let infos = {
        let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(a) = lock.as_ref().and_then(|m| m.addons.get(addon)) else {
            return Vec::new();
        };
        if !a.state.is_active() {
            return Vec::new();
        }
        let Some(p) = a.pages.get(page) else {
            return Vec::new();
        };
        p.items
            .iter()
            .filter(|i| i.visible && i.kind == ItemKind::Info)
            .map(|i| (i.handle, i.text, i.callback))
            .collect::<Vec<_>>()
    };
    let values = infos
        .into_iter()
        .map(|(handle, f, user)| (handle, text_value(owner(addon), f, user)))
        .collect::<Vec<_>>();
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(a) = lock.as_mut().and_then(|m| m.addons.get_mut(addon)) else {
        return Vec::new();
    };
    for (handle, value) in values {
        if let Some(i) = item_mut(a, handle) {
            i.right = value;
        }
    }
    let Some(p) = a.pages.get(page) else {
        return Vec::new();
    };
    p.items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.visible)
        .map(|(item, i)| {
            let target = if matches!(i.kind, ItemKind::Link) {
                a.pages
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.handle == i.target)
                    .map(|(page, p)| PageView {
                        addon,
                        page,
                        label: format!("{}: {}", a.name, p.title),
                    })
            } else {
                None
            };
            ItemView {
                addon,
                page,
                item,
                label: i.label.clone(),
                right: i.right.clone(),
                enabled: !matches!(i.kind, ItemKind::Info | ItemKind::Header),
                stepable: matches!(
                    &i.value,
                    Value::Int(..) | Value::Float(..) | Value::List(..)
                ),
                target,
                text_input: match &i.value {
                    Value::Text(value) => Some((i.prompt.clone(), value.clone())),
                    _ => None,
                },
            }
        })
        .collect()
}
pub(crate) fn activate(addon: usize, page: usize, item: usize, direction: i32) -> String {
    let (invocation, label, addon_name) = {
        let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(a) = lock.as_mut().and_then(|m| m.addons.get_mut(addon)) else {
            return tr("addon unavailable").into();
        };
        if !a.state.is_active() {
            return tr("addon unavailable").into();
        }
        let Some(i) = a.pages.get_mut(page).and_then(|p| p.items.get_mut(item)) else {
            return tr("addon item unavailable").into();
        };
        let (kind, callback, value, label, addon_name) = (
            i.kind,
            i.callback,
            i.value.clone(),
            i.label.clone(),
            a.name.clone(),
        );
        let mut invocation = None;
        match (kind, value) {
            (ItemKind::Action, Value::None) => {
                if let Callback::Action(f) = i.action {
                    invocation = Some(Invocation::Action(f, callback));
                }
            }
            (ItemKind::Toggle, Value::Toggle(v)) => {
                let n = i32::from(v == 0);
                i.value = Value::Toggle(n);
                i.right = if n != 0 { "on" } else { "off" }.into();
                if let Callback::Toggle(f) = i.action {
                    invocation = Some(Invocation::Toggle(f, callback, n));
                }
            }
            (ItemKind::Int, Value::Int(v, lo, hi, step)) => {
                let n = if direction < 0 {
                    if v.saturating_sub(step) < lo {
                        hi
                    } else {
                        v - step
                    }
                } else if v.saturating_add(step) > hi {
                    lo
                } else {
                    v + step
                };
                i.value = Value::Int(n, lo, hi, step);
                i.right = n.to_string();
                if let Callback::Int(f) = i.action {
                    invocation = Some(Invocation::Int(f, callback, n));
                }
            }
            (ItemKind::Float, Value::Float(v, lo, hi, step)) => {
                let n = if direction < 0 {
                    if v - step < lo { hi } else { v - step }
                } else if v + step > hi {
                    lo
                } else {
                    v + step
                };
                i.value = Value::Float(n, lo, hi, step);
                i.right = format!("{n:.2}");
                if let Callback::Float(f) = i.action {
                    invocation = Some(Invocation::Float(f, callback, n));
                }
            }
            (ItemKind::List, Value::List(opts, v)) => {
                let n = if opts.is_empty() {
                    0
                } else if direction < 0 {
                    (v + opts.len() as i32 - 1) % opts.len() as i32
                } else {
                    (v + 1) % opts.len() as i32
                };
                i.value = Value::List(opts.clone(), n);
                i.right = opts.get(n as usize).cloned().unwrap_or_default();
                if let Callback::Int(f) = i.action {
                    invocation = Some(Invocation::Int(f, callback, n));
                }
            }
            (ItemKind::Text, Value::Text(_)) => {
                return "".into();
            }
            _ => {}
        }
        persist_saved(a, page, item);
        (invocation, label, addon_name)
    };
    if invocation.as_ref().is_some_and(|i| !i.call(owner(addon))) {
        return format!("{addon_name}: {}", tr("addon callback faulted"));
    }
    format!("{addon_name}: {label}")
}

enum Invocation {
    Action(ActionFn, *mut c_void),
    Toggle(ToggleFn, *mut c_void, i32),
    Int(IntFn, *mut c_void, i32),
    Float(FloatFn, *mut c_void, f32),
    Text(StringFn, *mut c_void, String),
}
impl Invocation {
    fn call(&self, a: *mut Addon) -> bool {
        match self {
            Self::Action(f, u) => guarded(a, "action", || unsafe { f(*u) }).is_some(),
            Self::Toggle(f, u, v) => guarded(a, "toggle", || unsafe { f(*u, *v) }).is_some(),
            Self::Int(f, u, v) => guarded(a, "int", || unsafe { f(*u, *v) }).is_some(),
            Self::Float(f, u, v) => guarded(a, "float", || unsafe { f(*u, *v) }).is_some(),
            Self::Text(f, u, v) => {
                let Ok(text) = std::ffi::CString::new(v.as_bytes()) else {
                    return false;
                };
                guarded(a, "text", || unsafe { f(*u, text.as_ptr()) }).is_some()
            }
        }
    }
}

pub(crate) fn summary() -> String {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = lock.as_ref() else {
        return tr("no addon directory").into();
    };
    if m.addons.is_empty() {
        tr("No addons found").into()
    } else {
        m.addons
            .iter()
            .map(|a| {
                format!(
                    "{} {} ({})",
                    a.name,
                    a.version,
                    match a.state {
                        State::Active => tr("Active"),
                        State::Disabled => tr("off"),
                        State::Failed => tr("Failed"),
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static INIT_REASON: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    static SHUTDOWN_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    unsafe extern "C" fn test_tick(_: *mut c_void, _: f64) {}

    unsafe extern "C" fn test_init(api: *const Api) -> i32 {
        let api = unsafe { &*api };
        INIT_REASON.store(api.init_reason, Ordering::Relaxed);
        OK
    }

    unsafe extern "C" fn test_shutdown() {
        SHUTDOWN_CALLS.fetch_add(1, Ordering::Relaxed);
    }

    fn fixture_addon() -> Box<Addon> {
        let mut addon = Box::new(Addon {
            module: std::ptr::null_mut(),
            info: unsafe { std::mem::zeroed() },
            id: "io.test.fixture".into(),
            name: "Fixture".into(),
            version: "1.0".into(),
            init: test_init,
            shutdown: Some(test_shutdown),
            api: api(std::ptr::null_mut()),
            state: State::Active,
            last_error: String::new(),
            faults: Vec::new(),
            last_slow: None,
            pages: Vec::new(),
            tick: None,
            jobs: Vec::new(),
            next_handle: 1,
            data_dir: PathBuf::new(),
            last_tick: Instant::now(),
            subscriptions: Vec::new(),
            next_subscription: 1,
            restore: Vec::new(),
            data_files: std::array::from_fn(|_| Vec::new()),
            data: std::array::from_fn(|_| Vec::new()),
            next_location: 1,
            path: PathBuf::new(),
            limits: Limits::default(),
            limit_messages: HashSet::new(),
            notify_at: None,
            log_window: Instant::now(),
            log_count: 0,
            log_dropped: 0,
        });
        let context = (&mut *addon as *mut Addon).cast();
        addon.api = api(context);
        addon
    }

    #[test]
    fn kerosene_state_flags_keep_menu_and_clean_mode_bits_independent() {
        assert_eq!(state_flags(false, false), 0);
        assert_eq!(state_flags(true, false), STATE_MENU_OPEN);
        assert_eq!(state_flags(false, true), STATE_CLEAN_MODE);
        assert_eq!(state_flags(true, true), STATE_MENU_OPEN | STATE_CLEAN_MODE);
    }

    #[test]
    fn addon_ui_and_callbacks_require_active_state() {
        assert!(State::Active.is_active());
        assert!(!State::Disabled.is_active());
        assert!(!State::Failed.is_active());
    }

    #[test]
    fn addon_disable_clears_runtime_registrations_and_reenable_uses_restart_reason() {
        INIT_REASON.store(0, Ordering::Relaxed);
        SHUTDOWN_CALLS.store(0, Ordering::Relaxed);
        let mut addon = fixture_addon();
        addon.data[0].push("stale|vehicle|0x0000000000000001".into());
        addon.pages.push(Page {
            handle: 1,
            title: "Fixture".into(),
            visible: true,
            items: Vec::new(),
            slots_added: 0,
        });
        addon.tick = Some((test_tick, std::ptr::null_mut()));

        deactivate_addon(&mut addon);

        assert!(matches!(addon.state, State::Disabled));
        assert!(addon.pages.is_empty());
        assert!(addon.tick.is_none());
        assert!(addon.data.iter().all(Vec::is_empty));
        assert_eq!(SHUTDOWN_CALLS.load(Ordering::Relaxed), 1);
        let name = std::ffi::CString::new("vehicle_x").unwrap();
        unsafe {
            assert_eq!(
                (addon.api.add_data)(addon.api.context, 0, std::ptr::null(), name.as_ptr(), 1),
                NOT_ACTIVE
            );
        }

        activate_addon(&mut addon, 3);

        assert!(matches!(addon.state, State::Active));
        assert_eq!(INIT_REASON.load(Ordering::Relaxed), 3);
        assert!(addon.data.iter().all(Vec::is_empty));
        unsafe {
            assert_eq!(
                (addon.api.add_data)(addon.api.context, 0, std::ptr::null(), name.as_ptr(), 1),
                OK
            );
        }
        assert_eq!(addon.data[0].len(), 1);
    }

    #[test]
    fn clean_mode_event_payload_matches_kerosene_v1_layout() {
        assert_eq!(EVENT_CLEAN_MODE_CHANGED, 8);
        assert_eq!(std::mem::size_of::<CleanModeChangedV1>(), 4);
        assert_eq!(CleanModeChangedV1 { on: 0 }.on, 0);
        assert_eq!(CleanModeChangedV1 { on: 1 }.on, 1);
    }

    #[test]
    fn kerosene_catalog_rows_match_trainer_consumers() {
        for kind in [0, 1] {
            let line = catalog_row(kind, "Emergency", "police_sedan", 0);
            let fields: Vec<_> = line.split('|').collect();
            assert_eq!(fields.len(), 3);
            assert_eq!((fields[0], fields[1]), ("Emergency", "police_sedan"));
            assert_eq!(
                u64::from_str_radix(fields[2].trim_start_matches("0x"), 16).unwrap(),
                model_key("police_sedan")
            );
        }

        let scenario = catalog_row(2, "", "WORLD_HUMAN_STAND_MOBILE", 0);
        let (name, hash) = scenario.split_once('|').unwrap();
        assert_eq!(name, "WORLD_HUMAN_STAND_MOBILE");
        assert_eq!(
            u32::from_str_radix(hash.trim_start_matches("0x"), 16).unwrap(),
            joaat(name)
        );
    }

    #[test]
    fn kerosene_location_rows_parse_into_landmark_entries() {
        let row = location_row(
            7,
            12.345,
            -98.765,
            3.2,
            "Vice City",
            "Downtown",
            "Addon",
            "Test Pier",
        );
        let parsed = crate::locations::parse(&row);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "Test Pier");
        assert_eq!(parsed[0].region, "Vice City");
        assert_eq!(
            (parsed[0].x, parsed[0].y, parsed[0].z),
            (12.35, -98.76, 3.2)
        );
    }

    #[test]
    fn copied_kerosene_abi_registers_catalog_and_location_rows() {
        let addon = fixture_addon();
        // This is the by-value API table passed to kerosene_addon_init.
        let plugin_api = addon.api;
        let vehicle_category = std::ffi::CString::new("Emergency").unwrap();
        let vehicle_name = std::ffi::CString::new("police_sedan").unwrap();
        let ped_category = std::ffi::CString::new("Birds").unwrap();
        let ped_name = std::ffi::CString::new("a_c_seagull").unwrap();
        let scenario = std::ffi::CString::new("WORLD_HUMAN_STAND_MOBILE").unwrap();
        let location_name = std::ffi::CString::new("Test Pier").unwrap();
        let region = std::ffi::CString::new("Vice City").unwrap();
        let district = std::ffi::CString::new("Downtown").unwrap();
        let category = std::ffi::CString::new("Addon").unwrap();

        unsafe {
            assert_eq!(
                (plugin_api.add_data)(
                    plugin_api.context,
                    0,
                    vehicle_category.as_ptr(),
                    vehicle_name.as_ptr(),
                    0,
                ),
                OK
            );
            assert_eq!(
                (plugin_api.add_data)(
                    plugin_api.context,
                    1,
                    ped_category.as_ptr(),
                    ped_name.as_ptr(),
                    0,
                ),
                OK
            );
            assert_eq!(
                (plugin_api.add_data)(
                    plugin_api.context,
                    2,
                    std::ptr::null(),
                    scenario.as_ptr(),
                    0
                ),
                OK
            );
            assert_eq!(
                (plugin_api.add_location)(
                    plugin_api.context,
                    location_name.as_ptr(),
                    12.25,
                    -98.5,
                    3.0,
                    region.as_ptr(),
                    district.as_ptr(),
                    category.as_ptr(),
                ),
                OK
            );
        }

        assert_eq!(
            addon.data[0],
            [catalog_row(0, "Emergency", "police_sedan", 0)]
        );
        assert_eq!(addon.data[1], [catalog_row(1, "Birds", "a_c_seagull", 0)]);
        assert_eq!(
            addon.data[2],
            [catalog_row(2, "", "WORLD_HUMAN_STAND_MOBILE", 0)]
        );
        assert_eq!(addon.data[3].len(), 1);
        let parsed = crate::locations::parse(&addon.data[3][0]);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "Test Pier");
        assert_eq!(parsed[0].region, "Vice City");
        assert_eq!((parsed[0].x, parsed[0].y, parsed[0].z), (12.25, -98.5, 3.0));
    }

    #[test]
    fn catalog_api_rejects_missing_context_and_malformed_arguments() {
        let addon = fixture_addon();
        let plugin_api = addon.api;
        let category = std::ffi::CString::new("Vehicles").unwrap();
        let name = std::ffi::CString::new("adder").unwrap();

        unsafe {
            assert_eq!(
                (plugin_api.add_data)(std::ptr::null_mut(), 0, category.as_ptr(), name.as_ptr(), 0),
                NOT_ACTIVE
            );
            assert_eq!(
                (plugin_api.add_location)(
                    std::ptr::null_mut(),
                    name.as_ptr(),
                    0.0,
                    0.0,
                    0.0,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                ),
                NOT_ACTIVE
            );
            assert_eq!(
                (plugin_api.add_data)(plugin_api.context, 3, category.as_ptr(), name.as_ptr(), 0),
                BAD_ARG
            );
            assert_eq!(
                (plugin_api.add_data)(
                    plugin_api.context,
                    0,
                    category.as_ptr(),
                    std::ptr::null(),
                    0
                ),
                BAD_ARG
            );
            assert_eq!(
                (plugin_api.add_location)(
                    plugin_api.context,
                    name.as_ptr(),
                    f32::NAN,
                    0.0,
                    0.0,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                ),
                BAD_ARG
            );
        }
        assert!(addon.data.iter().all(Vec::is_empty));
    }

    #[test]
    fn ids_match_kerosene_rules() {
        assert!(valid_id("io.github.example-addon"));
        assert!(!valid_id(""));
        assert!(!valid_id("../x"));
        assert!(!valid_id("a/b"));
        assert!(!valid_id(".hidden"));
    }
    #[test]
    fn text_copy_checks_capacity() {
        let mut out = [0i8; 4];
        assert_eq!(write_c(out.as_mut_ptr(), 4, "abc"), OK);
        assert_eq!(write_c(out.as_mut_ptr(), 4, "abcd"), LIMIT);
    }
}
