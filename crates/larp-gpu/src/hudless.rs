//! The colour of a presented frame without the title's interface, for
//! frame generation's UI exclusion (DLSS-G's `DLSSG.HUDLess`, FSR's
//! `hudless`): where the interface is drawn into the texture the title
//! presents by one triangle of the interface composite, the texture as it
//! is before that draw is copied into one of our textures in front of it,
//! and the present after the list's submission tags the frame with the
//! copy. Mirrors `victory-gpu`'s `streamline.rs` hudless capture.
//!
//! A copy is recorded by [`before_target_draw`], called from
//! `crate::draw` before a draw into a single colour target with no
//! depth, while frame generation is on ([`wanted`]): the target is one
//! the title presents ([`SHOWN`]) and the draw is the title's interface
//! composite ([`INTERFACE_COMPOSITE`]; `triangle`: one triangle, one
//! instance). One copy a list ([`crate::host::HostList::hudless`]); a
//! list that recorded one has it taken at its submission
//! ([`submitted`], from `crate::host`), and the present of its target
//! ([`presented`], from `crate::dlssfg`) takes the first copy submitted
//! for it since the target's last present.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST,
    ID3D12Resource,
};
use windows::core::Interface;

use crate::host::HostList;
use crate::object::This;
use crate::pipeline::host::HostPipeline;

/// The title's interface composite where the interface is no plane of the
/// present: one triangle that blends the interface target over the
/// frame's colour, the frame's last draw into the texture it presents.
/// The hashes are the shaders' content hashes (`pipeline.rs` `Shader::hash`,
/// blake3's first 16 hex digits), as `victory-gpu` names the same draw.
pub(crate) const INTERFACE_COMPOSITE: [&str; 2] = ["0602c2384acbb3b2", "a78d088fa55aa495"];

/// Whether draws are looked at for the colour without the interface:
/// frame generation is asked for or already generating (NGX **or** Streamline),
/// and the capture has not been switched off with `LARP_FG_HUDLESS=0` (the
/// escape hatch if the composite detection ever misbehaves on a machine: frame
/// generation then works exactly as it did before this capture existed).
///
/// Gate on [`crate::dlssfg::asked_count`] as well as `generated_each`: Streamline
/// FG never raises NGX's generated count, but still needs HUD-less colour.
#[inline]
pub(crate) fn wanted() -> bool {
    static OFF: AtomicBool = AtomicBool::new(false);
    static CHECKED: AtomicBool = AtomicBool::new(false);
    if !CHECKED.load(Ordering::Relaxed) {
        let off = std::env::var("LARP_FG_HUDLESS")
            .is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false" | "no"));
        OFF.store(off, Ordering::Relaxed);
        CHECKED.store(true, Ordering::Relaxed);
        if off {
            tracing::info!("hudless: LARP_FG_HUDLESS=0, interface capture off");
        }
    }
    !OFF.load(Ordering::Relaxed)
        && (crate::dlssfg::asked_count() != 0
            || crate::dlssfg::generated_each() != 0
            || (crate::slfg::live() && crate::dlssfg::streamline_requested_count() != 0)
            || crate::xefg::hudless_wanted()
            || crate::dlssnr::active())
}

/// The host textures of the last presents (their addresses): the textures
/// the title presents (it has two, in turn).
static SHOWN: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
static SHOWN_NEXT: AtomicU32 = AtomicU32::new(0);

/// A copy of a presented texture taken in front of the interface composite.
struct Copied {
    id: u64,
    /// The host texture copied (its address).
    target: usize,
    texture: Arc<ID3D12Resource>,
}

/// The copies recorded in lists not submitted yet, and those submitted and
/// not presented yet, in submission order.
static HUD_PENDING: Mutex<Vec<Copied>> = Mutex::new(Vec::new());
static HUD_SUBMITTED: Mutex<Vec<Copied>> = Mutex::new(Vec::new());
static HUD_NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Slots kept live while Streamline (or XeFG) still tags a prior present's
/// HUDLess. Four was too few once readers hold the `Arc` past Present —
/// overwriting a still-tagged slot left FG sampling a stale / smeared colour
/// under small scene motion (blur that would not clear until a hard look).
/// In-flight MFG + late presents can still hold several Arcs; 12 exhausted under
/// 4x–6x and left HUDLess untagged → hair/light flash. Keep headroom.
const HUDLESS_SLOTS: usize = 16;

/// The textures the copies go to in turn (a present reads one while later
/// lists may already be recorded), with their size and format.
struct HudlessTextures {
    size: [u32; 2],
    format: i32,
    /// Descriptor used to grow slots lazily (see [`reserve_texture`]).
    template: D3D12_RESOURCE_DESC,
    textures: [Option<Arc<ID3D12Resource>>; HUDLESS_SLOTS],
}

