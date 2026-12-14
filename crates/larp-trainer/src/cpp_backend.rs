//! Optional compatibility backend. Rust remains the default implementation.
//! All C++ access is confined to the elected game-script thread. The host UI
//! only reads immutable snapshots and queues commands; it never calls natives.
use crate::input::Pad;
#[cfg(feature = "cpp-backend")]
use std::ffi::c_void;
use std::{
    collections::VecDeque,
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering},
    },
};
#[derive(Clone, Default)]
pub struct Item {
    pub label: String,
    pub help: String,
    pub value: String,
    pub index: i32,
    pub kind: i32,
    pub enabled: bool,
}
#[derive(Clone, Default)]
pub struct Snapshot {
    pub title: String,
    pub status: String,
    pub prompt: String,
    pub page: i32,
    pub typing: bool,
    pub visible: bool,
    pub busy: bool,
    pub rows: Vec<Item>,
}
#[derive(Clone)]
pub enum Draw {
    Rect(f32, f32, f32, f32, u32),
    Text(String, f32, f32, f32, u32, i32),
}
static ENABLED: AtomicBool = AtomicBool::new(false);
static SNAPSHOT: Mutex<Option<Snapshot>> = Mutex::new(None);
static BUILDING: Mutex<Snapshot> = Mutex::new(Snapshot {
    title: String::new(),
    status: String::new(),
    prompt: String::new(),
    page: 0,
    typing: false,
    visible: false,
    busy: false,
    rows: Vec::new(),
});
static COMMANDS: Mutex<VecDeque<(i32, i32, i32, String)>> = Mutex::new(VecDeque::new());
static DRAW: Mutex<Vec<Draw>> = Mutex::new(Vec::new());
static FRAME: Mutex<Vec<Draw>> = Mutex::new(Vec::new());
static SELECTED: AtomicUsize = AtomicUsize::new(0);
static OPEN_CHANGED: AtomicI32 = AtomicI32::new(-1);
static HIDDEN: AtomicBool = AtomicBool::new(false);
static CAPTURE_HIDDEN: AtomicBool = AtomicBool::new(false);
static BLOCKED: Mutex<Vec<(u8, std::time::Instant)>> = Mutex::new(Vec::new());
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}
pub fn ready() -> bool {
    enabled() && SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}
