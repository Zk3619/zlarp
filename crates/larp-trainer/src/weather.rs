//! Kerosene weather behavior implemented in Rust. All natives run on the
//! elected game script thread; the overlay only reads snapshots.
use crate::{
    garage::joaat,
    lang::tr,
    scriptthread::{self as st, native},
};
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU64, Ordering},
};
use std::time::Instant;

const SET: u64 = 0x01F6A4A5A6E8B0E5;
const FROZEN: u64 = 0x247EEB5028B53208;
const NEXT: u64 = 0x09D5557CAEFDE2C9;
const PREV: u64 = 0x4358CD16B414BD51;
const TC_INDEX: u64 = 0x6C1D4C2C58FAC6BD;
const WIND: u64 = 0x23FB56602FF3D27D;
pub const GROUPS: [&str; 7] = [
    "Weather",
    "Classic",
    "Winter",
    "Spring",
    "Summer",
    "Autumn",
    "Mission Weather",
];
pub const RAIN: [&str; 6] = [
    "Weather Decides",
    "None",
    "Drizzle",
    "Light Rain",
    "Rain",
    "Heavy Rain",
];
pub const WINDS: [&str; 6] = [
    "Weather Decides",
    "Calm",
    "Breeze",
    "Windy",
    "Strong",
    "Gale",
];
pub const SNOW: [&str; 6] = ["Off", "Flurries", "Light", "Medium", "Heavy", "Blizzard"];
const MODS: [&str; 6] = [
    "",
    "w_mod_precip_0",
    "w_mod_precip_100_drizzle",
    "w_mod_precip_40_rain",
    "w_mod_precip_100_rain",
    "w_mod_precip_100_heavyrain",
];
const SPEEDS: [f32; 6] = [-1., 0., 3., 6., 9., 12.];
const SNOW_SKY: [&str; 6] = [
    "",
    "am_drizzle",
    "am_drizzle",
    "am_rain",
    "am_heavyrain",
    "am_heavyrain",
];
const SNOW_LEVEL: [f32; 6] = [-0.01, 0.4, 0.6, 0.8, 1., 1.];
static BASE: AtomicU64 = AtomicU64::new(0);
pub fn init(base: u64) {
    BASE.store(base, Ordering::Relaxed);
}
pub struct Type {
    pub id: &'static str,
    pub label: &'static str,
    pub group: usize,
}
pub fn types() -> &'static [Type] {
    static TYPES: OnceLock<Vec<Type>> = OnceLock::new();
    TYPES.get_or_init(|| {
        include_str!("../data/kerosene-weather.tsv")
            .lines()
            .filter_map(|s| {
                if s.starts_with('#') {
                    return None;
                }
                let mut c = s.split('\t');
                Some(Type {
                    id: c.next()?,
                    label: c.next()?,
                    group: c.next()?.parse().ok()?,
                })
            })
            .collect()
    })
}
#[derive(Clone, Copy)]
pub struct Snapshot {
    pub current: Option<usize>,
    pub keep: bool,
    pub rain: usize,
    pub wind: usize,
    pub snow: usize,
    pub prev: u32,
    pub next: u32,
}
struct State {
    view: Snapshot,
    game: u32,
    seen: u32,
    before_snow: Option<usize>,
    tc: u32,
    tc_strength: f32,
    tc_index: i32,
    check: u64,
    tc_check: u64,
    snow_original: Option<f32>,
}
static STATE: Mutex<State> = Mutex::new(State {
    view: Snapshot {
        current: None,
        keep: false,
        rain: 0,
        wind: 0,
        snow: 0,
        prev: 0,
        next: 0,
    },
    game: 0,
    seen: 0,
    before_snow: None,
    tc: 0,
    tc_strength: 1.,
    tc_index: -1,
    check: 0,
    tc_check: 0,
    snow_original: None,
});
fn f(x: f32) -> u64 {
    u64::from(x.to_bits())
}
fn hash(id: u64) -> u32 {
    native(id, &[]).map_or(0, |v| v[0] as u32)
}
fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}
pub fn snapshot() -> Snapshot {
    STATE.lock().unwrap().view
}
pub fn refresh() {
    st::call(|| {
        let mut s = STATE.lock().unwrap();
        s.view.prev = hash(PREV);
        s.view.next = hash(NEXT);
    });
}
pub fn owns_weather() -> bool {
    STATE.lock().unwrap().view.current.is_some()
}
pub fn name(hash: u32) -> String {
    types().iter().find(|t| joaat(t.id) == hash).map_or_else(
        || format!("0x{hash:08X}"),
        |t| {
            if t.group < 2 {
                tr(t.label).into()
            } else {
                format!("{} ({})", tr(t.label), tr(GROUPS[t.group]))
            }
        },
    )
}
fn force(s: &State, clouds: bool) -> bool {
    let Some(t) = s.view.current.and_then(|i| types().get(i)) else {
        return false;
    };
    native(
        SET,
        &[
            u64::from(joaat(t.id)),
            1,
            1,
            0,
            f(0.),
            if clouds { 2 } else { 0 },
            0,
        ],
    )
    .is_some()
}
fn tc_apply(s: &mut State, seconds: f32) {
    if s.tc == 0 {
        return;
    }
    native(0x0B7E27F3006D85F6, &[u64::from(s.tc), f(seconds)]);
    native(0x3AB3C0C80248B363, &[f(s.tc_strength)]);
    s.tc_index = hash(TC_INDEX) as i32;
}
fn tc_set(s: &mut State, module: &str, strength: f32) {
    s.tc = joaat(module);
    s.tc_strength = strength;
    tc_apply(s, 1.);
    s.tc_check = now() + 2000;
}
fn tc_clear(s: &mut State) {
    if s.tc != 0 && hash(TC_INDEX) as i32 == s.tc_index {
        native(0x29CB6E04F1C0B50D, &[]);
    }
    s.tc = 0;
    s.tc_index = -1;
}
fn apply(s: &mut State, i: usize) -> bool {
    if i >= types().len() {
        return false;
    }
    let before = hash(NEXT);
    if s.view.current.is_none() {
        s.game = before;
    }
    s.view.current = Some(i);
    s.seen = 0;
    if !force(s, true) {
        return false;
    }
    if s.view.keep {
        native(FROZEN, &[1]);
    }
    s.view.prev = hash(PREV);
    s.view.next = hash(NEXT);
    if s.view.prev == s.view.next && s.view.next != 0 {
        s.seen = s.view.next;
    }
    s.check = now() + 500;
    if s.tc != 0 {
        tc_apply(s, 0.5);
    }
    !(s.view.next != joaat(types()[i].id) && s.view.next == before && s.view.prev == before)
}
fn forced() -> u32 {
    let (mut persist, mut other) = (0u64, 0u64);
    native(
        0x0A2C87B322A9F541,
        &[
            &mut persist as *mut u64 as u64,
            &mut other as *mut u64 as u64,
        ],
    );
    persist as u32
}
fn release(s: &mut State) {
    s.view.keep = false;
    s.view.current = None;
    native(FROZEN, &[0]);
    native(0x9001C33C7F5C670E, &[]);
    native(0xECE1B51627A201A3, &[]);
    for h in [s.game, hash(NEXT)] {
        if forced() == 0 {
            break;
        }
        if h != 0 {
            native(SET, &[u64::from(h), 1, 0, 0, f(0.), 0, 0]);
        }
    }
    if forced() != 0 {
        native(0x1354C38D91A58041, &[0, 0]);
        let h = hash(NEXT);
        if h != 0 {
            native(SET, &[u64::from(h), 1, 0, 0, f(0.), 0, 0]);
        }
    }
    s.game = 0;
    s.view.prev = hash(PREV);
    s.view.next = hash(NEXT);
}
fn snow_level(s: &mut State, value: f32) -> bool {
    let base = BASE.load(Ordering::Relaxed);
    let signature = [
        0x48, 0x83, 0xec, 0x28, 0xc5, 0xfa, 0x10, 0x05, 0xdc, 0x93, 0xbd, 0x08,
    ];
    if crate::mem::read_bytes(base + 0x1F6D020, signature.len()).as_deref() != Some(&signature) {
        return false;
    }
    let address = base + 0xAB46408;
    let Some(old) = crate::mem::read::<f32>(address).filter(|x| x.is_finite()) else {
        return false;
    };
    s.snow_original.get_or_insert(old);
    let mut written = 0;
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            address as *const _,
            (&value as *const f32).cast(),
            4,
            &mut written,
        ) != 0
            && written == 4
    }
}
fn snow_off(s: &mut State) {
    if s.view.snow == 0 {
        return;
    }
    s.view.snow = 0;
    snow_level(s, s.snow_original.unwrap_or(-0.01));
    tc_clear(s);
    if s.view.wind != 0 {
        s.view.wind = 0;
        native(WIND, &[f(-1.)]);
    }
    if let Some(i) = s.before_snow.take() {
        apply(s, i);
    } else {
        release(s);
    }
}
#[derive(Clone, Copy)]
pub enum Edit {
    Type(usize),
    Keep,
    Rain(i32),
    Wind(i32),
    Snow(i32),
    SnowDay,
    Lightning,
    Reset,
}
pub fn edit(edit: Edit) -> String {
    let result = st::call(move || {
        let mut s = STATE.lock().unwrap();
        let s = &mut *s;
        match edit {
            Edit::Type(i) => {
                if i >= types().len() {
                    return tr("Trainer action failed").into();
                }
                // Release the legacy clear-sky switch; it must not fight an explicit choice.
                crate::toggles::set_bits(crate::toggles::bits() & !(1 << 22));
                crate::toggles::WEATHER.store(0, Ordering::Relaxed);
                if !apply(s, i) {
                    return larp_core::i18n::format(
                        "trainer.weather.not_loaded",
                        &[&name(joaat(types()[i].id))],
                    );
                }
            }
            Edit::Keep => {
                s.view.keep = !s.view.keep;
                native(FROZEN, &[u64::from(s.view.keep)]);
                if s.view.keep && s.view.current.is_none() {
                    apply(s, 0);
                }
            }
            Edit::Rain(step) => {
                let i = (s.view.rain as i32 + step).rem_euclid(6) as usize;
                snow_off(s);
                s.view.rain = i;
                if i == 0 {
                    tc_clear(s);
                } else {
                    tc_set(s, MODS[i], 1.);
                }
            }
            Edit::Wind(step) => {
                s.view.wind = (s.view.wind as i32 + step).rem_euclid(6) as usize;
                native(WIND, &[f(SPEEDS[s.view.wind])]);
            }
            Edit::Snow(_) | Edit::SnowDay => {
                let i = match edit {
                    Edit::Snow(step) => (s.view.snow as i32 + step).rem_euclid(6) as usize,
                    _ => 4,
                };
                if i == 0 {
                    snow_off(s);
                } else {
                    if s.view.snow == 0 {
                        s.before_snow = s.view.current;
                    }
                    s.view.rain = 0;
                    s.view.snow = i;
                    if let Some(w) = types().iter().position(|t| t.id == SNOW_SKY[i]) {
                        apply(s, w);
                    }
                    tc_set(s, "w_mod_misc_hail", if i == 1 { 0.6 } else { 1. });
                    snow_level(s, SNOW_LEVEL[i]);
                    if i == 5 {
                        s.view.wind = 5;
                        native(WIND, &[f(12.)]);
                    } else if s.view.wind == 5 {
                        s.view.wind = 0;
                        native(WIND, &[f(-1.)]);
                    }
                }
            }
            Edit::Lightning => {
                native(0xAEF05F7FC9624A4D, &[]);
            }
            Edit::Reset => {
                snow_off(s);
                tc_clear(s);
                release(s);
                s.view.rain = 0;
                s.view.wind = 0;
                native(0xD97CF029E6C203FA, &[f(-1.)]);
                native(WIND, &[f(-1.)]);
            }
        }
        tr("Weather").to_string()
    });
    result.unwrap_or_else(|| tr("script thread not ready").into())
}
pub fn tick() {
    let time = now();
    let mut s = STATE.lock().unwrap();
    if s.tc != 0 && time >= s.tc_check {
        s.tc_check = time + 2000;
        if hash(TC_INDEX) as i32 != s.tc_index {
            tc_apply(&mut s, 0.5);
        }
    }
    if time < s.check {
        return;
    }
    s.check = time + 500;
    s.view.prev = hash(PREV);
    s.view.next = hash(NEXT);
    if s.view.current.is_none() || !s.view.keep {
        return;
    }
    if s.seen == 0 && s.view.prev == s.view.next && s.view.next != 0 {
        s.seen = s.view.next;
    }
    let want = if s.seen != 0 {
        s.seen
    } else {
        joaat(types()[s.view.current.unwrap()].id)
    };
    if s.view.prev != want || s.view.next != want {
        force(&s, false);
        native(FROZEN, &[1]);
    }
}

