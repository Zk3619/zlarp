use crate::lang::tr;
use crate::locate::Game;
use crate::log;
use crate::mem::{ptr_ok, read, read_bytes};
use crate::scriptthread::{PLAYER_PED_ID, handle_of, native};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub static MODE: AtomicUsize = AtomicUsize::new(0);
pub(crate) const MODES: [(&str, u8); 6] = [
    ("Off", 0),
    ("People", 1),
    ("Vehicles", 2),
    ("People & vehicles", 3),
    ("Loot", 4),
    ("Everything", 7),
];
const PEOPLE: u8 = 1;
const VEHICLES: u8 = 2;
const LOOT: u8 = 4;

fn mask() -> u8 {
    MODES[MODE.load(Ordering::Relaxed) % MODES.len()].1 | visual_mask()
}
fn visual_mask()->u8 {let o=crate::visuals::snapshot();let shared=o.on("radar_on")||o.on("mm_on")||o.on("info_on")&&o.on("info_counts");(if o.on("p_on")||shared {PEOPLE}else{0}) | (if o.on("v_on")||shared{VEHICLES}else{0})}
pub static RANGE: AtomicUsize = AtomicUsize::new(1);
const RANGES: [f32; 4] = [50.0, 100.0, 200.0, 400.0];

const IS_PED_DEAD_OR_DYING: u64 = 0x7736_AFC7_CCE8_2124;
const IS_PED_A_COP: u64 = 0xCC53_2654_BF7A_E433;
const IS_PED_IN_COMBAT: u64 = 0x9959_D871_B7A6_0E03;
const GET_RELATIONSHIP_BETWEEN_PEDS: u64 = 0xF150_8EDE_145A_52C5;
const IS_LAW_ENFORCEMENT_VEHICLE: u64 = 0x1A22_2320_871F_DED3;
const IS_PED_IN_VEHICLE: u64 = 0xD864_4624_5C11_B5F8;
const GET_SCREEN_COORD_FROM_WORLD_COORD: u64 = 0x3374_F139_34AF_2850;

const POLICE: u8 = 1;
const HOSTILE: u8 = 2;
const DEAD: u8 = 4;
const MINE: u8 = 8;

static TAGS: Mutex<Option<HashMap<(u64, u32), u8>>> = Mutex::new(None);
#[allow(clippy::type_complexity)]
static ENTITIES: Mutex<Option<(Instant, u64, u64, Arc<Vec<Ent>>)>> = Mutex::new(None);
type Scan = Option<(u64, Vec<Ent>, HashMap<(u64, u32), u8>, Duration)>;
static SCAN_PENDING: Mutex<Option<mpsc::Receiver<Scan>>> = Mutex::new(None);
static HWND_: AtomicUsize = AtomicUsize::new(0);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn label() -> String {
    format!(
        "{}: {}",
        tr("ESP"),
        tr(MODES[MODE.load(Ordering::Relaxed) % MODES.len()].0)
    )
}

pub fn range_label() -> String {
    format!(
        "{}: {} m",
        tr("ESP range"),
        RANGES[RANGE.load(Ordering::Relaxed) % 4]
    )
}

pub fn cycle() -> String {
    MODE.store(
        (MODE.load(Ordering::Relaxed) + 1) % MODES.len(),
        Ordering::Relaxed,
    );
    label()
}

pub fn prev() -> String {
    MODE.store(
        (MODE.load(Ordering::Relaxed) + MODES.len() - 1) % MODES.len(),
        Ordering::Relaxed,
    );
    label()
}

pub fn prev_range() -> String {
    RANGE.store((RANGE.load(Ordering::Relaxed) + 3) % 4, Ordering::Relaxed);
    range_label()
}

pub fn cycle_range() -> String {
    RANGE.store((RANGE.load(Ordering::Relaxed) + 1) % 4, Ordering::Relaxed);
    range_label()
}

