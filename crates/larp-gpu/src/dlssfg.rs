//! Frame generation between the title's presented frames, by one of two
//! generators: NVIDIA's DLSS frame generation, or AMD's FSR frame
//! generation ([`crate::fsrfg`]). How many frames are generated to each of
//! the title's (none, or one to five: 2x to 6x) and by which
//! generator are asked for at any time ([`ask`], [`ask_generator`], from the
//! layer's settings: at the start and from its menu), within what the
//! generator offers ([`offered`]: DLSS up to five, FSR one); off until
//! asked. Unless one is named, DLSS generates where NGX offers frame
//! generation, else FSR where AMD's runtime does. Either generator works
//! with either of the layer's upscalers: both answer the title's upscaler
//! dispatch, which gives frame generation its inputs.
//!
//! DittoSR's generator ([`Generator::Ditto`]) is the FSR path
//! ([`crate::fsrfg`]) on DittoSR's runtime ([`crate::ffx::Library::Ditto`]),
//! one frame to each of the title's. It is named, never the default.
//!
//! DLSS's feature is NGX's frame generation, made and evaluated through the
//! same core the upscaler uses ([`crate::dlss`]); nothing of NVIDIA's is
//! linked. FSR's context is made and driven through AMD's runtime
//! ([`crate::ffx`]). Both write into the same pictures of ours, and need
//! the same three things of each of the title's frames:
//!
//! - its depth and motion vectors, which the title names in its upscaler
//!   dispatch and may write again before its present: [`dispatched`] copies
//!   them, in the title's list where the dispatch stands, into textures of
//!   ours;
//! - its camera, read from the title's viewport record at the same point
//!   (through what `apps/larp` set with [`set_camera_source`]);
//! - its final picture, which is what the title presents: [`present`].
//!
//! The title records a frame's dispatch, submits its lists and presents on
//! different threads, and it records the next frame while this one is still
//! to be presented; so what [`dispatched`] gathers waits by title list until
//! that list is submitted ([`submitted`], on the thread that also presents).
//!
//! At a present the frames between the last picture and this one are
//! generated on a list of ours and the first is shown at once; the others
//! and the title's own picture, kept in a texture of ours, are shown at
//! even steps of the title's frame time by a thread of ours ([`pacer`]).
//! The pacer presents generated pictures with `DXGI_PRESENT_DO_NOT_WAIT` so a
//! full flip queue cannot block inside [`PRESENTING`] and stall the title
//! (native FPS collapse at 4x–6x).
//! The title's present call never waits for any of it.
//!
//! Where the title presents more planes than its picture (`crate::planes`:
//! its interface, of another size), frames are generated from the picture
//! alone, at its own size. The other planes are copied into textures of
//! ours at the present, since the title draws into its own again before
//! the last of the frame's pictures is shown, and every picture shown is
//! drawn over the window with those copies blended over it: the generated
//! ones carry the interface of the frame they lead up to, and no interface
//! goes through the generation.
//!
//! A count asked for is taken at the title's next present ([`switch`]),
//! the one point where nothing of ours is between two of its frames but
//! what still waits to be shown of the last, which every present catches
//! up with:
//!
//! - on: the presenting side ([`Presenting`]) is made there and the pacer
//!   started; inputs gathered before are let go, so the first frame
//!   generated to is one whose dispatch was copied after; the feature is
//!   made at the first frame with inputs;
//! - off: what waits of the last frame is caught up with, our lists are
//!   waited for, and the presenting side, the feature, our pictures and
//!   input copies are released; the title's presents go the plain way, as
//!   in a run that never had frame generation;
//! - from one count to another: the feature stays, since the count is
//!   given to it with each evaluation (`DLSSG.MultiFrameCount`), not at its
//!   making; our pictures are made again for the new count and its next
//!   evaluation starts anew;
//! - from one generator to the other: the other's feature is made at the
//!   next frame with inputs, and the one before goes once the lists that
//!   named it have run; the generation starts anew.
//!
//! A generator given up after failures ([`give_up`]) goes off at the next
//! present and stays off: a count asked of it later is not taken, and
//! [`offered`] says why; unless one is named, the other generates if it
//! can. A feature a generator refuses to make is not asked of it again
//! for the same picture, render size and flags; it steps aside meanwhile,
//! and the other does not take over.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_BOX, D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
    D3D12_FENCE_FLAG_NONE, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE_DEFAULT,
    D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_0, D3D12_RESOURCE_BARRIER_TYPE_UAV,
    D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D,
    D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
    D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE,
    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
    D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET,
    D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATES, D3D12_RESOURCE_UAV_BARRIER,
    D3D12_TEXTURE_COPY_LOCATION, D3D12_TEXTURE_COPY_LOCATION_0,
    D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, ID3D12CommandAllocator, ID3D12CommandList,
    ID3D12Fence, ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_INVALID_CALL, DXGI_ERROR_WAS_STILL_DRAWING, DXGI_PRESENT,
    DXGI_PRESENT_ALLOW_TEARING, DXGI_PRESENT_DO_NOT_WAIT, IDXGISwapChain3,
};
use windows::core::Interface;

use crate::dlss::{Map, Params, init_result_text, result_text, succeeded};
use crate::host::{Host, HostList, transition};
use crate::object::This;

/// `NVSDK_NGX_Feature_FrameGeneration`.
const NGX_FEATURE_FRAME_GENERATION: i32 = 11;

/// The most frames generated to one of the title's (a 6x rate).
const MOST_GENERATED: u32 = 5;

/// The state our input copies are in between the lists that use them.
const INPUT_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

/// The state our pictures (the kept frame and the generated ones) are in
/// between the lists that use them: the two they are shown from, a copy
/// where a picture has the window's size and nothing lies over it, a draw
/// where not.
const PICTURE_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(
    D3D12_RESOURCE_STATE_COPY_SOURCE.0 | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0,
);

/// The state our copies of the planes over the picture are in between the
/// lists that use them: the one they are drawn from.
const OVER_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;

/// Evaluations that fail in a row before a generator is given up for the
/// run.
const FAILURES_TO_GIVE_UP: u32 = 8;

/// The frames FSR generates to one of the title's: the one between two of
/// them (`frame-interpolation.md`).
const FSR_MOST: u32 = 1;

/// What generates the frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generator {
    /// NVIDIA's, through NGX.
    Dlss,
    /// AMD's, through its FidelityFX runtime ([`crate::fsrfg`]).
    Fsr,
    /// The layer's own, from the title's motion vectors ([`crate::mvfg`]).
    Mvfg,
    /// DittoSR's, through its runtime, on the same path as AMD's.
    Ditto,
    /// Apex Neural Rendering's, through its own provider ([`crate::anrfg`]),
    /// on the path DLSS's feature takes.
    Anr,
}

impl Generator {
    const ALL: [Generator; 5] = [
        Generator::Dlss,
        Generator::Fsr,
        Generator::Mvfg,
        Generator::Ditto,
        Generator::Anr,
    ];

    fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Generator::Dlss => "DLSS",
            Generator::Fsr => "FSR",
            Generator::Mvfg => "MVFG",
            Generator::Ditto => "DittoSR",
            Generator::Anr => "ANR",
        }
    }

    /// What the card's time in its generation goes under
    /// (`crate::cardzones`).
    fn card_name(self) -> &'static str {
        match self {
            Generator::Dlss => "layer: DLSS frame generation",
            Generator::Fsr => "layer: FSR frame generation",
            Generator::Mvfg => "layer: MVFG frame generation",
            Generator::Ditto => "layer: DittoSR frame generation",
            Generator::Anr => "layer: ANR frame generation",
        }
    }

    /// The FidelityFX runtime of a generator on the FSR path.
    fn library(self) -> crate::ffx::Library {
        match self {
            Generator::Ditto => crate::ffx::Library::Ditto,
            _ => crate::ffx::Library::Amd,
        }
    }
}

/// The count last given to [`ask`].
static ASKED: AtomicU32 = AtomicU32::new(0);

/// Dynamic Multi Frame Generation (Streamline `DLSSGMode::eDynamic`): the
/// runtime picks how many frames to generate toward a target rate.
static ASKED_DYNAMIC: AtomicBool = AtomicBool::new(false);
/// Target FPS bits for dynamic MFG (`0.0` = follow the display refresh rate).
static DYNAMIC_TARGET_FPS_BITS: AtomicU32 = AtomicU32::new(0);

/// The generator last given to [`ask_generator`]: 1 DLSS, 2 FSR, 3 MVFG,
/// 4 DittoSR, 5 ANR, 6 XeFG, 7 MAKO, 0 the default.
static ASKED_GENERATOR: AtomicU32 = AtomicU32::new(0);

/// ANR's value in [`ask_generator`]'s numbering.
const ANR_ID: u32 = 5;

/// Intel XeFG's value in [`ask_generator`]'s numbering (not a [`Generator`]).
const XEFG_ID: u32 = 6;

pub(crate) fn xefg_requested() -> bool {
    ASKED_GENERATOR.load(Relaxed) == XEFG_ID
}

/// MAKO's number as a generator asked for. It is none of [`Generator`]: it
/// generates outside the layer ([`crate::mako`]), from the frames the title
/// presents, and while it is the one asked for the layer generates nothing
/// itself.
const MAKO_ID: u32 = 7;

/// MAKO was named off Wine, where there is none of it: refused, the default
/// generator runs, and the menu says why.
static MAKO_OFF_WINE: AtomicBool = AtomicBool::new(false);

/// The generator [`ask_generator`] takes for `which`: 1 to 4 and ANR as named,
/// MAKO only under Wine (`wine`), else none (the default generator).
fn taken_generator(which: Option<u32>, wine: bool) -> u32 {
    match which {
        Some(n @ 1..=4) => n,
        Some(ANR_ID) => ANR_ID,
        Some(XEFG_ID) => XEFG_ID,
        Some(MAKO_ID) if wine => MAKO_ID,
        _ => 0,
    }
}

/// MAKO is the generator asked for: only ever under Wine ([`taken_generator`]).
fn mako_asked() -> bool {
    ASKED_GENERATOR.load(Relaxed) == MAKO_ID
}

#[cfg(test)]
mod mako_choice_tests {
    use super::{ANR_ID, MAKO_ID, taken_generator};

    #[test]
    fn mako_is_taken_only_under_wine() {
        assert_eq!(taken_generator(Some(MAKO_ID), false), 0);
        assert_eq!(taken_generator(Some(MAKO_ID), true), MAKO_ID);
        assert_eq!(taken_generator(Some(ANR_ID), false), ANR_ID);
        assert_eq!(taken_generator(Some(2), false), 2);
        assert_eq!(taken_generator(Some(9), true), 0);
        assert_eq!(taken_generator(None, true), 0);
    }
}

/// Gives MAKO its rate: the count asked for while it is the generator asked
/// for, else none (its 0x).
fn tell_mako() {
    crate::mako::ask(if mako_asked() { ASKED.load(Relaxed) } else { 0 });
}

/// [`prepare`]'s findings by generator: the raw hardware/driver most frames
/// each generates to one of the title's, or why it is not there.
/// (`crate::mfg::effective_max_generated` is applied dynamically so late
/// `nvngx_dlssg.dll` loads on Ada/Blackwell are never frozen at 2x.)
static OFFERED: [OnceLock<Result<u32, String>>; Generator::ALL.len()] =
    [const { OnceLock::new() }; Generator::ALL.len()];

/// The versions of FSR frame generation AMD's runtime offers on the card,
/// newest first; and the one it runs for the last context made.
static FSR_VERSIONS: OnceLock<Vec<String>> = OnceLock::new();
static FSR_RUNS: Mutex<Option<String>> = Mutex::new(None);

/// Why a generator was given up for the run, once it was.
static GAVE_UP: [OnceLock<String>; Generator::ALL.len()] =
    [const { OnceLock::new() }; Generator::ALL.len()];

/// Why ANR cannot generate beside Streamline's frame generation: it needs
/// larp's own pacing, which Streamline's proxied swap chain does not have.
const STREAMLINE_CONFLICT: &str = "use larp (own pacing): set LARP_FG_BACKEND=ngx and restart";

/// Frame generation does without [`prepare`] only where the layer does not
/// answer the title's upscaler (or FG passthrough).
const NO_UPSCALER: &str = "the layer does not answer the title's upscaler, and the frame's depth and motion vectors come from its dispatch";

/// `LARP_FG_PRESET` when set to A/B/C; applied only when a backend documents a stable hint.
fn fg_preset_requested() -> Option<String> {
    let v = std::env::var("LARP_FG_PRESET").ok()?;
    let v = v.trim().to_ascii_uppercase();
    matches!(v.as_str(), "A" | "B" | "C").then_some(v)
}

const NO_CAMERA_HOOK: &str = "no hook for this build (the title's viewport records): no camera";

/// Why `generator` has no answer of [`prepare`]'s: the layer does not answer
/// the title's upscaler. Where that is because the generator's own runtime
/// is not there (no `fsr\` or `dlss\` folder, as with an UPDATE package
/// extracted alone), that is what is said: it is what the user can mend.
fn not_prepared(generator: Generator) -> String {
    let upscaler = match generator {
        Generator::Dlss => Some(crate::dlss::DLSS),
        Generator::Fsr => Some(crate::dlss::FSR),
        Generator::Ditto => Some(crate::dlss::DITTO),
        Generator::Mvfg | Generator::Anr => None,
    };
    no_upscaler(upscaler.and_then(crate::dlss::why_missing))
}

/// [`not_prepared`]'s words, by why the generator's runtime is not there.
fn no_upscaler(runtime: Option<&str>) -> String {
    match runtime {
        Some(why) => format!(
            "its runtime is not there ({why}), so the layer does not answer the title's upscaler"
        ),
        None => NO_UPSCALER.to_owned(),
    }
}

/// `generator` can generate in this run.
fn can(generator: Generator) -> bool {
    GAVE_UP[generator.index()].get().is_none()
        && matches!(OFFERED[generator.index()].get(), Some(Ok(_)))
}

/// The most frames `generator` can generate to one of the title's, or why
/// it cannot in this run.
fn offered_by(generator: Generator) -> Result<u32, String> {
    if let Some(why) = GAVE_UP[generator.index()].get() {
        return Err(format!("given up for the rest of the run: {why}"));
    }
    let raw = OFFERED[generator.index()]
        .get()
        .cloned()
        .unwrap_or_else(|| Err(not_prepared(generator)))?;
    Ok(match generator {
        Generator::Dlss => crate::mfg::effective_max_generated(raw).clamp(1, MOST_GENERATED),
        Generator::Anr => {
            crate::anrfg::max_generated().map_or(raw, |cap| cap.clamp(1, MOST_GENERATED))
        }
        _ => raw,
    })
}

/// The generator [`ask_generator`]'s value `n` names; `None` for 0 (the
/// default) and for a value no generator has.
fn generator_of(n: u32) -> Option<Generator> {
    match n {
        1 => Some(Generator::Dlss),
        2 => Some(Generator::Fsr),
        3 => Some(Generator::Mvfg),
        4 => Some(Generator::Ditto),
        ANR_ID => Some(Generator::Anr),
        _ => None,
    }
}

/// The generator [`ask_generator`] named; unless it named one, DLSS where it
/// can generate, else FSR where it can.
fn chosen() -> Generator {
    match generator_of(ASKED_GENERATOR.load(Relaxed)) {
        Some(generator) => generator,
        None if !can(Generator::Dlss) && can(Generator::Fsr) => Generator::Fsr,
        None => Generator::Dlss,
    }
}

/// The generator that generates when frames are asked for, and the most
/// frames it can generate to one of the title's (DLSS 1 to 3, FSR 1); or
/// why there is no frame generation in this run (no upscaler of the
/// layer's, no camera hook, an old driver, no AMD runtime, given up after
/// failures, ...).
pub fn offered() -> Result<(Generator, u32), String> {
    if xefg_requested() {
        return Err("XeFG uses its own swap chain".to_owned());
    }
    let generator = chosen();
    offered_by(generator)
        .map(|most| (generator, most))
        .map_err(|why| {
            if ASKED_GENERATOR.load(Relaxed) == 0 {
                let fsr = offered_by(Generator::Fsr).err().unwrap_or_default();
                format!("DLSS: {why}; FSR: {fsr}")
            } else {
                format!("{}: {why}", generator.name())
            }
        })
}

/// Asks for `count` frames generated to each of the title's (0: off), from
/// any thread at any time; taken at the title's next present. What will be
/// generated: `count` within what [`offered`] says, 0 where it offers none.
/// Clears a prior [`ask_dynamic`] request.
pub fn ask(count: u32) -> u32 {
    ASKED_DYNAMIC.store(false, Relaxed);
    DYNAMIC_TARGET_FPS_BITS.store(0.0f32.to_bits(), Relaxed);
    let count = count.min(MOST_GENERATED);
    let was = ASKED.swap(count, Relaxed);
    // FG keeps the user's upscaler/scale. Opt-in LARP_FG_OWN_DLSS=1 may
    // temporarily promote OWN→DLSS Quality (restored on Off).
    let promoted = if was == 0 && count != 0 {
        crate::dlss::promote_for_streamline_fg()
    } else if was != 0 && count == 0 {
        crate::dlss::restore_after_streamline_fg();
        false
    } else {
        false
    };
    // OWN+FG passthrough still needs an FFX context remake, but must not flush
    // kept mips (that refill from disk while DLSS-G allocates → hang).
    // Skip when opt-in promote already armed a full reset.
    if !promoted && (was == 0) != (count == 0) && crate::dlss::upscaler() == crate::dlss::OWN {
        crate::dlss::request_fg_light_frame_reset();
    }
    // Streamline: tear down DLSS-G now (no RETAIN); arm Reflex before Present
    // when turning On. Recreate the swap chain on every on/off edge (NVIDIA
    // ProgrammingGuideDLSS_G §18) so Off does not keep the proxy's off-screen
    // copy + queue sync (play.log: Off stuck ~20fps for seconds, re-On → ~15).
    if was != 0 && count == 0 {
        // The host drains Present and GPU work before applying DLSS-G Off and
        // releasing its retained inputs. Calling Streamline here races the
        // in-flight Present worker and its tagged resources.
        // #region agent log
        crate::agent_dbg::log(
            "B,C,D",
            "dlssfg.rs:ask:off",
            "FG ask edge Off",
            &format!(
                "{{\"was\":{was},\"count\":{count},\"upscaler\":{},\"live\":{},\"proxied_ever\":{}}}",
                crate::dlss::upscaler(),
                crate::slfg::live(),
                crate::slfg::swap_chain_was_made()
            ),
        );
        // #endregion
        crate::host::request_fg_swapchain_rebuild();
    } else if was == 0 && count != 0 {
        crate::slfg::arm_reflex_for_fg();
        // Startup 0→N: first presenter() builds the right chain. Rebuild only
        // on a real Off→On edge after a chain has existed.
        let rebuild = crate::slfg::swap_chain_was_made();
        // #region agent log
        crate::agent_dbg::log(
            "A,C,D",
            "dlssfg.rs:ask:on",
            "FG ask edge On",
            &format!(
                "{{\"was\":{was},\"count\":{count},\"upscaler\":{},\"live\":{},\"rebuild\":{rebuild},\"promoted\":{promoted}}}",
                crate::dlss::upscaler(),
                crate::slfg::live()
            ),
        );
        // #endregion
        if rebuild {
            // Opt-in promote remakes RTs first; defer proxy remake until
            // resetting() so both do not allocate in the same present.
            if promoted {
                crate::dlss::defer_fg_swapchain_rebuild_after_promote();
            } else {
                crate::host::request_fg_swapchain_rebuild();
            }
        }
    }
    tell_mako();
    if xefg_requested() && crate::xefg::ready() {
        count.min(1)
    } else {
        wanted().1
    }
}

/// Asks for Streamline dynamic MFG toward `target_fps` frames per second
/// (`0.0`: follow the display refresh rate). Taken at the next present when
/// the Streamline FG backend is live; otherwise status explains the need.
pub fn ask_dynamic(target_fps: f32) {
    let fps = if target_fps.is_finite() && target_fps >= 0.0 {
        target_fps
    } else {
        0.0
    };
    ASKED_DYNAMIC.store(true, Relaxed);
    DYNAMIC_TARGET_FPS_BITS.store(fps.to_bits(), Relaxed);
    // Keep a non-zero fixed ask so OWN+FG passthrough and input gather stay armed;
    // Streamline uses the dynamic mode flag instead of this ceiling alone.
    let was = ASKED.swap(MOST_GENERATED, Relaxed);
    if was == 0 {
        let promoted = crate::dlss::promote_for_streamline_fg();
        if !promoted && crate::dlss::upscaler() == crate::dlss::OWN {
            crate::dlss::request_fg_light_frame_reset();
        }
        crate::slfg::arm_reflex_for_fg();
        if crate::slfg::swap_chain_was_made() {
            if promoted {
                crate::dlss::defer_fg_swapchain_rebuild_after_promote();
            } else {
                crate::host::request_fg_swapchain_rebuild();
            }
        }
    }
}

/// Whether [`ask_dynamic`] is the active request.
pub fn asked_dynamic() -> bool {
    ASKED_DYNAMIC.load(Relaxed)
}

/// Target FPS for dynamic MFG (`0.0` = display refresh).
pub fn dynamic_target_fps() -> f32 {
    f32::from_bits(DYNAMIC_TARGET_FPS_BITS.load(Relaxed))
}

/// Asks for a generator (1 DLSS, 2 FSR, 3 MVFG, 4 DittoSR, 5 ANR, 6 XeFG,
/// 7 MAKO under Wine only; `None`: the default, DLSS where it can generate,
/// else FSR), from any thread at any time; taken at the title's next present
/// (MAKO, outside the layer, within a quarter of a second).
pub fn ask_generator(which: Option<u32>) {
    let taken = taken_generator(which, crate::host::on_wine());
    ASKED_GENERATOR.store(taken, Relaxed);
    MAKO_OFF_WINE.store(which == Some(MAKO_ID) && taken != MAKO_ID, Relaxed);
    tell_mako();
}

/// For the settings menu: how frame generation stands against what was
/// asked for, and which generator generates; empty while none is asked for.
pub fn status() -> String {
    if MAKO_OFF_WINE.load(Relaxed) {
        let count = ASKED.load(Relaxed);
        if count == 0 {
            return larp_core::i18n::format(
                "status.not_there",
                &[
                    &"MAKO: needs Linux for now (a Vulkan layer under Proton); the default generator runs instead"
                        as &dyn std::fmt::Display,
                ],
            );
        }
        return crate::mako::status(count);
    }
    if mako_asked() {
        return crate::mako::status(ASKED.load(Relaxed));
    }
    let asked = asked();
    if asked == 0 && !asked_dynamic() {
        return String::new();
    }
    if xefg_requested() {
        return crate::xefg::status();
    }
    let anr = anr_selected();
    let streamline = crate::slfg::status();
    if !anr && streamline.as_ref().is_some_and(|_| crate::slfg::live()) {
        return streamline.unwrap_or_default();
    }
    if asked_dynamic() {
        let mut said = streamline.unwrap_or_default();
        if !said.is_empty() {
            said.push(' ');
        }
        said.push_str(larp_core::i18n::text("status.fg_dynamic_needs_streamline"));
        return said;
    }
    let (generator, most) = match offered() {
        Ok(found) => found,
        Err(why) => {
            let mut said = streamline.unwrap_or_default();
            if !said.is_empty() {
                said.push(' ');
            }
            said.push_str(&larp_core::i18n::format(
                "status.not_there",
                &[&crate::dlss::unavailable_reason(&why)],
            ));
            return said;
        }
    };
    // Depth / MV come from an upscaler dispatch or OWN+FG passthrough.
    if !crate::dlss::on() && !crate::dlss::fg_passthrough() {
        let mut said = streamline.unwrap_or_default();
        if !said.is_empty() {
            said.push(' ');
        }
        said.push_str(larp_core::i18n::text("status.fg_needs_inputs"));
        return said;
    }
    let count = asked.min(most);
    let scheduled = generator != Generator::Anr || anr_scheduled();
    let mut said = streamline.unwrap_or_default();
    if !said.is_empty() {
        said.push(' ');
    }
    said.push_str(
        &if !scheduled || (running(), generated_each()) != (Some(generator), count) {
            larp_core::i18n::format("status.fg_next_present", &[&generator.name()])
        } else {
            match generator {
                Generator::Dlss => {
                    larp_core::i18n::format("status.fg_dlss_active", &[&count, &(count + 1)])
                }
                Generator::Fsr => larp_core::i18n::format(
                    "status.fg_fsr_active",
                    &[&count, &(count + 1), &fsr_version()],
                ),
                Generator::Mvfg => {
                    larp_core::i18n::format("status.fg_mvfg_active", &[&count, &(count + 1)])
                }
                Generator::Ditto => {
                    larp_core::i18n::format("status.fg_ditto_active", &[&count, &(count + 1)])
                }
                Generator::Anr => {
                    larp_core::i18n::format("status.fg_anr_active", &[&count, &(count + 1)])
                }
            }
        },
    );
    if crate::dlss::fg_passthrough() {
        said.push(' ');
        said.push_str(larp_core::i18n::text("status.fg_passthrough"));
    }
    if let Some(preset) = fg_preset_requested() {
        said.push(' ');
        said.push_str(&larp_core::i18n::format(
            "status.fg_preset_unused",
            &[&preset],
        ));
    }
    if asked > most {
        said.push(' ');
        said.push_str(&larp_core::i18n::format("status.fg_most", &[&(most + 1)]));
    }
    if generator == Generator::Dlss
        && let Some(note) = crate::mfg::status_note()
    {
        said.push(' ');
        said.push_str(&note);
    }
    said
}