static HUD_TEXTURES: Mutex<Option<HudlessTextures>> = Mutex::new(None);

// Since the last line about it (every ten seconds): copies recorded,
// presents tagged with one, presents with frame generation on that had
// none, composite draws, those after a copy in their list, draws of other
// pipelines into a presented texture, copies with no free texture.
static HUD_COUNTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
const HUD_COPIES: usize = 0;
const HUD_TAGGED: usize = 1;
const HUD_MISSING: usize = 2;
const HUD_COMPOSITES: usize = 3;
const HUD_AGAIN: usize = 4;
const HUD_OTHERS: usize = 5;
const HUD_BUSY: usize = 6;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the card's time in the copy [`before_target_draw`] records goes
/// under (`crate::cardzones`): the draw behind it takes a mark of its own.
pub(crate) const CARD_COPY: &str =
    "layer: frame generation's copy of the colour without the interface";

/// Before a draw of `pipeline` into `target` alone (no depth), with frame
/// generation: if `target` is a texture the title presents and the draw is
/// the title's interface composite ([`INTERFACE_COMPOSITE`]; `triangle`:
/// one triangle, one instance), the target as it is now, the frame
/// without the interface, is copied into a texture of ours, recorded into
/// `list` in front of the draw; the present after the list's submission
/// takes it as the colour without the interface. One copy a list. Other
/// pipelines that draw into a presented texture are named in the log once
/// each with their shader hashes: the interface is in the copy if one of
/// them draws it before the composite, and the hashes say whether the
/// composite's are [`INTERFACE_COMPOSITE`]'s.
pub(crate) fn before_target_draw(
    list: &HostList,
    target: This,
    pipeline: &HostPipeline,
    triangle: bool,
) {
    let Some(texture) = crate::resource::host_resource(target) else {
        return;
    };
    let shown = texture.as_raw() as usize;
    if !SHOWN.iter().any(|s| s.load(Ordering::Relaxed) == shown) {
        return;
    }
    let composite = triangle
        && INTERFACE_COMPOSITE
            .iter()
            .all(|hash| pipeline.stages.iter().any(|s| s.shader.hash == *hash));
    if !composite {
        HUD_COUNTS[HUD_OTHERS].fetch_add(1, Ordering::Relaxed);
        static SEEN: Mutex<Vec<usize>> = Mutex::new(Vec::new());
        let key = std::ptr::from_ref(pipeline) as usize;
        let mut seen = lock(&SEEN);
        if !seen.contains(&key) && seen.len() < 24 {
            seen.push(key);
            let hashes: Vec<&str> = pipeline
                .stages
                .iter()
                .map(|s| s.shader.hash.as_str())
                .collect();
            tracing::info!(
                pipeline = %pipeline.name,
                state = %pipeline.state,
                triangle,
                hashes = ?hashes,
                after_the_copy_in_its_list = list.hudless() != 0,
                "frame generation: this pipeline draws into the texture the title presents (the scene's \
                 composite does; an interface drawn here before the interface composite would be in the \
                 colour without the interface)"
            );
        }
        return;
    }
    HUD_COUNTS[HUD_COMPOSITES].fetch_add(1, Ordering::Relaxed);
    if list.hudless() != 0 {
        HUD_COUNTS[HUD_AGAIN].fetch_add(1, Ordering::Relaxed);
        return;
    }
    let id = HUD_NEXT_ID.fetch_add(1, Ordering::Relaxed) + 1;
    // The target's host copy and the layout it is in at this point of the
    // list's recording: the copy's barriers bracket from and back to it.
    let Some(host_texture) = crate::resource::host_copy(target) else {
        return;
    };
    let Some(layout) = list.layout_now(&host_texture) else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "frame generation: the presented texture has more than one subresource; no colour without \
                 the interface is copied for it (said once)"
            );
        }
        return;
    };
    let Some(copy) = hudless_texture(texture, id) else {
        return;
    };
    crate::cardzones::own(list, CARD_COPY);
    // To a layout that holds the copy's read, the copy, back to the layout
    // the draw's own preparation finds it in.
    let [to, back] = crate::barriers::around(
        texture,
        crate::barriers::WHOLE,
        layout,
        crate::barriers::ACCESS_COPY_SOURCE,
    );
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&to));
    // SAFETY: an open list; the source is in a copy-source layout in it,
    // ours is a copy's destination; same size, one level, formats of one
    // family.
    unsafe { list.list.CopyResource(copy.as_ref(), texture) };
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&back));
    list.hold(Box::new(copy.clone()));
    // The host copy outlives the title's release of its resource until the
    // list has run.
    list.hold(Box::new(host_texture));
    let mut pending = lock(&HUD_PENDING);
    pending.retain(|c| id.saturating_sub(c.id) < 16);
    pending.push(Copied {
        id,
        target: shown,
        texture: copy.clone(),
    });
    drop(pending);
    list.mark_hudless(id);
    HUD_COUNTS[HUD_COPIES].fetch_add(1, Ordering::Relaxed);
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !ONCE.swap(true, Ordering::Relaxed) {
        // SAFETY: a live texture.
        let desc = unsafe { texture.GetDesc() };
        tracing::info!(
            width = desc.Width,
            height = desc.Height,
            format = desc.Format.0,
            pipeline = %pipeline.name,
            state = %pipeline.state,
            "frame generation: the colour without the interface is copied in front of the title's \
             interface composite (first time)"
        );
    }
}