pub(crate) fn is_overlay(h: HWND) -> bool {
    h as usize == HWND_.load(Ordering::Relaxed)
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn f3(b: &[u8], at: usize) -> [f32; 3] {
    let f = |i: usize| f32::from_le_bytes(b[at + 4 * i..at + 4 * i + 4].try_into().unwrap());
    [f(0), f(1), f(2)]
}

fn unpack(b: &[u8], at: usize) -> [f32; 3] {
    let [x, y, z] = f3(b, at);
    let c =
        |i: usize| f32::from(i16::from_le_bytes([b[at + 12 + 2 * i], b[at + 13 + 2 * i]])) * 32.0;
    [x + c(0), y + c(1), z]
}

struct Cam {
    right: [f32; 3],
    fwd: [f32; 3],
    up: [f32; 3],
    pos: [f32; 3],
    t: f32,
    aspect: f32,
}

fn camera(g: &Game) -> Option<Cam> {
    let b = read_bytes(g.base + g.build.offsets.camera, 0x54)?;
    let fov = f32::from_le_bytes(b[0x50..0x54].try_into().unwrap());
    let [w, h]: [i32; 2] = read(g.base + g.build.offsets.render_size)?;
    let aspect = if w > 0 && h > 0 {
        w as f32 / h as f32
    } else {
        16.0 / 9.0
    };
    (1.0..170.0).contains(&fov).then(|| Cam {
        right: f3(&b, 0),
        fwd: f3(&b, 0x10),
        up: f3(&b, 0x20),
        pos: unpack(&b, 0x30),
        t: (fov.to_radians() / 2.0).tan(),
        aspect,
    })
}

fn project(c: &Cam, p: [f32; 3]) -> Option<(f32, f32)> {
    let d = sub(p, c.pos);
    let depth = dot(d, c.fwd);
    (depth > 0.1).then(|| {
        (
            0.5 + 0.5 * dot(d, c.right) / (depth * c.t * c.aspect),
            0.5 - 0.5 * dot(d, c.up) / (depth * c.t),
        )
    })
}

#[derive(Clone)]
struct Ent {
    ptr: u64,
    generation: u32,
    vehicle: bool,
    arch: u64,
    rows: [[f32; 3]; 3],
    pos: [f32; 3],
    handle:[u64;2],
    class:usize,
    health:f32,
    in_vehicle:bool,
    name:String,
}

fn walk(g: &Game, n: u64, skip: u64, from: [f32; 3], range: f32, out: &mut Vec<Ent>) {
    let ptr = |a: u64| read::<u64>(a).filter(|&v| ptr_ok(v)).unwrap_or(0);
    let pool = ptr(g.base + g.build.offsets.entity_pools + n * 8);
    if pool == 0 {
        return;
    }
    let (storage, elem, cap, flags, occ) = (
        ptr(pool),
        u64::from(read::<u32>(pool + 8).unwrap_or(0)),
        read::<u32>(pool + 0xc).unwrap_or(0).min(4096),
        ptr(pool + 0x28),
        read::<u32>(pool + 0x30).unwrap_or(0),
    );
    if storage == 0 || flags == 0 || occ == 0 || !(0x80..=0x4_0000).contains(&elem) {
        return;
    }
    let Some(fl) = read_bytes(flags, cap as usize * 4) else {
        return;
    };
    for (i, f) in fl
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .enumerate()
    {
        let ptr = storage + i as u64 * elem;
        if f & occ != occ || ptr == skip {
            continue;
        }
        let Some(b) = read_bytes(ptr, 0x80) else {
            continue;
        };
        let pos = unpack(&b, 0x70);
        if b[0x30] != n as u8 || dot(sub(pos, from), sub(pos, from)) > range * range {
            continue;
        }
        let arch = u64::from_le_bytes(b[0x20..0x28].try_into().unwrap());
        out.push(Ent {
            ptr,
            generation: f & 0x07fe_0000,
            vehicle: n == 2,
            arch,
            rows: [f3(&b, 0x40), f3(&b, 0x50), f3(&b, 0x60)],
            pos,handle:[0;2],class:0,health:1.,in_vehicle:false,name:String::new(),
        });
    }
}

fn entities(g: &Game) -> Option<(u64, Vec<Ent>)> {
    let mode = mask();
    let me = crate::game::player_ped(g).ok()?;
    let at = crate::game::world_position(me)?;
    let o=crate::visuals::snapshot();
    let range = RANGES[RANGE.load(Ordering::Relaxed) % 4].max(o.n("p_dist") as f32).max(o.n("v_dist") as f32).max(o.range("radar_range")).max(o.range("mm_range"));
    let mut v = Vec::new();
    if mode & PEOPLE != 0 {
        walk(g, 3, me, at, range, &mut v);
    }
    if mode & VEHICLES != 0 {
        walk(g, 2, me, at, range, &mut v);
    }
    Some((me, v))
}

pub fn tick(g: &Game) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if mask() & LOOT == 0 {
        LOOT_SEEN.lock().unwrap().clear();
    }
    if mask() == 0 {
        *TAGS.lock().unwrap() = None;
        *ENTITIES.lock().unwrap() = None;
        *SCAN_PENDING.lock().unwrap() = None;
        return;
    }
    if mask() & LOOT != 0 {
        loot_scan(g);
    }
    if mask() & (PEOPLE | VEHICLES) == 0 {
        *ENTITIES.lock().unwrap() = None;
        *TAGS.lock().unwrap() = None;
        return;
    }
    let pending = SCAN_PENDING.lock().unwrap().take();
    if let Some(rx) = pending {
        match rx.try_recv() {
            Ok(Some((me, ents, tags, took))) => {
                static N: AtomicUsize = AtomicUsize::new(0);
                if N.fetch_add(1, Ordering::Relaxed).is_multiple_of(240) {
                    log!(
                        "esp: classified {} entities in {} us (script thread)",
                        tags.len(),
                        took.as_micros()
                    );
                }
                *TAGS.lock().unwrap() = Some(tags);
                *ENTITIES.lock().unwrap() = Some((Instant::now(), g.base, me, Arc::new(ents)));
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {}
            Err(mpsc::TryRecvError::Empty) => {
                *SCAN_PENDING.lock().unwrap() = Some(rx);
                return;
            }
        }
    }
    {
        let mut l = LAST.lock().unwrap();
        if l.is_some_and(|t| t.elapsed() < Duration::from_millis(250)) {
            return;
        }
        *l = Some(Instant::now());
    }
    let g = *g;
    let rx = crate::scriptthread::try_call_async(move || {
        let t = Instant::now();
        let (me_ptr, mut ents) = entities(&g)?;
        let at=crate::game::world_position(me_ptr)?;
        ents.sort_by(|a,b|dot(sub(a.pos,at),sub(a.pos,at)).total_cmp(&dot(sub(b.pos,at),sub(b.pos,at))));
        let(mut np,mut nv)=(0,0);ents.retain(|e|{let n=if e.vehicle{&mut nv}else{&mut np};*n+=1;*n<=128});
        let guards=crate::people::guards();
        for e in &mut ents {e.handle=handle_of(g.base,e.ptr);let model=read::<u64>(e.arch+0x60).unwrap_or(0);let (class,name)=model_info(model,e.vehicle);e.class=class;e.name=name;e.in_vehicle=!e.vehicle&&native(0xe2da35f466854298,&[e.handle[0],e.handle[1],0,0,0]).is_some_and(|r|r[0]&255!=0);
            if !e.vehicle{if guards.contains(&e.handle){e.class=6;}else if native(0x566d8862467ff9e2,&e.handle).is_some_and(|r|r[0]&255==0){e.class=3;}}
            let hp=native(0x158c3f087dc97878,&e.handle).map_or(0,|r|r[0] as i32);let max=native(0x92e8f3c3ea28a89f,&[e.handle[0],e.handle[1],0]).map_or(100,|r|r[0] as i32);e.health=if max>0{hp as f32/max as f32}else{0.};}

        let me = native(PLAYER_PED_ID, &[])?;
        let yes = |id: u64, a: &[u64]| native(id, a).is_some_and(|r| r[0] & 0xff != 0);
        let tags: HashMap<(u64, u32), u8> = ents
            .iter()
            .map(|e| {
                let h = handle_of(g.base, e.ptr);
                let tag = if e.vehicle {
                    (if yes(IS_LAW_ENFORCEMENT_VEHICLE, &h) {
                        POLICE
                    } else {
                        0
                    }) | if yes(IS_PED_IN_VEHICLE, &[me[0], me[1], h[0], h[1], 0, 0, 0]) {
                        MINE
                    } else {
                        0
                    }
                } else if e.health<=0. || yes(IS_PED_DEAD_OR_DYING, &[h[0], h[1], 1]) {
                    DEAD
                } else {
                    let hostile = yes(IS_PED_IN_COMBAT, &[h[0], h[1], me[0], me[1]])
                        || native(GET_RELATIONSHIP_BETWEEN_PEDS, &[h[0], h[1], me[0], me[1]])
                            .is_some_and(|r| r[0] as u32 == 5);
                    (if yes(IS_PED_A_COP, &h) { POLICE } else { 0 })
                        | if hostile { HOSTILE } else { 0 }
                };
                ((e.ptr, e.generation), tag)
            })
            .collect();
        Some((me_ptr, ents, tags, t.elapsed()))
    });
    if let Some(rx) = rx {
        *SCAN_PENDING.lock().unwrap() = Some(rx);
    }
}

fn cached_entities(g: &Game) -> Option<(u64, Arc<Vec<Ent>>)> {
    ENTITIES
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|(at, base, me, ents)| {
            (*base == g.base && at.elapsed() <= Duration::from_secs(1))
                .then(|| (*me, Arc::clone(ents)))
        })
}

fn model_info(model:u64,vehicle:bool)->(usize,String){
    static PEDS:OnceLock<HashMap<u64,(usize,String)>>=OnceLock::new();
    static CARS:OnceLock<HashMap<u64,(usize,String)>>=OnceLock::new();
    let m=if vehicle{CARS.get_or_init(||crate::props::data_text("vehicles.txt").unwrap_or_default().lines().filter(|l|!l.starts_with('#')).filter_map(|l|{let mut w=l.split_whitespace();let h=u64::from_str_radix(w.next()?,16).ok()?;let name=crate::car::vehicle_label(h).map_or_else(||w.next().unwrap_or_default().replace('_'," "),str::to_string);let c=l.split("category=").nth(1).unwrap_or("");let cat=if c.contains("Motorcycle")||c.contains("Bicycle"){1}else if c=="Helicopters"||c=="Planes"{2}else if c=="Boats"{3}else if c.contains("Emergency")||c.contains("Military"){4}else if c.contains("Trailer")||c.contains("Train"){5}else{0};Some((h,(cat,name)))}).collect())}else{PEDS.get_or_init(||crate::people::model_catalog().iter().flat_map(|(cat,models)|{let class=match cat.as_str(){"Police & Law"=>0,"Gangs"=>1,"Ambient Female"|"Ambient Male"|"Service & Workers"=>2,"Animals"=>3,"Story Characters"|"Player & Protagonists"=>4,_=>5};models.iter().map(move|(name,hash)|(*hash,(class,name.clone())))}).collect())};m.get(&model).cloned().unwrap_or_else(||(if vehicle{0}else{5},format!("{model:016X}")))
}
fn vehicle_name(hash: u64) -> Option<&'static str> {
    crate::car::vehicle_label(hash)
}

