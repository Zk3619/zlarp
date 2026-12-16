//! Rust MetaPed loading, complete live snapshots and one-build dressing.
//! Kerosene 0.11 / nvianin's game item-key path; see KEROSENE-CREDITS.md.
use crate::{locate::Game, mem::read, scriptthread::native};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
#[path = "metaped_data.rs"]
mod data;
static READY: OnceLock<bool> = OnceLock::new();
static FAULT: AtomicBool = AtomicBool::new(false);
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Key {
    pub lo: u64,
    pub hi: u32,
    pub gender: u32,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Piece {
    pub item: u32,
    pub cat: u32,
    pub key: Option<Key>,
}
#[repr(C, align(16))]
struct Aligned<T>(T);
#[repr(C)]
struct Delegate {
    ctx: *const std::ffi::c_void,
    invoke: u64,
    copy: u64,
    destroy: u64,
}
#[repr(C)]
struct Built {
    handle: u32,
    inv: u32,
    flag: u32,
    reference: [u32; 2],
}
fn guarded<R>(f: impl FnMut() -> R) -> Option<R> {
    if FAULT.load(Ordering::Relaxed) {
        return None;
    }
    let r = crate::foreign::guarded(f);
    if r.is_none() {
        FAULT.store(true, Ordering::Relaxed);
        crate::log!("metaped: foreign call faulted; disabled for this session");
    }
    r
}
pub fn supported(g: Game) -> bool {
    !FAULT.load(Ordering::Relaxed)
        && *READY.get_or_init(|| {
            let Some(pe) = read::<u32>(g.base + 0x3c).filter(|v| (0x40..=0x1000).contains(v))
            else {
                return false;
            };
            read::<u32>(g.base + u64::from(pe) + 8) == Some(1794606036)
                && read::<u32>(g.base + u64::from(pe) + 0x50) == Some(0x0b06d000)
                && data::SIGS.iter().all(|(at, bytes)| {
                    crate::mem::read_bytes(g.base + at, bytes.len()).as_deref() == Some(*bytes)
                })
        })
}
pub fn body(cat: u32) -> bool {
    data::BODY.iter().any(|x| x.0 == cat)
}
/// Clothing, accessories and hair: a piece in it can be listed and taken off without baring the body (Kerosene
/// `metaped::listable`).
pub fn listable(cat: u32) -> bool {
    clothing(cat) || hair(cat)
}
/// Of the body parts, the ones only a fresh build changes: the head and the body layers itself. The rest of the body
/// list (eyes, teeth, lashes, nails, colouring, make-up) is put on piece by piece like anything else, and a build never
/// gives it back — it is not in the story record (Kerosene 0.11.1, #116).
pub fn build_part(cat: u32) -> bool {
    const BUILT: [u32; 17] = [
        0x3459_6CE1, 0x4E34_7DC1, 0xB094_E700, 0x6EDE_472E, 0x05DC_C7A8, 0x121D_2B2B, // basetops, basebottoms
        0x3817_131D, 0x4492_5BFD, 0xCFDF_F07D, 0x4B89_4C48, 0x71D8_70AD, 0xA684_DF51, // bodyuppers, bodylowers
        0xAC82_AD6B, 0x20AA_FA4D, 0x5E03_C64B, // fullbody
        0x378A_D10C, 0xC43C_D230, // heads
    ];
    // The third of each trio is the proxy category; 0x61326BC9 (a head proxy) closes the list in the upstream table.
    BUILT.contains(&cat) || cat == 0x6132_6BC9
}
pub fn covers(cat:u32)->bool{data::COVERING.iter().any(|x|x.0==cat)}
pub fn has_body(pieces:&[Piece])->bool{["basetops","basebottoms"].iter().all(|n|pieces.iter().any(|p|data::BODY.iter().any(|c|c.0==p.cat&&c.1==*n)))||["bodyuppers","bodylowers"].iter().all(|n|pieces.iter().any(|p|data::BODY.iter().any(|c|c.0==p.cat&&c.1==*n)))}
pub fn clothing(cat: u32) -> bool {
    data::COVERING
        .iter()
        .chain(data::ACCESSORIES)
        .any(|x| x.0 == cat)
}
pub fn hair(cat: u32) -> bool {
    data::HAIR.iter().any(|x| x.0 == cat)
}
pub fn category(cat: u32) -> String {
    data::COVERING
        .iter()
        .chain(data::ACCESSORIES)
        .chain(data::BODY)
        .chain(data::HAIR)
        .find(|x| x.0 == cat)
        .map_or_else(|| format!("{cat:08X}"), |x| crate::lang::tr(x.1).into())
}
fn resolve(g: Game, h: [u64; 2]) -> Option<u64> {
    if !supported(g) {
        return None;
    }
    let h = Aligned(h);
    guarded(||unsafe { std::mem::transmute::<u64,unsafe extern "system" fn(*const u64)->u64>(g.base+0x526e340)(h.0.as_ptr()) }).filter(|p|crate::mem::ptr_ok(*p))
}
pub fn pieces(g: Game, h: [u64; 2]) -> Vec<Piece> {
    crate::scriptthread::call(move || {
        let ped = resolve(g, h)?;
        let ecs = read::<u32>(ped + 0x9c)?;
        let meta = guarded(|| unsafe {
            std::mem::transmute::<u64, unsafe extern "system" fn(u32) -> u64>(g.base + 0xfe83b0)(
                ecs,
            )
        })?;
        let n = read::<u32>(meta + 0x160).filter(|v| *v <= 512)?;
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..u64::from(n) {
            let block = read::<u64>(meta + 0x168 + (i / 3) * 8)?;
            let entry = block + (i % 3) * 0x28;
            let def = read::<u64>(entry)?;
            let item = read::<u32>(def + 0x50)?;
            let cat = read::<u32>(def + 0x54)?;
            let rec = read::<u64>(entry + 8).unwrap_or(0);
            let key = (0..=0x20).step_by(4).find_map(|o| {
                let k = read::<[u8; 12]>(rec + o)?;
                (item != 0 && u32::from_le_bytes(k[..4].try_into().ok()?) == item && k[11] == 0xff)
                    .then(|| Key {
                        lo: u64::from_le_bytes(k[..8].try_into().unwrap()),
                        hi: u32::from_le_bytes(k[8..].try_into().unwrap()),
                        gender: u32::from(k[8] >> 4),
                    })
            });
            if item != 0 && !out.iter().any(|p: &Piece| p.item == item) {
                out.push(Piece { item, cat, key });
            }
        }
        Some(out)
    })
    .flatten()
    .unwrap_or_default()
}
pub fn key(g: Game, h: [u64; 2], item: u32, pack: u32) -> Option<Key> {
    crate::scriptthread::call(move||{
        let ped=resolve(g,h)?;
        let model=read::<u64>(ped+0x20)?;
        let value=read::<u32>(model+0x264)?;
        let gender=u32::from(value!=0 && value!=0xf6a70676);
        let mut k=Aligned([0u8;16]);
        guarded(||unsafe{std::mem::transmute::<u64,unsafe extern "system" fn(*mut u8,u32,u32,u32)->*mut u8>(g.base+0x1a67930)(k.0.as_mut_ptr(),item,gender,pack)})?;
        k.0[10]=0x0f;
        (u32::from_le_bytes(k.0[..4].try_into().ok()?)==item).then(||Key{lo:u64::from_le_bytes(k.0[..8].try_into().unwrap()),hi:u32::from_le_bytes(k.0[8..12].try_into().unwrap()),gender})
    }).flatten()
}
fn bytes(k: Key) -> Aligned<[u8; 16]> {
    let mut b = [0; 16];
    b[..8].copy_from_slice(&k.lo.to_le_bytes());
    b[8..12].copy_from_slice(&k.hi.to_le_bytes());
    Aligned(b)
}
pub fn wear(g: Game, h: [u64; 2], k: Key) -> bool {
    let start = std::time::Instant::now();
    loop {
        let ready = crate::scriptthread::call(move || {
            if resolve(g, h).is_none() {
                return None;
            }
            let k = bytes(k);
            if guarded(|| unsafe {
                std::mem::transmute::<u64, unsafe extern "system" fn(*const u8) -> u8>(
                    g.base + 0x19e4dd0,
                )(k.0.as_ptr())
            })? != 0
            {
                return Some(true);
            }
            let mut out = Aligned([0u8; 16]);
            let pos = Aligned([0f32; 4]);
            let empty = Delegate {
                ctx: std::ptr::null(),
                invoke: 0,
                copy: 0,
                destroy: 0,
            };
            guarded(|| unsafe {
                std::mem::transmute::<
                    u64,
                    unsafe extern "system" fn(
                        *mut u8,
                        *const u8,
                        u32,
                        *const f32,
                        *const Delegate,
                        *const Delegate,
                    ) -> u64,
                >(g.base + 0x7a0e80)(
                    out.0.as_mut_ptr(),
                    k.0.as_ptr(),
                    0,
                    pos.0.as_ptr(),
                    &empty,
                    &empty,
                )
            })?;
            (out.0[..12] == k.0[..12]).then_some(false)
        })
        .flatten();
        match ready {
            Some(true) => {
                return crate::scriptthread::call(move || {
                    native(0x33e80177b03da5b6, &[h[0], h[1], k.lo, u64::from(k.hi), 1])
                        .is_some_and(|r| r[0] & 255 != 0)
                })
                .unwrap_or(false);
            }
            None => return false,
            _ => {}
        }
        if start.elapsed() > std::time::Duration::from_secs(2)
            || !crate::nap(std::time::Duration::from_millis(16))
        {
            return false;
        }
    }
}
pub fn remove(g: Game, h: [u64; 2], item: u32) -> bool {
    crate::scriptthread::call(move||{
        let Some(p)=resolve(g,h) else{return false};
        let Some(ecs)=read::<u32>(p+0x9c) else{return false};
        guarded(||unsafe{std::mem::transmute::<u64,unsafe extern "system" fn(u32,u32,u32)>(g.base+0x19e50c0)(ecs,item,0)}).is_some()
    }).unwrap_or(false)
}
/// Ask the game to build the complete item list once. Its own copied delegates
/// apply/free the inventory, so no Rust code or allocation is retained by it.
pub fn compose(g: Game, h: [u64; 2], items: &[u32]) -> bool {
    let refs: Vec<[u32; 2]> = items.iter().copied().map(|i| [i, 0]).collect();
    crate::scriptthread::call(move || {
        let Some(ped) = resolve(g, h) else {
            return false;
        };
        let Some(pool) = read::<u64>(g.base + 0xabb6918).filter(|p| *p != 0) else {
            return false;
        };
        let (Some(base), Some(size), Some(flags)) = (
            read::<u64>(pool),
            read::<u32>(pool + 8),
            read::<u64>(pool + 0x28),
        ) else {
            return false;
        };
        if base == 0 || size == 0 || flags == 0 || ped < base || (ped - base) % u64::from(size) != 0
        {
            return false;
        }
        let idx = ((ped - base) / u64::from(size)) as u32 & 0x1ffff;
        let Some(flag) = read::<u32>(flags + u64::from(idx) * 4) else {
            return false;
        };
        let handle = (flag & 0xfffe0000) | idx;
        guarded(|| unsafe {
            let mut inv = u32::MAX;
            let mut created = 0u8;
            std::mem::transmute::<u64, unsafe extern "system" fn(*mut u32, *mut u8, u8) -> u64>(
                g.base + 0x1ad8d40,
            )(&mut inv, &mut created, 2);
            if inv & 0xffff == 0xffff {
                return false;
            }
            let failed = std::mem::transmute::<u64, unsafe extern "system" fn(*const u32)>(
                g.base + 0x2799220,
            );
            if std::mem::transmute::<u64, unsafe extern "system" fn(u64, u32) -> u8>(
                g.base + 0x1ad8a60,
            )(ped, inv)
                == 0
            {
                failed(&inv);
                return false;
            }
            let fill = std::mem::transmute::<
                u64,
                unsafe extern "system" fn(u32, u64, *const u32, u64, u64, u32) -> u64,
            >(g.base + 0x2772770);
            if refs.is_empty() {
                fill(inv, ped, std::ptr::null(), 0, 0, 0);
            } else {
                for r in &refs {
                    fill(inv, ped, r.as_ptr(), 0, 0, 0);
                }
            }
            let built = Built {
                handle,
                inv,
                flag: 0,
                reference: [0; 2],
            };
            let on_built = Delegate {
                ctx: (&built as *const Built).cast(),
                invoke: g.base + 0x384fd20,
                copy: g.base + 0x2fa9450,
                destroy: g.base + 0x4380,
            };
            let on_failed = Delegate {
                ctx: (&inv as *const u32).cast(),
                invoke: g.base + 0x2799220,
                copy: g.base + 0x13b41f0,
                destroy: g.base + 0x4380,
            };
            let ok = std::mem::transmute::<
                u64,
                unsafe extern "system" fn(u32, u8, *const Delegate, *const Delegate) -> u8,
            >(g.base + 0x27993d0)(inv, 1, &on_built, &on_failed)
                != 0;
            if !ok {
                failed(&inv)
            }
            ok
        })
        .unwrap_or(false)
    })
    .unwrap_or(false)
}
/// Missing keyed pieces first, then removable extras. Keep body layers and
/// unrecoverable hair, exactly as the upstream 0.11 reconciliation does.
pub fn restore(g: Game, h: [u64; 2], want: &[Piece]) -> usize {
    if want.is_empty() {
        return 0;
    }
    let items: Vec<u32> = want.iter().map(|p| p.item).collect();
    if !crate::swap::is_borrowed()
        && crate::appearance::player(g).is_some_and(|(_, p)| p == h)
        && want.iter().all(|p| p.key.is_some() || body(p.cat))
        && compose(g, h, &items)
    {
        crate::nap(std::time::Duration::from_millis(1000));
    }
    let mut tried = std::collections::BTreeSet::new();
    for _ in 0..3 {
        let on = pieces(g, h);
        if on.is_empty() {
            break;
        }
        let missing: Vec<Piece> = want
            .iter()
            .copied()
            .filter(|p| !on.iter().any(|x| x.item == p.item))
            .collect();
        for p in &missing {
            if let Some(k) = p.key.or_else(|| key(g, h, p.item, 0))
                && tried.insert(p.item)
            {
                wear(g, h, k);
            }
        }
        for p in &on {
            if !want.iter().any(|w| w.item == p.item)
                && !body(p.cat)
                && (clothing(p.cat)
                    || hair(p.cat)
                    || crate::wardrobe::items().iter().any(|i| i.id == p.item))
                && !(hair(p.cat) && missing.iter().any(|m| m.cat == p.cat))
            {
                remove(g, h, p.item);
            }
        }
        if !crate::nap(std::time::Duration::from_millis(250)) {
            break;
        }
        let on = pieces(g, h);
        if on.iter().all(|p| items.contains(&p.item))
            && want.iter().all(|p| on.iter().any(|x| x.item == p.item))
        {
            return want.len();
        }
    }
    let on = pieces(g, h);
    want.iter()
        .filter(|p| on.iter().any(|x| x.item == p.item))
        .count()
}
pub fn encode(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|p| match p.key {
            Some(k) => format!(
                "={:08X}:{:08X}:{:016X}:{:08X}:{}",
                p.item, p.cat, k.lo, k.hi, k.gender
            ),
            None => format!("={:08X}:{:08X}", p.item, p.cat),
        })
        .collect::<Vec<_>>()
        .join(",")
}
pub fn decode(s: &str) -> Vec<Piece> {
    s.split(',')
        .take(512)
        .filter_map(|p| {
            let fields: Vec<&str> = p.trim().strip_prefix('=')?.split(':').collect();
            let item = u32::from_str_radix(fields.first()?, 16).ok()?;
            let cat = u32::from_str_radix(fields.get(1)?, 16).ok()?;
            let key = (fields.len() >= 5)
                .then(|| {
                    Some(Key {
                        lo: u64::from_str_radix(fields[2], 16).ok()?,
                        hi: u32::from_str_radix(fields[3], 16).ok()?,
                        gender: fields[4].parse().ok()?,
                    })
                })
                .flatten();
            (item != 0).then_some(Piece { item, cat, key })
        })
        .collect()
}
/// Enumerate even looks the population system never chooses. Read keys afresh
/// after a model reload; a transient key-read exception remains retryable.
pub fn looks(g: Game, model: u64) -> Vec<Key> {
    looks_of(g, model).unwrap_or_default()
}
/// The same read, telling "the game's looks couldn't be read just now" (a fault right after a model change reads again
/// a moment later) from "this model has no looks of its own": an empty list is the second one.
pub fn looks_of(g: Game, model: u64) -> Option<Vec<Key>> {
    crate::scriptthread::call(move || {
        if !supported(g) {
            return None;
        }
        let mut number = 0x3fffffu32;
        let record = guarded(|| unsafe {
            std::mem::transmute::<u64, unsafe extern "system" fn(u64, *mut u32, u8) -> u64>(
                g.base + 0xbf810,
            )(model, &mut number, 1)
        })?;
        if record == 0 || number & 0x3fffff == 0x3fffff {
            return None;
        }
        let filed = read::<u32>(record + 0x21c)?;
        let mut out = Vec::new();
        for i in 0..128u32 {
            if filed == 0 {
                break;
            }
            let mut k = Aligned([0u8; 16]);
            crate::foreign::guarded(|| unsafe {
                std::mem::transmute::<u64, unsafe extern "system" fn(*mut u8, u32, u32) -> *mut u8>(
                    g.base + 0x5b56080,
                )(k.0.as_mut_ptr(), number, i)
            })?;
            let lo = u64::from_le_bytes(k.0[..8].try_into().ok()?);
            if lo as u32 == 0
                || (lo >> 32) as u32 != filed
                || out.first().is_some_and(|p: &Key| p.lo as u32 == lo as u32)
            {
                break;
            }
            out.push(Key {
                lo,
                hi: u32::from_le_bytes(k.0[8..12].try_into().ok()?),
                gender: u32::from(k.0[8] >> 4),
            });
        }
        Some(out)
    })
    .flatten()
}
/// Warm a donor model before its filed look keys are read. The keys are a read of the model's record, so nothing waits
/// on the files here (Kerosene asks for nothing at all at this point): this only starts the stream, so the look's own
/// files come in sooner. Waiting for the model to report in, as this did, held the menu's worker for two seconds a page
/// and refused the next press while it did.
pub fn prepare_model(g: Game, model: u64) -> bool {
    if !supported(g) { return false; }
    let number = crate::gamethread::call(move || crate::foreign::guarded(|| crate::spawn::model_by_hash(&g,model)).flatten()).flatten();
    let Some(number) = number else { return false };
    if crate::spawn::model_loaded(&g, number) { return true; }
    let _ = crate::gamethread::call(move || crate::spawn::request_model_full(&g, number, 5, 1));
    false
}
/// One step of the dress loop, said plainly so a failure can name itself.
#[derive(Clone, Copy)]
enum Step {
    /// The game put the look on.
    Taken,
    /// The ped is no longer there.
    Gone,
    /// The ped is another model now: the look was built for the one it was.
    Changed,
    /// Not on yet: what the game said about the look's files and its outfit record this time round.
    Waiting {
        accepted: bool,
        record: bool,
        resident: bool,
    },
}
/// Put look `index` of `model` on `h`, the way Kerosene's `looks::wearFrom` does it (looks.cpp, 0.11.0): the model's
/// look table is read, the look's own files are asked for every second until they are in, and the ped is dressed whole
/// as soon as the game has an outfit record for it, or tried after 0.75 s and then every 0.25 s while it says not yet.
///
/// The model itself is never streamed for this: its look table is a read of its record (Kerosene's `gameTargetFor` asks
/// the same way). Waiting for the donor model to report in first, as this did, failed every donor look — a model that
/// nothing nearby wears does not report in within any wait worth having, so its looks were never read at all.
///
/// `Err` is the reason, in Kerosene's own words, so the menu can say what went wrong instead of "it failed".
pub fn wear_look(g: Game, h: [u64; 2], model: u64, index: usize) -> Result<(), &'static str> {
    if !supported(g) {
        return Err("the game's look routines aren't where 1.0.2.1 has them");
    }
    let mut table = None;
    for _ in 0..3 {
        table = looks_of(g, model);
        if table.is_some() || !crate::nap(std::time::Duration::from_millis(200)) {
            break;
        }
    }
    let Some(all) = table else {
        return Err("the game's looks couldn't be read just now: try again");
    };
    let Some(key) = all.get(index).copied() else {
        return Err("the game's looks for this model changed: open the page again");
    };
    let original =
        crate::scriptthread::call(move || resolve(g, h).and_then(|p| read::<u64>(p + 0x20)))
            .flatten();
    let Some(original) = original else {
        return Err("the game has no ped there");
    };
    let start = std::time::Instant::now();
    let mut ask = std::time::Instant::now() - std::time::Duration::from_secs(2);
    let mut last_try = ask;
    let mut refused = 0;
    // What the game said the last time round, said in the give-up line below: both are set by every pass of the loop.
    let mut files;
    let mut had_record;
    loop {
        let request = ask.elapsed() >= std::time::Duration::from_secs(1);
        let attempt = start.elapsed() >= std::time::Duration::from_millis(750)
            && last_try.elapsed() >= std::time::Duration::from_millis(250);
        let r = crate::scriptthread::call(move || {
            let ped = match resolve(g, h) {
                Some(p) => p,
                None => return Some(Step::Gone),
            };
            if read::<u64>(ped + 0x20) != Some(original) {
                return Some(Step::Changed);
            }
            let k = bytes(key);
            let resident = guarded(|| unsafe {
                std::mem::transmute::<u64, unsafe extern "system" fn(*const u8) -> u8>(
                    g.base + 0x19e4dd0,
                )(k.0.as_ptr())
            })? != 0;
            let empty = Delegate {
                ctx: std::ptr::null(),
                invoke: 0,
                copy: 0,
                destroy: 0,
            };
            let mut accepted = true;
            if !resident && request {
                let mut out = Aligned([0u8; 16]);
                let pos = Aligned([0f32; 4]);
                guarded(|| unsafe {
                    std::mem::transmute::<
                        u64,
                        unsafe extern "system" fn(
                            *mut u8,
                            *const u8,
                            u32,
                            *const f32,
                            *const Delegate,
                            *const Delegate,
                        ) -> u64,
                    >(g.base + 0x7a0e80)(
                        out.0.as_mut_ptr(),
                        k.0.as_ptr(),
                        0,
                        pos.0.as_ptr(),
                        &empty,
                        &empty,
                    )
                })?;
                accepted = out.0[..12] == k.0[..12];
            }
            let mut record = false;
            if resident || attempt {
                let rec = guarded(|| unsafe {
                    std::mem::transmute::<u64, unsafe extern "system" fn(*const u8) -> u64>(
                        g.base + 0x2778940,
                    )(k.0.as_ptr())
                })?;
                // No record yet: the look's files aren't in, so there is nothing to dress the ped in.
                if rec != 0
                    && let Some(stamp) = read::<u64>(rec + 0x3d8)
                {
                    record = true;
                    if guarded(|| unsafe {
                        std::mem::transmute::<
                            u64,
                            unsafe extern "system" fn(
                                u64,
                                *const u8,
                                u8,
                                u64,
                                *const Delegate,
                                *const Delegate,
                            ) -> u8,
                        >(g.base + 0x19e4e60)(
                            ped, k.0.as_ptr(), 2, stamp, &empty, &empty
                        )
                    })? != 0
                    {
                        return Some(Step::Taken);
                    }
                }
            }
            Some(Step::Waiting {
                accepted,
                record,
                resident,
            })
        })
        .flatten();
        match r {
            Some(Step::Taken) => return Ok(()),
            Some(Step::Gone) => return Err("the game has no ped there"),
            Some(Step::Changed) => return Err("it changed model"),
            Some(Step::Waiting {
                accepted,
                record,
                resident,
            }) => {
                files = resident;
                had_record = record;
                if request {
                    refused = if accepted { 0 } else { refused + 1 };
                    ask = std::time::Instant::now();
                    if refused >= 3 {
                        crate::log!(
                            "looks: failed to get the files of look {index} of model {model:#018x} in: the game turned the request away {refused} times"
                        );
                        return Err("the game wouldn't load it");
                    }
                }
            }
            None => {
                return Err(if supported(g) {
                    "the game's looks couldn't be read just now: try again"
                } else {
                    "reading the look faulted (switched off for this session)"
                });
            }
        }
        if attempt {
            last_try = std::time::Instant::now()
        }
        if start.elapsed() > std::time::Duration::from_secs(10) {
            crate::log!(
                "looks: failed to put look {index} of model {model:#018x} on the lead in 10 s: files {files}, outfit record {had_record}"
            );
            return Err(if had_record {
                "the game didn't take it (the ped may be too far away to change)"
            } else {
                "its files didn't load"
            });
        }
        if !crate::nap(std::time::Duration::from_millis(16)) {
            return Err("reading the look faulted (switched off for this session)");
        }
    }
}

