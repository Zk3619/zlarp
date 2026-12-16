//! Native Rust Body Shape. Kerosene 0.11 algorithms and control definitions.
//! Methods: Modmee Character Editor; research: KLVS and Z-ROX; names: SixNG.
//! See KEROSENE-CREDITS.md for the upstream notices and provenance.
use crate::{
    lang::tr,
    locate::Game,
    mem::{read, write},
    scriptthread::native,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::c_void,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
#[path = "bodyshape_data.rs"]
pub mod data;
#[path = "bodyshape_pose.rs"]
mod pose;
pub struct Control {
    pub key: &'static str,
    pub label: &'static str,
    pub group: usize,
    pub more: u32,
    pub less: u32,
    pub kind: usize,
}
pub struct Face {
    pub key: &'static str,
    pub label: &'static str,
    pub section: usize,
    pub bones: [&'static str; 2],
    pub kind: usize,
    pub lo: f32,
    pub hi: f32,
    pub random: bool,
}
pub struct Fit {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub lo: f32,
}
#[derive(Clone)]
pub struct Shape {
    pub body: [f32; 36],
    pub size: f32,
    pub face: [f32; 30],
    pub fit: [f32; 8],
    pub bounce: [f32; 4],
    pub stand: bool,
    base: BTreeMap<u32, f32>,
    pub own: f32,
}
impl Default for Shape {
    fn default() -> Self {
        Self {
            body: [0.; 36],
            size: 100.,
            face: [0.; 30],
            fit: [0.; 8],
            bounce: [0., 0., 50., 50.],
            stand: true,
            base: BTreeMap::new(),
            own: 0.,
        }
    }
}
impl Shape {
    fn active(&self) -> bool {
        self.body
            .iter()
            .chain(self.face.iter())
            .chain(self.fit.iter())
            .any(|v| *v != 0.)
            || self.size > 100.
            || self.bounce[..2].iter().any(|v| *v > 0.)
    }
}
struct State {
    g: Game,
    path: PathBuf,
    shapes: [Shape; 2],
    who: Option<usize>,
    ped: u64,
    handle: [u64; 2],
    who_at: Instant,
    written: BTreeMap<u32, f32>,
    fights: BTreeMap<u32, (u32, Instant)>,
    let_go: BTreeSet<u32>,
    size_written: bool,
    dirty: bool,
    save_at: Option<Instant>,
    ready: bool,
    open: bool,
    core_fault: bool,
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
const NAMES: [&str; 2] = ["jason", "lucia"];
pub fn init(g: Game, directory: &Path) {
    let path = directory.join("bodyshape.ini");
    let mut shapes = [Shape::default(), Shape::default()];
    if let Ok(text) = std::fs::read_to_string(&path) {
        let kv: BTreeMap<_, _> = text
            .lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.trim(), v.trim()))
            .collect();
        for (w, sh) in shapes.iter_mut().enumerate() {
            let p = format!("{}.", NAMES[w]);
            let number = |key: &str, default: f32, lo: f32, hi: f32| {
                kv.get(format!("{p}{key}").as_str())
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| v.is_finite())
                    .unwrap_or(default)
                    .clamp(lo, hi)
            };
            for (i, c) in data::CONTROLS.iter().enumerate() {
                sh.body[i] = number(
                    &format!("body.{}", c.key),
                    0.,
                    if c.less != 0 { -100. } else { -50. },
                    150.,
                );
            }
            sh.size = number("size", 100., 100., 200.);
            sh.own = number("own_size", 0., 0., 1.25);
            if sh.own <= 0.8 {
                sh.own = 0.;
            }
            sh.stand = number("stand", 1., 0., 1.) != 0.;
            for (i, c) in data::FACE.iter().enumerate() {
                sh.face[i] = number(&format!("face.{}", c.key), 0., -100., 100.);
            }
            for (i, c) in data::FIT.iter().enumerate() {
                sh.fit[i] = number(&format!("fit.{}", c.key), 0., c.lo, 10.);
            }
            for (i, k) in ["breast", "butt", "soft", "settle"].iter().enumerate() {
                sh.bounce[i] = number(
                    &format!("bounce.{k}"),
                    [0., 0., 50., 50.][i],
                    0.,
                    if i < 2 { 200. } else { 100. },
                );
            }
            for (k, v) in &kv {
                if let Some(k) = k.strip_prefix(&format!("{p}base.")) {
                    if let (Ok(k), Ok(v)) = (u32::from_str_radix(k, 16), v.parse::<f32>()) {
                        if v.is_finite() && sh.base.len() < 4096 {
                            sh.base.insert(k, v.clamp(-0.5, 1.5));
                        }
                    }
                }
            }
        }
    }
    let valid = matches_signature(
        g.base,
        0x4d9fa40,
        &[
            0x48, 0x83, 0xec, 0x28, 0xe8, 0x17, 0, 0, 0, 0x48, 0x85, 0xc0, 0x74, 9, 0x48, 0x8b,
        ],
    ) && matches_signature(
        g.base,
        0x4f95310,
        &[
            0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83,
            0xec, 0x58,
        ],
    );
    let _ = STATE.set(Mutex::new(State {
        g,
        path,
        shapes,
        who: None,
        ped: 0,
        handle: [0; 2],
        who_at: Instant::now() - Duration::from_secs(3),
        written: BTreeMap::new(),
        fights: BTreeMap::new(),
        let_go: BTreeSet::new(),
        size_written: false,
        dirty: true,
        save_at: None,
        ready: g.build.name == "1.0.2.1" && valid,
        open: false,
        core_fault: false,
    }));
    pose::init(g.base);
}
pub(super) fn matches_signature(base: u64, rva: u64, sig: &[u8]) -> bool {
    read::<u16>(base) == Some(0x5a4d)
        && crate::mem::read_bytes(base + rva, sig.len()).is_some_and(|b| b == sig)
}
pub(super) fn getter(function: u64, argument: u64) -> Option<u64> {
    struct Call {
        f: u64,
        a: u64,
        r: u64,
    }
    unsafe extern "system" fn invoke(p: *mut c_void) {
        let c = unsafe { &mut *(p as *mut Call) };
        let f: unsafe extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(c.f) };
        c.r = unsafe { f(c.a) };
    }
    let mut c = Call {
        f: function,
        a: argument,
        r: 0,
    };
    unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) }.then_some(c.r)
}
fn set(base: u64, store: u64, id: u32, value: f32) -> bool {
    struct Call {
        f: u64,
        s: u64,
        id: u32,
        v: f32,
    }
    unsafe extern "system" fn invoke(p: *mut c_void) {
        let c = unsafe { &*(p as *const Call) };
        let f: unsafe extern "system" fn(u64, u32, f32) = unsafe { std::mem::transmute(c.f) };
        unsafe { f(c.s, c.id, c.v) };
    }
    let mut c = Call {
        f: base + 0x4f95310,
        s: store,
        id,
        v: value,
    };
    unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) }
}
fn component(obj: u64, ty: u8) -> Option<u64> {
    if obj < 0x10000 {
        return None;
    }
    for k in 0..6 {
        let slot = read::<u8>(obj + 0x18 + u64::from(ty) * 6 + k)?;
        if slot != 0x1e {
            return read(obj + 0xa0 + u64::from(slot) * 8);
        }
    }
    None
}
fn store(base: u64, ped: u64) -> Option<u64> {
    let ent = getter(base + 0x4d9fa40, u64::from(read::<u32>(ped + 0x9c)?))?;
    let x = component(ent, read(base + 0xabc3b18)?)?;
    let obj = read::<u64>(x + 8)?;
    let a = component(obj, read(base + 0x99a9fe8)?)?;
    let c = read::<u64>(a + 0x18)?;
    let i = read::<u8>(c + 0xc0 + u64::from(read::<u8>(base + 0xa95df30)?))?;
    if i == 0xff {
        return None;
    }
    read(c + 0x10 + u64::from(i) * 8)
}
fn dofs(store: u64) -> BTreeMap<u32, f32> {
    let mut out = BTreeMap::new();
    let Some((list, n, frame)) = read::<u64>(store + 0x20)
        .zip(read::<u32>(store + 0x50))
        .zip(read::<u64>(store + 0x68))
        .map(|((a, b), c)| (a, b, c))
    else {
        return out;
    };
    if n > 50000 || frame < 0x10000 {
        return out;
    }
    // One read for the catalogue instead of three process reads per control.
    let Some(entries) = crate::mem::read_bytes(list, n as usize * 12) else {
        return out;
    };
    for e in entries.chunks_exact(12) {
        let id = u32::from_le_bytes(e[..4].try_into().unwrap());
        if u32::from_le_bytes(e[4..8].try_into().unwrap()) != 0x2deefadd {
            continue;
        }
        let slot = u16::from_le_bytes(e[10..12].try_into().unwrap());
        if let Some(v) = read::<f32>(frame + u64::from(slot) * 4).filter(|v| v.is_finite()) {
            out.insert(id, v);
        }
    }
    out
}
fn size_now(ped: u64) -> Option<f32> {
    let m = read::<[f32; 16]>(ped + 0x40)?;
    (m[7].is_finite() && m[7].abs() <= 0.3 && (m[7] - m[11]).abs() < 1e-5).then_some(1. + m[7])
}
fn set_size(ped: u64, want: f32) {
    let Some(pm) = read::<[f32; 16]>(ped + 0x40) else {
        return;
    };
    let a = read::<u64>(ped + 0x28).unwrap_or(0);
    let b = read::<u64>(ped + 0x38).unwrap_or(0);
    for at in [
        ped + 0x40,
        if a > 0x10000 { a + 0x160 } else { 0 },
        if a > 0x10000 { a + 0x1e0 } else { 0 },
        if b > 0x10000 { b + 0x50 } else { 0 },
    ] {
        let Some(m) = read::<[f32; 16]>(at) else {
            continue;
        };
        if !m.iter().all(|v| v.is_finite())
            || m[7].abs() > 0.3
            || (m[7] - m[11]).abs() > 1e-5
            || (12..15).any(|k| (m[k] - pm[k]).abs() > 1.)
        {
            continue;
        }
        if (m[7] - want).abs() > 1e-5 {
            write(at + 0x1c, want);
            write(at + 0x2c, want);
        }
    }
}
fn played(s: &mut State) -> Option<usize> {
    // Model changer / borrowed NPCs must never be treated as an editable story body.
    if crate::swap::is_borrowed() {
        s.who = None;
        return None;
    }
    let me = native(0x6471F11FF69D8A77, &[]).map(|r| [r[0], r[1]])?;
    if me != s.handle || s.who_at.elapsed() >= Duration::from_secs(2) {
        s.who_at = Instant::now();
        s.handle = me;
        s.who = None;
        let hash = native(0xE14D40F7F7B2B95D, &me)
            .map(|r| r[0] as u32)
            .unwrap_or(0);
        for (i, ch) in [0x072B3FF4u32, 0xD058819F].iter().enumerate() {
            if hash == *ch {
                s.who = Some(i);
                break;
            }
            if let Some(pc) = native(0x9A7C26AEB0891C98, &[u64::from(*ch)]) {
                if native(0x9351E011CE38F58E, &pc[..2]).is_some_and(|r| r[..2] == me) {
                    s.who = Some(i);
                    break;
                }
            }
        }
    }
    s.who
}
fn save(s: &mut State) {
    use std::fmt::Write;
    let mut text =
        String::from("# Trainer Body Shape; base.* preserves the character's original controls.\n");
    for (w, sh) in s.shapes.iter().enumerate() {
        let p = NAMES[w];
        for (i, c) in data::CONTROLS.iter().enumerate() {
            let _ = writeln!(text, "{p}.body.{}={}", c.key, sh.body[i]);
        }
        for (i, c) in data::FACE.iter().enumerate() {
            let _ = writeln!(text, "{p}.face.{}={}", c.key, sh.face[i]);
        }
        for (i, c) in data::FIT.iter().enumerate() {
            let _ = writeln!(text, "{p}.fit.{}={}", c.key, sh.fit[i]);
        }
        for (i, k) in ["breast", "butt", "soft", "settle"].iter().enumerate() {
            let _ = writeln!(text, "{p}.bounce.{k}={}", sh.bounce[i]);
        }
        let _ = writeln!(
            text,
            "{p}.size={}\n{p}.own_size={}\n{p}.stand={}",
            sh.size,
            sh.own,
            u8::from(sh.stand)
        );
        for (id, v) in &sh.base {
            let _ = writeln!(text, "{p}.base.{id:08X}={v}");
        }
    }
    if let Err(e) = crate::remember::write(&s.path, text) {
        crate::log!("body shape save: {e}");
    }
    s.save_at = None;
}
/// The character's own body back, and nothing held any more (Kerosene `bodyshape::off`).
pub fn off() {
    let Some(state) = STATE.get() else { return };
    let mut s = state.lock().unwrap();
    restore(&mut s);
    save(&mut s);
}
/// All Body Shape values back to their defaults, keeping the original base controls (Kerosene `resetAll`).
pub fn reset_all() {
    let Some(state) = STATE.get() else { return };
    let mut s = state.lock().unwrap();
    for sh in &mut s.shapes {
        let base = sh.base.clone();
        let own = sh.own;
        *sh = Shape::default();
        sh.base = base;
        sh.own = own;
    }
    s.dirty = true;
    s.save_at = Some(Instant::now());
}
fn restore(s: &mut State) {
    if let Some(w) = s.who {
        if let Some(store) = store(s.g.base, s.ped) {
            for id in s.written.keys() {
                if let Some(v) = s.shapes[w].base.get(id) {
                    set(s.g.base, store, *id, *v);
                }
            }
        }
        if s.size_written && s.shapes[w].own > 0. {
            set_size(s.ped, s.shapes[w].own - 1.);
        }
    }
    s.written.clear();
    s.size_written = false;
    s.fights.clear();
    s.let_go.clear();
    pose::clear();
}
pub fn tick() {
    let Some(state) = STATE.get() else {
        return;
    };
    let Ok(mut s) = state.try_lock() else {
        return;
    };
    if !s.ready || s.core_fault {
        return;
    }
    if !s.open && !s.shapes.iter().any(Shape::active) && s.written.is_empty() && !s.size_written {
        pose::clear();
        return;
    }
    let old_who = s.who;
    let who = played(&mut s);
    let ped = crate::game::player_ped(&s.g).unwrap_or(0);
    if s.ped != ped || old_who != who {
        let next = s.who;
        s.who = old_who;
        restore(&mut s);
        s.who = next;
        s.ped = ped;
        s.dirty = true;
    }
    let Some(w) = who.filter(|_| ped > 0x10000) else {
        pose::clear();
        return;
    };
    if s.dirty {
        s.let_go.clear();
        s.fights.clear();
    }
    let mut changed = s.dirty;
    s.dirty = false;
    if s.shapes[w].active() && s.shapes[w].own == 0. {
        if let Some(v) = size_now(ped).filter(|v| *v > 0.8 && *v < 1.25) {
            s.shapes[w].own = v;
            s.save_at = Some(Instant::now() + Duration::from_secs(1));
        }
    }
    if s.shapes[w].body.iter().any(|v| *v != 0.) || !s.written.is_empty() {
        if let Some(store) = store(s.g.base, ped) {
            let live = dofs(store);
            for c in &data::CONTROLS {
                for id in [c.more, c.less] {
                    if id != 0 && !s.shapes[w].base.contains_key(&id) {
                        if let Some(v) = live.get(&id) {
                            s.shapes[w].base.insert(id, v.clamp(-0.5, 1.5));
                            s.save_at = Some(Instant::now() + Duration::from_secs(1));
                        }
                    }
                }
            }
            let sh = &s.shapes[w];
            let mut want = BTreeMap::new();
            for (i, c) in data::CONTROLS.iter().enumerate() {
                let v = sh.body[i] / 100.;
                if v == 0. {
                    continue;
                }
                let pair = c.less != 0 && live.contains_key(&c.less);
                for (id, delta) in [
                    (c.more, if pair { v.max(0.) } else { v }),
                    (if pair { c.less } else { 0 }, (-v).max(0.)),
                ] {
                    if id != 0 && live.contains_key(&id) {
                        if let Some(base) = sh.base.get(&id) {
                            want.insert(id, (base + delta).clamp(-0.5, 1.5));
                        }
                    }
                }
            }
            let remove: Vec<_> = s
                .written
                .keys()
                .filter(|id| !want.contains_key(id))
                .copied()
                .collect();
            for id in remove {
                if let Some(v) = s.shapes[w].base.get(&id) {
                    set(s.g.base, store, id, *v);
                }
                s.written.remove(&id);
            }
            for (id, v) in want {
                if s.let_go.contains(&id) || live.get(&id).is_some_and(|x| (*x - v).abs() < 1e-4) {
                    continue;
                }
                let f = s.fights.entry(id).or_insert((0, Instant::now()));
                if f.1.elapsed() > Duration::from_secs(3) {
                    *f = (0, Instant::now());
                }
                f.0 += 1;
                if f.0 > 45 {
                    s.let_go.insert(id);
                    continue;
                }
                if set(s.g.base, store, id, v) {
                    s.written.insert(id, v);
                } else {
                    s.core_fault = true;
                    crate::log!("Body Shape: body setter faulted; disabled until restart");
                    break;
                }
            }
        }
    }
    let sh = &s.shapes[w];
    let own = if sh.own > 0. { sh.own } else { 1. };
    let want = (own * sh.size / 100.).clamp(own, 1.25);
    if sh.own > 0. && want > own + 1e-4 {
        set_size(ped, want - 1.);
        s.size_written = true;
    } else if s.size_written {
        set_size(ped, own - 1.);
        s.size_written = false;
        changed = true;
    }
    pose::bind(ped, &s.shapes[w], changed);
}
pub fn flush() {
    if let Some(state) = STATE.get() {
        let mut s = state.lock().unwrap();
        if s.save_at.is_some_and(|t| Instant::now() >= t) {
            save(&mut s);
        }
    }
}
pub fn shutdown() {
    pose::shutdown();
    if let Some(state) = STATE.get() {
        let mut s = state.lock().unwrap();
        restore(&mut s);
        if s.save_at.is_some() {
            save(&mut s);
        }
    }
}
pub fn open() {
    if let Some(state) = STATE.get() {
        state.lock().unwrap().open = true;
    }
}
pub fn close() {
    if let Some(state) = STATE.get() {
        state.lock().unwrap().open = false;
    }
}
#[derive(Clone, Copy)]
pub enum Edit {
    Body(usize),
    Face(usize),
    Fit(usize),
    Bounce(usize),
    Macro(usize),
    Size,
    Stand,
    Reset(usize),
    Random(bool),
}
pub fn edit(edit: Edit, step: i32) -> String {
    let Some(state) = STATE.get() else {
        return tr("Trainer action failed").into();
    };
    let mut s = state.lock().unwrap();
    let Some(w) = s.who else {
        return tr("Only on Jason or Lucia").into();
    };
    let sh = &mut s.shapes[w];
    let d = step as f32;
    match edit {
        Edit::Body(i) => {
            sh.body[i] = (sh.body[i] + d * 5.).clamp(
                if data::CONTROLS[i].less != 0 {
                    -100.
                } else {
                    -50.
                },
                150.,
            )
        }
        Edit::Face(i) => sh.face[i] = (sh.face[i] + d * 5.).clamp(-100., 100.),
        Edit::Fit(i) => sh.fit[i] = (sh.fit[i] + d * 0.5).clamp(data::FIT[i].lo, 10.),
        Edit::Bounce(i) => {
            sh.bounce[i] = (sh.bounce[i] + d * if i < 2 { 10. } else { 5. })
                .clamp(0., if i < 2 { 200. } else { 100. })
        }
        Edit::Size => {
            sh.size = (sh.size + d).clamp(100., (1.25 / sh.own.max(0.801) * 100.).floor().min(200.))
        }
        Edit::Stand => sh.stand = !sh.stand,
        Edit::Macro(kind) => {
            let avg = average(sh, kind);
            let v = (avg + d * 5.).clamp(if kind == 1 { -100. } else { -40. }, 120.);
            for (i, c) in data::CONTROLS.iter().enumerate() {
                if c.kind == kind {
                    sh.body[i] = v.max(if c.less == 0 { -50. } else { -100. });
                }
            }
        }
        Edit::Reset(page) => match page {
            0 => {
                let base = std::mem::take(&mut sh.base);
                let own = sh.own;
                *sh = Shape::default();
                sh.base = base;
                sh.own = own;
            }
            1..=6 => {
                for (i, c) in data::CONTROLS.iter().enumerate() {
                    if c.group == page - 1 {
                        sh.body[i] = 0.;
                    }
                }
            }
            7..=13 => sh.face = [0.; 30],
            14 => sh.fit = [0.; 8],
            15 => sh.bounce = [0., 0., 50., 50.],
            _ => {
                sh.body = [0.; 36];
                sh.size = 100.;
            }
        },
        Edit::Random(face) => {
            let mut seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64;
            let mut rnd = |lo: f32, hi: f32| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                ((lo + (hi - lo) * (seed % 10001) as f32 / 10000.) / 5.).round() * 5.
            };
            if face {
                for (i, c) in data::FACE.iter().enumerate() {
                    sh.face[i] = if c.random { rnd(-60., 60.) } else { 0. };
                }
            } else {
                for (i, c) in data::CONTROLS.iter().enumerate() {
                    sh.body[i] = rnd(
                        if c.less != 0 { -35. } else { 0. },
                        if c.kind == 0 { 60. } else { 90. },
                    );
                }
            }
        }
    }
    s.dirty = true;
    s.save_at = Some(Instant::now() + Duration::from_secs(1));
    String::new()
}
fn average(sh: &Shape, kind: usize) -> f32 {
    let v: Vec<_> = data::CONTROLS
        .iter()
        .enumerate()
        .filter(|(_, c)| c.kind == kind)
        .map(|(i, _)| sh.body[i])
        .collect();
    v.iter().sum::<f32>() / v.len().max(1) as f32
}
pub struct Row {
    pub label: &'static str,
    pub value: String,
    pub help: &'static str,
    pub page: Option<usize>,
    pub edit: Option<Edit>,
}
pub fn title(page: usize) -> &'static str {
    match page {
        1..=6 => data::GROUPS[page - 1],
        7 => "Face Shape",
        8..=13 => data::SECTIONS[page - 8],
        14 => "Clothes Fit",
        15 => "Bounce",
        _ => "Body Shape",
    }
}
pub fn rows(page: usize) -> Vec<Row> {
    let Some(state) = STATE.get() else {
        return Vec::new();
    };
    let s = state.lock().unwrap();
    let mut rows = Vec::new();
    let status = if !s.ready {
        tr("needs game build 1.0.2.1")
    } else if s.core_fault {
        tr("Trainer action failed")
    } else {
        s.who
            .map_or(tr("Only on Jason or Lucia"), |w| tr(["Jason", "Lucia"][w]))
    };
    rows.push(Row {
        label: "Character",
        value: status.into(),
        help: "",
        page: None,
        edit: None,
    });
    let Some(w) = s.who.filter(|_| s.ready && !s.core_fault) else {
        return rows;
    };
    let sh = &s.shapes[w];
    let mut add = |label, value, edit, page, help| {
        rows.push(Row {
            label,
            value,
            edit,
            page,
            help,
        })
    };
    match page {
        0 => {
            add(
                "Body Fat",
                format!("{:+.0}%", average(sh, 1)),
                Some(Edit::Macro(1)),
                None,
                "",
            );
            add(
                "Body Muscle",
                format!("{:+.0}%", average(sh, 2)),
                Some(Edit::Macro(2)),
                None,
                "",
            );
            add(
                "Body Size",
                format!("{:.0}%", sh.size),
                Some(Edit::Size),
                None,
                "",
            );
            add(
                "Stand Straight When Taller",
                tr(if sh.stand { "on" } else { "off" }).into(),
                Some(Edit::Stand),
                None,
                "",
            );
            for (i, l) in data::GROUPS.iter().enumerate() {
                add(l, String::new(), None, Some(i + 1), "");
            }
            for p in [7, 14, 15] {
                add(title(p), String::new(), None, Some(p), "");
            }
            add(
                "Random Body",
                String::new(),
                Some(Edit::Random(false)),
                None,
                "",
            );
            add("Reset Body", String::new(), Some(Edit::Reset(16)), None, "");
            add(
                "Reset Everything",
                String::new(),
                Some(Edit::Reset(0)),
                None,
                "",
            );
        }
        1..=6 => {
            for (i, c) in data::CONTROLS
                .iter()
                .enumerate()
                .filter(|(_, c)| c.group == page - 1)
            {
                add(
                    c.label,
                    format!("{:+.0}%", sh.body[i]),
                    Some(Edit::Body(i)),
                    None,
                    "",
                );
            }
            add(
                "Reset This Page",
                String::new(),
                Some(Edit::Reset(page)),
                None,
                "",
            );
        }
        7 => {
            for (i, l) in data::SECTIONS.iter().enumerate() {
                add(l, String::new(), None, Some(i + 8), "");
            }
            add(
                "Random Face",
                String::new(),
                Some(Edit::Random(true)),
                None,
                "",
            );
            add("Reset Face", String::new(), Some(Edit::Reset(7)), None, "");
        }
        8..=13 => {
            for (i, c) in data::FACE
                .iter()
                .enumerate()
                .filter(|(_, c)| c.section == page - 8)
            {
                add(
                    c.label,
                    format!("{:+.0}%", sh.face[i]),
                    Some(Edit::Face(i)),
                    None,
                    "",
                );
            }
        }
        14 => {
            for (i, c) in data::FIT.iter().enumerate() {
                add(
                    c.label,
                    format!("{:+.1} cm", sh.fit[i]),
                    Some(Edit::Fit(i)),
                    None,
                    c.help,
                );
            }
            add(
                "Reset Clothes Fit",
                String::new(),
                Some(Edit::Reset(14)),
                None,
                "",
            );
        }
        15 => {
            for (i, l) in [
                "Breast Bounce",
                "Butt Bounce",
                "Bounce Softness",
                "Bounce Settling",
            ]
            .iter()
            .enumerate()
            {
                add(
                    l,
                    format!("{:.0}%", sh.bounce[i]),
                    Some(Edit::Bounce(i)),
                    None,
                    "",
                );
            }
            add("Bounce Off", String::new(), Some(Edit::Reset(15)), None, "");
        }
        _ => {}
    }
    rows
}