fn screen_box(c: &Cam, e: &Ent, w: f32, h: f32) -> Option<RECT> {
    let bx = read_bytes(e.arch + 0x30, 0x1c).filter(|_| ptr_ok(e.arch));
    let (mut lo, mut hi) = bx.map_or(([-0.4, -0.4, -1.0], [0.4, 0.4, 1.0]), |b| {
        (f3(&b, 0), f3(&b, 0x10))
    });
    if !(0..3)
        .all(|i| lo[i].is_finite() && hi[i].is_finite() && lo[i] < hi[i] && hi[i] - lo[i] < 60.0)
    {
        (lo, hi) = ([-0.4, -0.4, -1.0], [0.4, 0.4, 1.0]);
    }
    if !e.vehicle {
        (lo[0], hi[0], lo[1], hi[1]) = (-0.3, 0.3, -0.25, 0.25);
    }
    let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for k in 0..8 {
        let o = [
            if k & 1 == 0 { lo[0] } else { hi[0] },
            if k & 2 == 0 { lo[1] } else { hi[1] },
            if k & 4 == 0 { lo[2] } else { hi[2] },
        ];
        let p: [f32; 3] = std::array::from_fn(|i| {
            e.pos[i] + e.rows[0][i] * o[0] + e.rows[1][i] * o[1] + e.rows[2][i] * o[2]
        });
        let (x, y) = project(c, p)?;
        (l, t, r, b) = (l.min(x * w), t.min(y * h), r.max(x * w), b.max(y * h));
    }
    (r > 0.0 && b > 0.0 && l < w && t < h && r - l < w).then(|| RECT {
        left: l as i32,
        top: t as i32,
        right: r as i32 + 1,
        bottom: b as i32 + 1,
    })
}

pub fn check(g: &Game) -> String {
    let g = *g;
    let aspect = crate::shot::game_window()
        .map(|gw| {
            let mut r: RECT = unsafe { std::mem::zeroed() };
            unsafe { GetClientRect(gw, &mut r) };
            r.right as f32 / r.bottom.max(1) as f32
        })
        .unwrap_or(16.0 / 9.0);
    crate::scriptthread::call(move || {
        let cam = camera(&g).ok_or("no camera")?;
        let mut ents = Vec::new();
        let me = crate::game::player_ped(&g).map_err(|_| "no player")?;
        let at = crate::game::world_position(me).ok_or("no player")?;
        walk(&g, 3, 0, at, 60.0, &mut ents);
        walk(&g, 2, 0, at, 60.0, &mut ents);
        let mut out = vec![format!(
            "window aspect {aspect:.3}, render aspect {:.3}",
            cam.aspect
        )];
        for e in ents.iter().take(10) {
            let (mut x, mut y) = (-2.0f32, -2.0f32);
            let v = crate::scriptthread::v3(e.pos);
            let ok = native(
                GET_SCREEN_COORD_FROM_WORLD_COORD,
                &[
                    v[0],
                    v[1],
                    &mut x as *mut f32 as u64,
                    &mut y as *mut f32 as u64,
                ],
            )
            .map(|r| r[0] & 0xff);
            let ours = project(&cam, e.pos);
            out.push(format!(
                "{:#x} {} game {ok:?} ({x:.4}, {y:.4}) ours {:.4?}",
                e.ptr,
                if e.vehicle { "veh" } else { "ped" },
                ours
            ));
        }
        Ok::<_, &str>(out.join("\n"))
    })
    .map_or_else(
        || "no script thread".into(),
        |r| r.unwrap_or_else(str::to_string),
    )
}

struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    font: HFONT,
    px: *mut u32,
    w: i32,
    h: i32,
    drawn: Vec<RECT>,
}

impl Surface {
    unsafe fn new(w: i32, h: i32) -> Option<Surface> {
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(std::ptr::null_mut(), screen);
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bmp);
            let face: Vec<u16> = crate::lang::font("Segoe UI").encode_utf16().chain([0]).collect();
            let font = CreateFontW(
                -(h * [14,17,21][crate::visuals::snapshot().n("text_size") as usize] / 1080).max(12),
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                0,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                0,
                face.as_ptr(),
            );
            SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT as i32);
            Some(Surface {
                dc,
                bmp,
                old,
                font,
                px: bits.cast(),
                w,
                h,
                drawn: Vec::new(),
            })
        }
    }

    fn fill(&mut self, r: &RECT, c: u32) {
        let (l, t, rr, b) = (
            r.left.clamp(0, self.w),
            r.top.clamp(0, self.h),
            r.right.clamp(0, self.w),
            r.bottom.clamp(0, self.h),
        );
        if rr <= l {
            return;
        }
        for y in t..b {
            let row = unsafe {
                std::slice::from_raw_parts_mut(self.px.add((y * self.w) as usize), self.w as usize)
            };
            row[l as usize..rr as usize].fill(c);
        }
    }

    fn frame(&mut self, r: &RECT, k: i32, c: u32) {
        let c = if c>>24==0{c|0xff00_0000}else{c};
        for e in [
            RECT {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.top + k,
            },
            RECT {
                left: r.left,
                top: r.bottom - k,
                right: r.right,
                bottom: r.bottom,
            },
            RECT {
                left: r.left,
                top: r.top,
                right: r.left + k,
                bottom: r.bottom,
            },
            RECT {
                left: r.right - k,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            },
        ] {
            self.fill(&e, c);
        }
        self.drawn.push(*r);
    }

    fn text(&mut self, x: i32, y: i32, s: &str, c: u32) -> RECT {
        let w: Vec<u16> = s.encode_utf16().collect();
        let mut sz = SIZE { cx: 0, cy: 0 };
        unsafe { GetTextExtentPoint32W(self.dc, w.as_ptr(), w.len() as i32, &mut sz) };
        let pad = sz.cy / 6;
        let r = RECT {
            left: x - sz.cx / 2 - pad,
            top: y,
            right: x + sz.cx / 2 + pad + 1,
            bottom: y + sz.cy,
        };
        self.fill(&r, 0xa000_0000);
        unsafe {
            SetTextColor(self.dc, (c >> 16) | (c & 0xff00) | ((c & 0xff) << 16));
            TextOutW(self.dc, r.left + pad, r.top, w.as_ptr(), w.len() as i32);
            GdiFlush();
        }
        let (l, t, rr, b) = (
            r.left.max(0),
            r.top.max(0),
            r.right.min(self.w),
            r.bottom.min(self.h),
        );
        for y in t..b {
            for x in l..rr {
                let p = unsafe { &mut *self.px.add((y * self.w + x) as usize) };
                if *p & 0x00ff_ffff != 0 {
                    *p |= 0xff00_0000;
                }
            }
        }
        self.drawn.push(r);
        r
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteObject(self.font);
            DeleteDC(self.dc);
        }
    }
}