pub fn settings() -> String {
    let s = snapshot();
    format!(
        "weather_pick={}\nweather_keep={}\nweather_rain={}\nweather_wind={}\nweather_snow={}\n",
        s.current.map_or(-1, |i| i as i32),
        u8::from(s.keep),
        s.rain,
        s.wind,
        s.snow
    )
}
pub fn restore(text: &str) {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))?
            .parse::<usize>()
            .ok()
    };
    // As in Kerosene's Remember Options, a selected sky is reapplied only when
    // explicitly kept; loading preferences never replays one-shot actions.
    if get("weather_keep") == Some(1) {
        if let Some(i) = get("weather_pick").filter(|i| *i < types().len()) {
            edit(Edit::Type(i));
        }
        if !snapshot().keep {
            edit(Edit::Keep);
        }
    }
    if let Some(i) = get("weather_rain").filter(|i| *i < RAIN.len() && *i != 0) {
        edit(Edit::Rain(i as i32));
    }
    if let Some(i) = get("weather_snow").filter(|i| *i < SNOW.len() && *i != 0) {
        edit(Edit::Snow(i as i32));
    }
    if let Some(i) = get("weather_wind").filter(|i| *i < WINDS.len() && *i != 0) {
        edit(Edit::Wind(i as i32 - snapshot().wind as i32));
    }
}
