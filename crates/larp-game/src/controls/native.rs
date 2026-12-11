use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

use super::{ACTIONS, RESOLVER, Sample, Scope, binding_key, id_hash, scoped_sample};
use crate::KnownBuild;
use larp_loader::{LoadedImage, callhook};

static BASE: OnceLock<usize> = OnceLock::new();
static EVALUATE: AtomicUsize = AtomicUsize::new(0);
static UI_EVALUATE: AtomicUsize = AtomicUsize::new(0);
const EVALUATE_RVA: usize = 0x41a27f0;
const EVALUATE_PROLOGUE: [u8; 6] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53];
const DESCRIPTOR_SITES: [(usize, usize); 2] = [(0x41a2862, 0x52d2920), (0x41a287f, 0x4db8640)];
const UI_EVALUATE_RVA: usize = 0x2251f30;
const UI_EVALUATE_PROLOGUE: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54];
const UI_EDGE_SITES: [(usize, usize); 2] = [(0x2252035, 0x763780), (0x225207d, 0x52d2920)];
const UI_QUERY_SITES: [(usize, usize); 2] = [(0x22525ac, 0x2252730), (0x2252b08, 0x2252730)];
const SITES: [(usize, usize); 7] = [
    (0x4bcf626, 0xb1afb0),
    (0x4bcf686, 0x4be8180),
    (0x4bcf566, 0x4be8280),
    (0x4bcf5c6, 0x4be8200),
    (0x4bca9a6, 0xa33560),
    (0x4bcaa06, 0x4beb8a0),
    (0x4bcaa66, 0x4beb800),
];

/// Installs verified script, descriptor and native UI queries for this build.
/// No control context or live controller resources are modified.
///
/// # Safety
/// The mapped title has not started running and remains mapped for the process.
pub unsafe fn install(image: &LoadedImage, build: &KnownBuild) -> Result<(), String> {
    if build.blake3 != "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93" {
        return Err("semantic control queries: unsupported title build".into());
    }
    let base = image.base();
    // Validate the entire set before changing the first instruction.
    for (site, target) in SITES
        .into_iter()
        .chain(DESCRIPTOR_SITES)
        .chain(UI_EDGE_SITES)
        .chain(UI_QUERY_SITES)
    {
        // SAFETY: mapped known-build code, before title startup.
        let bytes = unsafe { std::slice::from_raw_parts((base + site) as *const u8, 5) };
        if !callhook::is_call_to(bytes, base + site, base + target) {
            return Err(format!("semantic control query call mismatch at {site:#x}"));
        }
    }
    // Validate descriptor identities against the exact title table as well as
    // its evaluator prologue; no heuristic action names reach the input hook.
    for action in ACTIONS {
        let observed = unsafe {
            std::ptr::read_unaligned((base + 0x6191240 + action.id as usize * 4) as *const u32)
        };
        if observed != action.hash {
            return Err(format!("semantic action table mismatch: {}", action.token));
        }
    }
    for (id, hash) in [(396, super::FRONTEND_ACCEPT), (412, super::FRONTEND_SELECT)] {
        if unsafe { std::ptr::read_unaligned((base + 0x6191240 + id * 4) as *const u32) } != hash {
            return Err(format!("semantic UI action table mismatch: {id}"));
        }
    }
    if unsafe { std::slice::from_raw_parts((base + EVALUATE_RVA) as *const u8, 6) }
        != EVALUATE_PROLOGUE
    {
        return Err("semantic descriptor evaluator prologue mismatch".into());
    }
    if unsafe { std::slice::from_raw_parts((base + UI_EVALUATE_RVA) as *const u8, 6) }
        != UI_EVALUATE_PROLOGUE
    {
        return Err("semantic UI evaluator prologue mismatch".into());
    }
    BASE.set(base)
        .map_err(|_| "semantic control queries already installed")?;
    let replacements = [
        pressed as *const () as usize,
        released as *const () as usize,
        just_pressed as *const () as usize,
        just_released as *const () as usize,
        normal as *const () as usize,
        unscaled as *const () as usize,
        integer as *const () as usize,
    ];
    for ((site, target), replacement) in SITES.into_iter().zip(replacements) {
        // SAFETY: verified direct call; each replacement matches its native ABI.
        unsafe { callhook::replace_call(base + site, base + target, replacement) }
            .map_err(|e| e.to_string())?;
    }
    // Only the evaluator's two internal calls gain access to its scoped
    // descriptor identity. Unrelated shared primitive consumers stay native.
    unsafe {
        larp_loader::detour(
            base + EVALUATE_RVA,
            &EVALUATE_PROLOGUE,
            &[],
            evaluate as *const () as usize,
            &EVALUATE,
        )
    }
    .map_err(|e| e.to_string())?;
    for ((site, target), replacement) in DESCRIPTOR_SITES.into_iter().zip([
        descriptor_just_pressed as *const () as usize,
        descriptor_current as *const () as usize,
    ]) {
        unsafe { callhook::replace_call(base + site, base + target, replacement) }
            .map_err(|e| e.to_string())?;
    }
    // The title's native UI consumers bypass script and descriptor queries.
    // Keep their owner/context selection, filtering and repeat bookkeeping;
    // replace only the two edge tests inside the ID-scoped consumer.
    unsafe {
        larp_loader::detour(
            base + UI_EVALUATE_RVA,
            &UI_EVALUATE_PROLOGUE,
            &[],
            ui_evaluate as *const () as usize,
            &UI_EVALUATE,
        )
    }
    .map_err(|e| e.to_string())?;
    for ((site, target), replacement) in UI_EDGE_SITES.into_iter().zip([
        descriptor_just_released as *const () as usize,
        descriptor_just_pressed as *const () as usize,
    ]) {
        unsafe { callhook::replace_call(base + site, base + target, replacement) }
            .map_err(|e| e.to_string())?;
    }
    for (site, target) in UI_QUERY_SITES {
        unsafe {
            callhook::replace_call(base + site, base + target, ui_query as *const () as usize)
        }
        .map_err(|e| e.to_string())?;
    }
    tracing::info!(
        "installed semantic action queries, descriptor evaluator and native UI consumers"
    );
    Ok(())
}