fn union(rs: &[RECT]) -> Option<RECT> {
    rs.iter().copied().reduce(|a, b| RECT {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    })
}

unsafe fn render(g: &Game, h: HWND, s: &mut Surface, origin: POINT, full: bool) {
    let old = std::mem::take(&mut s.drawn);
    for r in &old {
        s.fill(r, 0);
    }
    let (w, hh) = (s.w as f32, s.h as f32);
    let k = (s.h / 540).max(1);
    if let (Some(cam), Some((me, ents))) = (camera(g), cached_entities(g)) {
        let at = crate::game::world_position(me).unwrap_or(cam.pos);
        for l in LOOT_SEEN.lock().unwrap().iter() {
            let Some((x, y)) = project(&cam, l.pos) else {
                continue;
            };
            let (x, y) = ((x * w) as i32, (y * hh) as i32);
            let r = RECT {
                left: x - 3 * k,
                top: y - 3 * k,
                right: x + 3 * k,
                bottom: y + 3 * k,
            };
            if r.right < 0 || r.bottom < 0 || r.left > s.w || r.top > s.h {
                continue;
            }
            s.frame(&r, k, l.colour);
            let d = dot(sub(l.pos, at), sub(l.pos, at)).sqrt();
            s.text(x, r.bottom + k, &format!("{}  {d:.0} m", l.label), l.colour);
        }
        draw_visuals(g,s,&cam,at,&ents,k);
    }else if let Some(cam)=camera(g){draw_visuals(g,s,&cam,cam.pos,&[],k);}
    if let Some(cam)=camera(g) {
        for(pos,label)in crate::inspector::markers(){if let Some((x,y))=project(&cam,pos){let(x,y)=((x*w)as i32,(y*hh)as i32);if x<0||y<0||x>s.w||y>s.h{continue}let size=if label.is_empty(){2*k}else{5*k};s.frame(&RECT{left:x-size,top:y-size,right:x+size,bottom:y+size},k,0xf0c674);if !label.is_empty(){s.text(x,y-20*k,&label,0xf0c674);}}}
    }

    let dirty = if full {
        Some(RECT {
            left: 0,
            top: 0,
            right: s.w,
            bottom: s.h,
        })
    } else {
        union(&[old, s.drawn.clone()].concat())
    };
    let Some(mut dirty) = dirty else { return };
    dirty = RECT {
        left: dirty.left.max(0),
        top: dirty.top.max(0),
        right: dirty.right.min(s.w),
        bottom: dirty.bottom.min(s.h),
    };
    if dirty.right <= dirty.left || dirty.bottom <= dirty.top {
        return;
    }
    unsafe {
        let size = SIZE { cx: s.w, cy: s.h };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            hdcDst: std::ptr::null_mut(),
            pptDst: &origin,
            psize: &size,
            hdcSrc: s.dc,
            pptSrc: &src,
            crKey: 0,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: &dirty,
        };
        UpdateLayeredWindowIndirect(h, &info);
    }
}

fn run(g: Game) {
    unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let class: Vec<u16> = "zlarp_trainer_esp".encode_utf16().chain([0]).collect();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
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
            64,
            64,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            inst,
            std::ptr::null(),
        );
        if h.is_null() {
            UnregisterClassW(class.as_ptr(), inst);
            return log!("esp: overlay window not created");
        }
        HWND_.store(h as usize, Ordering::Relaxed);
        let mut surface: Option<Surface> = None;
        let mut font_size = -1;
        let (mut shown, mut gw, mut looked) =
            (false, None, Instant::now() - Duration::from_secs(5));
        let (mut frames, mut spent, mut since) = (0u32, Duration::ZERO, Instant::now());
        loop {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            let o=crate::visuals::snapshot();
            SetWindowDisplayAffinity(h,if o.on("capture"){0x11}else{0});
            let on = !crate::cpp_backend::enabled() && (mask() != 0 || crate::visuals::active() || crate::inspector::has_marker()) && crate::game_focused() && (!crate::addons::clean_mode() || o.on("clean"));
            if !on {
                if shown {
                    ShowWindow(h, SW_HIDE);
                    shown = false;
                }
                surface = None;
                if !crate::nap(Duration::from_millis(200)) {
                    break;
                }
                continue;
            }
            if looked.elapsed() > Duration::from_secs(1) {
                gw = crate::shot::game_window();
                looked = Instant::now();
                SetWindowPos(
                    h,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                );
            }
            let Some(gw) = gw else {
                if !crate::nap(Duration::from_millis(200)) {
                    break;
                }
                continue;
            };
            let t = Instant::now();
            let mut r: RECT = std::mem::zeroed();
            GetClientRect(gw, &mut r);
            let mut o = POINT { x: 0, y: 0 };
            ClientToScreen(gw, &mut o);
            let desired_font=crate::visuals::snapshot().n("text_size");
            let fresh = font_size != desired_font || surface
                .as_ref()
                .is_none_or(|s| s.w != r.right || s.h != r.bottom);
            if fresh && r.right > 0 && r.bottom > 0 {
                surface = Surface::new(r.right, r.bottom);
                font_size=desired_font;
            }
            if let Some(s) = surface.as_mut() {
                render(&g, h, s, o, fresh);
                if !shown {
                    ShowWindow(h, SW_SHOWNOACTIVATE);
                    shown = true;
                }
            }
            (frames, spent) = (frames + 1, spent + t.elapsed());
            if since.elapsed() > Duration::from_secs(30) {
                log!(
                    "esp: {frames} frames in {:.0} s, {:.2} ms each (overlay thread)",
                    since.elapsed().as_secs_f32(),
                    spent.as_secs_f64() * 1000.0 / f64::from(frames.max(1))
                );
                (frames, spent, since) = (0, Duration::ZERO, Instant::now());
            }
            if !crate::nap(Duration::from_millis(15)) {
                break;
            }
        }
        drop(surface);
        HWND_.store(0, Ordering::Relaxed);
        DestroyWindow(h);
        UnregisterClassW(class.as_ptr(), inst);
    }
}

pub fn install(g: &Game) {
    let g = *g;
    *THREAD.lock().unwrap() = Some(std::thread::spawn(move || run(g)));
}

pub fn remove() {
    if let Some(t) = THREAD.lock().unwrap().take() {
        let _ = t.join();
    }
}

pub fn command(g: &Game, a: &[&str]) -> String {
    match a.first().copied() {
        Some("check") => check(g),
        Some(n) => {
            MODE.store(
                n.parse::<usize>().unwrap_or(0) % MODES.len(),
                Ordering::Relaxed,
            );
            label()
        }
        None => {
            let t = TAGS.lock().unwrap();
            let n = |bit: u8| {
                t.as_ref()
                    .map_or(0, |t| t.values().filter(|&&v| v & bit != 0).count())
            };
            let loot: Vec<String> = LOOT_SEEN
                .lock()
                .unwrap()
                .iter()
                .map(|l| l.label.clone())
                .collect();
            format!(
                "{} / {}: {} classified, police {}, hostile {}, dead {}, mine {}; loot {}: {}",
                label(),
                range_label(),
                t.as_ref().map_or(0, HashMap::len),
                n(POLICE),
                n(HOSTILE),
                n(DEAD),
                n(MINE),
                loot.len(),
                loot.join(", ")
            )
        }
    }
}