/// The version of FSR frame generation that runs: the one AMD's runtime
/// named for the last context made, else the newest it offers, which it
/// makes unless told otherwise.
fn fsr_version() -> String {
    held(&FSR_RUNS).clone().unwrap_or_else(|| {
        FSR_VERSIONS.get().and_then(|v| v.first()).map_or_else(
            || "?".to_owned(),
            |v| larp_core::i18n::format("status.fsr_version_offered", &[v]),
        )
    })
}

/// What was asked for of the layer's own generators: nothing while MAKO is
/// the generator asked for.
fn asked() -> u32 {
    if mako_asked() { 0 } else { ASKED.load(Relaxed) }
}

/// The generator asked for, and the count asked for within what it offers.
fn wanted() -> (Generator, u32) {
    let generator = chosen();
    if xefg_requested() {
        return (generator, 0);
    }
    match offered_by(generator) {
        Ok(most) if can(generator) => (generator, asked().min(most)),
        _ => (generator, 0),
    }
}

/// The frames generated to each of the title's as of its last present (0:
/// off), and the generator (its index and one; 0: off); changed only by
/// [`switch`], under the lock of [`PRESENTING`], which holds a presenting
/// side exactly while they are not 0.
static GENERATED_EACH: AtomicU32 = AtomicU32::new(0);
static RUNNING: AtomicU32 = AtomicU32::new(0);

/// The frames generated to each of the title's now (0: off).
pub fn generated_each() -> u32 {
    GENERATED_EACH.load(Relaxed)
}

/// The generator that generates now.
pub fn running() -> Option<Generator> {
    Generator::ALL
        .into_iter()
        .find(|g| g.index() as u32 + 1 == RUNNING.load(Relaxed))
}

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The title's camera for the frame it is drawing: its camera matrix (rows
/// right, up, back and position in the world; a point of the camera's
/// space times the matrix is the point in the world) and its projection's
/// near and far distance, vertical field of view in degrees and aspect.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub matrix: [[f32; 4]; 4],
    pub near: f32,
    pub far: f32,
    pub fov_degrees: f32,
    pub aspect: f32,
}

static CAMERA_SOURCE: OnceLock<fn() -> Option<Camera>> = OnceLock::new();

/// Sets what reads the title's camera on the thread that records its
/// upscaler dispatch. Without one no frame is generated.
pub fn set_camera_source(source: fn() -> Option<Camera>) {
    let _ = CAMERA_SOURCE.set(source);
}

/// The title's camera as of this recording thread (upscaler dispatch), if hooked.
pub(crate) fn camera_now() -> Option<Camera> {
    CAMERA_SOURCE.get().and_then(|read| read())
}

/// The title's camera as DLSS Ray Reconstruction takes it (`crate::dlss`):
/// world→view and view→clip (unjittered), row-major, row vectors. `None`
/// without a camera hook or a camera that fits the dispatch.
pub(crate) fn camera_matrices(
    planes: [f32; 2],
    fov: f32,
    depth_inverted: bool,
) -> Option<[[[f32; 4]; 4]; 2]> {
    let camera = CAMERA_SOURCE.get().and_then(|read| read())?;
    let view = View::of_parts(&camera, planes, fov, depth_inverted)?;
    Some([single(&view.from_world), single(&view.to_clip)])
}

/// Asks each generator whether it is there, and keeps the answers for
/// [`offered`]: NGX, once [`crate::dlss::prepare`] made it ready, and AMD's
/// runtime, once [`crate::ffx::prepare`] loaded it. The lines to print:
/// each generator's answer, and what frame generation starts with.
pub fn prepare() -> Vec<String> {
    let mut lines = Vec::new();
    for generator in Generator::ALL {
        let _ = OFFERED[generator.index()].get_or_init(|| match generator {
            Generator::Dlss => available_dlss(),
            Generator::Fsr => available_fsr(),
            Generator::Mvfg => available_mvfg(),
            Generator::Ditto => available_ditto(),
            Generator::Anr => available_anr(),
        });
        let found = offered_by(generator);
        let name = generator.name();
        lines.push(match found {
            Ok(most) => format!(
                "frame generation by {name} available: at most {most} generated to each frame of the title ({}x){}",
                most + 1,
                match generator {
                    Generator::Dlss | Generator::Mvfg | Generator::Ditto | Generator::Anr => String::new(),
                    Generator::Fsr => format!("; versions {}", FSR_VERSIONS.get().map_or(String::new(), |v| v.join(", "))),
                }
            ),
            Err(why) => format!("frame generation by {name} not there: {why}"),
        });
    }
    let ((generator, start), asked) = (wanted(), asked());
    let name = generator.name();
    lines.push(format!(
        "frame generation {}; changed in the layer's menu, made at the first present it is on for",
        match start {
            0 => "off at the start".to_owned(),
            n if n < asked => format!(
                "by {name} at the start, {n} generated to each frame ({}x; asked {}x)",
                n + 1,
                asked + 1
            ),
            n => format!(
                "by {name} at the start, {n} generated to each frame ({}x)",
                n + 1
            ),
        },
    ));
    if let Some(line) = crate::mako::prepared() {
        lines.push(line);
    }
    if mako_asked() {
        lines.push(format!(
            "frame generation by MAKO is the one asked for ({} to each frame of the title): the layer's own stay off",
            ASKED.load(Relaxed)
        ));
    }
    lines
}

/// The most frames NGX's feature generates to one of the title's, or why
/// it is not there.
fn available_dlss() -> Result<u32, String> {
    let ngx = crate::dlss::ngx().ok_or("NGX is not ready (DLSS's line says why)")?;
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    let _held = crate::dlss::lock();
    let mut caps = std::ptr::null_mut();
    // SAFETY: the core's export; it writes the map's pointer.
    let result = unsafe { (ngx.capability)(&mut caps) };
    if !succeeded(result) || caps.is_null() {
        return Err(format!(
            "NGX gave no capability parameters ({})",
            result_text(result)
        ));
    }
    let map = Map {
        params: caps,
        layout: ngx.layout,
    };
    let available = map.get_i32(c"FrameGeneration.Available");
    let old_driver = map.get_i32(c"FrameGeneration.NeedsUpdatedDriver");
    let init_result = map.get_i32(c"FrameGeneration.FeatureInitResult");
    let driver = (
        map.get_u32(c"FrameGeneration.MinDriverVersionMajor"),
        map.get_u32(c"FrameGeneration.MinDriverVersionMinor"),
    );
    let most = map.get_u32(c"DLSSG.MultiFrameCountMax");
    // SAFETY: a map from the capability call, which the caller destroys.
    unsafe { (ngx.destroy)(caps) };
    if old_driver.is_some_and(|v| v != 0) {
        return Err(format!(
            "frame generation needs a newer driver (at least {:?}.{:?})",
            driver.0, driver.1
        ));
    }
    if available != Some(1) {
        return Err(format!(
            "frame generation is not available (FrameGeneration.Available {available:?}, FeatureInitResult \
             {}; the model nvngx_dlssg.dll is looked for in {})",
            init_result_text(init_result),
            models_place(crate::dlss::model_folder().is_some())
        ));
    }
    if let Some(note) = count_note(most, crate::dlss::model_folder().is_some(), dlssg_version) {
        tracing::info!("{note}");
    }
    crate::mfg::try_unlock_loaded_providers();
    Ok(most.unwrap_or(1).clamp(1, MOST_GENERATED))
}

/// Where NGX looks for the model `nvngx_dlssg.dll`, as a message says it:
/// `folder_named` is whether `LARP_DLSS_PATH` names a model folder
/// (`crate::dlss::model_folder`); without one NGX has the program's own.
fn models_place(folder_named: bool) -> &'static str {
    let named = folder_named;
    if named {
        "the model folder LARP_DLSS_PATH"
    } else {
        "larp.exe's folder, as LARP_DLSS_PATH names no model folder"
    }
}

/// What is said where NGX reports no maximum of generated frames and 1 is
/// taken: `most` is its `DLSSG.MultiFrameCountMax`, none where it has none.
/// Nothing where it reports one. `folder_named` is as for [`models_place`];
/// `dlssg_version` gives what is said of the model's version
/// ([`dlssg_version`]), and is asked only for a note.
fn count_note(
    most: Option<u32>,
    folder_named: bool,
    dlssg_version: impl FnOnce() -> String,
) -> Option<String> {
    most.is_none().then(|| {
        format!(
            "frame generation by DLSS: NGX reports no maximum number of generated frames \
             (DLSSG.MultiFrameCountMax), so at most 1 is generated to each frame of the title (2x)\n  3x and 4x may \
             need a newer nvngx_dlssg.dll in {}; {}",
            models_place(folder_named),
            dlssg_version()
        )
    })
}

/// The file version of a program file (a DLL), as its version resource
/// holds it: major, minor, build and revision. Read from the resource's
/// `VS_FIXEDFILEINFO`, found by its signature with the structure version
/// 1.0 behind it (`verrsrc.h`); the signature alone is also in the code of
/// a file that reads version resources itself.
fn file_version(file: &[u8]) -> Option<[u16; 4]> {
    // The signature, then the structure's version where the whole is sought.
    let start = [0xFEEF_04BD_u32.to_le_bytes(), 0x0001_0000_u32.to_le_bytes()].concat();
    let at = file.windows(start.len()).position(|w| w == start)?;
    let u32_at = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    let (most, least) = (u32_at(at + 8)?, u32_at(at + 12)?);
    Some([
        (most >> 16) as u16,
        most as u16,
        (least >> 16) as u16,
        least as u16,
    ])
}

/// What a message says of the version of DLSS frame generation's model,
/// `nvngx_dlssg.dll`: `loaded` is the version of the file the process has
/// loaded by that name, `in_folder` that of the file in the model folder.
/// NGX may load a model from elsewhere (one it downloaded, under a name of
/// its own), so only a loaded file's version is said to be the one in use.
fn dlssg_version_said(loaded: Option<[u16; 4]>, in_folder: Option<[u16; 4]>) -> String {
    let dotted = |v: [u16; 4]| format!("{}.{}.{}.{}", v[0], v[1], v[2], v[3]);
    match (loaded, in_folder) {
        (Some(version), _) => format!("the nvngx_dlssg.dll loaded is version {}", dotted(version)),
        (None, Some(version)) => format!(
            "the nvngx_dlssg.dll in the model folder is version {}; NGX may have loaded another",
            dotted(version)
        ),
        (None, None) => {
            "no nvngx_dlssg.dll is loaded by that name or in the model folder: its version is not known".to_owned()
        }
    }
}

/// [`dlssg_version_said`] of this process and its model folder; the
/// folder's file is read only where none is loaded.
fn dlssg_version() -> String {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
    const FILE: &str = "nvngx_dlssg.dll";
    let loaded = || {
        let name: Vec<u16> = FILE.encode_utf16().chain(Some(0)).collect();
        // SAFETY: a terminated name.
        let module = unsafe { GetModuleHandleW(name.as_ptr()) };
        if module.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        // SAFETY: a module's handle and a buffer of the length given.
        let length =
            unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) } as usize;
        // The whole buffer: a path cut short.
        let path = path
            .get(..length)
            .filter(|p| !p.is_empty() && p.len() < 1024)?;
        file_version(&std::fs::read(std::ffi::OsString::from_wide(path)).ok()?)
    };
    let in_folder = || {
        let folder = crate::dlss::model_folder()?;
        file_version(&std::fs::read(std::path::Path::new(&folder).join(FILE)).ok()?)
    };
    let loaded = loaded();
    let in_folder = if loaded.is_none() { in_folder() } else { None };
    dlssg_version_said(loaded, in_folder)
}

#[cfg(test)]
mod dlssg_version_tests {
    use super::{count_note, dlssg_version, dlssg_version_said, file_version, models_place};

    /// A `VS_FIXEDFILEINFO` up to its file version.
    fn fixed(structure: u32, version: [u16; 4]) -> Vec<u8> {
        let [major, minor, build, revision] = version.map(u32::from);
        [
            0xFEEF_04BD,
            structure,
            (major << 16) | minor,
            (build << 16) | revision,
        ]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect()
    }

    #[test]
    fn a_file_version_is_read_from_the_version_resource() {
        let mut file = vec![0x4D, 0x5A, 0x90, 0x00, 0x03];
        file.extend(fixed(0x0001_0000, [310, 2, 1, 0]));
        file.extend([0u8; 16]);
        assert_eq!(file_version(&file), Some([310, 2, 1, 0]));
    }

    /// The driver's `nvngx_dlssg.dll` 310.2.1 has the signature three times
    /// in its code before its resource, each with other bytes behind it.
    #[test]
    fn the_signature_in_code_before_the_resource_is_passed_over() {
        let mut file = fixed(0x00D8_850F, [442, 0, 18432, 0]);
        file.extend([0xCC; 3]);
        file.extend(fixed(0x0001_0000, [310, 9, 16, 0]));
        assert_eq!(file_version(&file), Some([310, 9, 16, 0]));
    }

    #[test]
    fn a_file_without_a_version_resource_has_no_version() {
        assert_eq!(file_version(b"MZ, and nothing of a version"), None);
        assert_eq!(file_version(&fixed(0x00D8_850F, [442, 0, 18432, 0])), None);
        // The resource cut short of its version.
        assert_eq!(
            file_version(&fixed(0x0001_0000, [310, 2, 1, 0])[..12]),
            None
        );
        assert_eq!(file_version(&[]), None);
    }

    #[test]
    fn the_loaded_file_is_the_one_whose_version_is_said_to_be_in_use() {
        let said = dlssg_version_said(Some([310, 2, 1, 0]), Some([310, 9, 16, 0]));
        assert_eq!(said, "the nvngx_dlssg.dll loaded is version 310.2.1.0");
    }

    #[test]
    fn the_folders_file_is_not_said_to_be_the_one_in_use() {
        let said = dlssg_version_said(None, Some([310, 9, 16, 0]));
        assert_eq!(
            said,
            "the nvngx_dlssg.dll in the model folder is version 310.9.16.0; NGX may have loaded another"
        );
    }

    #[test]
    fn no_file_found_is_said_so() {
        let said = dlssg_version_said(None, None);
        assert_eq!(
            said,
            "no nvngx_dlssg.dll is loaded by that name or in the model folder: its version is not known"
        );
    }

    /// Whatever this process and its environment have, one of the three is said.
    #[test]
    fn something_is_said_of_this_process() {
        let said = dlssg_version();
        assert!(said.contains("nvngx_dlssg.dll"), "{said}");
    }

    #[test]
    fn a_missing_most_count_is_noted_with_the_models_version() {
        let note = count_note(None, true, || {
            "the nvngx_dlssg.dll loaded is version 310.2.1.0".to_owned()
        })
        .expect("a note");
        assert!(
            note.contains("at most 1 is generated to each frame of the title (2x)"),
            "{note}"
        );
        assert!(note.starts_with("frame generation by DLSS: "), "{note}");
        assert!(note.contains("DLSSG.MultiFrameCountMax"), "{note}");
        assert!(
            note.contains("3x and 4x may need a newer nvngx_dlssg.dll"),
            "{note}"
        );
        assert!(
            note.ends_with(
                "in the model folder LARP_DLSS_PATH; the nvngx_dlssg.dll loaded is version 310.2.1.0"
            ),
            "{note}"
        );
    }

    #[test]
    fn without_a_model_folder_the_note_names_the_programs_own() {
        let note =
            count_note(None, false, || "its version is not known".to_owned()).expect("a note");
        assert!(
            note.ends_with(
                "nvngx_dlssg.dll in larp.exe's folder, as LARP_DLSS_PATH names no model folder; its version is not known"
            ),
            "{note}"
        );
        assert!(!note.contains("the model folder LARP_DLSS_PATH"), "{note}");
    }

    #[test]
    fn the_models_place_is_the_folder_named_or_the_programs_own() {
        assert_eq!(models_place(true), "the model folder LARP_DLSS_PATH");
        assert_eq!(
            models_place(false),
            "larp.exe's folder, as LARP_DLSS_PATH names no model folder"
        );
    }

    #[test]
    fn a_most_count_ngx_reports_is_not_noted_and_no_file_is_read() {
        for most in [1, 3] {
            assert_eq!(
                count_note(Some(most), true, || panic!("the version was asked for")),
                None
            );
            assert_eq!(
                count_note(Some(most), false, || panic!("the version was asked for")),
                None
            );
        }
    }
}

/// The most frames FSR generates to one of the title's, or why it is not
/// there: AMD's runtime, and a version of its frame generation for the card.
/// The layer's own generator needs only the frame's inputs, which come with the title's upscaler dispatch.
fn available_mvfg() -> Result<u32, String> {
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    Ok(crate::mvfg::MOST)
}

fn available_fsr() -> Result<u32, String> {
    let amd = crate::ffx::Library::Amd;
    crate::ffx::prepare(amd)
        .map_err(|why| format!("AMD's FidelityFX runtime is not there: {why}"))?;
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    let versions: Vec<String> = crate::ffx::versions(amd, crate::ffx::CREATE_FRAMEGENERATION)
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    if versions.is_empty() {
        return Err("AMD's FidelityFX runtime offers no frame generation on this card".to_owned());
    }
    let _ = FSR_VERSIONS.set(versions);
    Ok(FSR_MOST)
}

/// The most frames DittoSR generates to one of the title's, or why it is
/// not there: its runtime. It lists no frame generation versions; whether
/// it makes a context (its ini's `frame_gen=1`) is found when one is made.
fn available_ditto() -> Result<u32, String> {
    crate::ffx::prepare(crate::ffx::Library::Ditto)
        .map_err(|why| format!("DittoSR is not there: {why}"))?;
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    Ok(FSR_MOST)
}

/// The most frames ANR generates to one of the title's, or why it is not
/// there: the title's camera (ANR interpolates with it), larp's own pacing
/// (not Streamline's proxied chain) and the provider at its fixed path.
fn available_anr() -> Result<u32, String> {
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    if crate::slfg::backend_streamline() {
        return Err(STREAMLINE_CONFLICT.to_owned());
    }
    crate::anrfg::provider_path()?;
    Ok(MOST_GENERATED)
}

/// What the layer's answer to the title's upscaler dispatch (DLSS's or
/// FSR's) knows of the frame.
pub(crate) struct Dispatched {
    /// The title's depth and motion vector textures.
    pub depth: This,
    pub vectors: This,
    pub render: [u32; 2],
    pub upscale: [u32; 2],
    pub vectors_scale: [f32; 2],
    /// As passed to the upscaler, in render pixels.
    pub jitter: [f32; 2],
    pub reset: bool,
    /// The two plane distances of the description (the title swaps them
    /// when its depth is inverted) and its vertical field of view, radians.
    pub planes: [f32; 2],
    pub fov: f32,
    pub depth_inverted: bool,
    pub vectors_jittered: bool,
    pub vectors_at_output: bool,
}

/// Our copies of a frame's depth and motion vectors. Whoever names them in
/// a list holds a share until the list has run.
pub(crate) struct InputCopies {
    pub(crate) depth: ID3D12Resource,
    pub(crate) vectors: ID3D12Resource,
    /// Width, height and format of the title's two textures.
    made_for: [(u64, u32, i32); 2],
    /// ANR brackets these textures on the graphics queue; the other
    /// generators never read or write ANR's ordered copy pair.
    anr: bool,
}

/// A frame's inputs, from its dispatch to its present. Cloning shares the
/// depth / MV textures so NR can peek while Streamline still takes them.
#[derive(Clone)]
pub(crate) struct Inputs {
    pub(crate) copies: Arc<InputCopies>,
    /// Reflex identity of the rendered frame these inputs belong to.
    /// Zero means the title submission was outside an active Reflex frame.
    reflex_frame: u64,
    /// The exact host-list recording that produced ANR's copies.
    anr_recording: Option<u64>,
    pub(crate) render: [u32; 2],
    /// The part of the motion vector texture the frame uses.
    pub(crate) vectors_size: [u32; 2],
    pub(crate) vectors_scale: [f32; 2],
    jitter: [f32; 2],
    pub(crate) reset: bool,
    planes: [f32; 2],
    fov: f32,
    pub(crate) depth_inverted: bool,
    vectors_jittered: bool,
    vectors_at_output: bool,
    camera: Option<Camera>,
}

/// The newest submitted upscaler inputs for DLSS 5 NR. With Streamline FG
/// live, clone the inputs belonging to this Present; otherwise consume the
/// newest frame for NR.
pub(crate) fn submitted_inputs_for_nr(streamline: bool, reflex_frame: u64) -> Option<Inputs> {
    let mut slot = held(&SUBMITTED);
    if streamline {
        // Streamline consumes this Reflex frame later in the same Present.
        // Queue submissions can interleave, so FIFO position is not identity.
        if reflex_frame != 0 {
            slot.iter()
                .find(|inputs| inputs.reflex_frame == reflex_frame)
                .cloned()
        } else {
            slot.back().cloned()
        }
    } else {
        // Without Streamline, NR needs the newest submitted frame, and older
        // queued copies can never match a future Present.
        let newest = slot.pop_back();
        slot.clear();
        newest
    }
}

#[cfg(test)]
#[test]
fn neural_rendering_leaves_the_inputs_for_streamline() {
    fn read_for_nr(slot: &mut Option<&'static str>, streamline: bool) -> Option<&'static str> {
        if streamline { *slot } else { slot.take() }
    }
    let mut slot = Some("frame 1");
    assert_eq!(read_for_nr(&mut slot, true), Some("frame 1"));
    assert_eq!(slot.take(), Some("frame 1"));
    let mut slot = Some("frame 2");
    assert_eq!(read_for_nr(&mut slot, false), Some("frame 2"));
    assert_eq!(slot, None);
}

/// FidelityFX scales vectors to pixels. NGX DLSS-G expects that pixel
/// scale (#3366); zero means "already in pixels".
fn pixel_motion_scale(scale: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|i| if scale[i] == 0.0 { 1.0 } else { scale[i] })
}

/// Streamline expects normalized screen-space motion over the active
/// vector extent (#2650). Do not feed this to NGX DLSS-G: shrinking the
/// scale to ~1/extent collapses camera-turn vectors and warps the image.
fn normalized_motion_scale(scale: [f32; 2], extent: [u32; 2]) -> [f32; 2] {
    [0, 1].map(|i| {
        let pixels = if scale[i] == 0.0 { 1.0 } else { scale[i] };
        pixels / extent[i].max(1) as f32
    })
}