fn sample(pad: u32, hash: u32) -> Option<Sample> {
    if pad != 0 || binding_key(hash).is_none() {
        return None;
    }
    let base = *BASE.get()?;
    // SAFETY: verified native game frame counter, mapped for the process.
    let epoch = unsafe { std::ptr::read_volatile((base + 0xabc_e29c) as *const u32) };
    RESOLVER.get()?(hash, epoch)
}

/// The native state has a 0x50-byte header and an array of 0x30-byte samples.
/// Current/previous values are at sample +4/+0xc. Copy the native header so its
/// enable bits, input filtering and scale still govern the independent key.
unsafe fn with_state<T>(
    pad: u32,
    hash: u32,
    value: Sample,
    active: bool,
    apply: impl FnOnce(*const u8, usize) -> T,
) -> T {
    let base = *BASE.get().expect("installed controls");
    // SAFETY: exact-build native routines and verified layouts; the VM caller
    // already holds its native input lock. All replacement storage is local.
    unsafe {
        let context: unsafe extern "C" fn(u32) -> *const u8 =
            std::mem::transmute(base + if active { 0xb1b030 } else { 0xa335d0 });
        let lookup: unsafe extern "C" fn(*const u8, *mut u32, u32) =
            std::mem::transmute(base + 0xb1b050);
        let entry: unsafe extern "C" fn(*const u8, u8, *mut *const u8, u32, u8) =
            std::mem::transmute(base + 0x501bda0);
        let state: unsafe extern "C" fn(*const u8) -> *const u8 =
            std::mem::transmute(base + 0x501bc50);
        let context = context(pad);
        let mut mapping = 0u32;
        lookup(context.add(0x2c0), &mut mapping, hash);
        let mut raw = std::ptr::null();
        entry(
            std::ptr::read_unaligned(context.add(0x308).cast()),
            *context.add(0x2a45),
            &mut raw,
            mapping & 0xffff,
            (mapping >> 16) as u8,
        );
        let source = state(raw);
        with_sample_state(source, value, |ptr| apply(ptr, base))
    }
}

/// Private copies preserve native filters without mutating the shared physical
/// channel or affecting a sibling action evaluated against the same resource.
unsafe fn with_sample_state<T>(
    source: *const u8,
    value: Sample,
    apply: impl FnOnce(*const u8) -> T,
) -> T {
    unsafe {
        let mut header = [0u64; 10];
        std::ptr::copy_nonoverlapping(source, header.as_mut_ptr().cast(), 0x50);
        let mut values = [0f32; 12];
        values[1] = value.current;
        values[3] = value.previous;
        let ptr = header.as_mut_ptr().cast::<u8>();
        std::ptr::write_unaligned(ptr.add(4).cast::<u32>(), 1);
        std::ptr::write_unaligned(ptr.add(8).cast::<*const f32>(), values.as_ptr());
        apply(ptr)
    }
}