const OBJECT_POOL: u64 = 4;
const LOOT_CAP: usize = 40;
const IS_ENTITY_ATTACHED: u64 = 0x40A6_3F48_1195_29C5;
const IS_ENTITY_VISIBLE: u64 = 0x805B_FB35_0036_9134;

struct Loot {
    pos: [f32; 3],
    label: String,
    colour: u32,
}

static LOOT_SEEN: Mutex<Vec<Loot>> = Mutex::new(Vec::new());

fn loot_kind(weapon: bool, hash: u64) -> Option<(String, u32)> {
    static WEAPONS: OnceLock<HashMap<u64, String>> = OnceLock::new();
    static PROPS: OnceLock<HashMap<u64, (&'static str, u32)>> = OnceLock::new();
    let names = |file: &str| -> Vec<(u64, String, f32)> {
        crate::props::data_text(file)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| {
                let mut w = l.split(' ');
                let h = u64::from_str_radix(w.next()?, 16).ok()?;
                let n = w.next()?.to_string();
                let size = w.next().map_or(0.0, |s| {
                    s.split('x')
                        .filter_map(|x| x.parse::<f32>().ok())
                        .fold(0.0, f32::max)
                });
                Some((h, n, size))
            })
            .collect()
    };
    if weapon {
        let name = WEAPONS
            .get_or_init(|| {
                names("weapon-models.txt")
                    .into_iter()
                    .map(|(h, n, _)| (h, n))
                    .collect()
            })
            .get(&hash);
        return weapon_label(name.map(String::as_str)).map(|l| (l, 0xff7406));
    }
    PROPS
        .get_or_init(|| {
            names("names.txt")
                .into_iter()
                .filter(|(_, _, size)| *size < 1.0)
                .filter_map(|(h, n, _)| prop_label(&n).map(|l| (h, l)))
                .collect()
        })
        .get(&hash)
        .map(|&(l, c)| (l.to_string(), c))
}

fn weapon_label(name: Option<&str>) -> Option<String> {
    let Some(n) = name else {
        return Some("weapon".into());
    };
    let t: Vec<&str> = n.trim_start_matches("w_").split('_').collect();
    let class = match t.first().copied()? {
        "ar" => "rifle",
        "pi" => "pistol",
        "rv" => "revolver",
        "sg" => "shotgun",
        "smg" => "SMG",
        "sr" => "sniper",
        "mg" => "MG",
        "lr" => "launcher",
        "tr" => "rifle",
        "ex" => return Some(t.get(1).copied().unwrap_or("throwable").to_string()),
        "me" => return Some(t.get(1).copied().unwrap_or("melee").to_string()),
        "ammo" => return Some("ammo".into()),
        _ => return None,
    };
    (t.len() == 3).then(|| format!("{class} ({})", t[1]))
}

fn prop_label(n: &str) -> Option<(&'static str, u32)> {
    let has = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if has(&["cash", "money", "dollar", "banknote"]) {
        Some(("cash", 0x40ff60))
    } else if has(&[
        "coke", "weed", "meth", "drug", "molly", "heroin", "crack", "pills",
    ]) {
        Some(("drugs", 0xff20d9))
    } else if n.contains("pickup") {
        Some(("pickup", 0x40eeff))
    } else {
        None
    }
}