// A recording, its GPU flight and the generator each hold their reservation.
// Merely keeping the texture alive is not enough: another frame must not write
// it until every reader has completed. Idle slots alone belong to this pool.
static COPIES: Mutex<Vec<Arc<InputCopies>>> = Mutex::new(Vec::new());
const INPUT_COPY_SLOTS: usize = 12;

/// Inputs by the title list their dispatch was recorded into, until that
/// list is submitted; and whether there are any.
static PENDING: Mutex<Vec<(usize, Inputs)>> = Mutex::new(Vec::new());
static PENDING_ANY: AtomicBool = AtomicBool::new(false);

/// Submitted frame inputs, in GPU submission order, until their Presents
/// consume them.
static SUBMITTED: Mutex<std::collections::VecDeque<Inputs>> =
    Mutex::new(std::collections::VecDeque::new());

// Since the last report.
/// By generator ([`Generator::index`]).
static GENERATED: [AtomicU64; Generator::ALL.len()] =
    [const { AtomicU64::new(0) }; Generator::ALL.len()];
static PRESENTED: AtomicU64 = AtomicU64::new(0);
static TITLE_FRAMES: AtomicU64 = AtomicU64::new(0);
/// By generator.
static FAILED: [AtomicU64; Generator::ALL.len()] =
    [const { AtomicU64::new(0) }; Generator::ALL.len()];
static NO_INPUTS: AtomicU64 = AtomicU64::new(0);
static NO_CAMERA: AtomicU64 = AtomicU64::new(0);
static STEPPED_ASIDE: AtomicU64 = AtomicU64::new(0);
static RESETS: AtomicU64 = AtomicU64::new(0);
static LATE: AtomicU64 = AtomicU64::new(0);
static DROPPED: AtomicU64 = AtomicU64::new(0);
static COPIED: AtomicU64 = AtomicU64::new(0);
static UNSUBMITTED: AtomicU64 = AtomicU64::new(0);
/// Since the start; by generator.
static FEATURES: [AtomicU64; Generator::ALL.len()] =
    [const { AtomicU64::new(0) }; Generator::ALL.len()];
static COPIES_MADE: AtomicU64 = AtomicU64::new(0);

/// Whether a generated ANR picture was the last thing scheduled to be
/// shown: its active status is only said then.
static ANR_SCHEDULED: AtomicBool = AtomicBool::new(false);

fn anr_scheduled() -> bool {
    ANR_SCHEDULED.load(Relaxed)
}

/// Whether ANR is the generator asked for by name.
pub fn anr_selected() -> bool {
    ASKED_GENERATOR.load(Relaxed) == ANR_ID
}

fn describe(texture: &ID3D12Resource) -> (D3D12_RESOURCE_DESC, (u64, u32, i32)) {
    // SAFETY: a live resource.
    let desc = unsafe { texture.GetDesc() };
    (desc, (desc.Width, desc.Height, desc.Format.0))
}

fn picture_desc(size: [u32; 2], format: DXGI_FORMAT) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(size[0]),
        Height: size[1],
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    }
}

fn anr_hdr(format: i32) -> bool {
    format == DXGI_FORMAT_R16G16B16A16_FLOAT.0
        || (format == DXGI_FORMAT_R10G10B10A2_UNORM.0 && crate::hdr::hdr_active())
}

/// A texture of ours like `desc`, in `state`.
pub(crate) fn texture(
    desc: &D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
) -> Option<ID3D12Resource> {
    let host = crate::host::host()?;
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_DEFAULT,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a texture.
    match unsafe {
        host.device.CreateCommittedResource(
            &heap,
            D3D12_HEAP_FLAG_NONE,
            desc,
            state,
            None,
            &mut made,
        )
    } {
        Ok(()) => made.inspect(|t| {
            crate::hostmem::committed(crate::hostmem::Pool::FrameGen, &heap, t);
            crate::residency::set_resource(&host.device, t, crate::residency::Priority::Critical);
        }),
        Err(e) => {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    error = %e,
                    width = desc.Width,
                    height = desc.Height,
                    format = desc.Format.0,
                    "frame generation: a texture of ours could not be made (said once)"
                );
            }
            None
        }
    }
}

/// Copy only `[0, extent)` when it is smaller than the full resource.
/// Returns false when a full `CopyResource` should be used instead.
fn copy_extent(
    list: &ID3D12GraphicsCommandList,
    dst: &ID3D12Resource,
    src: &ID3D12Resource,
    extent: [u32; 2],
) -> bool {
    let [w, h] = extent;
    if w == 0 || h == 0 {
        return false;
    }
    // SAFETY: live textures.
    let src_desc = unsafe { src.GetDesc() };
    let dst_desc = unsafe { dst.GetDesc() };
    if src_desc.SampleDesc.Count > 1
        || dst_desc.SampleDesc.Count > 1
        || src_desc.MipLevels != 1
        || dst_desc.MipLevels != 1
        || src_desc.DepthOrArraySize != 1
        || dst_desc.DepthOrArraySize != 1
    {
        return false;
    }
    let full_w = src_desc.Width as u32;
    let full_h = src_desc.Height;
    if w >= full_w && h >= full_h {
        return false;
    }
    let w = w.min(full_w).min(dst_desc.Width as u32);
    let h = h.min(full_h).min(dst_desc.Height);
    if w == 0 || h == 0 {
        return false;
    }
    let sub = |texture: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
        pResource: unsafe { std::mem::transmute_copy(texture) },
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
            SubresourceIndex: 0,
        },
    };
    let box_ = D3D12_BOX {
        left: 0,
        top: 0,
        front: 0,
        right: w,
        bottom: h,
        back: 1,
    };
    // SAFETY: open list; both textures in COPY_* states; box inside both.
    unsafe {
        list.CopyTextureRegion(&sub(dst), 0, 0, 0, &sub(src), Some(&box_));
    }
    true
}

/// Our copies for a depth and a motion vector texture of the title: the
/// an idle matching pair, else a new pair within the bounded pool.
fn input_copies(
    depth: &ID3D12Resource,
    vectors: &ID3D12Resource,
    anr: bool,
) -> Option<Arc<InputCopies>> {
    let (depth_desc, depth_key) = describe(depth);
    let (vectors_desc, vectors_key) = describe(vectors);
    let mut slot = held(&COPIES);
    if let Some(copies) = slot
        .iter()
        .find(|c| {
            Arc::strong_count(c) == 1 && c.anr == anr && c.made_for == [depth_key, vectors_key]
        })
    {
        return Some(copies.clone());
    }
    // Retire idle allocations of an obsolete size/backend. Busy ones keep
    // their reservation until their GPU/SDK reader finishes.
    slot.retain(|c| {
        Arc::strong_count(c) != 1 || (c.anr == anr && c.made_for == [depth_key, vectors_key])
    });
    if slot.len() >= INPUT_COPY_SLOTS {
        return None;
    }
    // As the title's, less what only its own use needs: a copy is written
    // by copies and read by the feature.
    //
    // Streamline `cloneResource` may add ALLOW_RENDER_TARGET. Title textures
    // (and 4 KiB tight-aligned copies) then hit CREATERESOURCE_INVALIDALIGNMENT
    // (SL #27) → "unsupported alignment" warn and a slow/failed clone during
    // Present. Force 64 KiB placement so SL can clone cleanly.
    let like = |mut desc: D3D12_RESOURCE_DESC| {
        desc.Alignment = u64::from(D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT);
        let dsv = desc.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        desc.Flags = if dsv {
            D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL
        } else {
            D3D12_RESOURCE_FLAG_NONE
        };
        desc
    };
    let made = Arc::new(InputCopies {
        depth: texture(&like(depth_desc), INPUT_REST)?,
        vectors: texture(&like(vectors_desc), INPUT_REST)?,
        made_for: [depth_key, vectors_key],
        anr,
    });
    COPIES_MADE.fetch_add(1, Relaxed);
    tracing::debug!(
        depth = format_args!("{}x{} format {}", depth_key.0, depth_key.1, depth_key.2),
        motion_vectors = format_args!(
            "{}x{} format {}",
            vectors_key.0, vectors_key.1, vectors_key.2
        ),
        "frame generation: copies of the frame's depth and motion vectors made"
    );
    slot.push(made.clone());
    Some(made)
}

/// What the card's time in [`dispatched`]'s copies goes under
/// (`crate::cardzones`).
pub(crate) const CARD_INPUTS: &str = "layer: frame generation's copies of depth and motion vectors";

/// The title's upscaler dispatch was answered on `list`, the host side of
/// `title_list`: the frame's depth and motion vectors are copied where the
/// dispatch stands, and its camera is read.
pub(crate) fn dispatched(list: &HostList, title_list: This, d: &Dispatched) {
    // Streamline FG and DLSS 5 NR share the same captured depth / MVs.
    // NR with mvec=zero|off and depth=off only binds 64×64 fallbacks — skip the
    // render-res copies when nothing else needs them (avoids a present-path hitch
    // that is not Feature 18's neural cost).
    if generated_each() == 0
        && !(crate::slfg::live() && streamline_requested_count() != 0)
        && !(crate::xefg::ready() && asked() != 0)
        && !crate::dlssnr::wants_engine_guides()
    {
        return;
    }
    let _zone = larp_tracy::zone!("frame generation: copy the frame's inputs");
    let (Some(depth), Some(vectors)) = (
        crate::resource::host_resource(d.depth),
        crate::resource::host_resource(d.vectors),
    ) else {
        return;
    };
    let anr = running() == Some(Generator::Anr);
    let Some(copies) = input_copies(depth, vectors, anr) else {
        return;
    };
    const COPY_SOURCE: u32 = 0x800;
    crate::list::uses(list, d.depth, COPY_SOURCE);
    crate::list::uses(list, d.vectors, COPY_SOURCE);
    crate::cardzones::own(list, CARD_INPUTS);
    let vectors_size = if d.vectors_at_output {
        d.upscale
    } else {
        d.render
    };
    // SAFETY: an open host list; the title's two textures in the layouts
    // it hands them to its upscaler in, which shaders read and so a copy
    // may (`crate::barriers`); our two, which every list leaves in their
    // state of rest.
    unsafe {
        list.list.ResourceBarrier(&[
            transition(&copies.depth, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
            transition(&copies.vectors, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
        ]);
        // Depth-stencil / MSAA must stay full-resource; colour depth and MV
        // only need the active upscaler extent (Streamline tags that box).
        let depth_desc = depth.GetDesc();
        let depth_ds = depth_desc
            .Flags
            .contains(D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)
            || depth_desc.SampleDesc.Count > 1;
        if depth_ds || !copy_extent(&list.list, &copies.depth, depth, d.render) {
            list.list.CopyResource(&copies.depth, depth);
        }
        if !copy_extent(&list.list, &copies.vectors, vectors, vectors_size) {
            list.list.CopyResource(&copies.vectors, vectors);
        }
        list.list.ResourceBarrier(&[
            transition(&copies.depth, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
            transition(&copies.vectors, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
        ]);
    }
    list.hold(Box::new(copies.clone()));
    COPIED.fetch_add(1, Relaxed);
    let inputs = Inputs {
        copies,
        reflex_frame: 0,
        anr_recording: anr.then(|| list.mark_anr_inputs()),
        render: d.render,
        vectors_size,
        vectors_scale: d.vectors_scale,
        jitter: d.jitter,
        reset: d.reset,
        planes: d.planes,
        fov: d.fov,
        depth_inverted: d.depth_inverted,
        vectors_jittered: d.vectors_jittered,
        vectors_at_output: d.vectors_at_output,
        camera: CAMERA_SOURCE.get().and_then(|read| read()),
    };
    let key = title_list as usize;
    let mut pending = held(&PENDING);
    // A list may record another upscaler dispatch before it is submitted.
    pending.retain(|(k, _)| *k != key);
    // Under load, many recording lists can sit pending before submit. Dropping
    // FG depth/MV here leaves the next present untagged → Streamline FG
    // toggles off and lights/shadows flash. Cap was 8; keep more headroom
    // while FG or Streamline FG is asked.
    let cap = if asked_count() != 0 || (crate::slfg::live() && streamline_requested_count() != 0) {
        24
    } else {
        8
    };
    if pending.len() >= cap {
        pending.remove(0);
        UNSUBMITTED.fetch_add(1, Relaxed);
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                "frame generation: pending depth/MV inputs overflowed and an older recording was dropped (high load); expect untagged presents / lighting flicker if this repeats"
            );
        }
    }
    pending.push((key, inputs));
    PENDING_ANY.store(true, Relaxed);
}

fn take_pending<T>(pending: &mut Vec<(usize, T)>, list: usize) -> Option<T> {
    let index = pending.iter().position(|(key, _)| *key == list)?;
    Some(pending.remove(index).1)
}

/// The title discards this recording on list reset or destruction. Inputs
/// already moved to SUBMITTED still belong to the upcoming present.
pub(crate) fn discard_recording(list: This) {
    if !PENDING_ANY.load(Relaxed) {
        return;
    }
    let mut pending = held(&PENDING);
    let _ = take_pending(&mut pending, list as usize);
    PENDING_ANY.store(!pending.is_empty(), Relaxed);
}

/// The title submits `lists`, in this order, on the thread that presents:
/// on the card's queue now, or held by their queue and run by the next
/// present at the latest (`crate::queue::release_held`). Keep the last input
/// found in this submission batch; preserve earlier reset flags within the
/// batch, while separate submissions remain paired with separate presents.
pub(crate) fn submitted(lists: &[This]) {
    if !PENDING_ANY.load(Relaxed) {
        return;
    }
    let mut pending = held(&PENDING);
    let mut submitted = held(&SUBMITTED);
    let mut frame = None;
    for &list in lists {
        if let Some(mut inputs) = take_pending(&mut pending, list as usize) {
            // Multiple upscaler lists can participate in one frame; do not
            // lose a reset when the last dispatch replaces an earlier one.
            inputs.reset |= frame.as_ref().is_some_and(|earlier: &Inputs| earlier.reset);
            frame = Some(inputs);
        }
    }
    if let Some(inputs) = frame {
        let mut inputs = inputs;
        inputs.reflex_frame = crate::reflex::submission_frame().unwrap_or(0);
        if inputs.reflex_frame != 0
            && let Some(existing) = submitted
                .iter_mut()
                .find(|queued| queued.reflex_frame == inputs.reflex_frame)
        {
            // Separate queue submissions can carry multiple dispatches for
            // one rendered frame. Keep that frame's newest input and retain
            // any reset requested by its earlier dispatches.
            inputs.reset |= existing.reset;
            *existing = inputs;
        } else {
            submitted.push_back(inputs);
        }
    }
    PENDING_ANY.store(!pending.is_empty(), Relaxed);
}

#[cfg(test)]
#[test]
fn a_discarded_recording_has_no_inputs_when_its_list_is_reused() {
    let mut pending = vec![(1, "discarded recording"), (2, "another list")];
    assert_eq!(take_pending(&mut pending, 1), Some("discarded recording"));
    assert_eq!(take_pending(&mut pending, 1), None);
    assert_eq!(take_pending(&mut pending, 2), Some("another list"));
}

type M4 = [[f64; 4]; 4];

fn mul(a: &M4, b: &M4) -> M4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn single(m: &M4) -> [[f32; 4]; 4] {
    m.map(|row| row.map(|v| v as f32))
}

/// A camera as the feature wants it. Vectors are rows and a matrix stands
/// to their right, as in the title: translation in the fourth row.
#[derive(Clone, Copy)]
struct View {
    /// Camera space to the world, and back.
    to_world: M4,
    from_world: M4,
    /// Camera space to clip space without jitter, and back.
    to_clip: M4,
    from_clip: M4,
    near: f32,
    far: f32,
    /// Radians.
    fov: f32,
    aspect: f32,
}

impl View {
    /// From the title's camera, if it is one: finite, its axes of length
    /// one and at right angles, and its projection the one the dispatch
    /// names.
    fn of(camera: &Camera, inputs: &Inputs) -> Option<View> {
        Self::of_parts(camera, inputs.planes, inputs.fov, inputs.depth_inverted)
    }

    fn of_parts(
        camera: &Camera,
        planes: [f32; 2],
        fov_given: f32,
        depth_inverted: bool,
    ) -> Option<View> {
        let m = camera.matrix;
        let axis = |i: usize| [f64::from(m[i][0]), f64::from(m[i][1]), f64::from(m[i][2])];
        let (right, up, back, at) = (axis(0), axis(1), axis(2), axis(3));
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let all = [right, up, back, at];
        if !all.iter().flatten().all(|v| v.is_finite()) {
            return None;
        }
        let unit = |a: [f64; 3]| (dot(a, a) - 1.0).abs() < 0.02;
        let square = |a: [f64; 3], b: [f64; 3]| dot(a, b).abs() < 0.02;
        if !(unit(right)
            && unit(up)
            && unit(back)
            && square(right, up)
            && square(up, back)
            && square(back, right))
        {
            return None;
        }
        // Whichever way round the record has them (the title swaps the
        // dispatch's two when its depth is inverted).
        let (near, far) = (
            f64::from(camera.near.min(camera.far)),
            f64::from(camera.near.max(camera.far)),
        );
        let fov = f64::from(camera.fov_degrees).to_radians();
        let aspect = f64::from(camera.aspect);
        if !(near > 0.0
            && far > near
            && far.is_finite()
            && fov > 0.01
            && fov < 3.1
            && aspect > 0.1
            && aspect < 10.0)
        {
            return None;
        }
        // The dispatch's planes and field of view come from this record.
        let (least, most) = (
            f64::from(planes[0].min(planes[1])),
            f64::from(planes[0].max(planes[1])),
        );
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-3 * a.abs().max(b.abs());
        if !(close(near, least) && close(far, most) && close(fov, f64::from(fov_given))) {
            return None;
        }
        let to_world = [
            [right[0], right[1], right[2], 0.0],
            [up[0], up[1], up[2], 0.0],
            [back[0], back[1], back[2], 0.0],
            [at[0], at[1], at[2], 1.0],
        ];
        // The inverse of a rotation and a translation.
        let from_world = [
            [right[0], up[0], back[0], 0.0],
            [right[1], up[1], back[1], 0.0],
            [right[2], up[2], back[2], 0.0],
            [-dot(at, right), -dot(at, up), -dot(at, back), 1.0],
        ];
        // The camera looks down its negative third axis; depth runs from 0
        // at the near plane to 1 at the far one, or the other way round.
        let (sx, sy) = (1.0 / ((fov / 2.0).tan() * aspect), 1.0 / (fov / 2.0).tan());
        let (a, b) = if depth_inverted {
            (near / (far - near), near * far / (far - near))
        } else {
            (far / (near - far), near * far / (near - far))
        };
        let to_clip = [
            [sx, 0.0, 0.0, 0.0],
            [0.0, sy, 0.0, 0.0],
            [0.0, 0.0, a, -1.0],
            [0.0, 0.0, b, 0.0],
        ];
        let from_clip = [
            [1.0 / sx, 0.0, 0.0, 0.0],
            [0.0, 1.0 / sy, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0 / b],
            [0.0, 0.0, -1.0, a / b],
        ];
        Some(View {
            to_world,
            from_world,
            to_clip,
            from_clip,
            near: near as f32,
            far: far as f32,
            fov: fov as f32,
            aspect: aspect as f32,
        })
    }

    /// This camera's clip space to `other`'s.
    fn clip_to_clip_of(&self, other: &View) -> M4 {
        mul(
            &mul(&mul(&self.from_clip, &self.to_world), &other.from_world),
            &other.to_clip,
        )
    }

    /// The camera in the world: its right, up and forward axes and its
    /// position.
    fn axes(&self) -> [[f32; 3]; 4] {
        let row = |i: usize, sign: f64| [0, 1, 2].map(|j| (self.to_world[i][j] * sign) as f32);
        [row(0, 1.0), row(1, 1.0), row(2, -1.0), row(3, 1.0)]
    }
}

/// Reset DLSS-G history only on a discontinuous look flip between title frames.
///
/// Fast pans stay on motion vectors: a ~35° floor was resetting history on
/// ordinary mouse turns and showed as hitch/jump of generated frames. Floor
/// ~90° (still scaled up when title frames are slow) so only hard cuts /
/// reverse looks clear history; cinematic teleports are rare on this path.
fn camera_cut(earlier: &View, view: &View, step: Duration) -> bool {
    forward_turned(earlier.axes()[2], view.axes()[2], step)
}

fn forward_turned(earlier: [f32; 3], now: [f32; 3], step: Duration) -> bool {
    let scale = (step.as_secs_f32() * 60.0).clamp(1.0, 2.5);
    let cos_thresh = (90.0_f32.to_radians() * scale).cos();
    let dot = earlier[0] * now[0] + earlier[1] * now[1] + earlier[2] * now[2];
    dot < cos_thresh
}

/// HUDLess must match the kept backbuffer or DLSS-G mis-composites lighting.
fn hudless_matches_picture(hudless: &ID3D12Resource, picture: (u32, u32, i32)) -> bool {
    // SAFETY: a live texture of ours or the title's capture.
    let desc = unsafe { hudless.GetDesc() };
    desc.Width == u64::from(picture.0) && desc.Height == picture.1 && desc.Format.0 == picture.2
}

/// The source of a pre-overlay image on the present list.
pub(crate) enum XefgHudless<'a> {
    Captured(Arc<ID3D12Resource>),
    BeforeSeparatePlanes(&'a ID3D12Resource),
}

/// Consume the inputs from the upscaler dispatch that was actually submitted.
pub(crate) fn tag_xefg(
    presenter: &mut crate::xefg::Presentation,
    list: &HostList,
    frame: u64,
    output: [u32; 2],
    plain: bool,
    hudless: Option<XefgHudless<'_>>,
) {
    let inputs = held(&SUBMITTED).pop_front();
    let view = inputs.as_ref().filter(|_| asked() > 0 && !plain).and_then(|input| {
        if !input.depth_inverted || input.vectors_jittered || input.vectors_size != input.render
            || input.vectors_at_output
            || !input.render.into_iter().zip(output).all(|(render, out)| render > 0 && render <= out)
        {
            static REPORTED: AtomicBool = AtomicBool::new(false);
            if !REPORTED.swap(true, Relaxed) {
                tracing::warn!(
                    render = ?input.render, motion = ?input.vectors_size, ?output,
                    inverted = input.depth_inverted, jittered = input.vectors_jittered,
                    at_output = input.vectors_at_output, "XeFG: incompatible depth or motion vectors"
                );
            }
            return None;
        }
        let flatten = |matrix: M4| std::array::from_fn(|i| matrix[i / 4][i % 4] as f32);
        let view = input.camera.as_ref().and_then(|camera| View::of(camera, input));
        if let Some(view) = view {
            Some((flatten(view.from_world), flatten(view.to_clip)))
        } else {
            crate::xefg::dispatch_matrices(input.render, input.planes, input.fov)
        }
    });
    let Some((inputs, (view, projection))) = inputs.zip(view) else {
        presenter.before_present(&list.list, frame, None);
        return;
    };

    let textures = [&inputs.copies.depth, &inputs.copies.vectors];
    let copy_source = D3D12_RESOURCE_STATE_COPY_SOURCE;
    // SAFETY: the list is open. Both copies are left in INPUT_REST by the
    // submitted dispatch, and the SDK returns them to their incoming state.
    unsafe {
        list.list
            .ResourceBarrier(&textures.map(|tex| transition(tex, INPUT_REST, copy_source)))
    };
    let hudless = hudless.filter(|_| crate::hudless::wanted() && crate::xefg::hudless_wanted());
    let hudless_resource = match &hudless {
        Some(XefgHudless::Captured(texture)) => Some((
            texture.as_ref(),
            D3D12_RESOURCE_STATE_COPY_DEST,
            "single-plane capture",
        )),
        Some(XefgHudless::BeforeSeparatePlanes(back)) => Some((
            *back,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
            "before separate title planes",
        )),
        None => None,
    };
    if let Some((texture, state, _)) = hudless_resource {
        // SAFETY: HUD capture leaves its texture in COPY_DEST, or the present list
        // has prepared its back buffer as a render target for the title planes.
        unsafe {
            list.list
                .ResourceBarrier(&[transition(texture, state, copy_source)]);
        }
    }
    let jitter = [
        inputs.jitter[0].clamp(-0.5, 0.5),
        inputs.jitter[1].clamp(-0.5, 0.5),
    ];
    presenter.before_present(
        &list.list,
        frame,
        Some(crate::xefg::Frame {
            depth: textures[0],
            motion: textures[1],
            hudless: hudless_resource.map(|(texture, _, source)| (texture, output, source)),
            render: inputs.render,
            view,
            projection,
            jitter,
            motion_scale: inputs.vectors_scale,
            reset: inputs.reset,
        }),
    );
    if let Some((texture, state, _)) = hudless_resource {
        // SAFETY: the SDK records its copy now and returns the resource to COPY_SOURCE.
        unsafe {
            list.list
                .ResourceBarrier(&[transition(texture, copy_source, state)]);
        }
    }
    if let Some(XefgHudless::Captured(texture)) = hudless {
        // The pool reservation must survive until the tagging list retires.
        list.hold(Box::new(texture));
    }
    // SAFETY: restore both textures for their next use by the upscaler.
    unsafe {
        list.list
            .ResourceBarrier(&textures.map(|tex| transition(tex, copy_source, INPUT_REST)))
    };
    list.hold(Box::new(inputs.copies));
}

/// A list of ours and its allocator, our fence's value behind its last
/// run, and that run's marks for the card's time.
struct OwnList {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    sent: u64,
    zones: crate::cardzones::OwnerLanded,
}

/// What the card's time goes under (`crate::cardzones`) in the list that
/// generates, before the generation; and in a list that shows a picture.
const CARD_KEPT: &str = "layer: frame generation's copies of the title's picture";
const CARD_SHOWN: &str = "layer: frame generation's pictures into the window";

/// Of lists whose last runs our fence was signalled `sent` behind (0: never
/// run), the places of those that have run by the fence's value `finished`,
/// in the order they ran.
fn ran_in_order(sent: impl Iterator<Item = u64>, finished: u64) -> Vec<usize> {
    let mut ran: Vec<(u64, usize)> = sent
        .enumerate()
        .filter(|&(_, sent)| sent != 0 && sent <= finished)
        .map(|(place, sent)| (sent, place))
        .collect();
    ran.sort_unstable();
    ran.into_iter().map(|(_, place)| place).collect()
}

/// The pictures of ours a frame goes through: the title's own, kept until
/// it is shown, and the generated ones; and our copies of the planes the
/// title lays over its picture, each with the format it is read in.
struct Pictures {
    kept: ID3D12Resource,
    generated: Vec<ID3D12Resource>,
    over: Vec<(ID3D12Resource, DXGI_FORMAT)>,
    made_for: (u32, u32, i32),
    /// Width, height and format of each of the title's planes over it.
    over_for: Vec<(u64, u32, i32)>,
}

/// What a generator's feature is made for: one is made again when any of
/// it changes.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Made {
    generator: Generator,
    /// The pictures' width, height and format.
    picture: (u32, u32, i32),
    render: [u32; 2],
    /// FSR's creation flags ([`crate::fsrfg::flags`]); 0 for DLSS.
    flags: u32,
}

/// A generator's feature: NGX's, or AMD's context.
struct Feature {
    of: Of,
    made_for: Made,
}

enum Of {
    Ngx(NgxFeature),
    Fsr(crate::fsrfg::Context),
    Mvfg(crate::mvfg::Context),
    Anr(crate::anrfg::Feature),
}

/// NGX's feature and the map it is evaluated with.
struct NgxFeature {
    handle: usize,
    params: usize,
}

impl Drop for NgxFeature {
    fn drop(&mut self) {
        let Some(ngx) = crate::dlss::ngx() else {
            return;
        };
        let _held = crate::dlss::lock();
        // SAFETY: a handle and a map from the core; every list of ours that
        // evaluated the feature has run ([`Presenting::retire`], or waited
        // for when frame generation goes off: [`switch`]).
        unsafe {
            let result = (ngx.release)(self.handle as *mut c_void);
            if !succeeded(result) {
                tracing::warn!(result = %result_text(result), "DLSS frame generation: the feature could not be released");
            }
            (ngx.destroy)(self.params as *mut Params);
        }
    }
}

/// One of our pictures to show.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    Generated(usize),
    Kept,
}