/// One of the four textures the colour without the interface is copied to
/// (the first of them, from `id` on, that no pending or submitted copy
/// still names), made like `target` in the swap chain's format; `None` if
/// `target` is no plain 2D texture of a format that is shown, or all four
/// are in use.
fn hudless_texture(target: &ID3D12Resource, id: u64) -> Option<Arc<ID3D12Resource>> {
    // SAFETY: a live texture.
    let desc = unsafe { target.GetDesc() };
    let plain = desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.DepthOrArraySize == 1
        && desc.MipLevels == 1
        && desc.SampleDesc.Count == 1;
    let format = crate::host::swap_format(desc.Format).filter(|_| plain);
    let Some(format) = format else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                format = desc.Format.0,
                levels = desc.MipLevels,
                samples = desc.SampleDesc.Count,
                "frame generation: the presented texture cannot be copied for the colour without the \
                 interface; none is tagged (said once)"
            );
        }
        return None;
    };
    let size = [desc.Width as u32, desc.Height];
    let mut slot = lock(&HUD_TEXTURES);
    if slot
        .as_ref()
        .is_none_or(|t| t.size != size || t.format != format.0)
    {
        let mut ours = desc;
        ours.Format = format;
        ours.Flags = D3D12_RESOURCE_FLAG_NONE;
        // 0 is D3D12's default (a committed texture is placed at 64 KiB
        // anyway). Streamline's cloneResource only accepts 0: a stated
        // 65536 makes it log that the alignment is unsupported and override
        // it to 0, so naming it bought nothing and warned on every enable.
        ours.Alignment = 0;
        // Grow on demand up to HUDLESS_SLOTS — allocating all twelve full-res
        // copies up front burned hundreds of MiB and contended the heap.
        *slot = Some(HudlessTextures {
            size,
            format: format.0,
            template: ours,
            textures: std::array::from_fn(|_| None),
        });
    }
    let pool = slot.as_mut()?;
    // The reservation stays live while a copy is pending or submitted, and
    // while Streamline / XeFG still hold the `Arc` after Present.
    if let Some(texture) = reserve_texture(pool, id) {
        return Some(texture);
    }
    HUD_COUNTS[HUD_BUSY].fetch_add(1, Ordering::Relaxed);
    None
}

fn reserve_texture(pool: &mut HudlessTextures, id: u64) -> Option<Arc<ID3D12Resource>> {
    let start = id as usize % HUDLESS_SLOTS;
    for i in 0..HUDLESS_SLOTS {
        let idx = (start + i) % HUDLESS_SLOTS;
        match &pool.textures[idx] {
            Some(texture) if Arc::strong_count(texture) == 1 => return Some(texture.clone()),
            Some(_) => {}
            None => {
                let made = crate::dlssfg::texture(&pool.template, D3D12_RESOURCE_STATE_COPY_DEST)
                    .map(Arc::new)?;
                pool.textures[idx] = Some(made.clone());
                return Some(made);
            }
        }
    }
    None
}

/// A host list that recorded copy `id` of the colour without the interface
/// is submitted (in submission order, before the present that follows it).
pub(crate) fn submitted(id: u64) {
    if id == 0 {
        return;
    }
    let copied = {
        let mut pending = lock(&HUD_PENDING);
        let at = pending.iter().position(|c| c.id == id);
        at.map(|i| pending.swap_remove(i))
    };
    if let Some(copied) = copied {
        let mut submitted = lock(&HUD_SUBMITTED);
        if submitted.len() >= 8 {
            submitted.remove(0);
        }
        submitted.push(copied);
    }
}

/// Drop all HUDLess pool textures and pending/submitted copies.
///
/// Call before an FG swap-chain remake so 4K colour copies are not stacked
/// on the new proxy chain (peak VRAM → ResizeBuffers / LLVM OOM).
pub(crate) fn release_pool() {
    lock(&HUD_PENDING).clear();
    lock(&HUD_SUBMITTED).clear();
    *lock(&HUD_TEXTURES) = None;
}

