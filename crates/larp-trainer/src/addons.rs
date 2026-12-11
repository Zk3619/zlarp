//! Kerosene addon API 1.1 bridge.
//!
//! Addons are native code and therefore remain opt-in. The bridge keeps their
//! pages in the trainer menu, runs callbacks on the trainer worker, and keeps
//! each module loaded until shutdown.

use std::ffi::{CStr, c_char, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

pub const OK: i32 = 0;
const BAD_ARG: i32 = 2;
const QUEUE_FULL: i32 = 4;
const LIMIT: i32 = 7;
const NOT_ACTIVE: i32 = 8;
const ABI_MAJOR: u32 = 1;
const ABI_MINOR: u32 = 1;
const MAX_ITEMS: usize = 128;
const MAX_PAGES: usize = 32;
const MAX_JOBS: usize = 8;
const MAX_TEXT: usize = 128;
const MAX_SUBSCRIPTIONS: usize = 32;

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
    pages: Vec<Page>,
    tick: Option<(TickFn, *mut c_void)>,
    jobs: Vec<Job>,
    next_handle: u32,
    data_dir: PathBuf,
    last_tick: Instant,
    subscriptions: Vec<Subscription>,
    next_subscription: i32,
    restore: Vec<Invocation>,
}

unsafe impl Send for Addon {}
unsafe impl Send for Job {}

struct Manager {
    addons: Vec<Box<Addon>>,
    roots: Vec<PathBuf>,
    data_dir: PathBuf,
}
static MANAGER: Mutex<Option<Manager>> = Mutex::new(None);

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() }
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
        && id.len() <= 64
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
    };
    for root in m.roots.clone() {
        scan_root(&mut m, &root);
    }
    if !m.addons.is_empty() {
        crate::log!("addons: loaded {} Kerosene addon(s)", m.addons.len());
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
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        info_fn(&mut info)
    }));
    let id = cbytes(&info.id);
    if result.ok() != Some(OK)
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
        state: State::Active,
        last_error: String::new(),
        pages: Vec::new(),
        tick: None,
        jobs: Vec::new(),
        next_handle: 1,
        data_dir: dir,
        last_tick: Instant::now(),
        subscriptions: Vec::new(),
        next_subscription: 1,
        restore: Vec::new(),
    });
    let ptr = (&mut *addon) as *mut Addon;
    addon.api.context = ptr.cast();
    let init_api = addon.api;
    let init_fn = addon.init;
    let rc = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        init_fn(&init_api)
    }));
    if !matches!(rc, Ok(OK)) {
        addon.state = State::Failed;
        addon.last_error = match rc {
            Ok(code) => format!("init returned {code}"),
            Err(_) => "init panicked".into(),
        };
    }
    m.addons.push(addon);
}