unsafe extern "C-unwind" fn evaluate(context: *const u8, descriptor: *const u8, output: *mut f32) {
    unsafe {
        let base = *BASE.get().unwrap();
        let id = std::ptr::read_unaligned(descriptor.cast::<u32>());
        // The global root is player zero's canonical context. Do not apply a
        // keyboard binding to other players or foreign descriptor evaluators.
        let value = if context as usize == base + 0xab778d0 {
            id_hash(id).and_then(|hash| sample(0, hash))
        } else {
            None
        };
        let _scope = Scope::enter(value);
        let original: unsafe extern "C-unwind" fn(*const u8, *const u8, *mut f32) =
            std::mem::transmute(EVALUATE.load(Ordering::Acquire));
        original(context, descriptor, output);
    }
}

unsafe extern "C-unwind" fn ui_evaluate(
    owner: *const u8,
    input: *const u8,
    id: u32,
    release: u32,
    allow_repeat: u8,
) -> bool {
    // Unlike the script descriptor evaluator, this routine selects the local
    // player or frontend context itself (owner +0x14). Both are player zero UI.
    let _scope = Scope::enter(id_hash(id).and_then(|hash| sample(0, hash)));
    let original: unsafe extern "C-unwind" fn(*const u8, *const u8, u32, u32, u8) -> bool =
        unsafe { std::mem::transmute(UI_EVALUATE.load(Ordering::Acquire)) };
    unsafe { original(owner, input, id, release, allow_repeat) }
}

unsafe extern "C" fn ui_query(id: u32, context: *const u8, release: u32, unblock: u8) -> bool {
    unsafe {
        let base = *BASE.get().unwrap();
        let Some(value) = id_hash(id).and_then(|hash| sample(0, hash)) else {
            let original: unsafe extern "C" fn(u32, *const u8, u32, u8) -> bool =
                std::mem::transmute(base + 0x2252730);
            return original(id, context, release, unblock);
        };
        // This is the verified original 0x2252730 flow: optional unblocking,
        // canonical-ID resource lookup, then the native edge primitive. Never
        // mutate the shared physical resource or OR its value into the key.
        if unblock != 0 {
            let mapping =
                std::ptr::read_unaligned(context.add(0x2a50 + id as usize * 4).cast::<u32>());
            let call: unsafe extern "C" fn(*const u8, u32, u8, u8) =
                std::mem::transmute(base + 0x1b7eaf0);
            call(
                context.add(0x2c0),
                mapping & 0xffff,
                (mapping >> 16) as u8,
                0,
            );
        }
        // The native helper reloads this mapping after unblocking; do not carry
        // a pre-call snapshot across a native routine with mutable context.
        let mapping = std::ptr::read_unaligned(context.add(0x2a50 + id as usize * 4).cast::<u32>());
        let entry: unsafe extern "C" fn(*const u8, u8, *mut *const u8, u32, u8) =
            std::mem::transmute(base + 0x501bda0);
        let state: unsafe extern "C" fn(*const u8) -> *const u8 =
            std::mem::transmute(base + 0x501bc50);
        let mut raw = std::ptr::null();
        entry(
            std::ptr::read_unaligned(context.add(0x308).cast()),
            *context.add(0x2a45),
            &mut raw,
            mapping & 0xffff,
            (mapping >> 16) as u8,
        );
        let routine = if release != 0 { 0x763780 } else { 0x52d2920 };
        let call: unsafe extern "C" fn(*const u8, u32, f32, u32) -> bool =
            std::mem::transmute(base + routine);
        let threshold = std::ptr::read_unaligned((base + 0x5fc6edc) as *const f32);
        let flags = std::ptr::read_volatile((base + 0xa9b3f50) as *const u32);
        with_sample_state(state(raw), value, |copy| call(copy, 0, threshold, flags))
    }
}

