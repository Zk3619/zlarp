//! Post-animation face, garment, spring and standing-height pass.
use super::{Shape, data, getter, matches_signature};
use crate::{
    mem::{read, write},
    posehook::Hook,
};
use std::{
    collections::BTreeMap,
    ffi::c_void,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
type V = [f32; 3];
type Q = [f32; 4];
fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn mul(a: V, v: f32) -> V {
    a.map(|x| x * v)
}
fn dot(a: V, b: V) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn len(a: V) -> f32 {
    dot(a, a).sqrt()
}
fn norm(a: V) -> Option<V> {
    let l = len(a);
    (l > 1e-6 && l.is_finite()).then(|| mul(a, 1. / l))
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn conj(a: Q) -> Q {
    [-a[0], -a[1], -a[2], a[3]]
}
fn rot(q: Q, v: V) -> V {
    let t = mul(cross([q[0], q[1], q[2]], v), 2.);
    add(v, add(mul(t, q[3]), cross([q[0], q[1], q[2]], t)))
}
fn qm(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
fn arc(a: V, b: V) -> Q {
    let w = len(a) * len(b) + dot(a, b);
    let v = cross(a, b);
    let l = (dot(v, v) + w * w).sqrt();
    if l > 1e-7 {
        [v[0] / l, v[1] / l, v[2] / l, w / l]
    } else {
        [0., 0., 0., 1.]
    }
}
#[derive(Clone, Copy)]
struct Transform {
    q: Q,
    t: V,
    s: V,
}
impl Transform {
    fn get(at: u64) -> Option<Self> {
        let d = read::<[f32; 12]>(at)?;
        d.iter().all(|v| v.is_finite()).then(|| Self {
            q: d[..4].try_into().unwrap(),
            t: d[4..7].try_into().unwrap(),
            s: d[8..11].try_into().unwrap(),
        })
    }
}
#[derive(Clone, Copy)]
struct Skel {
    obj: u64,
    buf: u64,
    n: u32,
    n0: u32,
    count: u32,
}
impl Skel {
    fn open(ped: u64, base: u64) -> Option<Self> {
        let vt = read::<u64>(ped)?;
        if vt < base || vt >= base + 0xb06d000 {
            return None;
        }
        let f = read::<u64>(vt + 0xa8)?;
        if f < base || f >= base + 0xb06d000 {
            return None;
        }
        Self::at(getter(f, ped)?)
    }
    fn at(obj: u64) -> Option<Self> {
        if obj < 0x10000 {
            return None;
        }
        let s = Self {
            obj,
            buf: read(obj)?,
            n: read(obj + 0x1d8)?,
            n0: read(obj + 0x1d0)?,
            count: read(obj + 0x1d4)?,
        };
        let parts = read::<u32>(obj + 0x14)?;
        (s.n > 0
            && s.n <= 2048
            && s.count > 0
            && s.count <= 4096
            && s.n0 <= s.count
            && parts > 0
            && parts <= 48
            && read::<u8>(s.buf + (2 * s.n as u64 + 1) * 48 + s.count as u64 * 4 - 1).is_some())
        .then_some(s)
    }
    fn index(self, base: u64, name: &str) -> Option<u32> {
        struct Call {
            f: u64,
            s: u64,
            h: u32,
            ix: i32,
            ok: bool,
        }
        unsafe extern "system" fn invoke(p: *mut c_void) {
            let c = unsafe { &mut *(p as *mut Call) };
            let f: unsafe extern "system" fn(u64, u32, *mut i32) -> bool =
                unsafe { std::mem::transmute(c.f) };
            c.ok = unsafe { f(c.s, c.h, &mut c.ix) };
        }
        let mut c = Call {
            f: base + 0x746e0,
            s: self.obj,
            h: crate::garage::joaat(name) as u32,
            ix: -1,
            ok: false,
        };
        (unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) }
            && c.ok
            && c.ix >= 0
            && (c.ix as u32) < self.count)
            .then_some(c.ix as u32)
    }
    fn slot(self, bone: u32) -> Option<u32> {
        let slot = read::<i16>(self.buf + (2 * self.n as u64 + 1) * 48 + u64::from(bone) * 2)?;
        (slot >= 0 && (slot as u32) < self.n).then_some(slot as u32)
    }
    fn parent(self, bone: u32) -> Option<u32> {
        let p = if bone < self.n0 {
            read::<u64>(read::<u64>(self.obj + 0x18)? + 0x40)? + u64::from(bone) * 2
        } else {
            read::<u64>(self.obj + 0x198)? + u64::from(bone - self.n0) * 2
        };
        let b = read::<i16>(p)?;
        (b >= 0 && (b as u32) < self.count).then_some(b as u32)
    }
    fn local(self, slot: u32) -> u64 {
        self.buf + u64::from(slot) * 48
    }
    fn global(self, slot: u32) -> Option<Transform> {
        Transform::get(self.buf + u64::from(self.n + 1 + slot) * 48)
    }
    fn world(self, base: u64, bone: u32, rotation: bool) -> Option<Q> {
        #[repr(C, align(16))]
        struct V4(Q);
        struct Call {
            f: u64,
            s: u64,
            b: i32,
            v: V4,
        }
        unsafe extern "system" fn invoke(p: *mut c_void) {
            let c = unsafe { &mut *(p as *mut Call) };
            let f: unsafe extern "system" fn(u64, *mut V4, i32) =
                unsafe { std::mem::transmute(c.f) };
            unsafe { f(c.s, &mut c.v, c.b) };
        }
        let mut c = Call {
            f: base + if rotation { 0x5129280 } else { 0x4fb4f10 },
            s: self.obj,
            b: bone as i32,
            v: V4([0.; 4]),
        };
        (unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) }
            && c.v.0.iter().all(|v| v.is_finite()))
        .then_some(c.v.0)
    }
    fn pos(self, base: u64, bone: u32) -> Option<V> {
        self.world(base, bone, false).map(|p| [p[0], p[1], p[2]])
    }
}
#[derive(Clone)]
struct FaceEntry {
    slot: u32,
    bone: u32,
    delta: V,
    scale: V,
    base_t: V,
    last_t: V,
    base_s: V,
    last_s: V,
    seen: bool,
}
#[derive(Clone)]
struct BounceEntry {
    slot: u32,
    parent: u32,
    group: usize,
    side: usize,
    base: V,
    last: V,
    x: V,
    v: V,
    seen: bool,
    init: bool,
}
#[derive(Clone)]
struct FitEntry {
    slot: u32,
    parent: Option<u32>,
    group: usize,
    follow: Option<(usize, f32)>,
    base: V,
    last: V,
    seen: bool,
}
#[derive(Default)]
struct Hip {
    root: Option<u32>,
    legs: [[u32; 3]; 2],
    owner: u64,
    map: u64,
    off: f32,
    lift: f32,
    last: Option<V>,
    work: Vec<u64>,
    frames: Vec<(u64, f32, f32)>,
}
impl Hip {
    fn get(&self, frame: u64, z: f32) -> f32 {
        self.frames
            .iter()
            .rev()
            .find(|e| e.0 == frame && (e.1 - z).abs() < 1e-4)
            .map_or(0., |e| e.2)
    }
    fn record(&mut self, frame: u64, z: f32, lift: f32) {
        self.frames.retain(|e| e.0 != frame);
        if self.frames.len() >= 16 {
            self.frames.remove(0);
        }
        self.frames.push((frame, z, lift));
    }
    fn z(&self, frame: u64, map: u64, limit: u32) -> Option<u64> {
        if frame < 0x10000 || map < 0x10000 {
            return None;
        }
        let i = read::<u16>(map)?;
        if i == 0xffff {
            return None;
        }
        let at = u64::from(i & 0x7fff) * 4 + 8;
        if limit != 0 && at + 4 > u64::from(limit) {
            return None;
        }
        Some(frame + at)
    }
}
struct Pose {
    base: u64,
    valid: bool,
    fault: bool,
    skel: Option<Skel>,
    hook: Option<Hook>,
    copy: Option<Hook>,
    job: Option<Hook>,
    last_bind: Instant,
    next_probe: Instant,
    revision: bool,
    face: Vec<FaceEntry>,
    bounce: Vec<BounceEntry>,
    fit: Vec<FitEntry>,
    amounts: [f32; 2],
    spring: (f32, f32),
    fit_off: [f32; 8],
    last_tick: Option<Instant>,
    hip: Hip,
    hook_tries: u32,
    jobs_tried: bool,
}
static POSE: OnceLock<Mutex<Pose>> = OnceLock::new();
const PROLOG: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x28,
    1, 0, 0,
];
pub fn init(base: u64) {
    let valid = [
        (
            0x746e0,
            &[
                0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83,
                0xec, 0x38,
            ][..],
        ),
        (
            0x4da4db0,
            &[
                0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x8b, 0x81, 0xd4, 1, 0, 0, 0x85, 0xc0, 0x7e,
                0x4a,
            ],
        ),
        (
            0x4fb4f10,
            &[
                0x56, 0x57, 0x48, 0x83, 0xec, 0x68, 0xc5, 0xf8, 0x29, 0x74, 0x24, 0x50, 0x41, 0x83,
                0xf8, 0xff,
            ],
        ),
        (
            0x5129280,
            &[
                0x56, 0x57, 0x48, 0x81, 0xec, 0x98, 0, 0, 0, 0xc5, 0x78, 0x29, 0x8c, 0x24, 0x80, 0,
                0,
            ],
        ),
    ]
    .iter()
    .all(|(r, s)| matches_signature(base, *r, s));
    let _ = POSE.set(Mutex::new(Pose {
        base,
        valid,
        fault: false,
        skel: None,
        hook: None,
        copy: None,
        job: None,
        last_bind: Instant::now() - Duration::from_secs(2),
        next_probe: Instant::now(),
        revision: true,
        face: Vec::new(),
        bounce: Vec::new(),
        fit: Vec::new(),
        amounts: [0.; 2],
        spring: (0., 0.),
        fit_off: [0.; 8],
        last_tick: None,
        hip: Hip::default(),
        hook_tries: 0,
        jobs_tried: false,
    }));
}
pub fn clear() {
    if let Some(p) = POSE.get() {
        if let Ok(mut p) = p.try_lock() {
            p.restore();
            p.skel = None;
            p.hip = Hip::default();
            p.last_tick = None;
        }
    }
}
pub fn shutdown() {
    if let Some(p) = POSE.get() {
        let mut p = p.lock().unwrap();
        p.restore();
        p.skel = None;
        // Release the state lock before waiting for a callback which may be entering.
        let hooks = [p.hook.take(), p.copy.take(), p.job.take()];
        drop(p);
        for h in hooks.into_iter().flatten() {
            h.detach();
        }
    }
}
impl Pose {
    fn update(&mut self, s: Skel) -> bool {
        struct Call {
            f: u64,
            s: u64,
        }
        unsafe extern "system" fn invoke(p: *mut c_void) {
            let c = unsafe { &*(p as *const Call) };
            let f: unsafe extern "system" fn(u64) = unsafe { std::mem::transmute(c.f) };
            unsafe { f(c.s) };
        }
        let mut c = Call {
            f: self.base + 0x4da4db0,
            s: s.obj,
        };
        let ok = unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) };
        if !ok {
            self.fault = true;
            crate::log!(
                "Body Shape: skeleton update faulted; pose controls disabled until restart"
            );
        }
        ok
    }
    fn restore(&mut self) {
        if let Some(s) = self.skel {
            if read::<u64>(s.obj) == Some(s.buf) && read::<u32>(s.obj + 0x1d8) == Some(s.n) {
                for e in &self.face {
                    if e.seen {
                        if read::<V>(s.local(e.slot) + 16) == Some(e.last_t) {
                            write(s.local(e.slot) + 16, e.base_t);
                        }
                        if read::<V>(s.local(e.slot) + 32) == Some(e.last_s) {
                            write(s.local(e.slot) + 32, e.base_s);
                        }
                    }
                }
                for e in &self.bounce {
                    if e.seen && read::<V>(s.local(e.slot) + 16) == Some(e.last) {
                        write(s.local(e.slot) + 16, e.base);
                    }
                }
                for e in &self.fit {
                    if e.seen && read::<V>(s.local(e.slot) + 16) == Some(e.last) {
                        write(s.local(e.slot) + 16, e.base);
                    }
                }
                self.update(s);
            }
        }
    }
    fn bind_face(&mut self, s: Skel, sh: &Shape) {
        let old = std::mem::take(&mut self.face);
        if sh.face.iter().all(|v| *v == 0.) {
            return;
        }
        let mut entries: BTreeMap<u32, FaceEntry> = BTreeMap::new();
        let directions = (|| {
            let el = s.pos(self.base, s.index(self.base, "fb_l_eyeball")?)?;
            let er = s.pos(self.base, s.index(self.base, "fb_r_eyeball")?)?;
            let hd = s.pos(self.base, s.index(self.base, "skel_head")?)?;
            let nk = s.pos(self.base, s.index(self.base, "skel_neck1")?)?;
            let side = norm(sub(el, er))?;
            let u = sub(hd, nk);
            let up = norm(sub(u, mul(side, dot(u, side))))?;
            let mut fwd = cross(side, up);
            if dot(fwd, sub(mul(add(el, er), 0.5), hd)) < 0. {
                fwd = mul(fwd, -1.);
            }
            Some([side, up, fwd])
        })();
        if let Some(directions) = directions {
            for (i, c) in data::FACE.iter().enumerate() {
                let pct = sh.face[i];
                let v = if pct < 0. {
                    -pct / 100. * c.lo
                } else {
                    pct / 100. * c.hi
                };
                for (k, name) in c.bones.iter().enumerate().filter(|(_, n)| !n.is_empty()) {
                    let Some((bone, slot)) = s
                        .index(self.base, name)
                        .and_then(|b| s.slot(b).map(|sl| (b, sl)))
                    else {
                        continue;
                    };
                    let e = entries.entry(slot).or_insert_with(|| {
                        let mut e =
                            old.iter()
                                .find(|e| e.slot == slot)
                                .cloned()
                                .unwrap_or(FaceEntry {
                                    slot,
                                    bone,
                                    delta: [0.; 3],
                                    scale: [1.; 3],
                                    base_t: [0.; 3],
                                    last_t: [0.; 3],
                                    base_s: [1.; 3],
                                    last_s: [1.; 3],
                                    seen: false,
                                });
                        e.delta = [0.; 3];
                        e.scale = [1.; 3];
                        e
                    });
                    if c.kind == 3 {
                        e.scale = e.scale.map(|x| x * (1. + v));
                    } else if c.kind < 3 {
                        if let Some(q) = s.world(self.base, bone, true) {
                            let best = (0..3)
                                .max_by(|a, b| {
                                    let axis = |i| {
                                        let mut v = [0.; 3];
                                        v[i] = 1.;
                                        dot(rot(q, v), directions[c.kind]).abs()
                                    };
                                    axis(*a).total_cmp(&axis(*b))
                                })
                                .unwrap_or(0);
                            e.scale[best] *= 1. + v;
                        }
                    } else if let Some(q) = s.parent(bone).and_then(|b| s.world(self.base, b, true))
                    {
                        let d = if c.kind == 7 { 2 } else { c.kind - 4 };
                        let sign = if c.kind == 7 || (c.kind == 4 && k == 1) {
                            -1.
                        } else {
                            1.
                        };
                        e.delta = add(e.delta, rot(conj(q), mul(directions[d], v * sign)));
                    }
                }
            }
        }
        self.face = entries.into_values().collect();
    }
    fn bind_bounce(&mut self, s: Skel, sh: &Shape) {
        let old = std::mem::take(&mut self.bounce);
        self.amounts = [sh.bounce[0] / 100., sh.bounce[1] / 100.];
        let w = std::f32::consts::TAU * (6. - 3.5 * sh.bounce[2] / 100.);
        self.spring = (w * w, 2. * (0.45 - 0.37 * sh.bounce[3] / 100.) * w);
        for (g, names) in [
            ["sec_l_full_breast", "sec_r_full_breast"],
            ["bm_l_butt", "bm_r_butt"],
        ]
        .iter()
        .enumerate()
        {
            if self.amounts[g] <= 0. {
                continue;
            }
            for (side, name) in names.iter().enumerate() {
                let Some((slot, parent)) = s
                    .index(self.base, name)
                    .and_then(|b| Some((s.slot(b)?, s.slot(s.parent(b)?)?)))
                else {
                    continue;
                };
                let mut e = old
                    .iter()
                    .find(|e| e.slot == slot)
                    .cloned()
                    .unwrap_or(BounceEntry {
                        slot,
                        parent,
                        group: g,
                        side,
                        base: [0.; 3],
                        last: [0.; 3],
                        x: [0.; 3],
                        v: [0.; 3],
                        seen: false,
                        init: false,
                    });
                e.parent = parent;
                e.group = g;
                e.side = side;
                self.bounce.push(e);
            }
        }
    }
    fn bind_fit(&mut self, s: Skel, sh: &Shape) {
        let old = std::mem::take(&mut self.fit);
        self.fit_off = sh.fit.map(|x| x * 0.01);
        for &(name, group) in data::FIT_BONES {
            let follow = follow(name).filter(|(g, _)| self.amounts[g / 2] > 0.);
            if follow.is_none() && self.fit_off[group] == 0. {
                continue;
            }
            let Some(bone) = s.index(self.base, name) else {
                continue;
            };
            let Some(slot) = s.slot(bone) else {
                continue;
            };
            let parent = s.parent(bone).and_then(|b| s.slot(b));
            let mut e = old
                .iter()
                .find(|e| e.slot == slot)
                .cloned()
                .unwrap_or(FitEntry {
                    slot,
                    parent,
                    group,
                    follow,
                    base: [0.; 3],
                    last: [0.; 3],
                    seen: false,
                });
            e.parent = parent;
            e.group = group;
            e.follow = follow;
            self.fit.push(e);
        }
    }
    fn bind_hip(&mut self, s: Skel, off: f32) {
        if off < 0.01 {
            self.hip = Hip::default();
            return;
        }
        let root = s.index(self.base, "skel_root").and_then(|b| s.slot(b));
        let mut legs = [[0; 3]; 2];
        for (k, names) in [
            ["skel_l_thigh", "skel_l_calf", "skel_l_foot"],
            ["skel_r_thigh", "skel_r_calf", "skel_r_foot"],
        ]
        .iter()
        .enumerate()
        {
            for (i, n) in names.iter().enumerate() {
                let Some(sl) = s.index(self.base, n).and_then(|b| s.slot(b)) else {
                    self.hip = Hip::default();
                    return;
                };
                legs[k][i] = sl;
            }
        }
        if self.hip.root != root || self.hip.legs != legs {
            self.hip = Hip::default();
        }
        self.hip.root = root;
        self.hip.legs = legs;
        self.hip.off = off.min(0.45);
    }
    fn face_pose(&mut self, s: Skel) {
        for e in &mut self.face {
            let at = s.local(e.slot);
            let Some(t) = Transform::get(at) else {
                continue;
            };
            if !e.seen || t.t != e.last_t {
                e.base_t = t.t;
            }
            if !e.seen || t.s != e.last_s {
                e.base_s = t.s;
            }
            let nt = add(e.base_t, e.delta);
            let ns = std::array::from_fn(|i| e.base_s[i] * e.scale[i]);
            if nt.iter().chain(ns.iter()).all(|x| x.is_finite()) {
                write(at + 16, nt);
                write(at + 32, ns);
                e.last_t = nt;
                e.last_s = ns;
                e.seen = true;
            }
        }
        if !self.face.is_empty() {
            self.update(s);
        }
    }
    fn bounce_pose(&mut self, s: Skel) -> [V; 4] {
        let now = Instant::now();
        let elapsed = self
            .last_tick
            .map_or(0., |t| now.duration_since(t).as_secs_f32());
        let fresh = elapsed <= 0. || elapsed > 0.25;
        if fresh || elapsed >= 0.002 {
            self.last_tick = Some(now);
        }
        let dt = if elapsed < 0.002 {
            0.
        } else {
            elapsed.min(1. / 30.)
        };
        let mut swing = [[0.; 3]; 4];
        if self.bounce.is_empty() {
            return swing;
        }
        self.update(s);
        for e in &mut self.bounce {
            let at = s.local(e.slot);
            let Some(t) = Transform::get(at) else {
                continue;
            };
            if !e.seen || t.t != e.last {
                e.base = t.t;
            }
            let Some(p) = s.global(e.parent) else {
                continue;
            };
            let point = add(p.t, rot(p.q, std::array::from_fn(|i| e.base[i] * p.s[i])));
            if fresh || !e.init || len(sub(e.x, point)) > 0.3 {
                e.x = point;
                e.v = [0.; 3];
                e.init = true;
            }
            let steps = (dt * 240.).ceil().max(1.) as usize;
            let h = dt / steps as f32;
            for _ in 0..steps {
                e.v = add(
                    e.v,
                    mul(
                        sub(mul(sub(point, e.x), self.spring.0), mul(e.v, self.spring.1)),
                        h,
                    ),
                );
                e.x = add(e.x, mul(e.v, h));
            }
            let mut off = mul(sub(e.x, point), self.amounts[e.group]);
            let l = len(off);
            if l > 0.05 {
                off = mul(off, 0.05 / l);
            }
            swing[e.group * 2 + e.side] = off;
            let local = rot(conj(p.q), off);
            let nt = std::array::from_fn(|i| {
                e.base[i]
                    + if p.s[i].abs() > 1e-3 {
                        local[i] / p.s[i]
                    } else {
                        0.
                    }
            });
            if nt.iter().all(|v| v.is_finite()) {
                write(at + 16, nt);
                e.last = nt;
                e.seen = true;
            }
        }
        self.update(s);
        swing
    }
    fn fit_pose(&mut self, s: Skel, swing: [V; 4]) {
        for e in &mut self.fit {
            let at = s.local(e.slot);
            let Some(t) = Transform::get(at) else {
                continue;
            };
            if !e.seen || t.t != e.last {
                e.base = t.t;
            }
            let off = self.fit_off[e.group];
            let mut nt = e.base;
            if e.group >= 6 {
                let l = len(e.base);
                if l >= 0.01 {
                    nt = mul(e.base, 1. + off * if e.group == 7 { 0.5 } else { 1. } / l);
                }
            } else {
                let r = (e.base[1] * e.base[1] + e.base[2] * e.base[2]).sqrt();
                if r >= 0.01 {
                    let d = off.max(-0.8 * r);
                    nt[1] += e.base[1] / r * d;
                    nt[2] += e.base[2] / r * d;
                }
            }
            if let Some((which, weight)) = e.follow {
                if let Some(p) = e.parent.and_then(|sl| s.global(sl)) {
                    let d = rot(conj(p.q), mul(swing[which], weight));
                    for i in 0..3 {
                        if p.s[i].abs() > 1e-3 {
                            nt[i] += d[i] / p.s[i];
                        }
                    }
                }
            }
            if nt.iter().all(|v| v.is_finite()) {
                write(at + 16, nt);
                e.last = nt;
                e.seen = true;
            }
        }
        if !self.fit.is_empty() {
            self.update(s);
        }
    }
    fn hip_pose(&mut self, s: Skel) {
        let previous_lift = self.hip.lift;
        self.hip.lift = 0.;
        let Some(root) = self.hip.root else {
            return;
        };
        let Some(mut t) = Transform::get(s.local(root)) else {
            return;
        };
        let frame = self
            .job_frame(s.obj)
            .and_then(|(fr, map)| self.hip.z(fr, map, 0).map(|z| (fr, z)));
        let mut pre = 0.;
        if let Some((fr, z)) = frame {
            if !self.hip.work.contains(&fr) {
                if self.hip.work.len() == 32 {
                    self.hip.work.remove(0);
                }
                self.hip.work.push(fr);
            }
            if let Some(v) = read::<f32>(z) {
                pre = self.hip.get(fr, v);
                if (t.t[2] - v).abs() >= 1e-4 {
                    pre = 0.;
                }
            }
        } else if self.hip.last == Some(t.t) {
            self.hip.lift = previous_lift;
            return;
        }
        if pre > 0. {
            t.t[2] -= pre;
            write(s.local(root) + 16, t.t);
            self.update(s);
        }
        let legs = self.hip.legs;
        let before = (|| {
            let mut out = [[(Transform {
                q: [0.; 4],
                t: [0.; 3],
                s: [0.; 3],
            }); 3]; 2];
            for k in 0..2 {
                for i in 0..3 {
                    out[k][i] = s.global(legs[k][i])?;
                }
            }
            Some(out)
        })();
        let Some(before) = before else {
            return;
        };
        let hip =
            before[0][0].t[2].min(before[1][0].t[2]) - before[0][2].t[2].min(before[1][2].t[2]);
        let mut cap = f32::MAX;
        let mut length = 0f32;
        for leg in before {
            let a = sub(leg[1].t, leg[0].t);
            let b = sub(leg[2].t, leg[1].t);
            let reach = (len(a) + len(b)) * 0.995;
            let d = sub(leg[2].t, leg[0].t);
            let room = reach * reach - d[0] * d[0] - d[1] * d[1];
            cap = cap.min(if room > 0. { room.sqrt() + d[2] } else { 0. });
            length = length.max(reach);
        }
        if length <= 0.05 {
            return;
        }
        let up = ((hip * (1. + self.hip.off) / length - 0.62) / 0.14).clamp(0., 1.);
        let lift = (self.hip.off * hip * up * up * (3. - 2. * up)).min(cap);
        let lift = previous_lift + (lift - previous_lift).clamp(-0.003, 0.003);
        if !lift.is_finite() || !(0.002..=0.5).contains(&lift) {
            self.hip.lift = 0.;
            self.hip.last = None;
            return;
        }
        t.t[2] += lift;
        write(s.local(root) + 16, t.t);
        self.hip.lift = lift;
        self.hip.last = Some(t.t);
        if let Some((fr, z)) = frame {
            if read::<f32>(z).is_some_and(|v| (v - (t.t[2] - lift + pre)).abs() < 1e-4) {
                write(z, t.t[2]);
                self.hip.record(fr, t.t[2], lift);
            }
        }
        self.update(s);
        for k in 0..2 {
            let [st, sc, sf] = legs[k];
            let Some((qt, qc, ef)) = s
                .global(st)
                .zip(s.global(sc))
                .zip(s.global(sf))
                .map(|((a, b), c)| (a, b, c))
            else {
                continue;
            };
            let a = sub(qc.t, qt.t);
            let b = sub(ef.t, qc.t);
            let tf = sub(before[k][2].t, qt.t);
            let l1 = len(a);
            let l2 = len(b);
            let dist = len(tf);
            if l1 < 1e-3 || l2 < 1e-3 || dist < 1e-3 {
                continue;
            }
            let dir = mul(tf, 1. / dist);
            let dist = dist.min((l1 + l2) * 0.998);
            let mut pole = sub(a, mul(dir, dot(a, dir)));
            if len(pole) < 1e-4 {
                pole = mul(sub(b, mul(dir, dot(b, dir))), -1.);
            }
            let Some(pole) = norm(pole) else {
                continue;
            };
            let x = (l1 * l1 - l2 * l2 + dist * dist) / (2. * dist);
            let y = (l1 * l1 - x * x).max(0.).sqrt();
            let nk = add(mul(dir, x), mul(pole, y));
            let nf = sub(mul(dir, dist), nk);
            let r1 = arc(a, nk);
            let r2 = arc(rot(r1, b), nf);
            let nqt = qm(r1, qt.q);
            let nqc = qm(r2, qm(r1, qc.q));
            let Some(local) = Transform::get(s.local(st)) else {
                continue;
            };
            let parent = qm(qt.q, conj(local.q));
            let q = [
                qm(conj(parent), nqt),
                qm(conj(nqt), nqc),
                qm(conj(nqc), before[k][2].q),
            ];
            if q.iter().flatten().all(|v| v.is_finite()) {
                for (sl, q) in [st, sc, sf].into_iter().zip(q) {
                    write(s.local(sl), q);
                }
            }
        }
        self.update(s);
    }
    #[inline(never)]
    fn job_frame(&self, skel: u64) -> Option<(u64, u64)> {
        use windows_sys::Win32::System::Diagnostics::Debug::{
            CONTEXT, RtlCaptureContext, RtlLookupFunctionEntry, RtlVirtualUnwind,
        };
        let (start, end) = self.hook.as_ref()?.range();
        struct Call {
            start: u64,
            end: u64,
            ret: u64,
            skel: u64,
            frame: u64,
            map: u64,
        }
        unsafe extern "system" fn invoke(p: *mut c_void) {
            let c = unsafe { &mut *(p as *mut Call) };
            let mut ctx: CONTEXT = unsafe { std::mem::zeroed() };
            unsafe { RtlCaptureContext(&mut ctx) };
            for _ in 0..24 {
                let inside = ctx.Rip >= c.start && ctx.Rip < c.end;
                let mut base = 0;
                let rf =
                    unsafe { RtlLookupFunctionEntry(ctx.Rip, &mut base, std::ptr::null_mut()) };
                if rf.is_null() {
                    return;
                }
                let mut data = std::ptr::null_mut();
                let mut frame = 0;
                unsafe {
                    RtlVirtualUnwind(
                        0,
                        base,
                        ctx.Rip,
                        rf,
                        &mut ctx,
                        &mut data,
                        &mut frame,
                        std::ptr::null_mut(),
                    );
                }
                if inside {
                    if ctx.Rip == c.ret
                        && ctx.Rbx == c.skel
                        && ctx.Rsi > 0x10000
                        && ctx.Rdi > 0x10000
                        && ctx.Rsi & 15 == 0
                    {
                        c.frame = ctx.Rsi;
                        c.map = ctx.Rdi;
                    }
                    return;
                }
            }
        }
        let mut c = Call {
            start,
            end,
            ret: self.base + 0x48ab43b,
            skel,
            frame: 0,
            map: 0,
        };
        (unsafe { crate::foreign::invoke(invoke, (&mut c as *mut Call).cast()) } && c.frame != 0)
            .then_some((c.frame, c.map))
    }
}
fn follow(name: &str) -> Option<(usize, f32)> {
    if name.contains("gm_bra_l_") {
        return Some((0, 1.));
    }
    if name.contains("gm_bra_r_") {
        return Some((1, 1.));
    }
    if name.contains("thighbutt") {
        return Some((if name.contains("_l_thighbutt") { 2 } else { 3 }, 1.));
    }
    for (s, i) in [
        ("spine4_lf", 0),
        ("spine5_lf", 0),
        ("spine4_rf", 1),
        ("spine5_rf", 1),
        ("pelvis_lb", 2),
        ("gm_u01_l_thigh01_cb", 2),
        ("gm_l01_l_thigh01_cb", 2),
        ("pelvis_rb", 3),
        ("gm_u01_r_thigh01_cb", 3),
        ("gm_l01_r_thigh01_cb", 3),
    ] {
        if name.contains(s) {
            return Some((i, 0.6));
        }
    }
    None
}
pub fn bind(ped: u64, sh: &Shape, changed: bool) {
    let Some(p) = POSE.get() else {
        return;
    };
    let Ok(mut p) = p.try_lock() else {
        return;
    };
    if !p.valid || p.fault {
        return;
    }
    let off = if sh.stand && sh.own > 0. {
        ((sh.own * sh.size / 100.).min(1.25) / sh.own - 1.).max(0.)
    } else {
        0.
    };
    let active = sh.face.iter().chain(sh.fit.iter()).any(|v| *v != 0.)
        || sh.bounce[0] > 0.
        || sh.bounce[1] > 0.
        || off >= 0.01;
    if !active {
        p.restore();
        p.face.clear();
        p.fit.clear();
        p.bounce.clear();
        p.hip = Hip::default();
        p.skel = None;
        return;
    }
    p.revision |= changed;
    if p.hook.is_none() {
        if Instant::now() < p.next_probe || p.hook_tries >= 4 {
            return;
        }
        p.hook_tries += 1;
        p.next_probe = Instant::now() + Duration::from_secs(5);
        p.hook = Hook::attach(p.base, 0x4da5740, PROLOG, callback);
        if p.hook.is_none() {
            return;
        }
    }
    if off >= 0.01 && !p.jobs_tried {
        p.jobs_tried = true;
        p.copy = Hook::attach(
            p.base,
            0x48adb00,
            &[
                0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83,
                0xec, 0x38,
            ],
            copy_callback,
        );
        p.job = Hook::attach(
            p.base,
            0x48ab3f0,
            &[
                0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0x41,
                0x40,
            ],
            job_callback,
        );
    }
    if p.last_bind.elapsed() < Duration::from_millis(100)
        || (!p.revision && p.last_bind.elapsed() < Duration::from_secs(1))
    {
        return;
    }
    let Some(s) = Skel::open(ped, p.base) else {
        return;
    };
    if p.skel
        .is_some_and(|old| old.obj != s.obj || old.buf != s.buf || old.n != s.n)
    {
        p.restore();
        p.face.clear();
        p.fit.clear();
        p.bounce.clear();
        p.hip = Hip::default();
    }
    p.restore();
    p.skel = Some(s);
    p.bind_face(s, sh);
    p.bind_bounce(s, sh);
    p.bind_fit(s, sh);
    p.bind_hip(s, off);
    p.last_bind = Instant::now();
    p.revision = false;
}
unsafe extern "system" fn callback(skel: u64) {
    let Some(p) = POSE.get() else {
        return;
    };
    let Ok(mut p) = p.try_lock() else {
        return;
    };
    if p.fault {
        return;
    }
    let Some(s) = p.skel.filter(|s| s.obj == skel) else {
        return;
    };
    if read::<u64>(skel) != Some(s.buf) || read::<u32>(skel + 0x1d8) != Some(s.n) {
        return;
    }
    p.hip_pose(s);
    if p.fault {
        return;
    }
    p.face_pose(s);
    if p.fault {
        return;
    }
    let swing = p.bounce_pose(s);
    if p.fault {
        return;
    }
    p.fit_pose(s, swing);
}
unsafe extern "system" fn job_callback(job: u64) {
    let Some(p) = POSE.get() else {
        return;
    };
    let Ok(mut p) = p.try_lock() else {
        return;
    };
    if p.hip.off == 0.
        || p.skel
            .is_none_or(|s| read::<u64>(job + 0x30) != Some(s.obj))
    {
        return;
    }
    p.hip.map = read(job + 0x38).unwrap_or(0);
    p.hip.owner = read(job + 0x40).unwrap_or(0);
}
unsafe extern "system" fn copy_callback(job: u64) {
    let Some(p) = POSE.get() else {
        return;
    };
    let Ok(mut p) = p.try_lock() else {
        return;
    };
    let h = &mut p.hip;
    if h.off == 0.
        || h.owner == 0
        || read::<u64>(job + 0x58) != Some(h.owner)
        || read::<u8>(job + 0x40).is_none_or(|v| v == 0)
    {
        return;
    }
    let Some((to, from, limit)) = read::<u64>(job + 0x28)
        .zip(read::<u64>(job + 0x30))
        .zip(read::<u32>(job + 0x50))
        .map(|((a, b), c)| (a, b, c))
    else {
        return;
    };
    if limit < 16 {
        return;
    }
    let Some((tz, fz)) = h.z(to, h.map, limit).zip(h.z(from, h.map, limit)) else {
        return;
    };
    let Some((vt, vf)) = read::<f32>(tz).zip(read::<f32>(fz)) else {
        return;
    };
    if !vt.is_finite() || !vf.is_finite() {
        return;
    }
    if h.work.contains(&to) {
        let pre = h.get(from, vf);
        let z = if (vt - vf).abs() < 1e-4 { vt - pre } else { vt };
        write(tz, z);
        h.record(to, z, 0.);
    } else if h.work.contains(&from) {
        let pre = h.get(from, vf);
        if (vt - vf).abs() < 1e-4 && pre > 0. {
            h.record(to, vt, pre);
        } else if (0.002..=0.5).contains(&h.lift) {
            let z = vt + h.lift;
            write(tz, z);
            let lift = h.lift;
            h.record(to, z, lift);
        } else {
            h.record(to, vt, 0.);
        }
    } else {
        h.record(to, vt, 0.);
    }
}