/// At a present of host texture `shown`: it is one the title presents
/// Copy the swap-chain back buffer as it stands (scene only) into a HUDLess
/// slot for Streamline. Used when the title's pre-UI capture is missing, or
/// when UI planes / the F9 overlay will be drawn onto `back` before Present:
/// without a HUDLess tag, DLSS-G warps that UI and leaves a dark streak where
/// the performance panel sits (upper left).
///
/// `back` must currently be in `back_state`; it is returned to that state.
pub(crate) fn snapshot_back(
    list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    back_state: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES,
) -> Option<Arc<ID3D12Resource>> {
    let id = HUD_NEXT_ID.fetch_add(1, Ordering::Relaxed) + 1;
    let dest = hudless_texture(back, id)?;
    let to_src = crate::host::transition(
        back,
        back_state,
        windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_COPY_SOURCE,
    );
    let from_src = crate::host::transition(
        back,
        windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_COPY_SOURCE,
        back_state,
    );
    // SAFETY: open list; `back` bridged to COPY_SOURCE; `dest` stays COPY_DEST.
    unsafe {
        list.ResourceBarrier(&[to_src]);
        list.CopyResource(dest.as_ref(), back);
        list.ResourceBarrier(&[from_src]);
    }
    HUD_COUNTS[HUD_COPIES].fetch_add(1, Ordering::Relaxed);
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !ONCE.swap(true, Ordering::Relaxed) {
        tracing::info!(
            "frame generation: Streamline HUDLess taken from the back buffer before UI / overlay (title capture was missing or UI planes are separate)"
        );
    }
    Some(dest)
}

pub(crate) fn presented_for_xefg(shown: &ID3D12Resource) -> Option<Arc<ID3D12Resource>> {
    let shown_addr = shown.as_raw() as usize;
    if !SHOWN
        .iter()
        .any(|s| s.load(Ordering::Relaxed) == shown_addr)
    {
        SHOWN[SHOWN_NEXT.fetch_add(1, Ordering::Relaxed) as usize % SHOWN.len()]
            .store(shown_addr, Ordering::Relaxed);
    }
    let mut submitted = lock(&HUD_SUBMITTED);
    // Several submitted composites may target the same title buffer before
    // it is presented. Its contents are from the last submission, so the
    // matching HUDLess must also be the last one, not an older scene copy.
    let latest = submitted
        .iter()
        .rposition(|c| c.target == shown_addr)
        .map(|i| submitted.remove(i));
    submitted.retain(|c| c.target != shown_addr);
    if latest.is_some() {
        HUD_COUNTS[HUD_TAGGED].fetch_add(1, Ordering::Relaxed);
    } else if wanted() {
        HUD_COUNTS[HUD_MISSING].fetch_add(1, Ordering::Relaxed);
    }
    // Every ten seconds: where the copies stand.
    static REPORT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut report = lock(&REPORT);
    let now = std::time::Instant::now();
    if report.is_none_or(|last| now.duration_since(last) >= std::time::Duration::from_secs(10)) {
        *report = Some(now);
        drop(report);
        let take = |n: usize| HUD_COUNTS[n].swap(0, Ordering::Relaxed);
        tracing::debug!(
            copies = take(HUD_COPIES),
            tagged = take(HUD_TAGGED),
            missing = take(HUD_MISSING),
            composites = take(HUD_COMPOSITES),
            again = take(HUD_AGAIN),
            others = take(HUD_OTHERS),
            busy = take(HUD_BUSY),
            "frame generation: hudless copies, last ten seconds"
        );
    }
    latest.map(|c| c.texture)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reserve_slot(
        textures: &mut [Option<Arc<usize>>; HUDLESS_SLOTS],
        id: u64,
    ) -> Option<Arc<usize>> {
        let start = id as usize % HUDLESS_SLOTS;
        for i in 0..HUDLESS_SLOTS {
            let idx = (start + i) % HUDLESS_SLOTS;
            if let Some(texture) = &textures[idx]
                && Arc::strong_count(texture) == 1
            {
                return Some(texture.clone());
            }
        }
        None
    }

    #[test]
    fn a_reserved_hudless_texture_stays_unavailable_until_the_reader_releases_it() {
        let mut textures = std::array::from_fn(|slot| Some(Arc::new(slot)));
        let pending = reserve_slot(&mut textures, 0).unwrap();
        let held = reserve_slot(&mut textures, 1).unwrap();
        let reserved: Vec<_> = (2..HUDLESS_SLOTS)
            .map(|id| reserve_slot(&mut textures, id as u64).unwrap())
            .collect();
        assert!(reserve_slot(&mut textures, 0).is_none());
        drop(pending);
        assert_eq!(*reserve_slot(&mut textures, 1).unwrap(), 0);
        drop(held);
        assert_eq!(*reserve_slot(&mut textures, 1).unwrap(), 1);
        drop(reserved);
    }
}