unsafe extern "C" fn descriptor_current(state: *const u8, index: u32, flags: u32) -> f32 {
    unsafe {
        let original: unsafe extern "C" fn(*const u8, u32, u32) -> f32 =
            std::mem::transmute(*BASE.get().unwrap() + 0x4db8640);
        if index == 0 {
            if let Some(value) = scoped_sample() {
                return with_sample_state(state, value, |copy| original(copy, 0, flags));
            }
        }
        original(state, index, flags)
    }
}

unsafe extern "C" fn descriptor_just_pressed(
    state: *const u8,
    index: u32,
    threshold: f32,
    flags: u32,
) -> bool {
    unsafe {
        let original: unsafe extern "C" fn(*const u8, u32, f32, u32) -> bool =
            std::mem::transmute(*BASE.get().unwrap() + 0x52d2920);
        scoped_edge(state, index, threshold, flags, original)
    }
}

unsafe extern "C" fn descriptor_just_released(
    state: *const u8,
    index: u32,
    threshold: f32,
    flags: u32,
) -> bool {
    unsafe {
        let original: unsafe extern "C" fn(*const u8, u32, f32, u32) -> bool =
            std::mem::transmute(*BASE.get().unwrap() + 0x763780);
        scoped_edge(state, index, threshold, flags, original)
    }
}

unsafe fn scoped_edge(
    state: *const u8,
    index: u32,
    threshold: f32,
    flags: u32,
    original: unsafe extern "C" fn(*const u8, u32, f32, u32) -> bool,
) -> bool {
    unsafe {
        if index == 0 {
            if let Some(value) = scoped_sample() {
                return with_sample_state(state, value, |copy| original(copy, 0, threshold, flags));
            }
        }
        original(state, index, threshold, flags)
    }
}

unsafe fn boolean(pad: u32, hash: u32, value: Sample, routine: usize, active: bool) -> bool {
    // SAFETY: native comparison signature verified at each original wrapper.
    unsafe {
        with_state(pad, hash, value, active, |state, base| {
            let call: unsafe extern "C" fn(*const u8, u32, f32, u32) -> bool =
                std::mem::transmute(base + routine);
            let threshold = std::ptr::read_unaligned((base + 0x5fc6edc) as *const f32);
            let flags = std::ptr::read_volatile((base + 0xa9b3f50) as *const u32);
            call(state, 0, threshold, flags)
        })
    }
}

macro_rules! bool_query {
    ($name:ident, $original:expr, $routine:expr, $active:expr, $invert:expr) => {
        unsafe extern "C" fn $name(pad: u32, hash: u32) -> bool {
            // SAFETY: installed mapped routines with the original call ABI.
            unsafe {
                if let Some(value) = sample(pad, hash) {
                    return boolean(pad, hash, value, $routine, $active) ^ $invert;
                }
                let original: unsafe extern "C" fn(u32, u32) -> bool =
                    std::mem::transmute(*BASE.get().unwrap() + $original);
                original(pad, hash)
            }
        }
    };
}
bool_query!(pressed, 0xb1afb0, 0x52d2970, true, false);
bool_query!(released, 0x4be8180, 0x52d2970, true, true);
bool_query!(just_pressed, 0x4be8280, 0x52d2920, true, false);
bool_query!(just_released, 0x4be8200, 0x763780, false, false);