pub fn snapshot() -> Option<Snapshot> {
    SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
pub fn selected() -> usize {
    SELECTED.load(Ordering::Relaxed)
}
pub fn selection(n: usize) {
    SELECTED.store(n, Ordering::Relaxed);
}
pub fn take_open_change() -> Option<bool> {
    match OPEN_CHANGED.swap(-1, Ordering::AcqRel) {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}
pub fn hidden() -> bool {
    enabled() && HIDDEN.load(Ordering::Acquire)
}
pub fn capture_hidden() -> bool {
    enabled() && CAPTURE_HIDDEN.load(Ordering::Acquire)
}
pub fn primitives() -> Vec<Draw> {
    FRAME.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
pub fn blocked_key(vk: u8) -> bool {
    let mut b = BLOCKED.lock().unwrap_or_else(|e| e.into_inner());
    b.retain(|(_, at)| at.elapsed().as_millis() < 400);
    b.iter().any(|(k, _)| *k == vk)
}
pub fn command(kind: i32, index: i32, arg: i32, text: &str) {
    if !enabled() {
        return;
    }
    let mut q = COMMANDS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < 64 {
        q.push_back((kind, index, arg, text.into()));
    }
}
pub fn open(on: bool) {
    command(0, 0, i32::from(on), "");
}
#[repr(C)]
struct Host {
    native: extern "C" fn(u64, *const u64, usize, *mut u64),
    exists: extern "C" fn(u64) -> bool,
    translate: extern "C" fn(*const c_char, *const c_char, *const c_char) -> *const c_char,
    log: extern "C" fn(*const c_char),
    toast: extern "C" fn(*const c_char),
    key: extern "C" fn(i32) -> bool,
    pad: extern "C" fn(*mut Pad) -> bool,
    focused: extern "C" fn() -> bool,
    begin: extern "C" fn(*const c_char, *const c_char, *const c_char, i32, i32, bool, bool, bool),
    row: extern "C" fn(*const c_char, *const c_char, *const c_char, i32, i32, bool),
    rect: extern "C" fn(f32, f32, f32, f32, u32),
    text: extern "C" fn(*const c_char, f32, f32, f32, u32, i32),
    end: extern "C" fn(),
    block: extern "C" fn(u32),
}
#[cfg(feature = "cpp-backend")]
unsafe extern "C" {
    fn zt_init(api: *const Host, base: *mut c_void, build: u32, data: *const u16);
    fn zt_tick();
    fn zt_command(kind: i32, index: i32, arg: i32, text: *const c_char);
    fn zt_stop();
    fn zt_hidden() -> bool;
    fn zt_capture_hidden() -> bool;
}
fn string(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}
extern "C" fn native(id: u64, args: *const u64, n: usize, out: *mut u64) {
    if n > 32 || out.is_null() {
        return;
    }
    let args = if n == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(args, n) }
    };
    // The C++ trainer (Kerosene) calls game natives through this bridge. The Rust `scriptthread` watcher cannot say
    // which side a zero/freeze write came from, so name the C++ side here, before the call, with no tag dependency.
    const SET_VELOCITY: u64 = 0x9169_2E90_E366_4484;
    const SET_FORWARD_SPEED: u64 = 0x60ED_0918_0606_D50B;
    const FREEZE: u64 = 0x294E_68AB_8261_0485;
    if matches!(id, SET_VELOCITY | SET_FORWARD_SPEED | FREEZE) {
        let car = crate::motion::CAR.load(std::sync::atomic::Ordering::Relaxed);
        // Second handle word: the first is shared by every entity (see `motion::CAR`).
        if car != 0 && args.get(1).copied() == Some(car) {
            let zero = |b: u64| f32::from_bits(b as u32).abs() < 0.5;
            let at = |i: usize| args.get(i).copied().unwrap_or(0);
            let hits = match id {
                // A call with no vector slots passes a zero vector (the buffer is zeroed past the args).
                SET_VELOCITY => {
                    if n >= 5 {
                        (0..3).all(|i| zero(at(2 + i)))
                    } else {
                        zero(at(2)) && zero(at(2) >> 32) && zero(at(3))
                    }
                }
                SET_FORWARD_SPEED => zero(at(2)),
                FREEZE => args.get(2).is_some_and(|&v| v != 0),
                _ => false,
            };
            if hits {
                crate::motion::WRITER_TAG.store(10, std::sync::atomic::Ordering::Relaxed);
                crate::log::action(&format!("zero write caught in C++ bridge: native {id:#018x} target {car:#x} n={n}"));
            }
        }
    }
    if let Some(r) = crate::scriptthread::native(id, args) {
        unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), out, 4) }
    }
}
extern "C" fn exists(id: u64) -> bool {
    crate::scriptthread::has_native(id)
}
fn fnv(s: &str) -> u64 {
    s.bytes().fold(14695981039346656037, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}
thread_local! {static TRANSLATED:std::cell::RefCell<CString>=std::cell::RefCell::new(CString::default());}
extern "C" fn translate(
    domain: *const c_char,
    id: *const c_char,
    fallback: *const c_char,
) -> *const c_char {
    let (domain, id, fallback) = (string(domain), string(id), string(fallback));
    let text = if domain == "@locale" {
        larp_core::i18n::language().to_owned()
    } else {
        let key = if domain.is_empty() {
            format!("trainer.features.text.{:016x}", fnv(&id))
        } else {
            format!(
                "trainer.features.name.{}.{:016x}",
                domain.to_ascii_lowercase(),
                fnv(&id)
            )
        };
        let value = larp_core::i18n::lookup(&key).unwrap_or(&fallback);
        // A format passed to printf must have exactly the same conversions, in order.
        if format_specs(value) != format_specs(&fallback) {
            fallback.clone()
        } else {
            value.to_owned()
        }
    };
    let text = text
        .replace("Kerosene\\", "trainer/features/")
        .replace("Kerosene", "trainer")
        .replace("ViceHook.log", "trainer log");
    TRANSLATED.with(|v| {
        let mut v = v.borrow_mut();
        *v = CString::new(text.replace('\0', "")).unwrap_or_default();
        v.as_ptr()
    })
}
fn format_specs(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'%' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        if b.get(i) == Some(&b'%') {
            i += 1;
            v.push("%%".into());
            continue;
        }
        while i < b.len() && b"-+#0123456789.*hlLzjtI".contains(&b[i]) {
            i += 1
        }
        if i < b.len() && b"diuoxXfFeEgGcspn".contains(&b[i]) {
            i += 1;
            v.push(s[start..i].into());
        }
    }
    v
}
extern "C" fn log(s: *const c_char) {
    crate::log!("features: {}", string(s));
}
extern "C" fn toast(s: *const c_char) {
    crate::log!("features: {}", string(s));
}
extern "C" fn key(vk: i32) -> bool {
    (1..256).contains(&vk) && crate::pressed(vk as u16)
}
extern "C" fn pad(out: *mut Pad) -> bool {
    if out.is_null() {
        return false;
    }
    let p = crate::input::pad();
    if let Some(p) = p {
        unsafe { out.write(p) };
        true
    } else {
        false
    }
}
extern "C" fn focused() -> bool {
    !crate::SETTINGS_OPEN.load(Ordering::Acquire) && crate::game_focused()
}
extern "C" fn begin(
    title: *const c_char,
    status: *const c_char,
    prompt: *const c_char,
    page: i32,
    _depth: i32,
    typing: bool,
    visible: bool,
    busy: bool,
) {
    *BUILDING.lock().unwrap_or_else(|e| e.into_inner()) = Snapshot {
        title: string(title),
        status: string(status),
        prompt: string(prompt),
        page,
        typing,
        visible,
        busy,
        rows: Vec::new(),
    };
}
extern "C" fn row(
    label: *const c_char,
    help: *const c_char,
    value: *const c_char,
    index: i32,
    kind: i32,
    enabled: bool,
) {
    BUILDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .rows
        .push(Item {
            label: string(label),
            help: string(help),
            value: string(value),
            index,
            kind,
            enabled,
        });
}
extern "C" fn rect(x: f32, y: f32, w: f32, h: f32, c: u32) {
    let mut v = DRAW.lock().unwrap_or_else(|e| e.into_inner());
    if v.len() < 8192 {
        v.push(Draw::Rect(x, y, w, h, c));
    }
}
extern "C" fn text(s: *const c_char, x: f32, y: f32, size: f32, c: u32, a: i32) {
    let mut v = DRAW.lock().unwrap_or_else(|e| e.into_inner());
    if v.len() < 8192 {
        v.push(Draw::Text(string(s), x, y, size, c, a));
    }
}
extern "C" fn end() {
    let s = BUILDING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut old = SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner());
    if old.as_ref().is_some_and(|o| o.page != s.page) {
        SELECTED.store(0, Ordering::Relaxed);
    }
    if old.as_ref().is_some_and(|o| o.visible != s.visible) {
        OPEN_CHANGED.store(i32::from(s.visible), Ordering::Release);
    }
    SELECTED.fetch_min(s.rows.len().saturating_sub(1), Ordering::Relaxed);
    crate::menu::ACTION_BUSY.store(s.busy, Ordering::Release);
    *old = Some(s);
}
extern "C" fn block(what: u32) {
    if what & 0x10000 != 0 {
        let vk = what as u8;
        let mut b = BLOCKED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = b.iter_mut().find(|v| v.0 == vk) {
            v.1 = std::time::Instant::now();
        } else {
            b.push((vk, std::time::Instant::now()));
        }
    }
}
static HOST: Host = Host {
    native,
    exists,
    translate,
    log,
    toast,
    key,
    pad,
    focused,
    begin,
    row,
    rect,
    text,
    end,
    block,
};
#[cfg_attr(not(feature = "cpp-backend"), allow(unused_variables))]
pub fn init(g: &crate::locate::Game, directory: &Path) -> Result<(), String> {
    if std::env::var("LARP_TRAINER_BACKEND").is_ok_and(|s| s.eq_ignore_ascii_case("cpp")) {
        #[cfg(not(feature = "cpp-backend"))]
        return Err(
            "C++ trainer backend was not compiled; build with the cpp-backend feature".into(),
        );
        #[cfg(feature = "cpp-backend")]
        {
            let dir = directory.join("features");
            std::fs::create_dir_all(dir.join("addons")).map_err(|e| e.to_string())?;
            for (name, data) in DATA {
                let path = dir.join(name);
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                {
                    Ok(mut f) => {
                        use std::io::Write;
                        f.write_all(data).map_err(|e| e.to_string())?;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(e) => return Err(e.to_string()),
                }
            }
            let path: Vec<u16> = format!("{}\\", dir.display())
                .encode_utf16()
                .chain([0])
                .collect();
            let build = crate::mem::read::<u32>(g.base + 0x3c)
                .and_then(|pe| crate::mem::read::<u32>(g.base + u64::from(pe) + 8))
                .unwrap_or(0);
            unsafe { zt_init(&HOST, g.base as *mut c_void, build, path.as_ptr()) };
            ENABLED.store(true, Ordering::Release);
            crate::log!("trainer: optional C++ compatibility backend selected");
        }
    } else {
        crate::log!("trainer: Rust backend selected (default)");
    }
    Ok(())
}
pub fn tick() {
    if !enabled() {
        return;
    }
    let pending: Vec<_> = COMMANDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
        .collect();
    for (k, i, a, t) in pending {
        let t = CString::new(t.replace('\0', "")).unwrap_or_default();
        #[cfg(feature = "cpp-backend")]
        unsafe {
            zt_command(k, i, a, t.as_ptr())
        }
        #[cfg(not(feature = "cpp-backend"))]
        let _ = (k, i, a, t);
    }
    DRAW.lock().unwrap_or_else(|e| e.into_inner()).clear();
    #[cfg(feature = "cpp-backend")]
    unsafe {
        zt_tick();
        HIDDEN.store(zt_hidden(), Ordering::Release);
        CAPTURE_HIDDEN.store(zt_capture_hidden(), Ordering::Release)
    };
    let draw = DRAW.lock().unwrap_or_else(|e| e.into_inner()).clone();
    *FRAME.lock().unwrap_or_else(|e| e.into_inner()) = draw;
}
pub fn stop() {
    if ENABLED.swap(false, Ordering::AcqRel) {
        #[cfg(feature = "cpp-backend")]
        unsafe {
            zt_stop()
        };
    }
}
const DATA: &[(&str, &[u8])] = &[
    (
        "vehicles.txt",
        include_bytes!("../native/kerosene/data/vehicles.txt"),
    ),
    (
        "peds.txt",
        include_bytes!("../native/kerosene/data/peds.txt"),
    ),
    (
        "weapons.txt",
        include_bytes!("../native/kerosene/data/weapons.txt"),
    ),
    (
        "locations.txt",
        include_bytes!("../native/kerosene/data/locations.txt"),
    ),
    (
        "scenarios.txt",
        include_bytes!("../native/kerosene/data/scenarios.txt"),
    ),
    (
        "vehicle_parts.txt",
        include_bytes!("../native/kerosene/data/vehicle_parts.txt"),
    ),
    (
        "vehicle_model_parts.txt",
        include_bytes!("../native/kerosene/data/vehicle_model_parts.txt"),
    ),
    // 0.12.0: the Spooner's and Spawn by Hash's object list (~4,800 names).
    (
        "objects.txt",
        include_bytes!("../native/kerosene/data/objects.txt"),
    ),
];