fn loot_scan(g: &Game) {
    let ptr = |a: u64| read::<u64>(a).filter(|&v| ptr_ok(v)).unwrap_or(0);
    let Some(at) = crate::game::player_ped(g)
        .ok()
        .and_then(crate::game::world_position)
    else {
        return;
    };
    let range = RANGES[RANGE.load(Ordering::Relaxed) % 4];
    let pool = ptr(g.base + g.build.offsets.entity_pools + OBJECT_POOL * 8);
    let (storage, elem, cap, flags, occ) = (
        ptr(pool),
        u64::from(read::<u32>(pool + 8).unwrap_or(0)),
        read::<u32>(pool + 0xc).unwrap_or(0).min(40_000),
        ptr(pool + 0x28),
        read::<u32>(pool + 0x30).unwrap_or(0),
    );
    if pool == 0 || storage == 0 || flags == 0 || occ == 0 || !(0x80..=0x1000).contains(&elem) {
        return;
    }
    let Some(fl) = read_bytes(flags, cap as usize * 4) else {
        return;
    };
    let fl: Vec<u32> = fl
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    let weapon_vt = g.base + g.build.offsets.weapon_model_vt;
    #[allow(clippy::type_complexity)]
    let mut found: Vec<(f32, usize, u32, u64, [f32; 3], String, u32)> = Vec::new();
    const BLOCK: usize = 64;
    for b0 in (0..fl.len()).step_by(BLOCK) {
        let n = BLOCK.min(fl.len() - b0);
        if !fl[b0..b0 + n].iter().any(|&f| f & occ == occ) {
            continue;
        }
        let Some(buf) = read_bytes(storage + b0 as u64 * elem, n * elem as usize) else {
            continue;
        };
        for i in 0..n {
            if fl[b0 + i] & occ != occ {
                continue;
            }
            let e = &buf[i * elem as usize..][..0x80];
            let pos = unpack(e, 0x70);
            let d2 = dot(sub(pos, at), sub(pos, at));
            if !matches!(
                d2.partial_cmp(&(range * range)),
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            ) {
                continue;
            }
            let arch = u64::from_le_bytes(e[0x20..0x28].try_into().unwrap());
            if !ptr_ok(arch) {
                continue;
            }
            let (Some(vt), Some(hash)) = (read::<u64>(arch), read::<u64>(arch + 0x60)) else {
                continue;
            };
            if let Some((label, colour)) = loot_kind(vt == weapon_vt, hash) {
                found.push((
                    d2,
                    b0 + i,
                    fl[b0 + i],
                    storage + (b0 + i) as u64 * elem,
                    pos,
                    label,
                    colour,
                ));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(LOOT_CAP);
    let keep: Vec<bool> = if crate::toggles::dev_off(crate::toggles::DEV_LOOT) || found.is_empty() {
        vec![true; found.len()]
    } else {
        let g = *g;
        let check: Vec<(u64, u32, u64)> = found
            .iter()
            .map(|f| (flags + f.1 as u64 * 4, f.2, f.3))
            .collect();
        crate::scriptthread::call(move || {
            let yes = |id: u64, h: [u64; 2]| native(id, &h).is_some_and(|r| r[0] & 0xff != 0);
            check
                .iter()
                .map(|&(fa, f, e)| {
                    if read::<u32>(fa) != Some(f) {
                        return false;
                    }
                    let h = handle_of(g.base, e);
                    h[0] != 0 && !yes(IS_ENTITY_ATTACHED, h) && yes(IS_ENTITY_VISIBLE, h)
                })
                .collect()
        })
        .unwrap_or_default()
    };
    let loot = found
        .into_iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|((_, _, _, _, pos, label, colour), _)| Loot { pos, label, colour })
        .collect();
    *LOOT_SEEN.lock().unwrap() = loot;
}

#[cfg(test)]
mod tests {
    #[test]
    fn loot_labels() {
        use super::{prop_label, weapon_label};
        assert_eq!(
            weapon_label(Some("w_pi_duke_01")).as_deref(),
            Some("pistol (duke)")
        );
        assert_eq!(weapon_label(Some("w_ar_kozlov_01_mag_01")), None);
        assert_eq!(weapon_label(Some("w_ammo_9mm_01")).as_deref(), Some("ammo"));
        assert_eq!(
            weapon_label(Some("w_me_knife_01")).as_deref(),
            Some("knife")
        );
        assert_eq!(weapon_label(Some("w_kit_binoculars_01")), None);
        assert_eq!(weapon_label(None).as_deref(), Some("weapon"));
        assert_eq!(
            prop_label("prop_am_com_cash_pile_pocket_01d").map(|x| x.0),
            Some("cash")
        );
        assert_eq!(
            prop_label("prop_am_com_drugs_coke_bagged_07a").map(|x| x.0),
            Some("drugs")
        );
        assert_eq!(prop_label("prop_chair_01"), None);
    }
}

#[derive(Clone,Default)]
struct Telemetry{wp:Option<[f32;3]>,at:[f32;3],heading:f32,speed:f32,hour:u32,minute:u32,fps:f32,wanted:i32,aiming:bool}
static TELEMETRY:Mutex<Telemetry>=Mutex::new(Telemetry{wp:None,at:[0.;3],heading:0.,speed:0.,hour:0,minute:0,fps:0.,wanted:0,aiming:false});
struct MapBlip{entity:[u64;2],generation:u32,id:u32,look:(i32,i32,bool,i32),pinned:bool}
static BLIPS:Mutex<Vec<MapBlip>>=Mutex::new(Vec::new());
fn remove_blip(id:u32){#[repr(align(16))]struct Cell([u64;2]);let mut c=Cell([id as u64,0]);native(0xb8555ab50d3c3625,&[c.0.as_mut_ptr() as u64]);}
pub fn shutdown(){let blips=std::mem::take(&mut *BLIPS.lock().unwrap());crate::scriptthread::call(move||{for b in blips{remove_blip(b.id);}});}
pub fn script_tick(){
    let o=crate::visuals::snapshot();let clean=crate::addons::clean_mode()&&!o.on("clean");
    if !o.on("mm_on")||clean{let mut bs=BLIPS.lock().unwrap();for b in bs.drain(..).take(256){remove_blip(b.id);} }
    if !crate::visuals::active(){return}
    static NEXT:Mutex<Option<Instant>>=Mutex::new(None);let now=Instant::now();let due={let mut t=NEXT.lock().unwrap();if t.is_none_or(|t|now>=t){*t=Some(now+Duration::from_millis(250));true}else{false}};
    if due{if let Some(p)=native(PLAYER_PED_ID,&[]){let h=[p[0],p[1]];let player=native(0x26a8372bb81c7a4f,&[]).map_or(0,|r|r[0]);let wp=if native(crate::scriptthread::IS_WAYPOINT_ACTIVE,&[]).is_some_and(|r|r[0]&255!=0){native(crate::scriptthread::GET_WAYPOINT_COORDS,&[]).map(|r|crate::scriptthread::to_v3(&r))}else{None};let at=native(0x6c660bb25792a0f9,&[h[0],h[1],1]).map_or([0.;3],|r|crate::scriptthread::to_v3(&r));let speed=native(0x5acc207e04945aef,&h).map_or(0.,|r|f32::from_bits(r[0] as u32));let heading=native(0x91d0aaf83dcf226a,&h).map_or(0.,|r|f32::from_bits(r[0] as u32));let dt=native(0xeb31c3c7a18dfdd6,&[]).map_or(0.,|r|f32::from_bits(r[0] as u32));*TELEMETRY.lock().unwrap()=Telemetry{wp,at,speed,heading,hour:native(0x3d4e6e6637d30df7,&[]).map_or(0,|r|r[0] as u32),minute:native(0x47dc2440b1e9ddce,&[]).map_or(0,|r|r[0] as u32),fps:if dt>0.&&dt.is_finite(){1./dt}else{0.},wanted:crate::wanted::crime_tier(h) as i32,aiming:native(0xb41e31626c906982,&[player]).is_some_and(|r|r[0]&255!=0)};}}
    if !o.on("mm_on")||clean{return}
    let Some((_,ents))=ENTITIES.lock().unwrap().as_ref().filter(|(t,_,_,_)|t.elapsed()<Duration::from_secs(1)).map(|(_,_,m,e)|(*m,Arc::clone(e)))else{return};
    let tags=TAGS.lock().unwrap().clone().unwrap_or_default();let meta=TELEMETRY.lock().unwrap().clone();let mut want=Vec::new();let(mut np,mut nv)=(0,0);
    let mut order:Vec<_>=ents.iter().collect();order.sort_by_key(|e|{let tag=tags.get(&(e.ptr,e.generation)).copied().unwrap_or(0);if tag&(HOSTILE|POLICE)!=0||!e.vehicle&&e.class==6{0}else{1}});
    for e in order{let t=tags.get(&(e.ptr,e.generation)).copied().unwrap_or(0);if t&MINE!=0||dot(sub(e.pos,meta.at),sub(e.pos,meta.at)).sqrt()>o.range("mm_range"){continue}let dead=t&DEAD!=0||e.health<=0.;let kind=if e.vehicle{if !o.on("mm_vehs")||nv>=o.n("mm_maxv")||dead&&!o.on("mm_wreck"){continue}nv+=1;if dead{8}else if t&HOSTILE!=0{7}else if t&POLICE!=0{6}else{5}}else{if !o.on("mm_peds")||np>=o.n("mm_maxp")||!o.on(&format!("p_cat{}",e.class))||dead&&!o.on("mm_dead")||o.on("mm_hostile")&&t&HOSTILE==0||e.in_vehicle&&o.on("mm_vehs"){continue}np+=1;if dead{4}else if t&HOSTILE!=0{2}else if e.class==6{3}else if t&POLICE!=0||e.class==0{1}else{0}};let look=(o.n(&format!("mm_style{kind}")),o.n(&format!("mm_icon{kind}")),o.on(&format!("mm_pulse{kind}")),o.n("mm_size"));want.push((e,look));}
    let mut bs=BLIPS.lock().unwrap();if !due{for b in bs.iter().filter(|b|!b.pinned).take(32){if let Some(e)=ents.iter().find(|e|e.handle==b.entity&&e.generation==b.generation){let p=crate::game::world_position(e.ptr).unwrap_or(e.pos);let v=crate::scriptthread::v3(p);native(0x1dc2b631b0098b0a,&[b.id as u64,v[0],v[1]]);}}return}let mut removed=0;let mut i=0;while i<bs.len(){let b=&bs[i];let found=want.iter().any(|(e,l)|e.handle==b.entity&&e.generation==b.generation&&*l==b.look);let exists=native(0xbf7f4c4e327d05e8,&[b.id as u64]).is_some_and(|r|r[0]&255!=0);if !found||!exists{let b=bs.swap_remove(i);if exists{remove_blip(b.id)}removed+=1;if removed>=8{break}}else{i+=1;}}
    for b in bs.iter().filter(|b|!b.pinned).take(32){if let Some((e,_))=want.iter().find(|(e,_)|e.handle==b.entity){let p=crate::game::world_position(e.ptr).unwrap_or(e.pos);let v=crate::scriptthread::v3(p);native(0x1dc2b631b0098b0a,&[b.id as u64,v[0],v[1]]);}}
    let mut made=0;for(e,look)in want{if bs.iter().any(|b|b.entity==e.handle&&b.generation==e.generation){continue}if made>=4{break}made+=1;if !native(0xd1f0e9882bd42914,&e.handle).is_some_and(|r|r[0]&255!=0){continue}let style=crate::garage::joaat(crate::visuals::BLIP_STYLES[look.0 as usize]);let v=crate::scriptthread::v3(e.pos);let Some(id)=native(0x09692ffdaab262ac,&[style as u64,v[0],v[1]]).map(|r|r[0] as u32).filter(|id|*id!=0&&*id!=u32::MAX)else{continue};let mut id=id;let pin=native(0x62918ced7cbc0752,&[id as u64,e.handle[0],e.handle[1],0x48c76438,0,1]).map(|r|r[0] as u32).filter(|v|*v!=0&&*v!=u32::MAX);if let Some(got)=pin{id=got;}let mut icon=look.1 as usize;if icon==3{icon=match e.class{3=>6,2=>7,_=>4};}if icon!=0{let h=crate::garage::joaat(crate::visuals::BLIP_ICONS[icon]);native(0xf812ada38b08b2cd,&[id as u64,h as u64,0]);}native(0x84d05da82c78bbe9,&[id as u64,(look.3 as f32/100.).to_bits() as u64]);if look.2{native(0x40e921d099d2c9b5,&[id as u64,crate::garage::joaat("blip_modifier_pulse_forever") as u64]);}native(0x028f05b3db4cb0fa,&[id as u64,3]);bs.push(MapBlip{entity:e.handle,generation:e.generation,id,look,pinned:pin.is_some()});}
}
impl Surface{
 fn line(&mut self,a:(i32,i32),b:(i32,i32),thick:i32,c:u32){let dx=(b.0-a.0)as f32;let dy=(b.1-a.1)as f32;let steps=dx.abs().max(dy.abs()).min((self.w+self.h)as f32).max(1.)as i32;for i in 0..=steps{let t=i as f32/steps as f32;let x=a.0+(dx*t)as i32;let y=a.1+(dy*t)as i32;self.fill(&RECT{left:x,top:y,right:x+thick,bottom:y+thick},c);}self.drawn.push(RECT{left:a.0.min(b.0)-thick,top:a.1.min(b.1)-thick,right:a.0.max(b.0)+thick+1,bottom:a.1.max(b.1)+thick+1});}
 fn box_corners(&mut self,r:RECT,k:i32,c:u32){let dx=(r.right-r.left)/4;let dy=(r.bottom-r.top)/4;for(x,sx)in[(r.left,1),(r.right,-1)]{for(y,sy)in[(r.top,1),(r.bottom,-1)]{self.line((x,y),(x+dx*sx,y),k,c);self.line((x,y),(x,y+dy*sy),k,c);}}}
 fn arrow(&mut self,cam:&Cam,p:[f32;3],c:u32,k:i32){let d=sub(p,cam.pos);let x=dot(d,cam.right);let y=-dot(d,cam.fwd);let len=x.hypot(y);if len<0.01{return}let r=(self.h as f32*0.42).min(self.w as f32*0.42);let(x,y)=(x/len,y/len);let at=((self.w as f32/2.+x*r)as i32,(self.h as f32/2.+y*r)as i32);for sign in[-1.,1.]{let b=(at.0+((-x*12.+sign*y*7.)*k as f32)as i32,at.1+((-y*12.-sign*x*7.)*k as f32)as i32);self.line(at,b,k,c);}}
}
fn draw_visuals(g:&Game,s:&mut Surface,cam:&Cam,at:[f32;3],ents:&[Ent],k:i32){
 let o=crate::visuals::snapshot();let meta=TELEMETRY.lock().unwrap().clone();let tags=TAGS.lock().unwrap().clone().unwrap_or_default();let legacy=MODES[MODE.load(Ordering::Relaxed)%MODES.len()].1;let mut counts=[0;2];
 let mut order:Vec<_>=ents.iter().collect();order.sort_by(|a,b|dot(sub(a.pos,at),sub(a.pos,at)).total_cmp(&dot(sub(b.pos,at),sub(b.pos,at))));
 for e in &order{let t=tags.get(&(e.ptr,e.generation)).copied().unwrap_or(0);if t&MINE!=0{continue}let p=if e.vehicle{"v"}else{"p"};let advanced=o.on(&format!("{p}_on"));if !advanced&&legacy&if e.vehicle{VEHICLES}else{PEOPLE}==0{continue}let d=dot(sub(e.pos,at),sub(e.pos,at)).sqrt();let range=if advanced{o.n(&format!("{p}_dist"))as f32}else{RANGES[RANGE.load(Ordering::Relaxed)%4]};if d>range{continue}let n=usize::from(e.vehicle);if advanced{if counts[n]>=o.n(&format!("{p}_max")){continue}if !o.on(&format!("{p}_cat{}",e.class)){continue}if !e.vehicle&&(t&DEAD!=0&&!o.on("p_dead")||e.in_vehicle&&!o.on("p_inveh")||o.on("p_hostile")&&t&HOSTILE==0){continue}}counts[n]+=1;
 let colour=if t&DEAD!=0{crate::visuals::colour(10)}else if t&HOSTILE!=0{crate::visuals::colour(o.n("hostile_color"))}else if e.vehicle{crate::visuals::colour(o.n("v_color"))}else{crate::visuals::colour(o.n(&format!("p_color{}",e.class)))};
 let drawn_start=s.drawn.len();let Some(r)=screen_box(cam,e,s.w as f32,s.h as f32)else{if !e.vehicle&&advanced&&o.on("p_arrows"){s.arrow(cam,e.pos,colour,k);}continue};
 let thick=k*o.n("thick").max(1);let box_style=if advanced{o.n(&format!("{p}_box"))}else{1};if box_style>0{if o.on("outline"){let outer=RECT{left:r.left-1,top:r.top-1,right:r.right+1,bottom:r.bottom+1};if box_style==2{s.box_corners(outer,thick+2,0x010101)}else{s.frame(&outer,thick+2,0x010101);}}if box_style==2{s.box_corners(r,thick,colour)}else{s.frame(&r,thick,colour)}}
 let cx=(r.left+r.right)/2;let mut label=Vec::new();if !advanced||o.on(&format!("{p}_name")){label.push(crate::lang::text(&e.name));}if !e.vehicle&&advanced&&o.on("p_type"){label.push(tr(["Police","Gang","Civilian","Animal","Story","Other Peds","Bodyguards"][e.class]).into());}if t&HOSTILE!=0{label.push(tr("Hostile").into());}if !advanced||o.on(&format!("{p}_distance")){label.push(format!("{d:.0} m"));}if !label.is_empty(){s.text(cx,r.bottom+k,&label.join(" · "),colour);}
 if advanced&&o.on(&format!("{p}_health")){let h=(r.bottom-r.top).max(0);let bg=RECT{left:r.left-5*k,top:r.top,right:r.left-2*k,bottom:r.bottom};s.fill(&bg,0xff202020);let hp=e.health.clamp(0.,1.);s.fill(&RECT{top:r.bottom-(h as f32*hp)as i32,..bg},0xff000000|if hp<0.3{0xff3030}else{0x42df70});s.drawn.push(bg);}
 if advanced&&o.on(&format!("{p}_tracer")){let from=(s.w/2,match o.n("tracer_from"){1=>s.h/2,2=>0,_=>s.h-1});s.line(from,(cx,r.bottom),thick,colour);}
 if !e.vehicle&&advanced&&o.on("p_head"){s.frame(&RECT{left:cx-3*k,top:r.top,right:cx+3*k,bottom:r.top+6*k},k,colour);}
 if o.on("fade")&&advanced{let alpha=((1.-(d/range).powi(2)).max(0.15)*255.)as u32;if let Some(region)=union(&s.drawn[drawn_start..]){shade(s,region,alpha);}}
 }
 if o.on("wp_on")&&let Some(p)=meta.wp{let colour=crate::visuals::colour(o.n("wp_color"));if let Some((x,y))=project(cam,p).filter(|(x,y)|(0. ..1.).contains(x)&&(0. ..1.).contains(y)){let(x,y)=((x*s.w as f32)as i32,(y*s.h as f32)as i32);s.box_corners(RECT{left:x-8*k,top:y-8*k,right:x+8*k,bottom:y+8*k},k,colour);if o.on("wp_distance"){s.text(x,y+10*k,&format!("{} {:.0} m",tr("Waypoint"),dot(sub(p,at),sub(p,at)).sqrt()),colour);}}else if o.on("wp_arrow"){s.arrow(cam,p,colour,k);}}
 if o.on("cross_on")&&(!o.on("cross_aim")||meta.aiming){let(cx,cy)=(s.w/2,s.h/2);let size=o.n("cross_size")*k;let thick=o.n("cross_thick")*k;let gap=o.n("cross_gap")*k;let colour=crate::visuals::colour(o.n("cross_color"));let style=o.n("cross_style");if o.on("cross_outline")&&(style==0||style==2){s.frame(&RECT{left:cx-thick/2-1,top:cy-thick/2-1,right:cx+thick/2+2,bottom:cy+thick/2+2},thick+2,0x010101);}if style==4&&o.on("cross_outline"){s.frame(&RECT{left:cx-size-1,top:cy-size-1,right:cx+size+1,bottom:cy+size+1},thick+2,0x010101);}if style==0||style==2{s.frame(&RECT{left:cx-thick/2,top:cy-thick/2,right:cx+thick/2+1,bottom:cy+thick/2+1},thick,colour);}if style==4{s.frame(&RECT{left:cx-size,top:cy-size,right:cx+size,bottom:cy+size},thick,colour);}else if style!=0{for a in 0..4{if style==3&&a==2{continue}let dx=if a<2{if a==0{1}else{-1}}else{0};let dy=if a>=2{if a==2{1}else{-1}}else{0};let from=(cx+dx*gap,cy+dy*gap);let to=(cx+dx*(gap+size),cy+dy*(gap+size));if o.on("cross_outline"){s.line((from.0-1,from.1-1),(to.0+1,to.1+1),thick+2,0x010101);}s.line(from,to,thick,colour);}}}
 if o.on("radar_on"){let size=(s.h as f32*[0.16,0.21,0.27][o.n("radar_size")as usize])as i32;let place=o.n("radar_place");let x=if place%2==1{s.w-size-20*k}else{20*k};let y=if place<2{s.h-size-20*k}else{20*k};let rect=RECT{left:x,top:y,right:x+size,bottom:y+size};s.fill(&rect,0xd0181820);s.frame(&rect,k,crate::visuals::colour(o.n("radar_color")));let(cx,cy)=(x+size/2,y+size/2);let range=o.range("radar_range");let point=|p:[f32;3]|{let d=sub(p,meta.at);let(x,y)=if o.on("radar_rotate"){(dot(d,cam.right),-dot(d,cam.fwd))}else{(d[0],-d[1])};((cx as f32+x/range*size as f32/2.).clamp((rect.left+3*k)as f32,(rect.right-3*k)as f32)as i32,(cy as f32+y/range*size as f32/2.).clamp((rect.top+3*k)as f32,(rect.bottom-3*k)as f32)as i32)};for e in &order{let tag=tags.get(&(e.ptr,e.generation)).copied().unwrap_or(0);if tag&MINE!=0||!o.on(&format!("{}_cat{}",if e.vehicle{"v"}else{"p"},e.class))||!o.on(if e.vehicle{"radar_vehs"}else{"radar_peds"})||dot(sub(e.pos,meta.at),sub(e.pos,meta.at)).sqrt()>range{continue}let(x,y)=point(e.pos);let t=tags.get(&(e.ptr,e.generation)).copied().unwrap_or(0);let c=crate::visuals::colour(if t&HOSTILE!=0{2}else if t&POLICE!=0{7}else if e.vehicle{6}else{1});s.fill(&RECT{left:x-2*k,top:y-2*k,right:x+2*k,bottom:y+2*k},0xff000000|c);}if o.on("radar_wp")&&let Some(p)=meta.wp{let(x,y)=point(p);s.frame(&RECT{left:x-3*k,top:y-3*k,right:x+3*k,bottom:y+3*k},k,crate::visuals::colour(o.n("wp_color")));}s.fill(&RECT{left:cx-2*k,top:cy-2*k,right:cx+2*k,bottom:cy+2*k},0xffffa040);s.drawn.push(rect);}
 if o.on("info_on"){let mut lines=Vec::new();let units=["mph","km/h","m/s"][o.n("info_units")as usize];let factor=[2.236_936_3,3.6,1.][o.n("info_units")as usize];if o.on("info_coords"){lines.push(format!("{} {:.1}, {:.1}, {:.1}",tr("Coordinates"),meta.at[0],meta.at[1],meta.at[2]));}if o.on("info_heading"){lines.push(format!("{} {:.1}°",tr("Heading"),meta.heading));}if o.on("info_speed"){lines.push(format!("{} {:.1} {units}",tr("Speed"),meta.speed*factor));}if o.on("info_time"){lines.push(format!("{} {:02}:{:02}",tr("Time"),meta.hour,meta.minute));}if o.on("info_fps"){lines.push(format!("FPS {:.0}",meta.fps));}if o.on("info_wanted"){lines.push(format!("{} {}",tr("Wanted Level"),meta.wanted));}if o.on("info_counts"){lines.push(format!("{} {} · {} {}",tr("Peds"),ents.iter().filter(|e|!e.vehicle).count(),tr("Vehicles"),ents.iter().filter(|e|e.vehicle).count()));}let place=o.n("info_place");let x=if place%2==1{s.w-180*k}else{180*k};let mut y=if place<2{25*k}else{s.h-(lines.len()as i32*23+25)*k};for line in lines{s.text(x,y,&line,0xffffff);y+=23*k;}}
 if o.n("opacity")<100{let rs=s.drawn.clone();if let Some(r)=union(&rs){shade(s,r,(o.n("opacity")*255/100)as u32);}}
 let _=g;
}
fn shade(s:&mut Surface,r:RECT,a:u32){for y in r.top.max(0)..r.bottom.min(s.h){for x in r.left.max(0)..r.right.min(s.w){let p=unsafe{&mut*s.px.add((y*s.w+x)as usize)};*p=((( *p>>24)*a/255)<<24)|(((*p>>16&255)*a/255)<<16)|(((*p>>8&255)*a/255)<<8)|((*p&255)*a/255);}}}