unsafe fn float_query(pad: u32, hash: u32, original: usize, routine: usize) -> f32 {
    // SAFETY: verified native functions, mapped until process exit.
    unsafe {
        if let Some(value) = sample(pad, hash) {
            return with_state(pad, hash, value, false, |state, base| {
                let call: unsafe extern "C" fn(*const u8, u32) -> f32 =
                    std::mem::transmute(base + routine);
                call(
                    state,
                    std::ptr::read_volatile((base + 0xa9b3f50) as *const u32),
                )
            });
        }
        let call: unsafe extern "C" fn(u32, u32) -> f32 =
            std::mem::transmute(*BASE.get().unwrap() + original);
        call(pad, hash)
    }
}
unsafe extern "C" fn normal(pad: u32, hash: u32) -> f32 {
    // SAFETY: original normal-query ABI.
    unsafe { float_query(pad, hash, 0xa33560, 0x501bc80) }
}
unsafe extern "C" fn unscaled(pad: u32, hash: u32) -> f32 {
    // SAFETY: original unscaled-query ABI.
    unsafe { float_query(pad, hash, 0x4beb8a0, 0x53d54a0) }
}
unsafe extern "C" fn integer(pad: u32, hash: u32) -> u32 {
    // SAFETY: original integer-query ABI and scale read from its VMULSS literal.
    unsafe {
        if sample(pad, hash).is_some() {
            return ((normal(pad, hash) * 127.5) as i32)
                .clamp(-127, 128)
                .wrapping_add(127) as u32;
        }
        let call: unsafe extern "C" fn(u32, u32) -> u32 =
            std::mem::transmute(*BASE.get().unwrap() + 0x4beb800);
        call(pad, hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Test the exact adapter used by the UI call sites. The mock represents
    // only the native primitive's threshold/filter contract; runtime execution
    // of the title's primitive still requires the live game.
    unsafe extern "C" fn edge_fixture(
        ptr: *const u8,
        release: u32,
        threshold: f32,
        flags: u32,
    ) -> bool {
        unsafe {
            assert_eq!(flags, 0x1234);
            if *ptr.add(0x45) != 1 || *ptr.add(0x46) & 1 != 0 {
                return false;
            }
            let samples = std::ptr::read_unaligned(ptr.add(8).cast::<*const f32>());
            let (current, previous) = (*samples.add(1) > threshold, *samples.add(3) > threshold);
            if release != 0 {
                previous && !current
            } else {
                current && !previous
            }
        }
    }
    unsafe extern "C" fn release_fixture(
        ptr: *const u8,
        _: u32,
        threshold: f32,
        flags: u32,
    ) -> bool {
        unsafe { edge_fixture(ptr, 1, threshold, flags) }
    }
    #[test]
    fn native_ui_edges_replace_physical_input_and_keep_filters_and_release() {
        let mut header = [0u64; 10];
        let mut samples = [0f32; 12];
        samples[1] = 1.0; // the old physical Ctrl / jump channel is held
        unsafe {
            let ptr = header.as_mut_ptr().cast::<u8>();
            std::ptr::write_unaligned(ptr.add(4).cast::<u32>(), 1);
            std::ptr::write_unaligned(ptr.add(8).cast::<*const f32>(), samples.as_ptr());
            *ptr.add(0x45) = 1;
            let _scope = Scope::enter(Some(Sample::default()));
            assert!(!scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
            {
                let _scope = Scope::enter(None);
                assert!(scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
            }
            {
                let _scope = Scope::enter(Some(Sample {
                    current: 1.0,
                    previous: 0.0,
                }));
                assert!(scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
                *ptr.add(0x46) = 1;
                assert!(!scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
                *ptr.add(0x46) = 0;
                *ptr.add(0x45) = 0;
                assert!(!scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
                *ptr.add(0x45) = 1;
            }
            {
                let _scope = Scope::enter(Some(Sample {
                    current: 0.0,
                    previous: 1.0,
                }));
                assert!(scoped_edge(ptr, 0, 0.5, 0x1234, release_fixture));
                assert!(!scoped_edge(ptr, 0, 0.5, 0x1234, edge_fixture));
            }
            assert_eq!(samples[1], 1.0);
        }
    }
    #[test]
    fn descriptor_copy_replaces_values_and_preserves_filters_without_mutating_source() {
        let mut header = [0u64; 10];
        let values = [5.0f32; 12];
        unsafe {
            let ptr = header.as_mut_ptr().cast::<u8>();
            std::ptr::write_unaligned(ptr.add(4).cast::<u32>(), 1);
            std::ptr::write_unaligned(ptr.add(8).cast::<*const f32>(), values.as_ptr());
            *ptr.add(0x45) = 0xa5;
            *ptr.add(0x46) = 0x5a;
            std::ptr::write_unaligned(ptr.add(0x40).cast::<f32>(), 0.75);
            let original = header;
            with_sample_state(
                ptr,
                Sample {
                    current: 0.0,
                    previous: 1.0,
                },
                |copy| {
                    let samples = std::ptr::read_unaligned(copy.add(8).cast::<*const f32>());
                    assert_eq!(*samples.add(1), 0.0); // no OR with held physical channel
                    assert_eq!(*samples.add(3), 1.0);
                    assert_eq!(*copy.add(0x45), 0xa5);
                    assert_eq!(*copy.add(0x46), 0x5a);
                    assert_eq!(std::ptr::read_unaligned(copy.add(0x40).cast::<f32>()), 0.75);
                },
            );
            assert_eq!(header, original);
            assert_eq!(values, [5.0; 12]);
        }
    }
}