fn api(ctx: *mut Addon) -> Api {
    Api {
        size: std::mem::size_of::<Api>() as u32,
        abi_major: ABI_MAJOR,
        abi_minor: ABI_MINOR,
        init_reason: 0,
        kerosene_major: 0,
        kerosene_minor: 10,
        kerosene_patch: 0,
        game_build: 0,
        kerosene_version: b"zlarp trainer\0".as_ptr().cast(),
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
    unsafe { (ctx as *mut Addon).as_mut() }
}
fn page<'a>(a: &'a mut Addon, handle: u32) -> Option<&'a mut Page> {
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
    let Some(p) = page(a, menu) else { return 0 };
    if p.items.len() >= MAX_ITEMS {
        return 0;
    }
    p.items.push(Item { handle: h, ..item });
    h
}
fn text_value(f: Option<TextFn>, user: *mut c_void) -> String {
    let Some(f) = f else { return String::new() };
    let mut out = vec![0i8; MAX_TEXT + 1];
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        f(user, out.as_mut_ptr(), out.len() as u32)
    }));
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
            if a.jobs.len() >= MAX_JOBS {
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
            if a.pages.len() >= MAX_PAGES {
                return 0;
            };
            let h = a.next_handle;
            a.next_handle = a.next_handle.wrapping_add(1).max(1);
            a.pages.push(Page {
                handle: h,
                title: cstr(title),
                visible: true,
                items: Vec::new(),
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
                    label: cstr(label),
                    description: cstr(desc),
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
                    label: cstr(label),
                    description: cstr(desc),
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
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Int,
                    label: cstr(label),
                    description: cstr(desc),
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
            new_item(
                a,
                menu,
                Item {
                    handle: 0,
                    kind: ItemKind::Float,
                    label: cstr(label),
                    description: cstr(desc),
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
            let options = if opts.is_null() {
                Vec::new()
            } else {
                (0..count.min(128))
                    .map(|i| cstr(*opts.add(i as usize)))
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
                    label: cstr(label),
                    description: cstr(desc),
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
                    label: cstr(label),
                    description: cstr(desc),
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
                label: cstr(label),
                description: cstr(desc),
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
                i.label = cstr(label);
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
                if let Value::Int(_, lo, hi, _) = i.value {
                    i.value = Value::Int(value.clamp(lo, hi), lo, hi, 1);
                    i.right = value.clamp(lo, hi).to_string();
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
            crate::log!("addon {}: {}", a.id, cstr(text));
        }
    }
}
unsafe extern "C" fn log_message(ctx: *mut c_void, _level: i32, text: *const c_char) {
    unsafe { notify(ctx, text) }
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
        if a.subscriptions.len() >= MAX_SUBSCRIPTIONS {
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
    let callbacks = {
        let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(m) = lock.as_ref() else { return };
        m.addons
            .iter()
            .filter(|a| matches!(a.state, State::Active))
            .flat_map(|a| a.subscriptions.iter())
            .filter(|s| s.kind == kind)
            .map(|s| (s.callback, s.user))
            .collect::<Vec<_>>()
    };
    let event = Event {
        size: std::mem::size_of::<Event>() as u32,
        kind,
        time: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64()),
        data,
        data_size,
    };
    for (callback, user) in callbacks {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            callback(user, &event)
        }));
    }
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
                i.description = cstr(desc);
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
    u32::from(crate::menu::is_open())
}
unsafe extern "C" fn add_data(
    _ctx: *mut c_void,
    _kind: i32,
    _category: *const c_char,
    _name: *const c_char,
    _key: u64,
) -> i32 {
    NOT_ACTIVE
}
unsafe extern "C" fn add_location(
    _ctx: *mut c_void,
    _name: *const c_char,
    _x: f32,
    _y: f32,
    _z: f32,
    _region: *const c_char,
    _district: *const c_char,
    _category: *const c_char,
) -> i32 {
    NOT_ACTIVE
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
                    label: cstr(label),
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
                    label: cstr(label),
                    description: cstr(desc),
                    right: cstr(initial),
                    visible: true,
                    badge: 0,
                    value: Value::Text(cstr(initial)),
                    action: f.map_or(Callback::None, Callback::Text),
                    callback: user,
                    target: 0,
                    text: None,
                    saved: false,
                    prompt: cstr(prompt),
                },
            )
        })
    }
}
fn persist_saved(a: &Addon, page_index: usize, item_index: usize) {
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
        let value = cstr(text).chars().take(MAX_TEXT).collect::<String>();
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
            return "addon unavailable".into();
        };
        let (invocation, label) = {
            let Some(i) = a
                .pages
                .get_mut(page_index)
                .and_then(|p| p.items.get_mut(item_index))
            else {
                return "addon item unavailable".into();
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
    if let Some(invocation) = invocation {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            invocation.call()
        }));
        if result.is_err() {
            return format!("{addon_name}: addon callback panicked");
        }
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
        let stored = fs::read_to_string(a.data_dir.join("values.ini"))
            .ok()
            .and_then(|text| {
                text.lines()
                    .filter_map(|line| line.split_once('='))
                    .find(|(k, _)| k.trim() == key)
                    .map(|(_, v)| v.trim().to_owned())
            });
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
    let addons = {
        let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(m) = lock.as_ref() else { return };
        m.addons
            .iter()
            .filter(|a| matches!(a.state, State::Active))
            .map(|a| (&**a) as *const Addon as *mut Addon)
            .collect::<Vec<_>>()
    };
    for ptr in addons {
        let (tick, jobs, restore) = unsafe {
            let a = &mut *ptr;
            let tick = a.tick.map(|(f, user)| {
                let dt = a.last_tick.elapsed().as_secs_f64();
                a.last_tick = Instant::now();
                (f, user, dt)
            });
            let jobs = std::mem::take(&mut a.jobs);
            let restore = std::mem::take(&mut a.restore);
            (tick, jobs, restore)
        };
        for invocation in restore {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
                invocation.call()
            }));
        }
        if let Some((f, user, dt)) = tick {
            let _ =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { f(user, dt) }));
        }
        for job in jobs {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
                (job.callback)(job.user)
            }));
        }
    }
}

pub(crate) fn shutdown() {
    let mut lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut m) = lock.take() else { return };
    for a in m.addons.drain(..) {
        if let Some(f) = a.shutdown {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { f() }));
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
                .filter(|(_, p)| p.visible)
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
        .map(|(handle, f, user)| (handle, text_value(f, user)))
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
            return "addon unavailable".into();
        };
        let Some(i) = a.pages.get_mut(page).and_then(|p| p.items.get_mut(item)) else {
            return "addon item unavailable".into();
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
        (invocation, label, addon_name)
    };
    if let Some(invocation) = invocation {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            invocation.call()
        }));
        if outcome.is_err() {
            return format!("{addon_name}: addon callback panicked");
        }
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
    unsafe fn call(self) {
        match self {
            Self::Action(f, u) => unsafe { f(u) },
            Self::Toggle(f, u, v) => unsafe { f(u, v) },
            Self::Int(f, u, v) => unsafe { f(u, v) },
            Self::Float(f, u, v) => unsafe { f(u, v) },
            Self::Text(f, u, ref v) => {
                let Ok(value) = std::ffi::CString::new(v.as_bytes()) else {
                    return;
                };
                unsafe { f(u, value.as_ptr()) }
            }
        }
    }
}

pub(crate) fn summary() -> String {
    let lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = lock.as_ref() else {
        return "no addon directory".into();
    };
    if m.addons.is_empty() {
        "no Kerosene addons found".into()
    } else {
        m.addons
            .iter()
            .map(|a| {
                format!(
                    "{} {} ({})",
                    a.name,
                    a.version,
                    match a.state {
                        State::Active => "active",
                        State::Disabled => "off",
                        State::Failed => "failed",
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