/// Bound transient render intervals before the pacing EMA.
/// 160 ms covers GPU-bound ~6 FPS title frames without letting one hitch dominate forever.
fn clamp_step(step: Duration) -> Duration {
    step.clamp(Duration::from_millis(4), Duration::from_millis(160))
}

/// How long the pacer may wait for the first generated picture before shifting
/// deadlines. Must stay under one present slot so `Kept` cannot slip past the
/// next title present: `interval / (each + 1) - 1 ms`, at least a quarter slot.
fn anchor_wait_cap(interval: Duration, each: u32) -> Duration {
    let slots = each.saturating_add(1).max(1);
    let slot = interval / slots;
    let margin = Duration::from_millis(1);
    let preferred = slot.saturating_sub(margin);
    let floor = slot / 4;
    preferred.max(floor)
}

/// Cap evaluated generated frames to about what the last title frame actually
/// delivered, plus one to climb back. Evaluating 5 MFG frames then dropping
/// most of them burns GPU and cuts native FPS roughly in half.
fn fit_generated(asked: u32, deliver_ema: f32) -> u32 {
    if asked <= 1 || !(deliver_ema >= 0.0) {
        return asked;
    }
    // +1.75: after a solid 3x delivery (~2 gens), still probe 4x.
    let room = (deliver_ema + 1.75).floor() as u32;
    room.clamp(1, asked)
}

/// Pop the next picture whose deadline has passed. One at a time: skip-to-
/// newest under high MFG dropped most generated frames whenever the pacer
/// woke a few slots late, collapsing 6x toward ~refresh-rate output.
fn take_due(waiting: &mut VecDeque<(Instant, Shown)>, now: Instant) -> Option<Shown> {
    let Some(&(at, shown)) = waiting.front() else {
        return None;
    };
    if at > now {
        return None;
    }
    waiting.pop_front();
    Some(shown)
}

/// Shifting every pending deadline by the GPU make-time can push `Kept` past
/// the next title present (especially at 4x–6x). With two or more pictures
/// waiting, keep the final `Kept` deadline fixed and fit the generated ones
/// between the first made frame and that deadline. A lone `Kept` (2x) still
/// shifts by the make-time, as before.
fn anchor_deadlines(waiting: &mut VecDeque<(Instant, Shown)>, start: Instant, shift: Duration) {
    if waiting.is_empty() {
        return;
    }
    if waiting.len() == 1 {
        waiting[0].0 += shift;
        return;
    }
    let last = waiting.back().unwrap().0;
    let first = (start + shift).min(last);
    let n = waiting.len() as u32;
    let span = last.saturating_duration_since(first);
    for (i, (at, _)) in waiting.iter_mut().enumerate() {
        *at = first + span * (i as u32 + 1) / n;
    }
}