pub fn gender(g: Game, h: [u64; 2]) -> Option<u32> {
    crate::scriptthread::call(move || {
        let ped = resolve(g, h)?;
        let model = read::<u64>(ped + 0x20)?;
        let value = read::<u32>(model + 0x264)?;
        Some(u32::from(value != 0 && value != 0xf6a70676))
    })
    .flatten()
}

/// Resident-only look probe; learning must never stream every outfit in a model.
pub fn resident(g: Game, key: Key) -> bool {
    crate::scriptthread::call(move || {
        if !supported(g) {
            return false;
        }
        let k = bytes(key);
        guarded(|| unsafe {
            std::mem::transmute::<u64, unsafe extern "system" fn(*const u8) -> u8>(
                g.base + 0x19e4dd0,
            )(k.0.as_ptr())
        })
        .is_some_and(|r| r != 0)
    })
    .unwrap_or(false)
}
/// Every component on the ped, raw, in the game's order: body parts with no item included (`item == 0`), duplicates
/// kept, keys where the record holds a valid one. `None`: the look couldn't be read (Kerosene `metaped::worn`).
pub fn worn(g: Game, h: [u64; 2]) -> Option<Vec<Piece>> {
    crate::scriptthread::call(move || {
        let ped = resolve(g, h)?;
        let ecs = read::<u32>(ped + 0x9c)?;
        let meta = guarded(|| unsafe {
            std::mem::transmute::<u64, unsafe extern "system" fn(u32) -> u64>(g.base + 0xfe83b0)(ecs)
        })?;
        let n = read::<u32>(meta + 0x160).filter(|v| *v <= 512)?;
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..u64::from(n) {
            let block = read::<u64>(meta + 0x168 + (i / 3) * 8)?;
            let entry = block + (i % 3) * 0x28;
            let def = read::<u64>(entry)?;
            let item = read::<u32>(def + 0x50)?;
            let cat = read::<u32>(def + 0x54)?;
            let rec = read::<u64>(entry + 8).unwrap_or(0);
            let mut key = None;
            if item != 0 {
                for o in (0..=0x20u64).step_by(4) {
                    let Some(k) = read::<[u8; 12]>(rec + o) else { break };
                    if u32::from_le_bytes(k[..4].try_into().unwrap()) == item && k[11] == 0xff {
                        key = Some(Key {
                            lo: u64::from_le_bytes(k[..8].try_into().unwrap()),
                            hi: u32::from_le_bytes(k[8..12].try_into().unwrap()),
                            gender: u32::from(k[8] >> 4),
                        });
                        break;
                    }
                }
            }
            out.push(Piece { item, cat, key });
        }
        Some(out)
    })
    .flatten()
}
/// A body part (head, body layers, eyes, teeth, lashes, nails, colouring...): Kerosene `metaped::bodyPart`.
pub fn body_part(cat: u32) -> bool {
    body(cat)
}
/// Whether a piece's files are loaded: 1 loaded, 0 not yet, -1 unavailable. Kerosene `metaped::pieceLoaded`.
pub fn piece_loaded(g: Game, k: Key) -> i32 {
    if k.lo == 0 || !supported(g) {
        return -1;
    }
    let k = bytes(k);
    crate::scriptthread::call(move || {
        guarded(|| unsafe {
            std::mem::transmute::<u64, unsafe extern "system" fn(*const u8) -> u8>(
                g.base + 0x19e4dd0,
            )(k.0.as_ptr())
        })
        .map(|r| i32::from(r != 0))
    })
    .flatten()
    .unwrap_or(-1)
}
/// Ask the game to load a piece (nothing waits in the game). Kerosene `metaped::requestPiece`.
pub fn request_piece(g: Game, k: Key) -> bool {
    if k.lo == 0 || !supported(g) {
        return false;
    }
    let k = bytes(k);
    crate::scriptthread::call(move || {
        let mut out = Aligned([0u8; 16]);
        let pos = Aligned([0f32; 4]);
        let empty = Delegate {
            ctx: std::ptr::null(),
            invoke: 0,
            copy: 0,
            destroy: 0,
        };
        guarded(|| unsafe {
            std::mem::transmute::<
                u64,
                unsafe extern "system" fn(
                    *mut u8,
                    *const u8,
                    u32,
                    *const f32,
                    *const Delegate,
                    *const Delegate,
                ) -> u64,
            >(g.base + 0x7a0e80)(
                out.0.as_mut_ptr(),
                k.0.as_ptr(),
                0,
                pos.0.as_ptr(),
                &empty,
                &empty,
            )
        })?;
        Some(out.0[..12] == k.0[..12])
    })
    .flatten()
    .unwrap_or(false)
}
/// Put a loaded piece on through the game's script command. Kerosene `metaped::wearPiece`.
pub fn wear_piece(g: Game, h: [u64; 2], k: Key) -> bool {
    if k.lo == 0 {
        return false;
    }
    crate::scriptthread::call(move || {
        if !supported(g) || resolve(g, h).is_none() {
            return false;
        }
        native(0x33e80177b03da5b6, &[h[0], h[1], k.lo, u64::from(k.hi), 1])
            .is_some_and(|r| r[0] & 255 != 0)
    })
    .unwrap_or(false)
}
/// The ped's model key (`GET_ENTITY_MODEL`), 0 when unknown.
pub fn model_of(h: [u64; 2]) -> u64 {
    crate::scriptthread::call(move || {
        crate::scriptthread::native(0x6def2c9a2589560c, &h).map(|r| r[0])
    })
    .flatten()
    .unwrap_or(0)
}