#[cfg(test)]
#[test]
fn anchor_handles_all_frame_counts_and_expired_deadlines() {
    let start = Instant::now();
    for count in 0..=5 {
        for interval in [
            Duration::from_millis(8),
            Duration::from_millis(33),
            Duration::from_micros(6944),
        ] {
            let step = interval / (count + 1);
            for shift in [Duration::ZERO, interval / 4, interval * 2] {
                let mut pending: VecDeque<_> = (1..=count)
                    .map(|i| {
                        (
                            start + step * i,
                            if i == count {
                                Shown::Kept
                            } else {
                                Shown::Generated(i as usize)
                            },
                        )
                    })
                    .collect();
                let before = pending.clone();
                anchor_deadlines(&mut pending, start, shift);
                assert_eq!(pending.len(), before.len());
                for ((_, old), (_, new)) in before.iter().zip(&pending) {
                    assert!(*old == *new);
                }
                if count >= 2 {
                    assert_eq!(pending.back().unwrap().0, before.back().unwrap().0);
                    assert!(
                        pending
                            .iter()
                            .zip(pending.iter().skip(1))
                            .all(|(a, b)| a.0 <= b.0)
                    );
                    assert!(
                        pending.front().unwrap().0 >= (start + shift).min(before.back().unwrap().0)
                    );
                } else {
                    for ((old, _), (new, _)) in before.iter().zip(&pending) {
                        assert_eq!(*new, *old + shift);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn anchor_wait_cap_scales_with_multiplier_and_keeps_kept_slot() {
    let interval = Duration::from_millis(33);
    for each in 1..=MOST_GENERATED {
        let slot = interval / (each + 1);
        let cap = anchor_wait_cap(interval, each);
        assert!(
            cap <= slot,
            "each={each}: cap {cap:?} exceeds slot {slot:?}"
        );
        assert!(
            cap >= slot / 4,
            "each={each}: cap {cap:?} below quarter slot"
        );
        // Kept still has a free slot after the wait.
        assert!(cap < interval);
    }
}

#[cfg(test)]
#[test]
fn four_x_anchor_preserves_the_title_deadline() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut pending = VecDeque::from([
        (at(8), Shown::Generated(1)),
        (at(16), Shown::Generated(2)),
        (at(24), Shown::Kept),
    ]);
    anchor_deadlines(&mut pending, start, Duration::from_millis(6));
    assert_eq!(
        pending.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        [at(12), at(18), at(24)]
    );

    let mut two_x = VecDeque::from([(at(16), Shown::Kept)]);
    anchor_deadlines(&mut two_x, start, Duration::from_millis(6));
    assert_eq!(two_x.front().unwrap().0, at(22));
}

#[cfg(test)]
#[test]
fn late_pacer_drains_due_pictures_in_order() {
    let t = Instant::now();
    let at = |ms| t + Duration::from_millis(ms);
    let batch = || {
        VecDeque::from([
            (at(8), Shown::Generated(1)),
            (at(16), Shown::Generated(2)),
            (at(24), Shown::Kept),
        ])
    };
    let mut q = batch();
    assert!(take_due(&mut q, at(7)).is_none());
    for (ms, want) in [
        (8, Shown::Generated(1)),
        (16, Shown::Generated(2)),
        (24, Shown::Kept),
    ] {
        assert_eq!(take_due(&mut q, at(ms)), Some(want));
    }
    let mut q = batch();
    assert_eq!(take_due(&mut q, at(17)), Some(Shown::Generated(1)));
    assert_eq!(take_due(&mut q, at(17)), Some(Shown::Generated(2)));
    assert_eq!(take_due(&mut q, at(24)), Some(Shown::Kept));
    let mut q = batch();
    assert_eq!(take_due(&mut q, at(40)), Some(Shown::Generated(1)));
    assert_eq!(take_due(&mut q, at(40)), Some(Shown::Generated(2)));
    assert_eq!(take_due(&mut q, at(40)), Some(Shown::Kept));
    assert!(q.is_empty());
}

/// Frame generation's side of the present queue (`crate::present_queue`):
/// its pictures are copied into the swap chain's buffer and presented
/// there, each behind our fence's value for the list that made it. A
/// frame's pictures are shown at even steps of the title's frame time from
/// when its first generated one is made, so the title's own picture is
/// often shown after the title's next present: each frame's pictures are
/// one of two sets in turn, so the next frame is generated into the other
/// set while this one's still waits.
struct OnPresentQueue {
    /// Signalled behind each of our lists on the present queue.
    fence: ID3D12Fence,
    sent: u64,
    lists: Vec<OwnList>,
    /// Things lists of ours on the present queue name, each until `fence`
    /// passes its value.
    retiring: Vec<(u64, Box<dyn std::any::Any + Send>)>,
    sets: [Option<Arc<Pictures>>; 2],
    /// Our value on `fence` behind the last list that read each set: the
    /// graphics queue waits for it before a frame is generated into the set.
    read: [u64; 2],
    /// The number of the title's last frame generated to.
    frame: u64,
    waiting: VecDeque<Waiting>,
    /// The frame whose first picture was sent last, and when.
    first_sent: Option<(u64, Instant)>,
    /// When the last picture was sent.
    last_sent: Option<Instant>,
    /// The frame [`pacer`] saw made last, and when.
    made: Option<(u64, Instant)>,
}

/// A picture of ours that waits to be shown on the present queue.
struct Waiting {
    /// When it is shown; `None` until its frame is made.
    at: Option<Instant>,
    shown: Shown,
    pictures: Arc<Pictures>,
    set: usize,
    /// Our graphics fence's value behind the list that made it.
    made_by: u64,
    frame: u64,
    /// Its place in its frame: 0 the first generated one, `of` the title's own.
    place: u32,
    of: u32,
}

impl OnPresentQueue {
    fn new(host: &Host) -> Option<OnPresentQueue> {
        if crate::present_queue::fallback_forced() {
            return None;
        }
        // SAFETY: plain object creation.
        let fence = unsafe {
            host.device
                .CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE)
        }
        .ok()?;
        Some(OnPresentQueue {
            fence,
            sent: 0,
            lists: Vec::new(),
            retiring: Vec::new(),
            sets: [None, None],
            read: [0, 0],
            frame: 0,
            waiting: VecDeque::new(),
            first_sent: None,
            last_sent: None,
            made: None,
        })
    }

    /// The set the title's last frame is generated into.
    fn set(&self) -> usize {
        (self.frame % 2) as usize
    }
}

/// What [`pacer`] does next on the present queue.
enum Next {
    /// Nothing waits.
    Idle,
    /// Look again: a picture was shown or times were set.
    Again,
    /// The first picture that waits is due then.
    At(Instant),
    /// Our graphics fence must reach this value, for this frame.
    Made(u64, u64),
}

/// Everything the presenting side has, under one lock: the thread that
/// presents the title's frames and [`pacer`] take turns.
struct Presenting {
    /// Where the swap chain is on the present queue (`crate::present_queue`).
    on_queue: Option<OnPresentQueue>,
    swap_chain: IDXGISwapChain3,
    /// The size and format of the swap chain's buffers.
    window: ([u32; 2], DXGI_FORMAT),
    fence: ID3D12Fence,
    /// The value last signalled behind a list of ours.
    sent: u64,
    lists: Vec<OwnList>,
    pictures: Option<Arc<Pictures>>,
    feature: Option<Arc<Feature>>,
    /// What a feature that could not be made was asked for: not asked again.
    refused: Option<Made>,
    /// Things lists of ours name, each until our fence passes its value.
    retiring: Vec<(u64, Box<dyn std::any::Any + Send>)>,
    /// The pictures still to show of the title's last frame, with their times.
    waiting: VecDeque<(Instant, Shown)>,
    /// The title's last present, and the time between its presents.
    last: Option<Instant>,
    interval: Duration,
    /// The last frame's camera, if the frame before this one was generated to.
    earlier: Option<View>,
    /// The next evaluation starts anew: the frame before it was not given
    /// to the feature.
    anew: bool,
    /// The time between the title's last two presents.
    step: Duration,
    failures: u32,
    /// The first generated picture of the title's last frame, until the card
    /// has made it: our fence's value behind it, and the title's present.
    /// The pictures that wait are shown at their steps from when it is made
    /// ([`pacer`]), not from the present: it is shown the moment it is made,
    /// a generation's time after the present, and the title's own picture,
    /// ready long before its time, would otherwise follow it by that much
    /// less than a step (short and long steps in turn).
    anchor: Option<(u64, Instant)>,
    /// Generated pictures actually presented since the last title present.
    delivered_gen: u32,
    /// EMA of [`Self::delivered_gen`]; `< 0` until the first paced interval.
    /// Caps how many MFG frames we evaluate so undeliverable gens do not
    /// burn GPU and halve native FPS at 4x–6x.
    deliver_ema: f32,
    /// Generated frames queued on the previous title present (`0` if none).
    last_each: u32,
}

// SAFETY: host objects that are free-threaded (a swap chain, a fence, lists
// used by whoever holds the lock) and plain values.
unsafe impl Send for Presenting {}
// SAFETY: two integers that name NGX objects, used under `crate::dlss::lock`.
unsafe impl Send for NgxFeature {}
// SAFETY: as above.
unsafe impl Sync for NgxFeature {}

static PRESENTING: Mutex<Option<Presenting>> = Mutex::new(None);

/// Told when [`Presenting::waiting`] gains a picture.
static WAITING: Condvar = Condvar::new();

/// Set when DLSS 5 NR toggles or finishes a create-time rebuild: drop queued
/// FG pictures that still show the previous NR look (same idea as Streamline
/// FG's `disable_now` — do not wait for the pacer to drain).
static NR_INVALIDATE: AtomicBool = AtomicBool::new(false);

/// Ask the FG pacer to drop waiting pictures after an NR switch/rebuild.
pub(crate) fn request_nr_invalidate() {
    NR_INVALIDATE.store(true, Relaxed);
}

fn take_nr_invalidate(p: &mut Presenting) {
    if !NR_INVALIDATE.swap(false, Relaxed) {
        return;
    }
    let dropped = p.waiting.len() as u64
        + p.on_queue
            .as_ref()
            .map_or(0, |side| side.waiting.len() as u64);
    if dropped != 0 {
        DROPPED.fetch_add(dropped, Relaxed);
    }
    p.waiting.clear();
    if let Some(side) = p.on_queue.as_mut() {
        side.waiting.clear();
    }
    p.anchor = None;
    p.anew = true;
}

impl Presenting {
    fn new(
        host: &Host,
        swap_chain: &IDXGISwapChain3,
        window: ([u32; 2], DXGI_FORMAT),
    ) -> Option<Presenting> {
        // SAFETY: plain object creation.
        let fence = unsafe {
            host.device
                .CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE)
        }
        .ok()?;
        // Without a fence for its side on the present queue, frame
        // generation's lists run on the graphics queue as they did before
        // that queue, and only its presents wait across ([`Self::present`]).
        let on_queue = crate::present_queue::get().and_then(|_| {
            let side = OnPresentQueue::new(host);
            if side.is_none() {
                tracing::warn!(
                    "frame generation: its pictures are put into the swap chain on the graphics queue, not on the present queue (no fence for it)"
                );
            }
            side
        });
        Some(Presenting {
            on_queue,
            swap_chain: swap_chain.clone(),
            window,
            fence,
            sent: 0,
            lists: Vec::new(),
            pictures: None,
            feature: None,
            refused: None,
            retiring: Vec::new(),
            waiting: VecDeque::new(),
            last: None,
            interval: Duration::from_micros(33_333),
            earlier: None,
            anew: true,
            step: Duration::from_micros(33_333),
            failures: 0,
            anchor: None,
            delivered_gen: 0,
            deliver_ema: -1.0,
            last_each: 0,
        })
    }

    /// With the card's time summed (`crate::cardzones::times`): every list
    /// of ours that has run lands its marks, in the order the lists ran.
    /// (A list landed already lands nothing.)
    fn land(&mut self) {
        if !crate::cardzones::times() {
            return;
        }
        // SAFETY: our fence.
        let finished = unsafe { self.fence.GetCompletedValue() };
        for place in ran_in_order(self.lists.iter().map(|l| l.sent), finished) {
            self.lists[place].zones.landed();
        }
        if let Some(side) = self.on_queue.as_mut() {
            // SAFETY: the present-queue side's fence.
            let finished = unsafe { side.fence.GetCompletedValue() };
            for place in ran_in_order(side.lists.iter().map(|l| l.sent), finished) {
                side.lists[place].zones.landed();
            }
        }
    }

    /// Records with `record` into a list of ours whose last run has
    /// finished (a new one if none has), runs it on the graphics queue and
    /// signals our fence behind it. False if there was no list or it did
    /// not run. The card's time in the list goes under `name` up to where
    /// `record` marks another (`crate::cardzones::OwnerLanded::mark`).
    fn completed(&self) -> u64 {
        let completed = unsafe { self.fence.GetCompletedValue() };
        if completed == u64::MAX {
            crate::host::fail(format_args!(
                "frame generation's fence reported device removal"
            ));
        }
        completed
    }

    fn run(
        &mut self,
        host: &Host,
        name: &'static str,
        anr_recording: Option<u64>,
        record: impl FnOnce(&ID3D12GraphicsCommandList, &crate::cardzones::OwnerLanded) -> bool,
    ) -> windows::core::Result<bool> {
        let finished = self.completed();
        self.retiring.retain(|(value, _)| *value > finished);
        // (Behind the fence's reading: the list taken below has landed.)
        self.land();
        let index = match self.lists.iter().position(|l| l.sent <= finished) {
            Some(i) => i,
            None => {
                // SAFETY: plain object creation.
                let made = unsafe {
                    (|| -> windows::core::Result<OwnList> {
                        let allocator: ID3D12CommandAllocator = host
                            .device
                            .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                        let list: ID3D12GraphicsCommandList = host.device.CreateCommandList(
                            0,
                            D3D12_COMMAND_LIST_TYPE_DIRECT,
                            &allocator,
                            None,
                        )?;
                        list.Close()?;
                        Ok(OwnList {
                            allocator,
                            list,
                            sent: 0,
                            zones: Default::default(),
                        })
                    })()
                };
                match made {
                    Ok(list) => {
                        self.lists.push(list);
                        self.lists.len() - 1
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "frame generation: no host list");
                        return Err(e);
                    }
                }
            }
        };
        let own = &mut self.lists[index];
        // SAFETY: the list's last run has finished; `record` records into
        // an open list; the list is closed before it runs.
        let ran = unsafe {
            (|| -> windows::core::Result<bool> {
                own.allocator.Reset()?;
                own.list.Reset(&own.allocator, None)?;
                own.zones.begin(&own.list, name);
                if !record(&own.list, &own.zones) {
                    return Ok(false);
                }
                own.zones.close(host, &own.list);
                own.list.Close()?;
                match anr_recording {
                    Some(recording) => {
                        host.run_anr(&own.list, &self.fence, self.sent + 1, recording)
                    }
                    None => host
                        .run_own(&own.list, &self.fence, self.sent + 1)
                        .map(|()| true),
                }
            })()
        };
        match &ran {
            Ok(true) => {
                self.sent += 1;
                own.sent = self.sent;
            }
            Ok(false) => {
                self.lists.swap_remove(index);
            }
            Err(e) => {
                own.zones.not_sent();
                tracing::warn!(error = %e, "frame generation: a list of ours did not run");
            }
        }
        ran
    }

    /// Keeps `thing` until the list of ours run last has finished.
    fn retire(&mut self, thing: Box<dyn std::any::Any + Send>) {
        self.retiring.push((self.sent, thing));
    }

    /// As [`Self::run`], on the present queue behind our graphics fence's
    /// `made_by` (the list that made what it reads); signals the present
    /// side's fence behind it.
    fn run_on_present_queue(
        &mut self,
        host: &Host,
        made_by: u64,
        record: impl FnOnce(&ID3D12GraphicsCommandList, &crate::cardzones::OwnerLanded) -> bool,
    ) -> bool {
        let Some(present) = crate::present_queue::get() else {
            return false;
        };
        let made_on = self.fence.clone();
        let Some(side) = self.on_queue.as_mut() else {
            return false;
        };
        // SAFETY: the present-queue side's fence.
        let finished = unsafe { side.fence.GetCompletedValue() };
        side.retiring.retain(|(value, _)| *value > finished);
        let Some(index) = free_list(host, &mut side.lists, finished) else {
            return false;
        };
        let own = &mut side.lists[index];
        let queue = present.queue();
        // SAFETY: the list's last run has finished; `record` records into
        // an open list; the list is closed before it runs; the fence it
        // waits for was signalled on the graphics queue before.
        let recorded = unsafe {
            (|| -> windows::core::Result<(ID3D12CommandList, bool)> {
                own.allocator.Reset()?;
                own.list.Reset(&own.allocator, None)?;
                own.zones.begin(&own.list, CARD_SHOWN);
                if !record(&own.list, &own.zones) {
                    own.zones.not_sent();
                    return Ok((own.list.cast()?, false));
                }
                own.zones.close(host, &own.list);
                own.list.Close()?;
                queue.Wait(&made_on, made_by)?;
                Ok((own.list.cast()?, true))
            })()
        };
        let tried = match recorded {
            Ok((closed, true)) => {
                // SAFETY: a closed list, on our queue, with our fence's
                // next value signalled behind it.
                let signalled = unsafe {
                    queue.ExecuteCommandLists(&[Some(closed)]);
                    queue.Signal(&side.fence, side.sent + 1)
                };
                match signalled {
                    Ok(()) => {
                        side.sent += 1;
                        Tried::Sent(side.sent)
                    }
                    Err(e) => {
                        tracing::warn!(
                            error = %e,
                            "frame generation: no signal behind a list of ours on the present queue"
                        );
                        Tried::Unsignalled
                    }
                }
            }
            Ok((_, false)) => Tried::Unsent,
            Err(e) => {
                tracing::warn!(
                    error = %e,
                    "frame generation: a list of ours did not run on the present queue; it is dropped"
                );
                Tried::Unsent
            }
        };
        settle(&mut side.lists, index, tried, |l| &mut l.sent);
        matches!(tried, Tried::Sent(_))
    }

    /// Shows one of our pictures: put into the swap chain's buffer on a
    /// list of ours, with the planes over it, then presented.
    ///
    /// `non_blocking`: the pacer's generated pictures use `DXGI_PRESENT_DO_NOT_WAIT`.
    /// When the flip queue is full, Present returns at once instead of blocking
    /// while [`PRESENTING`] is held — otherwise 4x–6x serialises several blocked
    /// Presents in front of the title thread and native FPS collapses.
    /// Returns false when that picture was not presented (caller counts a drop).
    fn show(&mut self, host: &Host, shown: Shown, non_blocking: bool) -> bool {
        let Some(pictures) = self.pictures.clone() else {
            return false;
        };
        self.show_from(host, &pictures, shown, None, non_blocking)
    }

    /// As [`Self::show`], from `pictures`; with `on_queue` (our graphics
    /// fence's value behind the list that made them, and their set), on
    /// the present queue.
    fn show_from(
        &mut self,
        host: &Host,
        pictures: &Arc<Pictures>,
        shown: Shown,
        on_queue: Option<(u64, usize)>,
        non_blocking: bool,
    ) -> bool {
        let source = match shown {
            Shown::Kept => &pictures.kept,
            Shown::Generated(i) => &pictures.generated[i],
        };
        // SAFETY: our swap chain.
        let buffer = unsafe {
            let index = self.swap_chain.GetCurrentBackBufferIndex();
            self.swap_chain.GetBuffer::<ID3D12Resource>(index)
        };
        let Ok(buffer) = buffer else {
            return false;
        };
        // Our list on the graphics queue, the swap chain on the present
        // queue: only that queue may write the buffer, so the list draws
        // into a texture of its own, copied there at the present.
        let staged = match on_queue {
            None if self.on_queue.is_none() => {
                crate::present_queue::get().and_then(|own| own.staging(&host.device, &buffer))
            }
            _ => None,
        };
        let back = staged.clone().unwrap_or_else(|| buffer.clone());
        let (size, format) = self.window;
        // Copied where it has the window's size, drawn stretched where not.
        let whole = [pictures.made_for.0, pictures.made_for.1] == size
            && !crate::planes::exposure_active()
            && crate::planes::aspect_viewport(size).is_none();
        // The layer's panel over the picture, if one shows: its buffer.
        let mut panel = None;
        let record = |list: &ID3D12GraphicsCommandList, _: &crate::cardzones::OwnerLanded| {
            let mut state = D3D12_RESOURCE_STATE_PRESENT;
            let to = |state: &mut D3D12_RESOURCE_STATES, next: D3D12_RESOURCE_STATES| {
                if *state != next {
                    // SAFETY: an open list of ours and the swap chain's
                    // current buffer, in the state the list left it in.
                    unsafe { list.ResourceBarrier(&[transition(&back, *state, next)]) };
                    *state = next;
                }
            };
            // SAFETY: an open list of ours, the swap chain's current buffer
            // and textures of ours in their states of rest.
            unsafe {
                if whole {
                    to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
                    list.CopyResource(&back, source);
                }
                if !whole || !pictures.over.is_empty() {
                    to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                    if !whole {
                        crate::planes::record(
                            host,
                            list,
                            &back,
                            size,
                            format,
                            source,
                            DXGI_FORMAT(pictures.made_for.2),
                            false,
                        );
                    }
                    for (plane, viewed) in &pictures.over {
                        crate::planes::record(
                            host, list, &back, size, format, plane, *viewed, true,
                        );
                    }
                }
                if crate::overlay::shown() {
                    to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
                    panel = crate::overlay::record(host, list, &back, format, size[0], size[1]);
                }
                to(&mut state, D3D12_RESOURCE_STATE_PRESENT);
            }
            true
        };
        let ran = match on_queue {
            None => {
                // Our list on the graphics queue, the swap chain on the
                // present queue: the list waits until what it writes is free.
                if self.on_queue.is_none()
                    && let Some(own) = crate::present_queue::get()
                {
                    own.before_copy(host.graphics_queue());
                }
                matches!(self.run(host, CARD_SHOWN, None, record), Ok(true))
            }
            Some((made_by, _)) => self.run_on_present_queue(host, made_by, record),
        };
        match (on_queue, self.on_queue.as_mut()) {
            (Some((_, set)), Some(side)) => {
                // Until that list has run (or at once, if it did not).
                if let Some(panel) = panel {
                    side.retiring.push((side.sent, Box::new(panel)));
                }
                side.retiring.push((side.sent, Box::new(pictures.clone())));
                if ran {
                    side.read[set] = side.sent;
                    side.last_sent = Some(Instant::now());
                }
            }
            _ => {
                if let Some(panel) = panel {
                    // Until that list has run (or at once, if it did not).
                    self.retire(Box::new(panel));
                }
            }
        }
        ran && self.present(
            host,
            staged.as_ref().map(|staging| (&buffer, staging)),
            non_blocking,
        )
    }

    /// On the present queue: of what waits through `before`, generated
    /// pictures whose presentation slot was missed are dropped, and the
    /// title's own picture is shown now, in order.
    fn let_go(&mut self, host: &Host, before: u64) {
        loop {
            let Some(w) = self.on_queue.as_mut().and_then(|side| {
                if side.waiting.front().is_some_and(|w| w.frame <= before) {
                    side.waiting.pop_front()
                } else {
                    None
                }
            }) else {
                return;
            };
            match w.shown {
                Shown::Generated(_) => {
                    DROPPED.fetch_add(1, Relaxed);
                }
                Shown::Kept => {
                    LATE.fetch_add(1, Relaxed);
                    let _ = self.show_from(
                        host,
                        &w.pictures,
                        Shown::Kept,
                        Some((w.made_by, w.set)),
                        false,
                    );
                }
            }
        }
    }

    /// On the present queue: [`pacer`]'s next step at `now`. A frame's
    /// pictures are timed once the card has made them: the first at once,
    /// the others at even steps of the title's frame time from when the
    /// first was made, or sent if that was later. None follows the one
    /// before by less than half a step: after a frame the card made late,
    /// its own picture is late too, and the next frame's first, made on
    /// time, would land right behind it; held back, the steps catch up
    /// over the next frames.
    fn next_on_queue(&mut self, host: &Host, now: Instant) -> Next {
        let interval = self.interval;
        // SAFETY: our fence.
        let made_to = unsafe { self.fence.GetCompletedValue() };
        let decision = {
            let Some(side) = self.on_queue.as_mut() else {
                return Next::Idle;
            };
            let Some(front) = side.waiting.front() else {
                return Next::Idle;
            };
            let half_step = interval / (2 * (front.of.max(1) + 1));
            let at = front
                .at
                .map(|at| side.last_sent.map_or(at, |last| at.max(last + half_step)));
            match at {
                Some(at) if at <= now => {
                    let Some(w) = side.waiting.pop_front() else {
                        return Next::Again;
                    };
                    if w.place == 0 {
                        side.first_sent.replace((w.frame, Instant::now()));
                    }
                    Some(w)
                }
                Some(at) => return Next::At(at),
                None if made_to < front.made_by => return Next::Made(front.made_by, front.frame),
                None => {
                    let frame = front.frame;
                    let made = side
                        .made
                        .filter(|(f, _)| *f == frame)
                        .map_or(now, |(_, t)| t);
                    let from = side
                        .first_sent
                        .filter(|(f, _)| *f == frame)
                        .map_or(made, |(_, t)| t.max(made));
                    for w in side
                        .waiting
                        .iter_mut()
                        .filter(|w| w.frame == frame && w.at.is_none())
                    {
                        w.at =
                            Some(from + interval.mul_f64(f64::from(w.place) / f64::from(w.of + 1)));
                    }
                    None
                }
            }
        };
        match decision {
            None => Next::Again,
            Some(w) => {
                let _zone = larp_tracy::zone!("frame generation: show a waiting picture");
                let non_blocking = matches!(w.shown, Shown::Generated(_));
                let delivered = matches!(w.shown, Shown::Generated(_));
                if self.show_from(
                    host,
                    &w.pictures,
                    w.shown,
                    Some((w.made_by, w.set)),
                    non_blocking,
                ) {
                    if delivered {
                        self.delivered_gen = self.delivered_gen.saturating_add(1);
                    }
                } else {
                    DROPPED.fetch_add(1, Relaxed);
                }
                Next::Again
            }
        }
    }

    /// `staged`: the swap chain's buffer and the texture our list drew
    /// into in its place ([`Self::show_from`]). With `non_blocking`,
    /// returns false when DXGI would have waited for a free frame-latency
    /// slot (`WAS_STILL_DRAWING`).
    fn present(
        &self,
        host: &Host,
        staged: Option<(&ID3D12Resource, &ID3D12Resource)>,
        non_blocking: bool,
    ) -> bool {
        let _zone = larp_tracy::zone!("frame generation: swap chain Present");
        // On the present queue: in this present's turn, until the signal
        // behind it.
        let turn = crate::present_queue::get().map(|own| own.present());
        // Our list ran on the graphics queue: the present waits for it,
        // behind the copy of what it drew into the buffer.
        if self.on_queue.is_none()
            && let Some(turn) = &turn
        {
            match staged {
                Some((buffer, staging)) => {
                    turn.copy_to_back(&host.device, host.graphics_queue(), buffer, staging);
                }
                None => {
                    turn.behind(host.graphics_queue());
                }
            }
        }
        // SAFETY: our swap chain, whose current buffer a list on the queue writes.
        // Always tear when capable: menu vsync would cap MFG at refresh rate.
        let (interval, base) = crate::host::fg_present_parameters();
        let flags = if non_blocking {
            base | DXGI_PRESENT_DO_NOT_WAIT
        } else {
            base
        };
        let mut result = unsafe { self.swap_chain.Present(interval, flags) };
        if non_blocking && result == DXGI_ERROR_WAS_STILL_DRAWING {
            if let Some(turn) = turn {
                turn.presented();
            }
            return false;
        }
        if flags.0 & DXGI_PRESENT_ALLOW_TEARING.0 != 0 && result == DXGI_ERROR_INVALID_CALL {
            let retry = if non_blocking {
                DXGI_PRESENT_DO_NOT_WAIT
            } else {
                DXGI_PRESENT(0)
            };
            result = unsafe { self.swap_chain.Present(interval, retry) };
            if non_blocking && result == DXGI_ERROR_WAS_STILL_DRAWING {
                if let Some(turn) = turn {
                    turn.presented();
                }
                return false;
            }
        }
        if crate::host::presented(result) {
            PRESENTED.fetch_add(1, Relaxed);
        }
        if let Some(turn) = turn {
            turn.presented();
        }
        true
    }

    /// The title's next frame is here: of what still waits, the generated
    /// pictures are let go and the title's own picture is shown now.
    fn catch_up(&mut self, host: &Host) {
        if self.on_queue.is_some() {
            self.let_go(host, u64::MAX);
            return;
        }
        self.anchor = None;
        let waiting = std::mem::take(&mut self.waiting);
        for (_, shown) in waiting {
            match shown {
                Shown::Generated(_) => {
                    DROPPED.fetch_add(1, Relaxed);
                }
                Shown::Kept => {
                    LATE.fetch_add(1, Relaxed);
                    let _ = self.show(host, Shown::Kept, false);
                }
            }
        }
    }

    /// Waits until every list of ours has run (bounded: a removed device
    /// never signals).
    fn wait(&self) {
        let until = Instant::now() + Duration::from_secs(2);
        if let Some(side) = &self.on_queue {
            // SAFETY: the present-queue side's fence.
            while unsafe { side.fence.GetCompletedValue() } < side.sent && Instant::now() < until {
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        // SAFETY: our fence.
        while unsafe { self.fence.GetCompletedValue() } < self.sent && Instant::now() < until {
            std::thread::sleep(Duration::from_micros(200));
        }
    }

    /// Our pictures for a frame of this size and format, with `count`
    /// generated ones, and our copies for the planes `over` it.
    fn pictures_for(
        &mut self,
        size: [u32; 2],
        format: DXGI_FORMAT,
        count: usize,
        over: &[Over],
    ) -> Option<Arc<Pictures>> {
        let key = (size[0], size[1], format.0);
        let (over_descs, over_for): (Vec<_>, Vec<_>) =
            over.iter().map(|plane| describe(&plane.0.texture)).unzip();
        // On the present queue, the set of the title's last frame.
        let set = self.on_queue.as_ref().map(OnPresentQueue::set);
        let current = match (set, &self.on_queue) {
            (Some(set), Some(side)) => side.sets[set].as_ref(),
            _ => self.pictures.as_ref(),
        };
        if let Some(p) = current
            .filter(|p| p.made_for == key && p.generated.len() == count && p.over_for == over_for)
        {
            return Some(p.clone());
        }
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(size[0]),
            Height: size[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let kept = texture(&desc, PICTURE_REST)?;
        let generated = (0..count)
            .map(|_| texture(&desc, PICTURE_REST))
            .collect::<Option<Vec<_>>>()?;
        // As the title's, less what only its own use needs: a copy is
        // written by copies and read by the draw.
        let over = over_descs
            .into_iter()
            .zip(over)
            .map(|(mut desc, plane)| {
                desc.Alignment = 0;
                desc.Flags = D3D12_RESOURCE_FLAG_NONE;
                Some((texture(&desc, OVER_REST)?, plane.1))
            })
            .collect::<Option<Vec<_>>>()?;
        let made = Arc::new(Pictures {
            kept,
            generated,
            over,
            made_for: key,
            over_for,
        });
        match (set, self.on_queue.as_mut()) {
            (Some(set), Some(side)) => {
                if let Some(old) = side.sets[set].replace(made.clone()) {
                    side.retiring.push((side.sent, Box::new(old)));
                }
            }
            _ => {
                if let Some(old) = self.pictures.replace(made.clone()) {
                    self.retire(Box::new(old));
                }
            }
        }
        Some(made)
    }
}

/// A list of `lists` whose last run has finished by our fence's `finished`,
/// or a new one: its index.
fn free_list(host: &Host, lists: &mut Vec<OwnList>, finished: u64) -> Option<usize> {
    free_or_new(
        lists,
        finished,
        |l| &mut l.sent,
        || {
            // SAFETY: plain object creation.
            let made = unsafe {
                (|| -> windows::core::Result<OwnList> {
                    let allocator: ID3D12CommandAllocator = host
                        .device
                        .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                    let list: ID3D12GraphicsCommandList = host.device.CreateCommandList(
                        0,
                        D3D12_COMMAND_LIST_TYPE_DIRECT,
                        &allocator,
                        None,
                    )?;
                    list.Close()?;
                    Ok(OwnList {
                        allocator,
                        list,
                        sent: 0,
                        zones: Default::default(),
                    })
                })()
            };
            made.inspect_err(|e| tracing::warn!(error = %e, "frame generation: no host list"))
                .ok()
        },
    )
}

/// In a pool of lists, each with `sent`, the value of the pool's fence
/// behind its last run: the index of one whose run has finished by
/// `finished`, or else of the one `new` adds.
fn free_or_new<T>(
    lists: &mut Vec<T>,
    finished: u64,
    sent: impl Fn(&mut T) -> &mut u64,
    new: impl FnOnce() -> Option<T>,
) -> Option<usize> {
    if let Some(i) = lists.iter_mut().position(|l| *sent(l) <= finished) {
        return Some(i);
    }
    lists.push(new()?);
    Some(lists.len() - 1)
}

/// What became of a try to record a list of a pool and send it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tried {
    /// Sent, with this value of the pool's fence signalled behind it.
    Sent(u64),
    /// Not sent: what failed came before (the resets, the recording,
    /// `Close()`, a wait).
    Unsent,
    /// Perhaps sent, with no value signalled behind it.
    Unsignalled,
}

/// Puts list `index` of a pool ([`free_or_new`]) back after a try:
/// - sent: free again once the fence passes the value behind it;
/// - unsent: dropped with its allocator. A list whose `Close()` failed can
///   never be reset again, so one kept would fail every later try; its
///   last run has finished, so nothing runs it, and the next try gets a
///   new pair;
/// - unsignalled: it may run, and no value says when it has finished: kept,
///   never free again.
fn settle<T>(lists: &mut Vec<T>, index: usize, tried: Tried, sent: impl Fn(&mut T) -> &mut u64) {
    match tried {
        Tried::Sent(value) => *sent(&mut lists[index]) = value,
        Tried::Unsent => {
            lists.swap_remove(index);
        }
        Tried::Unsignalled => *sent(&mut lists[index]) = u64::MAX,
    }
}

#[cfg(test)]
#[test]
fn a_list_whose_recording_failed_is_never_tried_again() {
    fn sent(l: &mut (u32, u64)) -> &mut u64 {
        &mut l.1
    }
    let mut made = 0;
    let mut new = || {
        made += 1;
        Some((made, 0))
    };
    let mut lists = Vec::new();
    // `Close()` fails on the first list: the next try gets a new one.
    let i = free_or_new(&mut lists, 0, sent, &mut new).unwrap();
    settle(&mut lists, i, Tried::Unsent, sent);
    assert!(lists.is_empty());
    let i = free_or_new(&mut lists, 0, sent, &mut new).unwrap();
    assert_eq!(lists[i], (2, 0));
    // While that one runs, a third; the signal behind it fails.
    settle(&mut lists, i, Tried::Sent(1), sent);
    let i = free_or_new(&mut lists, 0, sent, &mut new).unwrap();
    assert_eq!(lists[i], (3, 0));
    settle(&mut lists, i, Tried::Unsignalled, sent);
    // The second is free again once its run has finished; the third never is.
    assert_eq!(free_or_new(&mut lists, 1, sent, || None), Some(0));
    settle(&mut lists, 0, Tried::Sent(2), sent);
    assert_eq!(free_or_new(&mut lists, 1, sent, || None), None);
    assert_eq!(lists, [(2, 2), (3, u64::MAX)]);
}

/// Makes the feature `made` names (NGX's on `list`).
fn make_feature(list: &ID3D12GraphicsCommandList, made: Made) -> Option<Feature> {
    let _zone = larp_tracy::zone!("frame generation: make the feature");
    let (picture, render) = (made.picture, made.render);
    // (What the feature takes of the card is in no pool of the account:
    // the system's figures around its making say it.)
    let memory = |when| {
        if let Some(host) = crate::host::host() {
            host.log_video_memory(when);
        }
    };
    memory("right before the frame generation feature is made");
    let of = match made.generator {
        Generator::Dlss => make_ngx(list, picture, render).map(Of::Ngx),
        generator @ (Generator::Fsr | Generator::Ditto) => match crate::fsrfg::Context::make(
            generator.library(),
            [picture.0, picture.1],
            DXGI_FORMAT(picture.2),
            render,
            made.flags,
        ) {
            Ok(context) => Some(Of::Fsr(context)),
            Err(why) => {
                tracing::error!(
                    picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                    render = format_args!("{}x{}", render[0], render[1]),
                    flags = format_args!("{:#x}", made.flags),
                    "{} frame generation: {why}; the title's frames are presented as they are",
                    generator.name()
                );
                None
            }
        },
        Generator::Mvfg => {
            match crate::mvfg::Context::make([picture.0, picture.1], DXGI_FORMAT(picture.2), render)
            {
                Ok(context) => Some(Of::Mvfg(context)),
                Err(why) => {
                    tracing::error!(
                        picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                        render = format_args!("{}x{}", render[0], render[1]),
                        "MVFG frame generation: {why}; the title's frames are presented as they are"
                    );
                    None
                }
            }
        }
        Generator::Anr => {
            let real = texture(
                &picture_desc([picture.0, picture.1], DXGI_FORMAT(picture.2)),
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )?;
            let hdr = made.flags & 1 != 0;
            match crate::anrfg::Feature::make(list, picture, render, hdr, real) {
                Ok(feature) => Some(Of::Anr(feature)),
                Err(why) => {
                    tracing::error!(
                        picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                        render = format_args!("{}x{}", render[0], render[1]),
                        hdr,
                        "{why}; the title's frames are presented as they are"
                    );
                    None
                }
            }
        }
    };
    memory("right after the frame generation feature is made");
    let of = of?;
    FEATURES[made.generator.index()].fetch_add(1, Relaxed);
    match &of {
        Of::Ngx(_) => tracing::info!(
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            generated_each = generated_each(),
            "DLSS frame generation: feature made"
        ),
        Of::Fsr(context) => {
            if made.generator == Generator::Fsr {
                *held(&FSR_RUNS) = Some(context.provider.clone());
            }
            tracing::info!(
                picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                render = format_args!("{}x{}", render[0], render[1]),
                flags = format_args!("{:#x}", made.flags),
                version = %context.provider,
                card_memory_mb = context.memory / (1 << 20),
                "{} frame generation: context made",
                made.generator.name()
            );
        }
        Of::Mvfg(context) => tracing::info!(
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            card_memory_mb = context.memory / (1 << 20),
            generated_each = generated_each(),
            "MVFG frame generation: context made"
        ),
        Of::Anr(_) => tracing::info!(
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            hdr = made.flags & 1 != 0,
            generated_each = generated_each(),
            "ANR frame generation: feature made"
        ),
    }
    Some(Feature { of, made_for: made })
}

/// Makes NGX's feature on `list` for pictures of `picture` and inputs of
/// `render`.
fn make_ngx(
    list: &ID3D12GraphicsCommandList,
    picture: (u32, u32, i32),
    render: [u32; 2],
) -> Option<NgxFeature> {
    let ngx = crate::dlss::ngx()?;
    let _held = crate::dlss::lock();
    let mut params = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { (ngx.allocate)(&mut params) };
    if !succeeded(result) || params.is_null() {
        tracing::error!(result = %result_text(result), "DLSS frame generation: no parameter map");
        return None;
    }
    let map = Map {
        params,
        layout: ngx.layout,
    };
    map.set_u32(c"CreationNodeMask", 1);
    map.set_u32(c"VisibilityNodeMask", 1);
    map.set_u32(c"Width", picture.0);
    map.set_u32(c"Height", picture.1);
    map.set_u32(c"DLSSG.BackbufferFormat", picture.2 as u32);
    map.set_u32(c"DLSSG.InternalWidth", render[0]);
    map.set_u32(c"DLSSG.InternalHeight", render[1]);
    map.set_u32(c"DLSSG.DynamicResolution", 0);
    crate::mfg::try_unlock_loaded_providers();
    let mut handle = std::ptr::null_mut();
    // SAFETY: an open list of ours, a map of the core's and its out pointer.
    let result = unsafe {
        (ngx.create)(
            list.as_raw(),
            NGX_FEATURE_FRAME_GENERATION,
            params,
            &mut handle,
        )
    };
    crate::mfg::try_unlock_loaded_providers();
    if !succeeded(result) || handle.is_null() {
        // SAFETY: a map from `allocate`.
        unsafe { (ngx.destroy)(params) };
        if refused_at_any_size(result) {
            // NGX refused the feature itself, not this picture's size. Trying
            // the next resolution would fail the same way (#3280).
            give_up(
                Generator::Dlss,
                format_args!("NGX would not make the feature ({})", result_text(result)),
                || {
                    to_try(
                        Generator::Dlss,
                        crate::dlss::model_folder().is_some(),
                        dlssg_version,
                    )
                },
            );
        } else {
            tracing::error!(
                result = %result_text(result),
                picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                render = format_args!("{}x{}", render[0], render[1]),
                "DLSS frame generation: the feature could not be made; the title's frames are presented as they are"
            );
        }
        return None;
    }
    Some(NgxFeature {
        handle: handle as usize,
        params: params as usize,
    })
}

/// Whether NGX's `result` for making the frame generation feature says this
/// size is not the problem: the feature is unsupported or the parameters
/// are invalid at every size (#3280).
fn refused_at_any_size(result: u32) -> bool {
    matches!(result, 0xBAD0_0001 | 0xBAD0_0004)
}

/// What one of NGX's evaluations is told, besides its index.
struct Evaluation<'a> {
    feature: &'a NgxFeature,
    pictures: &'a Pictures,
    inputs: &'a Inputs,
    view: &'a View,
    clip_to_earlier: [[f32; 4]; 4],
    earlier_to_clip: [[f32; 4]; 4],
    reset: bool,
    count: u32,
    /// The colour without the interface (`crate::hudless`), read as
    /// `DLSSG.HUDLess`; none: the input stays empty.
    hudless: Option<&'a ID3D12Resource>,
}

/// Fills a parameter map for one generated frame index (DLSS-G / ANR).
fn write_eval_to_map(
    map: Map,
    pictures: &Pictures,
    inputs: &Inputs,
    view: &View,
    // Kept for call-site symmetry with View→earlier; NGX leaves camera
    // motion to the title MVs, so these stay identity below.
    _clip_to_earlier: [[f32; 4]; 4],
    _earlier_to_clip: [[f32; 4]; 4],
    reset: bool,
    reset_each: bool,
    index: u32,
    count: u32,
    color_hdr: bool,
    hudless: Option<&ID3D12Resource>,
) {
    let [right, up, forward, at] = view.axes();
    let [scale_x, scale_y] = pixel_motion_scale(inputs.vectors_scale);
    let to_clip = single(&view.to_clip);
    let from_clip = single(&view.from_clip);
    let identity = single(&[
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    map.set_resource(c"DLSSG.Backbuffer", pictures.kept.as_raw());
    map.set_resource(c"DLSSG.MVecs", inputs.copies.vectors.as_raw());
    map.set_resource(c"DLSSG.Depth", inputs.copies.depth.as_raw());
    map.set_resource(
        c"DLSSG.HUDLess",
        hudless.map_or(std::ptr::null_mut(), |t| t.as_raw() as *mut c_void),
    );
    map.set_resource(c"DLSSG.UI", std::ptr::null_mut());
    map.set_resource(c"DLSSG.UIAlpha", std::ptr::null_mut());
    map.set_resource(c"DLSSG.BidirectionalDistortionField", std::ptr::null_mut());
    map.set_resource(
        c"DLSSG.OutputInterpolated",
        pictures.generated[index as usize - 1].as_raw(),
    );
    map.set_resource(c"DLSSG.OutputReal", std::ptr::null_mut());
    map.set_resource(c"DLSSG.OutputDisableInterpolation", std::ptr::null_mut());
    map.set_u32(c"DLSSG.MultiFrameCount", count);
    map.set_u32(c"DLSSG.MultiFrameIndex", index);
    map.set_pointer(c"DLSSG.CameraViewToClip", to_clip.as_ptr().cast());
    map.set_pointer(c"DLSSG.ClipToCameraView", from_clip.as_ptr().cast());
    map.set_pointer(c"DLSSG.ClipToLensClip", identity.as_ptr().cast());
    // Same as Streamline / Darner: title MVs already include camera motion
    // (`CameraMotionIncluded`). Feeding clip-to-clip on top double-counted
    // turns and warped the background.
    map.set_pointer(c"DLSSG.ClipToPrevClip", identity.as_ptr().cast());
    map.set_pointer(c"DLSSG.PrevClipToClip", identity.as_ptr().cast());
    // NGX DLSS-G jitter is render pixels (#3366), matching SR Evaluate.
    map.set_f32(c"DLSSG.JitterOffsetX", inputs.jitter[0]);
    map.set_f32(c"DLSSG.JitterOffsetY", inputs.jitter[1]);
    map.set_f32(c"DLSSG.MvecScaleX", scale_x);
    map.set_f32(c"DLSSG.MvecScaleY", scale_y);
    map.set_f32(c"DLSSG.CameraPinholeOffsetX", 0.0);
    map.set_f32(c"DLSSG.CameraPinholeOffsetY", 0.0);
    for (names, v) in [
        (
            [
                c"DLSSG.CameraPosX",
                c"DLSSG.CameraPosY",
                c"DLSSG.CameraPosZ",
            ],
            at,
        ),
        (
            [c"DLSSG.CameraUpX", c"DLSSG.CameraUpY", c"DLSSG.CameraUpZ"],
            up,
        ),
        (
            [
                c"DLSSG.CameraRightX",
                c"DLSSG.CameraRightY",
                c"DLSSG.CameraRightZ",
            ],
            right,
        ),
        (
            [
                c"DLSSG.CameraFwdX",
                c"DLSSG.CameraFwdY",
                c"DLSSG.CameraFwdZ",
            ],
            forward,
        ),
    ] {
        for (name, value) in names.into_iter().zip(v) {
            map.set_f32(name, value);
        }
    }
    map.set_f32(c"DLSSG.CameraNear", view.near);
    map.set_f32(c"DLSSG.CameraFar", view.far);
    map.set_f32(c"DLSSG.CameraFOV", view.fov);
    map.set_f32(c"DLSSG.CameraAspectRatio", view.aspect);
    map.set_u32(c"DLSSG.ColorBuffersHDR", u32::from(color_hdr));
    map.set_u32(c"DLSSG.DepthInverted", u32::from(inputs.depth_inverted));
    map.set_u32(c"DLSSG.CameraMotionIncluded", 1);
    map.set_u32(
        c"DLSSG.Reset",
        u32::from(reset && (reset_each || index == 1)),
    );
    map.set_u32(c"DLSSG.AutomodeOverrideReset", 0);
    map.set_u32(c"DLSSG.NotRenderingGameFrames", 0);
    map.set_u32(c"DLSSG.OrthoProjection", 0);
    // Sentinel so zero motion (static lit/shadowed ground) is not treated as
    // "invalid MV" under load — a common mid-tier 3x FG light/shadow shimmer.
    map.set_f32(c"DLSSG.MvecInvalidValue", f32::MAX);
    map.set_u32(c"DLSSG.MvecDilated", 0);
    map.set_u32(c"DLSSG.MvecJittered", u32::from(inputs.vectors_jittered));
    map.set_u32(c"DLSSG.MenuDetectionEnabled", 0);
    map.set_f32(c"DLSSG.MinRelativeLinearDepthObjectSeparation", 40.0);
    let picture = [pictures.made_for.0, pictures.made_for.1];
    let hudless_size = if hudless.is_some() { picture } else { [0, 0] };
    // Full subrect set (DelusionFix / NGX DLSS-G): missing backbuffer/HUDLess
    // extents made Evaluate unstable especially when VRAM/GPU is tight.
    for (base, size, used) in [
        (
            [c"DLSSG.MVecsSubrectBaseX", c"DLSSG.MVecsSubrectBaseY"],
            [c"DLSSG.MVecsSubrectWidth", c"DLSSG.MVecsSubrectHeight"],
            inputs.vectors_size,
        ),
        (
            [c"DLSSG.DepthSubrectBaseX", c"DLSSG.DepthSubrectBaseY"],
            [c"DLSSG.DepthSubrectWidth", c"DLSSG.DepthSubrectHeight"],
            inputs.render,
        ),
        (
            [c"DLSSG.HUDLessSubrectBaseX", c"DLSSG.HUDLessSubrectBaseY"],
            [c"DLSSG.HUDLessSubrectWidth", c"DLSSG.HUDLessSubrectHeight"],
            hudless_size,
        ),
        (
            [c"DLSSG.UISubrectBaseX", c"DLSSG.UISubrectBaseY"],
            [c"DLSSG.UISubrectWidth", c"DLSSG.UISubrectHeight"],
            [0, 0],
        ),
        (
            [c"DLSSG.UIAlphaSubrectBaseX", c"DLSSG.UIAlphaSubrectBaseY"],
            [c"DLSSG.UIAlphaSubrectWidth", c"DLSSG.UIAlphaSubrectHeight"],
            [0, 0],
        ),
        (
            [
                c"DLSSG.BidirectionalDistortionFieldSubrectBaseX",
                c"DLSSG.BidirectionalDistortionFieldSubrectBaseY",
            ],
            [
                c"DLSSG.BidirectionalDistortionFieldSubrectWidth",
                c"DLSSG.BidirectionalDistortionFieldSubrectHeight",
            ],
            [0, 0],
        ),
        (
            [
                c"DLSSG.InputBackbufferSubrectBaseX",
                c"DLSSG.InputBackbufferSubrectBaseY",
            ],
            [
                c"DLSSG.InputBackbufferSubrectWidth",
                c"DLSSG.InputBackbufferSubrectHeight",
            ],
            picture,
        ),
        (
            [
                c"DLSSG.OutputInterpolatedSubrectBaseX",
                c"DLSSG.OutputInterpolatedSubrectBaseY",
            ],
            [
                c"DLSSG.OutputInterpolatedSubrectWidth",
                c"DLSSG.OutputInterpolatedSubrectHeight",
            ],
            picture,
        ),
        (
            [
                c"DLSSG.OutputRealSubrectBaseX",
                c"DLSSG.OutputRealSubrectBaseY",
            ],
            [
                c"DLSSG.OutputRealSubrectWidth",
                c"DLSSG.OutputRealSubrectHeight",
            ],
            [0, 0],
        ),
    ] {
        map.set_u32(base[0], 0);
        map.set_u32(base[1], 0);
        map.set_u32(size[0], used[0]);
        map.set_u32(size[1], used[1]);
    }
}

/// Evaluates NGX's generated frame `index` (from 1) on `list`; the result
/// code.
fn evaluate(list: &ID3D12GraphicsCommandList, e: &Evaluation, index: u32) -> u32 {
    let Some(ngx) = crate::dlss::ngx() else {
        return 0xBAD0_0000;
    };
    let _held = crate::dlss::lock();
    let map = Map {
        params: e.feature.params as *mut Params,
        layout: ngx.layout,
    };
    write_eval_to_map(
        map,
        e.pictures,
        e.inputs,
        e.view,
        e.clip_to_earlier,
        e.earlier_to_clip,
        e.reset,
        false,
        index,
        e.count,
        e.pictures.made_for.2 == DXGI_FORMAT_R16G16B16A16_FLOAT.0,
        e.hudless,
    );
    // SAFETY: an open list of ours, a live feature and its map.
    unsafe {
        (ngx.evaluate)(
            list.as_raw(),
            e.feature.handle as *const c_void,
            map.params,
            std::ptr::null(),
        )
    }
}

/// Why a generation failed where NGX's evaluation returned the failure
/// `result`.
fn evaluation_failure(result: u32) -> String {
    format!("an evaluation returned {}", result_text(result))
}

#[cfg(test)]
#[test]
fn a_failed_evaluation_names_its_result() {
    assert!(
        evaluation_failure(0xBAD0_0005)
            .starts_with("an evaluation returned 0xbad00005 (InvalidParameter: ")
    );
}

/// A plane the title lays over its picture (a title texture's host copy)
/// and the format it is read in.
pub(crate) type Over<'a> = (&'a crate::resource::HostTexture, DXGI_FORMAT);

/// `generator` goes off at the title's next present ([`switch`]) and stays
/// off: what failed would fail again.
///
/// `to_try` gives what the player can do about it, if anything; it is asked
/// only where this is the call that gives the generator up.
fn give_up(
    generator: Generator,
    why: std::fmt::Arguments,
    to_try: impl FnOnce() -> Option<String>,
) {
    let why = why.to_string();
    if GAVE_UP[generator.index()].set(why.clone()).is_ok() {
        let named = ASKED_GENERATOR.load(Relaxed) != 0;
        tracing::error!(
            "{}",
            give_up_line(generator, &why, named, to_try().as_deref())
        );
    }
}

/// The line that says `generator` is given up for the run: why, what
/// follows (`named`: a generator was asked for by name, so no other takes
/// over) and, on a line of its own, what to try.
fn give_up_line(generator: Generator, why: &str, named: bool, to_try: Option<&str>) -> String {
    let after = if named {
        "the title's frames are presented as they are"
    } else {
        "the other generator takes over where it can"
    };
    let to_try = to_try.map_or(String::new(), |what| format!("\n  to try: {what}"));
    format!(
        "{} frame generation is off for the rest of the run: {why}; {after}{to_try}",
        generator.name()
    )
}

/// Whether a generator is given up for the run, now that `failures` of its
/// generations failed in a row.
fn gives_up(failures: u32) -> bool {
    failures >= FAILURES_TO_GIVE_UP
}

/// Why a generator is given up after failures in a row, the last of them
/// for `why`.
fn failures_in_a_row(why: &str) -> String {
    format!("{FAILURES_TO_GIVE_UP} generations failed in a row, the last: {why}")
}

/// What a player can try once `generator` is given up after failed
/// generations: for DLSS, whose failures are NGX's refusals, another model
/// or another generator. `folder_named` is as for [`models_place`];
/// `dlssg_version` gives what is said of the model's version
/// ([`dlssg_version`]), and is asked only for DLSS.
fn to_try(
    generator: Generator,
    folder_named: bool,
    dlssg_version: impl FnOnce() -> String,
) -> Option<String> {
    (generator == Generator::Dlss).then(|| {
        format!(
            "another version of nvngx_dlssg.dll in {} ({}), or another generator: \
             LARP_FRAME_GENERATOR=fsr, mvfg or ditto, or the layer's menu (with none named, FSR takes over where it \
             can)",
            models_place(folder_named),
            dlssg_version()
        )
    })
}

#[cfg(test)]
mod give_up_tests {
    use super::{
        FAILURES_TO_GIVE_UP, Generator, failures_in_a_row, give_up_line, gives_up,
        refused_at_any_size, to_try,
    };

    #[test]
    fn ngx_feature_refusal_is_not_a_size_miss() {
        for result in [0xBAD0_0001, 0xBAD0_0004] {
            assert!(refused_at_any_size(result));
        }
        for result in [0x1, 0xBAD0_0000, 0xBAD0_0005, 0xBAD0_000D, 0xBAD0_000E] {
            assert!(!refused_at_any_size(result));
        }
    }

    #[test]
    fn a_generator_is_given_up_at_the_eighth_failure_in_a_row() {
        assert_eq!(FAILURES_TO_GIVE_UP, 8);
        assert!((0..8).all(|failures| !gives_up(failures)));
        assert!(gives_up(8) && gives_up(9));
    }

    #[test]
    fn the_reason_names_the_count_and_the_last_failure() {
        let why =
            failures_in_a_row("an evaluation returned 0xbad00005 (InvalidParameter: a parameter)");
        assert_eq!(
            why,
            "8 generations failed in a row, the last: an evaluation returned 0xbad00005 (InvalidParameter: a parameter)"
        );
    }

    #[test]
    fn what_to_try_is_said_for_dlss_with_the_models_version_and_the_other_generators() {
        let said = to_try(Generator::Dlss, true, || {
            "the nvngx_dlssg.dll loaded is version 310.2.1.0".to_owned()
        })
        .expect("advice");
        assert!(
            said.starts_with(
                "another version of nvngx_dlssg.dll in the model folder LARP_DLSS_PATH (the nvngx_dlssg.dll loaded \
                 is version 310.2.1.0), or another generator"
            ),
            "{said}"
        );
        assert!(
            said.contains("with none named, FSR takes over where it can"),
            "{said}"
        );
        assert!(
            said.contains("LARP_FRAME_GENERATOR=fsr, mvfg or ditto"),
            "{said}"
        );
    }

    #[test]
    fn without_a_model_folder_what_to_try_names_the_programs_own() {
        let said = to_try(Generator::Dlss, false, || {
            "its version is not known".to_owned()
        })
        .expect("advice");
        assert!(
            said.starts_with(
                "another version of nvngx_dlssg.dll in larp.exe's folder, as LARP_DLSS_PATH names no model folder (its \
                 version is not known), or another generator"
            ),
            "{said}"
        );
    }

    #[test]
    fn nothing_to_try_is_said_for_the_other_generators_and_no_file_is_read() {
        for generator in [Generator::Fsr, Generator::Mvfg, Generator::Ditto] {
            assert_eq!(
                to_try(generator, true, || panic!("the version was asked for")),
                None,
                "{generator:?}"
            );
        }
    }

    #[test]
    fn the_line_says_the_generator_why_and_what_follows() {
        assert_eq!(
            give_up_line(Generator::Fsr, "no fence", false, None),
            "FSR frame generation is off for the rest of the run: no fence; the other generator takes over where it can"
        );
        assert_eq!(
            give_up_line(Generator::Dlss, "no fence", true, None),
            "DLSS frame generation is off for the rest of the run: no fence; the title's frames are presented as they are"
        );
    }

    #[test]
    fn what_to_try_is_on_a_second_indented_line() {
        let line = give_up_line(
            Generator::Dlss,
            "8 failed, the last: 0xbad00005",
            true,
            Some("another model"),
        );
        let lines: Vec<&str> = line.lines().collect();
        assert_eq!(lines.len(), 2, "{line}");
        assert!(
            lines[0].contains("0xbad00005") && lines[0].ends_with("presented as they are"),
            "{line}"
        );
        assert_eq!(lines[1], "  to try: another model");
    }
}

/// Inputs gathered so far are let go: no present takes them.
fn forget_inputs() {
    {
        let mut pending = held(&PENDING);
        pending.clear();
        PENDING_ANY.store(false, Relaxed);
    }
    held(&SUBMITTED).clear();
    held(&COPIES).clear();
}

/// Free FG input copies / queued presents before a Streamline swap-chain
/// remake so native-chain colour/depth/MV are not still resident when the
/// proxy allocates (4K peak → OOM). Safe no-op when nothing is held.
pub(crate) fn release_for_swapchain_rebuild() {
    // A resize keeps the presenting object; a chain replacement must drop it.
    // Otherwise its swap_chain COM reference, feature and picture sets keep
    // the old chain/resources alive while the replacement is being created.
    let mut presenting = held(&PRESENTING);
    if let Some(mut p) = presenting.take() {
        DROPPED.fetch_add(p.waiting.len() as u64, Relaxed);
        p.waiting.clear();
        if let Some(side) = p.on_queue.as_mut() {
            DROPPED.fetch_add(side.waiting.len() as u64, Relaxed);
            side.waiting.clear();
        }
        p.anchor = None;
        p.wait();
        p.land();
    }
    GENERATED_EACH.store(0, Relaxed);
    RUNNING.store(0, Relaxed);
    drop(presenting);
    forget_inputs();
}

/// Takes up `wanted`, the generator and count asked for, at this present
/// of the title's where they are not the ones in use (the module's comment
/// says what each change does); the count in use after.
fn switch(
    presenting: &mut Option<Presenting>,
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    window: ([u32; 2], DXGI_FORMAT),
    (generator, wanted): (Generator, u32),
) -> u32 {
    let current = generated_each();
    if wanted == current && (wanted == 0 || running() == Some(generator)) {
        return current;
    }
    if wanted == 0 {
        if let Some(mut p) = presenting.take() {
            // The last frame's own picture before the caller presents this
            // one; then nothing of ours runs when all of it is released.
            p.catch_up(host);
            p.wait();
            p.land();
        }
        forget_inputs();
        GENERATED_EACH.store(0, Relaxed);
        RUNNING.store(0, Relaxed);
        tracing::info!("frame generation: off; the title's frames are presented as they are");
        return 0;
    }
    match presenting {
        Some(p) => {
            p.anew = true;
            p.earlier = None;
            p.failures = 0;
        }
        None => {
            // Of frames before it was on, and maybe of one long before.
            forget_inputs();
            let Some(made) = Presenting::new(host, swap_chain, window) else {
                give_up(generator, format_args!("no fence"), || None);
                return 0;
            };
            *presenting = Some(made);
            static PACER: Once = Once::new();
            PACER.call_once(|| {
                let _ = std::thread::Builder::new()
                    .name("larp-frame-pacer".into())
                    .spawn(|| {
                        crate::host::set_thread_priority(2);
                        pacer();
                    });
            });
        }
    }
    GENERATED_EACH.store(wanted, Relaxed);
    RUNNING.store(generator.index() as u32 + 1, Relaxed);
    tracing::info!(
        generated_each = wanted,
        "{} frame generation: on, {wanted} generated to each frame of the title ({}x)",
        generator.name(),
        wanted + 1
    );
    wanted
}

/// The title presents `shown` (a title texture's host copy of `size`)
/// with the planes `over` it, in a window of `window`; `format` is the
/// swap chain's, which fits `shown`. True: its picture is shown by us,
/// after the frames generated before it. False: the caller presents it as
/// it always did (`plain`: it has to, the frame is read back at once), and
/// nothing of ours waits to be shown.
pub(crate) fn present(
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    shown: &crate::resource::HostTexture,
    over: &[Over],
    size: [u32; 2],
    window: [u32; 2],
    format: DXGI_FORMAT,
    plain: bool,
    hudless: Option<ID3D12Resource>,
) -> bool {
    let mut target = wanted();
    if target.1 == 0 && generated_each() == 0 {
        // Off, and nothing of ours is left.
        return false;
    }
    let mut presenting = held(&PRESENTING);
    let _zone = larp_tracy::zone!("frame generation: present");
    // NR debounce/ini while classic FG owns the present (host path skipped).
    crate::dlssnr::poll_config();
    if target.0 == Generator::Anr && target.1 != 0 {
        if !crate::dlss::on() && !crate::dlss::fg_passthrough() {
            target.1 = 0;
        } else if crate::anrfg::max_generated().is_none() {
            match crate::anrfg::prepare(&host.device) {
                Ok(cap) => target.1 = target.1.min(cap),
                Err(why) => {
                    give_up(Generator::Anr, format_args!("{why}"), || None);
                    target.1 = 0;
                }
            }
        }
    }
    let mut each = switch(&mut presenting, host, swap_chain, (window, format), target);
    if each == 0 {
        return false;
    }
    let generator = target.0;
    let Some(p) = presenting.as_mut() else {
        return false;
    };
    if p.swap_chain != *swap_chain {
        p.swap_chain = swap_chain.clone();
    }
    // (A frame that steps aside below records no list of ours.)
    p.land();
    take_nr_invalidate(p);
    // What still waits is shown in the window as it was when it was made.
    // On the present queue the last frame's pictures go on waiting (their
    // set is not the one this frame is generated into); older ones go.
    match p.on_queue.as_ref().map(|side| side.frame) {
        Some(last) => p.let_go(host, last),
        None => p.catch_up(host),
    }
    let delivered = std::mem::take(&mut p.delivered_gen);
    if p.last_each > 0 {
        let sample = delivered as f32;
        p.deliver_ema = if p.deliver_ema < 0.0 {
            sample
        } else {
            (p.deliver_ema + sample) * 0.5
        };
    }
    // Do not evaluate more MFG frames than the pacer has been able to show.
    each = fit_generated(each, p.deliver_ema);
    p.window = (window, format);
    TITLE_FRAMES.fetch_add(1, Relaxed);
    let now = Instant::now();
    if let Some(last) = p.last.replace(now) {
        p.step = now.duration_since(last);
        // Half the last step and half the one before: one long frame does
        // not double the next frame's steps.
        let step = clamp_step(p.step);
        p.interval = (p.interval + step) / 2;
    }
    let inputs = held(&SUBMITTED).pop_front();
    // Why this frame is presented as it is, if it is.
    let aside = |p: &mut Presenting, counter: &AtomicU64| {
        // The caller presents this frame now: all of ours before it.
        p.catch_up(host);
        counter.fetch_add(1, Relaxed);
        p.anew = true;
        p.earlier = None;
        false
    };
    if plain {
        p.last_each = 0;
        return aside(p, &STEPPED_ASIDE);
    }
    let Some(inputs) =
        inputs.filter(|i| i.anr_recording.is_some() == (generator == Generator::Anr))
    else {
        p.last_each = 0;
        return aside(p, &NO_INPUTS);
    };
    if let Some(recording) = inputs.anr_recording
        && !host.anr_inputs_ready(recording)
    {
        p.last_each = 0;
        return aside(p, &NO_INPUTS);
    }
    let Some(view) = inputs
        .camera
        .as_ref()
        .and_then(|camera| View::of(camera, &inputs))
    else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                camera = ?inputs.camera,
                planes = ?inputs.planes,
                fov = inputs.fov,
                "frame generation: the title's viewport record is not the camera of its upscaler dispatch (no \
                 record, axes not of length one and at right angles, or other planes or field of view); such frames \
                 are presented as they are (said once; counted)"
            );
        }
        p.last_each = 0;
        return aside(p, &NO_CAMERA);
    };
    {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::debug!(
                camera = ?inputs.camera,
                render = format_args!("{}x{}", inputs.render[0], inputs.render[1]),
                motion_vectors = format_args!("{}x{} scale {} {}", inputs.vectors_size[0], inputs.vectors_size[1], inputs.vectors_scale[0], inputs.vectors_scale[1]),
                jitter = format_args!("{} {}", inputs.jitter[0], inputs.jitter[1]),
                depth_inverted = inputs.depth_inverted,
                picture = format_args!("{}x{} format {}", size[0], size[1], format.0),
                window = format_args!("{}x{}", window[0], window[1]),
                planes_over = over.len(),
                "frame generation: the first frame with inputs"
            );
        }
    }
    let failed = &FAILED[generator.index()];
    let picture = (size[0], size[1], format.0);
    let wanted = Made {
        generator,
        picture,
        render: inputs.render,
        flags: match generator {
            Generator::Dlss | Generator::Mvfg => 0,
            Generator::Fsr | Generator::Ditto => crate::fsrfg::flags(
                inputs.depth_inverted,
                inputs.vectors_jittered,
                inputs.vectors_at_output,
                format,
            ),
            Generator::Anr => u32::from(anr_hdr(picture.2)),
        },
    };
    if p.refused == Some(wanted) {
        p.last_each = 0;
        return aside(p, failed);
    }
    // On the present queue: this frame's set, written on the graphics queue
    // only once the last list of ours that read it has run.
    let set = p.on_queue.as_mut().map(|side| {
        side.frame += 1;
        let set = side.set();
        if side.read[set] != 0 {
            host.graphics_waits_for(&side.fence, side.read[set]);
        }
        set
    });
    let Some(pictures) = p.pictures_for(size, format, each as usize, over) else {
        give_up(
            generator,
            format_args!("no textures for the generated frames"),
            || None,
        );
        p.last_each = 0;
        return aside(p, failed);
    };
    let earlier_view = p.earlier;
    let reset = p.anew
        || inputs.reset
        || earlier_view.is_none()
        || earlier_view.is_some_and(|earlier| camera_cut(&earlier, &view, p.step));
    let earlier = p.earlier.unwrap_or(view);
    let mut feature = p.feature.clone().filter(|f| f.made_for == wanted);
    let mut made = None;
    // Why the generation failed, if it did.
    let mut failure: Option<String> = None;
    let swap_chain = p.swap_chain.as_raw();
    let frame_ms = p.step.as_secs_f32() * 1000.0;
    // The colour without the interface is only wanted where the interface is no
    // plane of the present ([`crate::hudless`]). Mismatched size/format makes
    // DLSS-G shimmer lights/shadows — drop the tag rather than feed a bad buffer.
    let hudless = hudless
        .filter(|_| over.is_empty())
        .filter(|h| hudless_matches_picture(h, picture));
    let mut nr_keep_alive: Option<Box<dyn std::any::Any + Send>> = None;
    let color_hdr = match generator {
        Generator::Anr => anr_hdr(picture.2),
        _ => picture.2 == DXGI_FORMAT_R16G16B16A16_FLOAT.0,
    };
    let anr_reset_each = generator == Generator::Anr;
    let ran = p.run(host, CARD_KEPT, inputs.anr_recording, |list, zones| {
        if feature.is_none() {
            made = Some(make_feature(list, wanted).map(Arc::new));
            feature = made.clone().flatten();
        }
        // SAFETY: an open list of ours; the title's textures, read where
        // the layouts they have hold a copy's read or bracketed to where
        // one does (`crate::barriers::bracket`); our pictures and copies in
        // their states of rest, which they are left in.
        unsafe {
            let (mut read, mut unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_COPY_SOURCE);
            for plane in over {
                let (there, from) = crate::barriers::bracket(plane.0, crate::barriers::ACCESS_COPY_SOURCE);
                read.extend(there);
                unread.extend(from);
            }
            crate::barriers::record_textures(list, &read);
            list.ResourceBarrier(&[transition(&pictures.kept, PICTURE_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
            list.CopyResource(&pictures.kept, &shown.texture);
            for ((ours, _), plane) in pictures.over.iter().zip(over) {
                list.ResourceBarrier(&[transition(ours, OVER_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
                list.CopyResource(ours, &plane.0.texture);
                list.ResourceBarrier(&[transition(ours, D3D12_RESOURCE_STATE_COPY_DEST, OVER_REST)]);
            }
            crate::barriers::record_textures(list, &unread);
            list.ResourceBarrier(&[transition(
                &pictures.kept,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )]);
            if let Some(hudless) = &hudless {
                list.ResourceBarrier(&[transition(
                    hudless,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                )]);
            }
            // Optional DLSS 5 NR before frame generation (#3157).
            let mut nr_hudless: Option<ID3D12Resource> = None;
            if crate::dlssnr::active() {
                let guides = crate::dlssnr::Guides {
                    depth: &inputs.copies.depth,
                    vectors: &inputs.copies.vectors,
                    render: inputs.render,
                    vectors_size: inputs.vectors_size,
                    vectors_scale: inputs.vectors_scale,
                    depth_inverted: inputs.depth_inverted,
                    reset,
                };
                let (bare_in, with_hud_in) = match &hudless {
                    Some(h) => (h, Some(&pictures.kept)),
                    None => (&pictures.kept, None),
                };
                if let Some(applied) =
                    crate::dlssnr::apply(host, list, size, format, bare_in, with_hud_in, Some(&guides))
                {
                    let enhanced_kept = applied.with_hud.as_ref().unwrap_or(&applied.bare);
                    list.ResourceBarrier(&[
                        transition(
                            enhanced_kept,
                            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                            D3D12_RESOURCE_STATE_COPY_SOURCE,
                        ),
                        transition(
                            &pictures.kept,
                            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                            D3D12_RESOURCE_STATE_COPY_DEST,
                        ),
                    ]);
                    list.CopyResource(&pictures.kept, enhanced_kept);
                    list.ResourceBarrier(&[
                        transition(
                            enhanced_kept,
                            D3D12_RESOURCE_STATE_COPY_SOURCE,
                            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                        ),
                        transition(
                            &pictures.kept,
                            D3D12_RESOURCE_STATE_COPY_DEST,
                            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                        ),
                    ]);
                    if hudless.is_some() {
                        nr_hudless = Some(applied.bare);
                    }
                    nr_keep_alive = Some(applied.keep_alive);
                }
            }
            let fg_hudless = nr_hudless.as_ref().or(hudless.as_ref());
            if let Some(feature) = &feature {
                let to_write: Vec<_> = pictures
                    .generated
                    .iter()
                    .map(|g| transition(g, PICTURE_REST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS))
                    .collect();
                list.ResourceBarrier(&to_write);
                zones.mark(list, feature.made_for.generator.card_name());
                match &feature.of {
                    Of::Ngx(ngx) => {
                        let evaluation = Evaluation {
                            feature: ngx,
                            pictures: &pictures,
                            inputs: &inputs,
                            view: &view,
                            clip_to_earlier: single(&view.clip_to_clip_of(&earlier)),
                            earlier_to_clip: single(&earlier.clip_to_clip_of(&view)),
                            reset,
                            count: each,
                            hudless: fg_hudless,
                        };
                        for index in 1..=each {
                            let result = evaluate(list, &evaluation, index);
                            if !succeeded(result) {
                                failure = Some(evaluation_failure(result));
                                break;
                            }
                        }
                    }
                    Of::Anr(anr) => {
                        let clip_to_earlier = single(&view.clip_to_clip_of(&earlier));
                        let earlier_to_clip = single(&earlier.clip_to_clip_of(&view));
                        list.ResourceBarrier(&[
                            transition(&inputs.copies.depth, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
                            transition(&inputs.copies.vectors, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
                        ]);
                        let anr_hudless = fg_hudless.filter(|h| {
                            let (a, b) = (h.GetDesc(), pictures.kept.GetDesc());
                            (a.Width, a.Height) == (b.Width, b.Height)
                                && crate::resource::family(a.Format.0 as u32) == crate::resource::family(b.Format.0 as u32)
                        });
                        let reuse_real = D3D12_RESOURCE_BARRIER {
                            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                                UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                                    pResource: std::mem::transmute_copy(anr.real_output()),
                                }),
                            },
                            ..Default::default()
                        };
                        for index in 1..=each {
                            list.ResourceBarrier(std::slice::from_ref(&reuse_real));
                            let result = anr.evaluate(list, |map| {
                                write_eval_to_map(
                                    map,
                                    &pictures,
                                    &inputs,
                                    &view,
                                    clip_to_earlier,
                                    earlier_to_clip,
                                    reset,
                                    anr_reset_each,
                                    index,
                                    each,
                                    color_hdr,
                                    anr_hudless,
                                )
                            });
                            if !succeeded(result) {
                                failure = Some(evaluation_failure(result));
                                break;
                            }
                        }
                        list.ResourceBarrier(&[
                            transition(&inputs.copies.depth, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
                            transition(&inputs.copies.vectors, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
                        ]);
                    }
                    Of::Fsr(context) => {
                        // DittoSR's generation ignores the picture without the
                        // interface its configuration names, and moves all it is
                        // given: it is given that picture, and the interface is
                        // put back over its frame, unmoved ([`crate::mvfg::interface`]).
                        let bare = fg_hudless.filter(|h| {
                            context.library() == crate::ffx::Library::Ditto && crate::mvfg::interface_ready() && {
                                let (a, b) = (h.GetDesc(), pictures.kept.GetDesc());
                                (a.Width, a.Height, a.Format) == (b.Width, b.Height, b.Format)
                            }
                        });
                        let [right, up, forward, position] = view.axes();
                        let frame = crate::fsrfg::Frame {
                            swap_chain,
                            depth: &inputs.copies.depth,
                            vectors: &inputs.copies.vectors,
                            picture: bare.unwrap_or(&pictures.kept),
                            output: &pictures.generated[0],
                            size,
                            format,
                            render: inputs.render,
                            jitter: inputs.jitter,
                            vectors_scale: inputs.vectors_scale,
                            planes: inputs.planes,
                            fov: inputs.fov,
                            frame_ms,
                            reset,
                            position,
                            up,
                            right,
                            forward,
                            hudless: fg_hudless,
                        };
                        failure = context.generate(list, &frame).err();
                        if let (None, Some(bare)) = (&failure, bare) {
                            let generated = &pictures.generated[..1];
                            if let Err(why) = crate::mvfg::interface(list, &pictures.kept, bare, generated, size, format) {
                                static SAID: AtomicBool = AtomicBool::new(false);
                                if !SAID.swap(true, Relaxed) {
                                    tracing::warn!("DittoSR frame generation: the interface not put back ({why})");
                                }
                            }
                        }
                    }
                    Of::Mvfg(context) => {
                        let frame = crate::mvfg::Frame {
                            depth: &inputs.copies.depth,
                            vectors: &inputs.copies.vectors,
                            picture: &pictures.kept,
                            outputs: &pictures.generated,
                            size,
                            format,
                            render: inputs.vectors_size,
                            vectors_scale: inputs.vectors_scale,
                            planes: inputs.planes,
                            depth_inverted: inputs.depth_inverted,
                            reset,
                        };
                        failure = context.generate(list, &frame).err();
                    }
                }
                let to_show: Vec<_> = pictures
                    .generated
                    .iter()
                    .map(|g| transition(g, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, PICTURE_REST))
                    .collect();
                list.ResourceBarrier(&to_show);
                if let Some(hudless) = &hudless {
                    list.ResourceBarrier(&[transition(
                        hudless,
                        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                        D3D12_RESOURCE_STATE_COPY_DEST,
                    )]);
                }
            }
            list.ResourceBarrier(&[transition(&pictures.kept, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, PICTURE_REST)]);
        }
        true
    });
    // What the list names, until it has run.
    p.retire(Box::new((
        pictures.clone(),
        inputs.copies.clone(),
        feature.clone(),
        hudless.clone(),
        nr_keep_alive,
    )));
    match made {
        Some(Some(new)) => {
            if let Some(old) = p.feature.replace(new) {
                p.retire(Box::new(old));
            }
        }
        Some(None) => p.refused = Some(wanted),
        None => {}
    }
    if matches!(ran, Ok(false) | Err(_)) {
        give_up(
            generator,
            format_args!("a list of ours did not run"),
            || None,
        );
        p.last_each = 0;
        return aside(p, failed);
    }
    if feature.is_none() || failure.is_some() {
        failed.fetch_add(1, Relaxed);
        if let Some(why) = failure {
            static SAID: [AtomicBool; 4] = [const { AtomicBool::new(false) }; 4];
            if !SAID[generator.index()].swap(true, Relaxed) {
                tracing::error!(
                    "{} frame generation: {why}; the frame is presented as it is (said once; counted)",
                    generator.name()
                );
            }
            p.failures += 1;
            if gives_up(p.failures) {
                give_up(
                    generator,
                    format_args!("{}", failures_in_a_row(&why)),
                    || {
                        to_try(
                            generator,
                            crate::dlss::model_folder().is_some(),
                            dlssg_version,
                        )
                    },
                );
            }
        }
        // The title's picture is in ours: shown from there, once.
        p.anew = true;
        p.earlier = None;
        p.last_each = 0;
        if let (Some(set), Some(side)) = (set, p.on_queue.as_mut()) {
            // After what still waits.
            let (made_by, frame) = (p.sent, side.frame);
            side.waiting.push_back(Waiting {
                at: Some(now),
                shown: Shown::Kept,
                pictures,
                set,
                made_by,
                frame,
                place: 0,
                of: 0,
            });
            drop(presenting);
            WAITING.notify_one();
            return true;
        }
        let _ = p.show(host, Shown::Kept, false);
        return true;
    }
    p.failures = 0;
    p.anew = false;
    p.earlier = Some(view);
    RESETS.fetch_add(u64::from(reset), Relaxed);
    GENERATED[generator.index()].fetch_add(u64::from(each), Relaxed);
    crate::host::frames_generated();
    if let (Some(set), Some(side)) = (set, p.on_queue.as_mut()) {
        // All of them wait (the first as soon as it can be shown), timed by
        // [`pacer`] once the card has made them.
        let (made_by, frame) = (p.sent, side.frame);
        for place in 0..=each {
            side.waiting.push_back(Waiting {
                at: (place == 0).then_some(now),
                shown: if place == each {
                    Shown::Kept
                } else {
                    Shown::Generated(place as usize)
                },
                pictures: pictures.clone(),
                set,
                made_by,
                frame,
                place,
                of: each,
            });
        }
        p.last_each = each;
        drop(presenting);
        WAITING.notify_one();
        return true;
    }
    // Queue every picture for the pacer — including the first generated
    // one. A blocking Present here held PRESENTING on the title thread and
    // cut native FPS roughly in half at 4x–6x.
    p.anchor = pace_from_made().then_some((p.sent, now));
    let step = p.interval / (each + 1);
    for k in 0..each {
        p.waiting
            .push_back((now + step * k, Shown::Generated(k as usize)));
    }
    p.waiting.push_back((now + step * each, Shown::Kept));
    p.last_each = each;
    drop(presenting);
    WAITING.notify_one();
    true
}

/// The swap chain's buffers are about to be made again: nothing of ours
/// waits to be shown, and no list of ours that names a buffer still runs.
pub(crate) fn before_resize() {
    let mut presenting = held(&PRESENTING);
    let Some(p) = presenting.as_mut() else { return };
    DROPPED.fetch_add(p.waiting.len() as u64, Relaxed);
    p.waiting.clear();
    if let Some(side) = p.on_queue.as_mut() {
        DROPPED.fetch_add(side.waiting.len() as u64, Relaxed);
        side.waiting.clear();
    }
    p.anchor = None;
    p.anew = true;
    p.earlier = None;
    p.wait();
    crate::dlssnr::before_resize();
}

/// Whether the steps between shown pictures start when the card has made
/// the first generated one (`LARP_FG_PACE_MADE`, on unless `0`) or at the
/// title's present, as before.
fn pace_from_made() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_FG_PACE_MADE").map_or(true, |v| v.trim() != "0"))
}

/// The thread that shows the pictures that wait, each at its time.
fn pacer() {
    crate::host::frame_thread();
    let Some(host) = crate::host::host() else {
        return;
    };
    let mut presenting = held(&PRESENTING);
    loop {
        if let Some(p) = presenting.as_mut() {
            p.land();
            take_nr_invalidate(p);
        }
        // On the present queue ([`Presenting::next_on_queue`]).
        if let Some(p) = presenting.as_mut()
            && p.on_queue.is_some()
        {
            match p.next_on_queue(host, Instant::now()) {
                Next::Again => {}
                Next::Idle => {
                    presenting = WAITING.wait(presenting).unwrap_or_else(|e| e.into_inner());
                }
                Next::At(at) => {
                    let now = Instant::now();
                    if at > now {
                        presenting = WAITING
                            .wait_timeout(presenting, at - now)
                            .unwrap_or_else(|e| e.into_inner())
                            .0;
                    }
                }
                Next::Made(value, frame) => {
                    let fence = p.fence.clone();
                    drop(presenting);
                    std::thread::sleep(Duration::from_micros(500));
                    // SAFETY: our fence.
                    let made = unsafe { fence.GetCompletedValue() } >= value;
                    let seen = Instant::now();
                    presenting = held(&PRESENTING);
                    if made
                        && let Some(side) = presenting.as_mut().and_then(|p| p.on_queue.as_mut())
                        && side.made.is_none_or(|(f, _)| f != frame)
                    {
                        side.made = Some((frame, seen));
                    }
                }
            }
            continue;
        }
        // Wait up to a quarter of the title's frame time for the first
        // generated picture. The local anchor_deadlines keeps 4x's final
        // title-frame deadline fixed rather than shifting it past the next render.
        if let Some(p) = presenting.as_mut()
            && let Some((value, since)) = p.anchor
        {
            // SAFETY: our fence.
            let made = unsafe { p.fence.GetCompletedValue() } >= value;
            let took = since.elapsed();
            let most = anchor_wait_cap(p.interval, generated_each());
            if made || took >= most {
                p.anchor = None;
                anchor_deadlines(&mut p.waiting, since, took.min(most));
            } else {
                presenting = WAITING
                    .wait_timeout(presenting, Duration::from_micros(500))
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
                continue;
            }
        }
        let due = presenting
            .as_ref()
            .and_then(|p| p.waiting.front().map(|(at, _)| *at));
        presenting = match due {
            None => WAITING.wait(presenting).unwrap_or_else(|e| e.into_inner()),
            Some(at) => {
                let now = Instant::now();
                if at > now {
                    WAITING
                        .wait_timeout(presenting, at - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                } else {
                    if let Some(p) = presenting.as_mut()
                        && let Some(shown) = take_due(&mut p.waiting, now)
                    {
                        let _zone = larp_tracy::zone!("frame generation: show a waiting picture");
                        // Generated pictures: never block Present under PRESENTING.
                        // Kept: must show (blocking); title present already waits here.
                        let non_blocking = matches!(shown, Shown::Generated(_));
                        if p.show(host, shown, non_blocking) {
                            if matches!(shown, Shown::Generated(_)) {
                                p.delivered_gen = p.delivered_gen.saturating_add(1);
                            }
                        } else {
                            // Do not requeue under PRESENTING: retries contended with
                            // the title present and collapsed native FPS.
                            DROPPED.fetch_add(1, Relaxed);
                        }
                    }
                    presenting
                }
            }
        };
    }
}

/// The report's line (diagnostics builds): what was counted since the last;
/// none for a stretch it was off all through.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let seconds = held(&LAST)
        .replace(Instant::now())
        .map_or(0.0, |last| last.elapsed().as_secs_f64());
    if generated_each() == 0 && TITLE_FRAMES.load(Relaxed) == 0 {
        return;
    }
    let take = |v: &AtomicU64| v.swap(0, Relaxed) as f64;
    let per_second = |v: f64| if seconds > 0.0 { v / seconds } else { 0.0 };
    let dlss = Generator::Dlss.index();
    let fsr = Generator::Fsr.index();
    for generator in Generator::ALL
        .into_iter()
        .filter(|g| !matches!(g, Generator::Dlss | Generator::Fsr))
    {
        let (name, index) = (generator.name(), generator.index());
        tracing::debug!(
            "  frame generation by {name}: per second {:.1} frames generated; per frame of the title {:.2} failed; \
             since the start {} contexts made",
            per_second(take(&GENERATED[index])),
            take(&FAILED[index]) / frames,
            FEATURES[index].load(Relaxed),
        );
    }
    let (presented, title) = (take(&PRESENTED), take(&TITLE_FRAMES));
    tracing::debug!(
        "  frame generation {}: per second {:.1} frames generated by DLSS and {:.1} by FSR, {:.1} presented by \
         it, {:.1} of the title's frames; per frame of the title {:.2} input copies, {:.2} presented as they are \
         for no submitted dispatch, {:.2} for no camera, {:.2} read back at once, {:.2} failed with DLSS and \
         {:.2} with FSR (generation, feature or list), {:.2} resets, {:.2} of its own pictures shown late (the \
         next frame was there), {:.2} generated pictures let go; {} inputs of lists never submitted; since the \
         start {} DLSS features and {} FSR contexts made, {} input copy pairs",
        match (running(), generated_each()) {
            (Some(generator), n) if n != 0 => format!("{} {}x", generator.name(), n + 1),
            _ => "off".to_owned(),
        },
        per_second(take(&GENERATED[dlss])),
        per_second(take(&GENERATED[fsr])),
        per_second(presented),
        per_second(title),
        take(&COPIED) / frames,
        take(&NO_INPUTS) / frames,
        take(&NO_CAMERA) / frames,
        take(&STEPPED_ASIDE) / frames,
        take(&FAILED[dlss]) / frames,
        take(&FAILED[fsr]) / frames,
        take(&RESETS) / frames,
        take(&LATE) / frames,
        take(&DROPPED) / frames,
        UNSUBMITTED.swap(0, Relaxed),
        FEATURES[dlss].load(Relaxed),
        FEATURES[fsr].load(Relaxed),
        COPIES_MADE.load(Relaxed),
    );
}

/// The frames asked to be generated to each of the title's (0 off, up to
/// five), for Streamline's frame generation (`crate::slfg`), which says
/// itself what the card gives. Dynamic MFG still reports a non-zero ceiling
/// so inputs stay gathered.
pub(crate) fn asked_count() -> u32 {
    asked()
}

pub(crate) fn streamline_requested_count() -> u32 {
    streamline_request().1
}

pub(crate) fn streamline_request() -> (bool, u32) {
    let generator = ASKED_GENERATOR.load(Relaxed);
    (generator == ANR_ID, streamline_count(generator, asked()))
}

fn streamline_count(generator: u32, asked: u32) -> u32 {
    if generator == ANR_ID || generator == MAKO_ID {
        0
    } else {
        asked
    }
}

pub(crate) fn discard_streamline_inputs() {
    held(&SUBMITTED).clear();
}

#[cfg(test)]
mod dynamic_ask_tests {
    use super::*;

    #[test]
    fn ask_dynamic_arms_ceiling_and_ask_clears_it() {
        ask_dynamic(120.0);
        assert!(asked_dynamic());
        assert_eq!(dynamic_target_fps(), 120.0);
        assert_eq!(asked_count(), MOST_GENERATED);
        ask(2);
        assert!(!asked_dynamic());
        assert_eq!(asked_count(), 2);
        ask(0);
    }
}

/// A frame's inputs for Streamline's frame generation: the copies of its
/// depth and motion vectors and what its constants are made of.
pub(crate) struct ForStreamline {
    pub depth: ID3D12Resource,
    pub vectors: ID3D12Resource,
    pub render: [u32; 2],
    pub vectors_size: [u32; 2],
    projection: StreamlineProjection,
    /// The title's camera of this frame and the frame before it. `None` in
    /// explicit identity-axis mode, and when the viewport record is not
    /// the dispatch's camera (#3838).
    camera: Option<StreamlineCamera>,
    jitter: [f32; 2],
    vectors_scale: [f32; 2],
    reset: bool,
    depth_inverted: bool,
    vectors_jittered: bool,
    /// Title camera pose for Streamline shot-cut detection only (not ASCD axes).
    pub pose: Option<StreamlinePose>,
    /// Held until a later present (the copies the tags name).
    pub keep: Box<dyn std::any::Any + Send>,
}

/// Look / position / FOV from the title camera at upscaler dispatch.
#[derive(Clone, Copy, Debug)]
pub struct StreamlinePose {
    pub look: [f32; 3],
    pub pos: [f32; 3],
    pub fov_degrees: f32,
}

/// The title's camera of a frame given to Streamline, and of the frame given
/// before it (`None`: none was, or that one had no camera).
#[derive(Clone, Copy)]
struct StreamlineCamera {
    view: View,
    earlier: Option<View>,
}

/// The camera of the last frame given to Streamline: `None` when the present
/// before had no usable frame, `Some(None)` when its frame had no camera.
static SL_EARLIER: Mutex<Option<Option<View>>> = Mutex::new(None);

/// Whether Streamline frame generation withholds the title's camera axes.
///
/// When available, the title's camera is sent by default so Streamline can
/// reproject across camera motion instead of relying on motion vectors alone.
/// `LARP_SLFG_NO_CAMERA` wins when set: `1` withholds the camera, `0` sends it.
/// Otherwise `LARP_SLFG_CAMERA=identity` (or `unit`) opts into identity axes;
/// `real` (or `title`) explicitly sends the title camera.
fn identity_camera_axes() -> bool {
    static IDENTITY: OnceLock<bool> = OnceLock::new();
    *IDENTITY.get_or_init(|| {
        let identity = identity_camera_axes_from(
            std::env::var("LARP_SLFG_NO_CAMERA").ok().as_deref(),
            std::env::var("LARP_SLFG_CAMERA").ok().as_deref(),
        );
        tracing::info!(identity, "Streamline: frame generation camera axes");
        identity
    })
}

pub(crate) fn identity_camera_axes_from(no_camera: Option<&str>, camera: Option<&str>) -> bool {
    if let Some(value) = no_camera.map(str::trim).filter(|v| !v.is_empty()) {
        // Community #3838: `1` withholds the title camera; `0` gives it.
        return !matches!(
            value.to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no"
        );
    }
    match camera
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.to_ascii_lowercase())
    {
        Some(value)
            if matches!(
                value.as_str(),
                "identity" | "unit" | "0" | "off" | "false" | "no"
            ) =>
        {
            true
        }
        _ => false,
    }
}

/// The camera to give Streamline for a frame whose view is `now`, after a
/// frame whose camera was `previous` (see [`SL_EARLIER`]); and whether the
/// history must start anew.
///
/// Only the **first** camera (no prior `SL_EARLIER` sample) forces Reset.
/// Brief Some↔None flicker of the title camera hook used to set `anew` every
/// recover and flashed hair/lights under FG alone — keep history and let
/// [`crate::slfg`] shot-cut handle real discontinuous looks.
fn streamline_camera(
    previous: Option<Option<View>>,
    now: Option<View>,
) -> (Option<StreamlineCamera>, bool) {
    let anew = previous.is_none() && now.is_some();
    (
        now.map(|view| StreamlineCamera {
            view,
            earlier: previous.flatten(),
        }),
        anew,
    )
}

/// The camera part of Streamline's constants: the projection and its
/// inverse, the two clip-to-clip transforms, the camera in the world, and
/// near, far, field of view and aspect.
struct StreamlineCameraConstants {
    to_clip: [[f32; 4]; 4],
    from_clip: [[f32; 4]; 4],
    clip_to_prev_clip: [[f32; 4]; 4],
    prev_clip_to_clip: [[f32; 4]; 4],
    /// Right, up, forward and position.
    axes: [[f32; 3]; 4],
    near: f32,
    far: f32,
    fov: f32,
    aspect: f32,
}

const IDENTITY_CLIP: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

impl StreamlineCameraConstants {
    /// With the title's camera: its projection and place in the world, and
    /// the transforms between its clip space and the earlier frame's, as
    /// larp's own DLSS frame generation gives NGX (`evaluate`). The title's
    /// vectors include the camera's motion; DLSS-G still reprojects depth
    /// with these, and with identities here every moving camera made what
    /// stands still on screen (a driven car) flicker (#3838). Without a
    /// camera: the dispatch's projection and identities.
    fn of(camera: Option<&StreamlineCamera>, projection: &StreamlineProjection) -> Self {
        let fallback = Self {
            to_clip: projection.to_clip,
            from_clip: projection.from_clip,
            clip_to_prev_clip: IDENTITY_CLIP,
            prev_clip_to_clip: IDENTITY_CLIP,
            axes: [
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0],
            ],
            near: projection.near,
            far: projection.far,
            fov: projection.fov,
            aspect: projection.aspect,
        };
        let Some(camera) = camera else {
            return fallback;
        };
        let view = &camera.view;
        let earlier = camera.earlier.as_ref().unwrap_or(view);
        let with_camera = Self {
            to_clip: single(&view.to_clip),
            from_clip: single(&view.from_clip),
            clip_to_prev_clip: single(&view.clip_to_clip_of(earlier)),
            prev_clip_to_clip: single(&earlier.clip_to_clip_of(view)),
            axes: view.axes(),
            near: view.near,
            far: view.far,
            fov: view.fov,
            aspect: view.aspect,
        };
        let finite = [
            with_camera.to_clip,
            with_camera.from_clip,
            with_camera.clip_to_prev_clip,
            with_camera.prev_clip_to_clip,
        ]
        .iter()
        .flatten()
        .flatten()
        .chain(with_camera.axes.iter().flatten())
        .all(|v| v.is_finite());
        if finite { with_camera } else { fallback }
    }
}

struct StreamlineProjection {
    to_clip: [[f32; 4]; 4],
    from_clip: [[f32; 4]; 4],
    near: f32,
    far: f32,
    fov: f32,
    aspect: f32,
}

impl StreamlineProjection {
    fn new(planes: [f32; 2], fov: f32, render: [u32; 2], depth_inverted: bool) -> Option<Self> {
        const FAR_LIMIT: f32 = 1e30;
        // The title can list the two planes in reverse order. Keep the
        // far-plane constant finite when the projection extends to infinity.
        let near = planes[0].min(planes[1]);
        let far = planes[0].max(planes[1]);
        if planes.iter().any(|plane| plane.is_nan())
            || !(0.0 < near && near < far.min(FAR_LIMIT) && 0.01 < fov && fov < 3.1)
            || render.contains(&0)
        {
            return None;
        }
        // Left-handed perspective in Streamline's row-vector layout.
        // Keep intermediate calculations in f64 for close or large planes.
        let aspect = f64::from(render[0]) / f64::from(render[1]);
        let y = 1.0 / (f64::from(fov) * 0.5).tan();
        let x = y / aspect;
        let (n, f) = (f64::from(near), f64::from(far));
        let (a, b) = match (far >= FAR_LIMIT, depth_inverted) {
            (false, false) => (f / (f - n), -n * f / (f - n)),
            (false, true) => (-n / (f - n), n * f / (f - n)),
            (true, false) => (1.0, -n),
            (true, true) => (0.0, n),
        };
        let to_clip = single(&[
            [x, 0.0, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0, 0.0, a, 1.0],
            [0.0, 0.0, b, 0.0],
        ]);
        let from_clip = single(&[
            [1.0 / x, 0.0, 0.0, 0.0],
            [0.0, 1.0 / y, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0 / b],
            [0.0, 0.0, 1.0, -a / b],
        ]);
        if !to_clip
            .iter()
            .chain(&from_clip)
            .flatten()
            .all(|v| v.is_finite())
        {
            return None;
        }
        Some(Self {
            to_clip,
            from_clip,
            near,
            far: far.min(FAR_LIMIT),
            fov,
            aspect: aspect as f32,
        })
    }
}

#[cfg(test)]
#[test]
fn streamline_projection_maps_depth_and_inverts_clip_space() {
    let near = 0.2;
    for far in [900.0, f32::INFINITY, f32::MAX] {
        for inverted in [false, true] {
            let planes = if inverted { [far, near] } else { [near, far] };
            let projection =
                StreamlineProjection::new(planes, 1.0, [2560, 1080], inverted).unwrap();
            let m = projection.to_clip;
            let depth = |z: f32| m[2][2] + m[3][2] / z;
            let near_depth = if inverted { 1.0 } else { 0.0 };
            assert!((depth(near) - near_depth).abs() < 1e-6);
            assert!((depth(far) - (1.0 - near_depth)).abs() < 1e-6);
            assert!((m[1][1] / m[0][0] - 2560.0 / 1080.0).abs() < 1e-6);
            assert!(projection.far.is_finite());

            let to_double = |m: [[f32; 4]; 4]| m.map(|row| row.map(f64::from));
            let round_trip = mul(&to_double(m), &to_double(projection.from_clip));
            for (i, row) in round_trip.iter().enumerate() {
                for (j, value) in row.iter().enumerate() {
                    assert!((value - f64::from(i == j)).abs() < 1e-6);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn streamline_projection_rejects_invalid_inputs() {
    for planes in [
        [f32::NAN, 20.0],
        [1.0, f32::NAN],
        [1.0, 1.0],
        [0.0, 20.0],
        [f32::INFINITY; 2],
    ] {
        assert!(StreamlineProjection::new(planes, 1.0, [1280, 720], true).is_none());
    }
    assert!(StreamlineProjection::new([1.0, 20.0], f32::INFINITY, [1280, 720], true).is_none());
    assert!(StreamlineProjection::new([1.0, 20.0], 1.0, [0, 720], true).is_none());
}

/// The inputs for this Reflex frame, taken once for Streamline's frame
/// generation. Consume the frame even with generation off.
pub(crate) fn for_streamline(enabled: bool, reflex_frame: u64) -> Option<ForStreamline> {
    let frame = streamline_frame(enabled, reflex_frame);
    if frame.is_none() && !identity_camera_axes() {
        // No frame given: the next real-axis frame has no earlier camera.
        *held(&SL_EARLIER) = None;
    }
    frame
}

fn streamline_frame(enabled: bool, reflex_frame: u64) -> Option<ForStreamline> {
    let inputs = {
        let mut submitted = held(&SUBMITTED);
        if reflex_frame != 0 {
            // Queue callbacks can interleave across D3D12 queues, so retire
            // by frame identity rather than assuming submission order.
            // Unknown and already-presented inputs cannot be paired safely.
            submitted.retain(|queued| queued.reflex_frame >= reflex_frame);
            let index = submitted
                .iter()
                .position(|queued| queued.reflex_frame == reflex_frame)?;
            submitted.remove(index)?
        } else {
            submitted.pop_front()?
        }
    };
    if !enabled {
        return None;
    }
    for (size, (width, height, _)) in [inputs.render, inputs.vectors_size]
        .into_iter()
        .zip(inputs.copies.made_for)
    {
        if size.contains(&0) || u64::from(size[0]) > width || size[1] > height {
            return None;
        }
    }
    if !inputs
        .jitter
        .iter()
        .chain(&inputs.vectors_scale)
        .all(|v| v.is_finite())
    {
        return None;
    }
    let Some(projection) = StreamlineProjection::new(
        inputs.planes,
        inputs.fov,
        inputs.render,
        inputs.depth_inverted,
    ) else {
        NO_CAMERA.fetch_add(1, Relaxed);
        return None;
    };
    let (camera, anew) = if identity_camera_axes() {
        (None, false)
    } else {
        let view = inputs
            .camera
            .as_ref()
            .and_then(|camera| View::of(camera, &inputs));
        streamline_camera(held(&SL_EARLIER).replace(view), view)
    };
    TITLE_FRAMES.fetch_add(1, Relaxed);
    Some(ForStreamline {
        depth: inputs.copies.depth.clone(),
        vectors: inputs.copies.vectors.clone(),
        render: inputs.render,
        vectors_size: inputs.vectors_size,
        projection,
        camera,
        jitter: inputs.jitter,
        vectors_scale: inputs.vectors_scale,
        reset: inputs.reset || anew,
        depth_inverted: inputs.depth_inverted,
        vectors_jittered: inputs.vectors_jittered,
        pose: inputs.camera.as_ref().and_then(streamline_pose),
        keep: Box::new(inputs.copies.clone()),
    })
}

/// Unit look (matrix row 2) and world position (row 3) for shot-cut tests.
fn streamline_pose(camera: &Camera) -> Option<StreamlinePose> {
    let look = [
        camera.matrix[2][0],
        camera.matrix[2][1],
        camera.matrix[2][2],
    ];
    let len = (look[0] * look[0] + look[1] * look[1] + look[2] * look[2]).sqrt();
    if !len.is_finite() || len < 1e-6 || !camera.fov_degrees.is_finite() {
        return None;
    }
    let pos = [
        camera.matrix[3][0],
        camera.matrix[3][1],
        camera.matrix[3][2],
    ];
    if !pos.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some(StreamlinePose {
        look: [look[0] / len, look[1] / len, look[2] / len],
        pos,
        fov_degrees: camera.fov_degrees,
    })
}

impl ForStreamline {
    /// Whether this frame's constants carry the title's camera. Explicit
    /// identity axes (including `LARP_SLFG_NO_CAMERA=1`) are `false`.
    pub(crate) fn has_camera(&self) -> bool {
        self.camera.is_some()
    }

    /// Real axes and clip-to-clip transforms let Streamline account for camera
    /// motion. Identity mode remains an explicit opt-out for systems where its
    /// lower fast-pan cost matters more than camera reprojection.
    pub(crate) fn constants(&self, reset_history: bool) -> crate::slfg::abi::Constants {
        use crate::slfg::abi;
        let camera = StreamlineCameraConstants::of(self.camera.as_ref(), &self.projection);
        let [right, up, forward, at] = camera.axes;
        abi::Constants {
            base: abi::BaseStructure::new(abi::CONSTANTS, 2),
            camera_view_to_clip: camera.to_clip,
            clip_to_camera_view: camera.from_clip,
            clip_to_lens_clip: IDENTITY_CLIP,
            clip_to_prev_clip: camera.clip_to_prev_clip,
            prev_clip_to_clip: camera.prev_clip_to_clip,
            jitter_offset: self.jitter,
            mvec_scale: normalized_motion_scale(self.vectors_scale, self.vectors_size),
            camera_pinhole_offset: [0.0, 0.0],
            camera_pos: at,
            camera_up: up,
            camera_right: right,
            camera_fwd: forward,
            camera_near: camera.near,
            camera_far: camera.far,
            camera_fov: camera.fov,
            camera_aspect_ratio: camera.aspect,
            // Match NGX: zero motion is valid for static lit ground; 0.0 as
            // "invalid" shimmered shadows when CameraMotionIncluded paths
            // still consulted the sentinel under load.
            motion_vectors_invalid_value: f32::MAX,
            depth_inverted: abi::boolean(self.depth_inverted),
            camera_motion_included: abi::TRUE,
            motion_vectors_3d: abi::FALSE,
            reset: abi::boolean(self.reset || reset_history),
            orthographic_projection: abi::FALSE,
            motion_vectors_dilated: abi::FALSE,
            motion_vectors_jittered: abi::boolean(self.vectors_jittered),
            min_relative_linear_depth_object_separation: 40.0,
        }
    }
}

#[cfg(test)]
mod camera_axis_tests {
    use super::{
        Camera, StreamlineCamera, StreamlineCameraConstants, StreamlineProjection, View,
        identity_camera_axes_from,
    };

    #[test]
    fn title_camera_is_default_and_identity_is_an_explicit_opt_out() {
        assert!(!identity_camera_axes_from(None, None));
        assert!(identity_camera_axes_from(None, Some("identity")));
        assert!(identity_camera_axes_from(None, Some("UNIT")));
        assert!(identity_camera_axes_from(None, Some("0")));
        assert!(!identity_camera_axes_from(None, Some("real")));
        assert!(!identity_camera_axes_from(None, Some("title")));
        assert!(!identity_camera_axes_from(None, Some("1")));
        // Community `LARP_SLFG_NO_CAMERA` overrides the local word.
        assert!(identity_camera_axes_from(Some("1"), Some("real")));
        assert!(identity_camera_axes_from(Some("on"), None));
        assert!(!identity_camera_axes_from(Some("0"), None));
        assert!(!identity_camera_axes_from(Some("off"), Some("identity")));
    }

    fn title_view(at: [f32; 3]) -> View {
        let camera = Camera {
            matrix: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [at[0], at[1], at[2], 1.0],
            ],
            near: 0.2,
            far: 900.0,
            fov_degrees: 60.0,
            aspect: 16.0 / 9.0,
        };
        View::of_parts(&camera, [900.0, 0.2], 60.0_f32.to_radians(), true).expect("camera")
    }

    #[test]
    fn a_missing_camera_stays_on_the_identity_axes() {
        let projection =
            StreamlineProjection::new([900.0, 0.2], 60.0_f32.to_radians(), [1280, 720], true)
                .unwrap();
        let constants = StreamlineCameraConstants::of(None, &projection);
        assert_eq!(constants.clip_to_prev_clip[0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(constants.axes[0], [1.0, 0.0, 0.0]);
        assert_eq!(constants.axes[3], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_title_camera_is_the_one_streamline_is_given() {
        let projection =
            StreamlineProjection::new([900.0, 0.2], 60.0_f32.to_radians(), [1280, 720], true)
                .unwrap();
        let view = title_view([3.0, 4.0, 5.0]);
        let constants = StreamlineCameraConstants::of(
            Some(&StreamlineCamera {
                view,
                earlier: None,
            }),
            &projection,
        );
        assert_eq!(constants.axes[3], [3.0, 4.0, 5.0]);
        assert_ne!(constants.axes[3], [0.0, 0.0, 0.0]);
    }
}

#[cfg(test)]
mod motion_scale_tests {
    use super::{normalized_motion_scale, pixel_motion_scale};

    #[test]
    fn pixel_scale_keeps_fidelityfx_units_and_zeros_mean_one() {
        assert_eq!(pixel_motion_scale([960.0, -544.0]), [960.0, -544.0]);
        assert_eq!(pixel_motion_scale([0.0, 0.0]), [1.0, 1.0]);
    }

    #[test]
    fn streamline_scale_normalizes_over_vector_extent() {
        assert_eq!(
            normalized_motion_scale([960.0, -544.0], [1920, 1088]),
            [0.5, -0.5]
        );
        assert_eq!(
            normalized_motion_scale([0.0, 0.0], [1920, 1080]),
            [1.0 / 1920.0, 1.0 / 1080.0]
        );
    }
}

#[cfg(test)]
mod camera_cut_tests {
    use super::{Duration, View, camera_cut, forward_turned};

    fn view_looking(forward_z: f64, forward_x: f64) -> View {
        let len = (forward_z * forward_z + forward_x * forward_x).sqrt();
        let (z, x) = (forward_z / len, forward_x / len);
        // Title camera looks down −Z of its third row; axes() flips the sign.
        let to_world = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-x, 0.0, -z, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        View {
            to_world,
            from_world: to_world,
            to_clip: to_world,
            from_clip: to_world,
            near: 0.1,
            far: 1000.0,
            fov: 1.0,
            aspect: 1.0,
        }
    }

    #[test]
    fn fast_pan_keeps_history_reverse_look_resets_at_60fps() {
        let a = view_looking(1.0, 0.0);
        let pan = view_looking(1.0, 0.84); // ~40° — ordinary fast turn, keep history
        let flip = view_looking(-1.0, 0.1); // ~180° — discontinuous
        let step = Duration::from_micros(16_667);
        assert!(!camera_cut(&a, &pan, step));
        assert!(camera_cut(&a, &flip, step));
    }

    #[test]
    fn mid_tier_frame_time_raises_cut_threshold() {
        let a = view_looking(1.0, 0.0);
        // ~95°: cuts at 60 FPS (90° floor); kept when slow frames raise the floor.
        let almost_flip = view_looking(-0.1, 1.0);
        assert!(camera_cut(&a, &almost_flip, Duration::from_micros(16_667)));
        assert!(!camera_cut(&a, &almost_flip, Duration::from_millis(50)));
    }

    #[test]
    fn forward_turned_matches_view_camera_cut() {
        let a = view_looking(1.0, 0.0);
        let flip = view_looking(-1.0, 0.1);
        let step = Duration::from_micros(16_667);
        assert_eq!(
            camera_cut(&a, &flip, step),
            forward_turned(a.axes()[2], flip.axes()[2], step)
        );
    }
}

#[cfg(test)]
mod pacing_tests {
    use super::{Duration, clamp_step, fit_generated};

    #[test]
    fn clamp_step_bounds_low_fps_and_spikes() {
        assert_eq!(
            clamp_step(Duration::from_millis(1)),
            Duration::from_millis(4)
        );
        assert_eq!(
            clamp_step(Duration::from_micros(33_333)),
            Duration::from_micros(33_333)
        );
        assert_eq!(
            clamp_step(Duration::from_micros(66_667)),
            Duration::from_micros(66_667)
        );
        assert_eq!(
            clamp_step(Duration::from_millis(120)),
            Duration::from_millis(120)
        );
        assert_eq!(
            clamp_step(Duration::from_millis(250)),
            Duration::from_millis(160)
        );
    }

    #[test]
    fn fit_generated_keeps_asked_until_samples_then_tracks_delivery() {
        assert_eq!(fit_generated(5, -1.0), 5);
        assert_eq!(fit_generated(5, 5.0), 5);
        assert_eq!(fit_generated(5, 2.0), 3);
        assert_eq!(fit_generated(5, 2.5), 4);
        assert_eq!(fit_generated(5, 0.0), 1);
        assert_eq!(fit_generated(1, 0.0), 1);
    }
}

#[cfg(test)]
mod card_time_tests {
    use super::{CARD_KEPT, CARD_SHOWN, Generator, ran_in_order};

    /// The card's time is summed by a mark's name: two kinds of work under
    /// one name are one row, and a name changed changes the rows a report
    /// is read by.
    #[test]
    fn each_generator_and_each_list_of_ours_has_a_card_name_of_its_own() {
        let mut names: Vec<&str> = Generator::ALL.iter().map(|g| g.card_name()).collect();
        names.extend([CARD_KEPT, CARD_SHOWN]);
        let wanted = [
            "layer: DLSS frame generation",
            "layer: FSR frame generation",
            "layer: MVFG frame generation",
            "layer: DittoSR frame generation",
            "layer: ANR frame generation",
            "layer: frame generation's copies of the title's picture",
            "layer: frame generation's pictures into the window",
        ];
        assert_eq!(names, wanted);
    }

    /// The profiler's row takes zones in the order the card ran them.
    #[test]
    fn lists_that_have_run_land_in_the_order_they_ran() {
        // By place: run fifth, never run, run third, still to run, run fourth.
        let sent = [5, 0, 3, 7, 4];
        assert_eq!(ran_in_order(sent.into_iter(), 6), [2, 4, 0]);
        assert_eq!(ran_in_order(sent.into_iter(), 7), [2, 4, 0, 3]);
        assert_eq!(ran_in_order(sent.into_iter(), 2), [0usize; 0]);
    }
}
