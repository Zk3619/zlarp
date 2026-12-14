//! NVIDIA DLSS or AMD FSR in place of the title's FidelityFX upscaler
//! (on by default; `LARP_UPSCALER=off` leaves the title as it is).
//!
//! The title calls FidelityFX through four imports of
//! `amd_fidelityfx_loader_xbox.dll`; `apps/larp` puts [`create_context`],
//! [`destroy_context`], [`query`] and [`dispatch`] in their slots, so the
//! console's FidelityFX code never runs. The descriptions are FidelityFX's
//! public API (`ffx_api.h`, `ffx_upscale.h`): a context is an object of
//! ours, made for DLSS or for FSR ([`crate::fsr`]) as the upscaler taken
//! when the title makes it. On a DLSS context the jitter queries are
//! answered as FSR answers them, and a dispatch is a DLSS evaluation
//! recorded into the title's host list where the dispatch stands; on an
//! FSR context both are AMD's runtime's. The title picks the FidelityFX path
//! only on a Series S; `apps/larp` detours its pick, after [`prepare`]
//! or [`crate::fsr::prepare`] said one of the two is ready.
//!
//! DittoSR ([`DITTO`]) is a third answer, on the FSR path with its own
//! FidelityFX runtime ([`crate::ffx::Library::Ditto`]).
//!
//! Which upscaler answers (the title's own, DLSS or FSR), and at what part
//! of the output size the title renders for DLSS or FSR, is asked for at any
//! time ([`ask_upscaler`], [`ask_scale`]: the layer's settings) and taken up
//! where the title takes up its own
//! settings: at its start and at its frame reset, which makes the
//! render-size targets, the upscaler and its context again from sizes it
//! asks for anew: every reset
//! destroys the title's FidelityFX context and makes it again (its callback
//! 18, "FidelityFX upscaler (FSR)"), so a change between DLSS and FSR is
//! a context of the other kind. The reset's
//! callback that sets those sizes is detoured ([`resetting`]) and what is
//! asked is taken there, so every size the reset reads is the new one and
//! none read before it is; outside a reset the title is answered as it was
//! at the last. A change asks the title for the reset by the request its
//! own settings raise, on the title's render thread as it begins a frame
//! ([`render_frame_begins`]). The thread matters: the render thread tests
//! the request twice at a frame's end, before and after it lets the update
//! thread go on. A reset found at the first test runs while the update
//! thread waits; one found only at the second runs while the update thread
//! builds the next frame, which is then recorded with pointers the reset
//! freed (the cascade shadows' shader instance, for one). Raised on the
//! render thread at its frame's begin, the request is there at the first test.
//!
//! NGX is called by function pointer from the driver's core library
//! (`_nvngx.dll`), not linked: nothing of NVIDIA's is part of this program.
//! Its parameter maps are a C++ interface, called through its table of
//! virtual functions, whose layout is checked at start ([`Layout`]).

use std::ffi::c_void;
use std::sync::atomic::{
    AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering, Ordering::Relaxed,
};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::core::Interface;

use crate::object::This;

/// The title's upscaler is answered by DLSS or FSR where the host has one
/// (checked when the title loads; with neither, the title keeps its own).
/// `LARP_UPSCALER=off` (or `0`, its number) leaves the title's own, unhooked.
pub fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| wanted_for(std::env::var("LARP_UPSCALER").ok().as_deref()))
}

/// [`wanted`] for the variable's value: every value but `off` or `0`, the
/// settings' off by its text or its number (`larp_hle::settings`).
fn wanted_for(value: Option<&str>) -> bool {
    value.is_none_or(|v| {
        let v = v.trim();
        !(v.eq_ignore_ascii_case("off") || v == "0")
    })
}

#[cfg(test)]
mod wanted_tests {
    use super::wanted_for;

    #[test]
    fn upscaler_off_by_text_or_number_is_unhooked() {
        assert!(wanted_for(None));
        for off in ["off", " OFF ", "0", " 0 "] {
            assert!(!wanted_for(Some(off)), "{off:?}");
        }
        for on in ["dlss", "fsr", "dittosr", "dlss-rr", "1", "2", "3", "4", ""] {
            assert!(wanted_for(Some(on)), "{on:?}");
        }
    }
}

/// The upscalers: the title's own (TAA2), DLSS, FSR, DittoSR, and DLSS Ray
/// Reconstruction (never the default: only when asked for with
/// [`ask_ray_reconstruction`], and only while DLSS is the upscaler).
pub const OWN: u32 = 0;
pub const DLSS: u32 = 1;
pub const FSR: u32 = 2;
pub const DITTO: u32 = 3;
pub const DLSS_RR: u32 = 4;
/// Asked for: the default ([`ask_upscaler`]).
const DEFAULT: u32 = u32::MAX;

/// What is asked for: the upscaler, and the render size as a part of the
/// output size (an `f32`'s bits).
static ASKED_UPSCALER: AtomicU32 = AtomicU32::new(DEFAULT);
static ASKED_SCALE: AtomicU32 = AtomicU32::new(0x3F00_0000);
/// Ray Reconstruction asked for ([`ask_ray_reconstruction`]): DLSS's
/// denoiser, not an upscaler of its own, so it answers only while DLSS does.
static ASKED_RR: AtomicBool = AtomicBool::new(false);

/// What the title is answered with: the scale's bits, the upscaler above
/// them ([`UPSCALER_SHIFT`]); nothing until the title first asks.
static TAKEN: AtomicU64 = AtomicU64::new(NOT_TAKEN);
const NOT_TAKEN: u64 = u64::MAX;
const UPSCALER_SHIFT: u32 = 32;

/// Why DLSS, FSR, DittoSR and DLSS Ray Reconstruction, by their number less
/// one, cannot answer in this run.
static MISSING: [OnceLock<String>; 4] = [const { OnceLock::new() }; 4];

/// The title's request for its frame reset (`g_frame_reset_request`, a
/// byte), as an address; 0 where the reset is not hooked, and what is asked
/// later than the start is then for the next start.
static RESET_REQUEST: AtomicUsize = AtomicUsize::new(0);

/// The title's render thread tells its frames' begins
/// ([`render_frame_begins`]); without them the request is not raised.
static RENDER_THREAD: AtomicBool = AtomicBool::new(false);

/// Why neither DLSS nor FSR answers in this run, where neither can.
static NOT_USED: OnceLock<String> = OnceLock::new();

/// Both sides of the title's render size are multiples of this: it makes
/// targets of a half, a quarter and a sixteenth of the size rounding down
/// and counts the 16-pixel tiles they hold rounding up.
const GRID: i32 = 16;

/// Whether `upscaler` can answer in this run.
fn ready(upscaler: u32) -> bool {
    match upscaler {
        DLSS => NGX.get().is_some(),
        FSR => crate::fsr::ready(crate::ffx::Library::Amd),
        DITTO => crate::fsr::ready(crate::ffx::Library::Ditto),
        DLSS_RR => NGX.get().is_some_and(|ngx| ngx.rr),
        _ => true,
    }
}

fn name(upscaler: u32) -> &'static str {
    match upscaler {
        DLSS => "DLSS",
        FSR => "FSR",
        DITTO => "DittoSR",
        DLSS_RR => "DLSS Ray Reconstruction",
        _ => "the title's own",
    }
}

/// The upscaler of what is asked or taken.
fn upscaler_of(taken: u64) -> u32 {
    (taken >> UPSCALER_SHIFT) as u32
}

/// The upscaler that answers for `base` asked and `rr` (Ray Reconstruction
/// asked): the default is DLSS where it is ready, else FSR where it is, else
/// the title's own; one asked that is not ready leaves the title's own
/// ([`status`] says why). Ray Reconstruction answers only while DLSS does:
/// with any other upscaler the ask is kept but ignored, and with DLSS ready
/// but RR not, DLSS Super Resolution answers in its place.
fn effective_asked(base: u32, rr: bool) -> u32 {
    if rr && matches!(base, DLSS | DEFAULT) {
        if ready(DLSS) {
            return if ready(DLSS_RR) { DLSS_RR } else { DLSS };
        }
        // Neither DLSS nor RR: FSR where it is (the old `dlss-rr` fallback),
        // else the title's own.
        return [DLSS, FSR].into_iter().find(|&u| ready(u)).unwrap_or(OWN);
    }
    match base {
        DEFAULT => [DLSS, FSR].into_iter().find(|&u| ready(u)).unwrap_or(OWN),
        u if ready(u) => u,
        _ => OWN,
    }
}

/// The upscaler asked for, as it can answer (see [`effective_asked`]).
fn asked_upscaler() -> u32 {
    effective_asked(ASKED_UPSCALER.load(Relaxed), ASKED_RR.load(Relaxed))
}

fn asked_for() -> u64 {
    u64::from(ASKED_SCALE.load(Relaxed)) | u64::from(asked_upscaler()) << UPSCALER_SHIFT
}

/// A context records whether it was created for RR, while the user may leave
/// RR before the title reaches its next frame reset. Honor that request on
/// each dispatch; the context itself is rebuilt at the reset.
fn rr_selected(context_rr: bool, asked: u32) -> bool {
    context_rr && asked == DLSS_RR
}

/// Asks for an upscaler: [`OWN`], [`DLSS`], [`FSR`] or [`DITTO`]; `None` (or
/// any other number) for the default. Ray Reconstruction is asked for on its
/// own ([`ask_ray_reconstruction`]); [`DLSS_RR`] here is the old combined
/// ask (`dlss-rr`): DLSS with Ray Reconstruction on. From any thread, taken
/// at the title's frame reset (module comment).
pub fn ask_upscaler(which: Option<u32>) {
    let (base, rr) = match which {
        Some(DLSS_RR) => (DLSS, true),
        Some(w) if matches!(w, OWN | DLSS | FSR | DITTO) => (w, ASKED_RR.load(Relaxed)),
        _ => (DEFAULT, ASKED_RR.load(Relaxed)),
    };
    apply_ask(base, rr);
}

/// Asks for DLSS Ray Reconstruction on or off. RR is DLSS's denoiser, not an
/// upscaler of its own: it answers only while DLSS is the upscaler
/// ([`ask_upscaler`]). An ask made under FSR, DittoSR or the title's own
/// upscaler is kept for when DLSS is asked again, and ignored until then.
/// From any thread, taken at the title's frame reset.
pub fn ask_ray_reconstruction(on: bool) {
    apply_ask(ASKED_UPSCALER.load(Relaxed), on);
}

/// Whether Ray Reconstruction is asked for (it answers only under DLSS).
pub fn ray_reconstruction() -> bool {
    ASKED_RR.load(Relaxed)
}

fn apply_ask(base: u32, rr: bool) {
    let was = effective_asked(ASKED_UPSCALER.load(Relaxed), ASKED_RR.load(Relaxed));
    let prev_base = ASKED_UPSCALER.swap(base, Relaxed);
    let prev_rr = ASKED_RR.swap(rr, Relaxed);
    if prev_base == base && prev_rr == rr {
        return;
    }
    let now = effective_asked(base, rr);
    // Leaving RR: stop G-buffer watch and drop decode textures immediately so
    // a delayed title reset cannot keep the RR CPU/GPU tax for many frames.
    if was == DLSS_RR && now != DLSS_RR {
        leave_ray_reconstruction();
    }
    if was != now {
        // Upscaler / scale change allocates a new resource set. Always empty kept
        // mips — FG light reset left ~12GB resident, then DLSS create OOM'd
        // (0x8007000E → STATUS_STACK_BUFFER_OVERRUN abort) when enabling DLSS amid FG.
        request_frame_reset();
    }
}

/// `upscaler` ([`DLSS`] or [`FSR`]) cannot answer in this run: why, for
/// [`status`].
pub fn missing(upscaler: u32, why: &str) {
    if let Some(slot) = upscaler
        .checked_sub(1)
        .and_then(|i| MISSING.get(i as usize))
    {
        let _ = slot.set(why.to_owned());
    }
}

/// Why `upscaler` cannot answer in this run, where [`missing`] was told.
pub(crate) fn why_missing(upscaler: u32) -> Option<&'static str> {
    MISSING
        .get(upscaler.checked_sub(1)? as usize)?
        .get()
        .map(String::as_str)
}

/// Asks for a render size of `scale` of the output size (to the title's
/// grid: [`render_size`]); from any thread, taken at the title's frame
/// reset.
pub fn ask_scale(scale: f64) {
    ASKED_SCALE.store((scale as f32).to_bits(), Relaxed);
}

/// Opt-in (`LARP_FG_OWN_DLSS=1`): while Streamline FG runs, temporarily
/// replace OWN with DLSS Quality. Default off — FG follows the user's
/// upscaler/scale ask (no forced downgrade).
static FG_OWN_PROMOTED: AtomicBool = AtomicBool::new(false);
static FG_OWN_SAVED_UPSCALER: AtomicU32 = AtomicU32::new(OWN);
static FG_OWN_SAVED_SCALE: AtomicU32 = AtomicU32::new(0x3F00_0000);
/// When opt-in promote remakes scale, defer the FG proxy remake until
/// [`resetting`] finishes — both in one present blew commit/pagefile
/// (os error 1455).
static FG_REBUILD_AFTER_PROMOTE: AtomicBool = AtomicBool::new(false);

/// Light frame resets remake FFX/passthrough (or absorb an upscaler ask) but
/// must **not** flush the kept-mip cache: emptying hundreds of MB forces a
/// DirectStorage/disk refill storm while DLSS-G / swap-chain work also
/// allocates — commit and disk hit 100% and the title freezes (play.log:
/// FG Off + "VRAM pressure" empty → stall 20s). Used for FG Off↔On.
/// Opt-in OWN→DLSS promote empties mips itself and takes a full reset.
/// Menu upscaler changes take a full reset ([`ask_upscaler`]).
static FG_LIGHT_RESET: AtomicBool = AtomicBool::new(false);

fn fg_own_promote_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    // Default off: keep the user's upscaler/scale while FG is on.
    // OWN@4K + FG Present-blocks (~half native); pick DLSS/FSR in settings
    // if you want a lower FG footprint. `LARP_FG_OWN_DLSS=1` restores the
    // old temporary OWN→DLSS Quality promote.
    *ON.get_or_init(|| match std::env::var("LARP_FG_OWN_DLSS") {
        Ok(v) => matches!(v.trim(), "1" | "true" | "on" | "yes"),
        Err(_) => false,
    })
}

/// Opt-in (`LARP_FG_OWN_DLSS=1`): Streamline FG on + title OWN → DLSS Quality
/// until FG turns off. Default does nothing so FG keeps the user's upscaler.
///
/// Safe to call repeatedly: early asks often land before NGX is `ready`.
///
/// Returns whether this call newly promoted (callers defer FG swap-chain
/// rebuild until [`resetting`] finishes the scale remake).
pub(crate) fn promote_for_streamline_fg() -> bool {
    if !fg_own_promote_enabled() {
        return false;
    }
    if FG_OWN_PROMOTED.load(Relaxed) {
        return false;
    }
    if !ready(DLSS) {
        return false;
    }
    if upscaler() != OWN {
        return false;
    }
    if FG_OWN_PROMOTED.swap(true, Relaxed) {
        return false;
    }
    FG_OWN_SAVED_UPSCALER.store(ASKED_UPSCALER.load(Relaxed), Relaxed);
    FG_OWN_SAVED_SCALE.store(ASKED_SCALE.load(Relaxed), Relaxed);
    ASKED_UPSCALER.store(DLSS, Relaxed);
    // Menu "quality" ≈ 0.667 of output; FG then runs on ~1440p colour at 4K.
    ASKED_SCALE.store((0.667_f32).to_bits(), Relaxed);
    // Scale 1.0→0.667 remakes the title's RT set. Free kept mips *before* that
    // remake so DLSS+new RTs are not layered on ~9GB of cache (commit/pagefile
    // blow-up, os error 1455). Full reset (not light): settle + empty already
    // done; FG proxy rebuild is deferred via [`FG_REBUILD_AFTER_PROMOTE`].
    let before_mb = card_used_mb();
    let freed = crate::mips::empty_kept_for_frame_reset();
    tracing::info!(
        before_mb,
        freed_mips_mb = freed >> 20,
        "upscaler: emptied held mips before OWN→DLSS promote for FG"
    );
    request_frame_reset();
    tracing::info!(
        "upscaler: LARP_FG_OWN_DLSS — temporarily using DLSS Quality while Streamline FG is on"
    );
    // #region agent log
    crate::agent_dbg::log(
        "A,D",
        "dlss.rs:promote_for_streamline_fg",
        "OWN promoted to DLSS Quality for FG (opt-in)",
        "{\"from\":\"OWN\",\"to\":\"DLSS\",\"scale\":0.667}",
    );
    // #endregion
    true
}

/// Mark that Streamline FG's proxy remake should wait until after a promote
/// scale remake ([`resetting`]).
pub(crate) fn defer_fg_swapchain_rebuild_after_promote() {
    FG_REBUILD_AFTER_PROMOTE.store(true, Ordering::Release);
}

/// Restores the upscaler ask saved by opt-in [`promote_for_streamline_fg`].
pub(crate) fn restore_after_streamline_fg() {
    // Off before promote's reset finished: drop the deferred On rebuild.
    FG_REBUILD_AFTER_PROMOTE.store(false, Ordering::Release);
    if !FG_OWN_PROMOTED.swap(false, Relaxed) {
        return;
    }
    ASKED_UPSCALER.store(FG_OWN_SAVED_UPSCALER.load(Relaxed), Relaxed);
    ASKED_SCALE.store(FG_OWN_SAVED_SCALE.load(Relaxed), Relaxed);
    request_fg_light_frame_reset();
    tracing::info!("upscaler: Streamline FG off — restored previous upscaler ask");
    // #region agent log
    crate::agent_dbg::log(
        "A,D",
        "dlss.rs:restore_after_streamline_fg",
        "restored upscaler after FG Off",
        &format!(
            "{{\"upscaler\":{},\"scale_bits\":{}}}",
            FG_OWN_SAVED_UPSCALER.load(Relaxed),
            FG_OWN_SAVED_SCALE.load(Relaxed)
        ),
    );
    // #endregion
}

/// The title's frame reset is hooked ([`resetting`] is called from it) and
/// its request is the byte at `request`.
pub fn reset_hooked(request: usize) {
    RESET_REQUEST.store(request, Relaxed);
}

/// The begin of the render thread's frames is hooked
/// ([`render_frame_begins`] is called from it).
pub fn render_thread_hooked() {
    RENDER_THREAD.store(true, Relaxed);
}

/// Neither DLSS nor FSR can answer in this run: why, for [`status`].
pub fn not_used(why: &str) {
    let _ = NOT_USED.set(why.to_owned());
}

/// What is asked for is taken while the title runs.
pub fn live() -> bool {
    NOT_USED.get().is_none() && RESET_REQUEST.load(Relaxed) != 0 && RENDER_THREAD.load(Relaxed)
}

/// Menu-facing reasons are translated when drawn, not when a backend is probed.
/// Full driver/runtime diagnostics remain in the log.
pub(crate) fn unavailable_reason(why: &str) -> String {
    if why.starts_with("missing ") {
        return larp_core::i18n::format("status.reason.streamline_missing", &[&why]);
    }
    let key = match why {
        "no hooks for this build (the upscaler's pick)"
        | "a hook of the title's upscaler was not placed" => "status.reason.upscaler_hook",
        "neither DLSS, FSR nor DittoSR is there" => "status.reason.upscalers_missing",
        "the layer does not answer the title's upscaler, and the frame's depth and motion vectors come from its dispatch" => {
            "status.reason.fg_inputs"
        }
        // Kept for older logs; menu now prefers status.fg_needs_inputs.
        "no hook for this build (the title's viewport records): no camera" => {
            "status.reason.camera_hook"
        }
        "NGX is not ready (DLSS's line says why)" => "status.reason.ngx_not_ready",
        "no nvapi64.dll: the card's driver is not NVIDIA's"
        | "AMD's FidelityFX runtime offers no frame generation on this card"
        | "DLSS Frame Generation or Reflex is not supported on this adapter (see above)" => {
            "status.reason.unsupported_gpu"
        }
        _ if why.starts_with("given up for the rest of the run: ") => {
            "status.reason.disabled_for_run"
        }
        _ if why.contains("signature") || why.contains("Authenticode") => {
            "status.reason.streamline_signature"
        }
        _ if why.contains("Streamline")
            || why.contains("slInit")
            || why.contains("sl.interposer")
            || why.contains("slDLSS") =>
        {
            "status.reason.streamline_init"
        }
        _ => "status.reason.initialization_failed",
    };
    if key == "status.reason.streamline_init" {
        return larp_core::i18n::format(key, &[&why]);
    }
    larp_core::i18n::text(key).to_owned()
}

/// For the settings menu: how the upscaler stands against what was asked
/// for: which answers (and FSR's version), why one asked is not there, or
/// when what is asked is taken; empty with nothing to say.
pub fn status() -> String {
    if let Some(why) = NOT_USED.get() {
        return larp_core::i18n::format("status.not_there", &[&unavailable_reason(why)]);
    }
    let mut said = Vec::new();
    let base = ASKED_UPSCALER.load(Relaxed);
    let rr = ASKED_RR.load(Relaxed);
    // What was asked and cannot answer: the upscaler itself, or RR under DLSS.
    let missing_one = if matches!(base, DLSS | FSR | DITTO) && !ready(base) {
        Some(base)
    } else if rr && matches!(base, DLSS | DEFAULT) && ready(DLSS) && !ready(DLSS_RR) {
        Some(DLSS_RR)
    } else {
        None
    };
    if let Some(what) = missing_one {
        let fallback = if what == DLSS_RR {
            MISSING[0].get()
        } else {
            None
        };
        let why = MISSING[what as usize - 1]
            .get()
            .or(fallback)
            .map(|why| unavailable_reason(why))
            .unwrap_or_else(|| larp_core::i18n::text("status.not_readied").to_owned());
        said.push(larp_core::i18n::format(
            "status.upscaler_missing",
            &[&name(what), &why],
        ));
    }
    // RR is DLSS's denoiser: asked for under another upscaler it does nothing.
    if rr && !(matches!(base, DLSS | DEFAULT) && ready(DLSS)) {
        said.push(larp_core::i18n::text("status.rr_needs_dlss").to_owned());
    }
    match TAKEN.load(Relaxed) {
        taken if taken != NOT_TAKEN && taken != asked_for() => {
            let key = if live() {
                "status.waits_frame_reset"
            } else {
                "status.taken_next_start"
            };
            said.push(larp_core::i18n::text(key).to_owned());
        }
        taken => match upscaler_of(if taken == NOT_TAKEN {
            asked_for()
        } else {
            taken
        }) {
            DLSS => {
                said.push(larp_core::i18n::text("status.dlss_answers").to_owned());
                if let Some(preset) = active_preset_name() {
                    let streamline_live = crate::slsr::backend_streamline()
                        && crate::slsr::ready()
                        && !crate::slsr::evaluate_failing();
                    if streamline_live {
                        said.push(larp_core::i18n::format(
                            "status.dlss_preset_streamline",
                            &[&preset],
                        ));
                    } else {
                        said.push(larp_core::i18n::format(
                            "status.dlss_preset",
                            &[&preset, &"NGX"],
                        ));
                    }
                }
                if let Some(note) = crate::slsr::status_note() {
                    said.push(note);
                }
                let failed = FAILED.load(Relaxed);
                let skipped = SKIPPED.load(Relaxed);
                if failed != 0 || skipped != 0 {
                    said.push(larp_core::i18n::format(
                        "status.dlss_evaluate_issues",
                        &[&failed, &skipped],
                    ));
                }
            }
            DLSS_RR => {
                said.push(
                    match RR_FELL_BACK
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .as_deref()
                    {
                        Some(why) => {
                            format!("DLSS Super Resolution in place of Ray Reconstruction: {why}.")
                        }
                        None => "DLSS Ray Reconstruction answers.".to_owned(),
                    },
                );
                if let Some(preset) = active_rr_preset_name() {
                    said.push(larp_core::i18n::format(
                        "status.dlss_preset",
                        &[&preset, &"NGX RR"],
                    ));
                }
            }
            DITTO => said.push(match crate::fsr::version(crate::ffx::Library::Ditto) {
                Some(v) => larp_core::i18n::format("status.ditto_version_answers", &[&v]),
                None => larp_core::i18n::text("status.ditto_answers").to_owned(),
            }),
            FSR => said.push(match crate::fsr::version(crate::ffx::Library::Amd) {
                Some(v) => larp_core::i18n::format("status.fsr_version_answers", &[&v]),
                None => larp_core::i18n::text("status.fsr_answers").to_owned(),
            }),
            OWN if fg_passthrough() => {
                said.push(larp_core::i18n::text("status.fg_passthrough").to_owned());
            }
            _ => {}
        },
    }
    said.join(" ")
}

/// What the title is answered with: at its first question what is asked,
/// from then on what its last frame reset took ([`resetting`]).
fn taken() -> u64 {
    let asked = asked_for();
    match TAKEN.compare_exchange(NOT_TAKEN, asked, Relaxed, Relaxed) {
        Ok(_) => asked,
        Err(taken) => taken,
    }
}

/// The title's render thread begins a frame: while what is asked is not
/// what the title was answered with, its request for the frame reset is
/// raised, here and on this thread so that the frame's end finds it at its
/// first test (module comment), and at every frame until the reset has
/// taken it.
pub fn render_frame_begins() {
    let request = RESET_REQUEST.load(Relaxed);
    let taken = TAKEN.load(Relaxed);
    if request != 0 && taken != NOT_TAKEN && taken != asked_for() {
        // SAFETY: the title's global in its mapped image, a byte its own
        // code sets to 1 (`frame_reset_request`) and reads on its update
        // and render threads.
        unsafe { (request as *mut u8).write_volatile(1) };
    }
}

/// The upscaler that answers as the title was last told, or as asked
/// before it was told anything (for the settings menu): [`OWN`], [`DLSS`]
/// or [`FSR`].
pub(crate) fn upscaler() -> u32 {
    upscaler_of(match TAKEN.load(Relaxed) {
        NOT_TAKEN => asked_for(),
        taken => taken,
    })
}

/// DLSS or FSR answers as the title was last told, or as asked before it
/// was told anything (for the settings menu).
pub(crate) fn on() -> bool {
    upscaler() != OWN
}

/// The title's frame reset is about to set its output and render size, the
/// first thing it makes again: what is asked is taken from here on.
///
/// Before the title remakes render targets / upscaler contexts, free the
/// unused kept-mip cache and (unless `LARP_RESET_SETTLE=0`) drain in-flight
/// GPU work. Mid-session switches to a larger scale — especially DLSS
/// `native` at 4K — otherwise keep the old and new resource sets resident
/// together, push card use over the DXGI budget, and collapse to a few FPS
/// until restart.
///
/// FG Off↔On uses [`request_fg_light_frame_reset`]: skip emptying kept mips
/// so the toggle does not refill hundreds of MB from disk while DLSS-G allocates.
pub fn resetting() {
    let before_mb = card_used_mb();
    // Drain GPU readers before invalidating descriptor/slot ownership. FG's
    // old 4K allocations must also leave before the title allocates new RTs.
    crate::slfg::release_for_resolution_change();
    let settle_ms = reset_settle_ms();
    crate::slotfree::frame_reset();
    let light = FG_LIGHT_RESET.swap(false, Ordering::AcqRel);
    let freed_mips = if light {
        tracing::info!(
            before_mb,
            "upscaler: FG light frame reset — keeping held mips (skip disk refill storm)"
        );
        0
    } else {
        crate::mips::empty_kept_for_frame_reset()
    };
    crate::shadow::let_go_idle();
    let after_mb = card_used_mb();
    let asked = asked_for();
    let was = TAKEN.swap(asked, Relaxed);
    let scale = f32::from_bits(asked as u32);
    if was != asked {
        tracing::info!(
            upscaler = name(upscaler_of(asked)),
            scale,
            before_mb,
            after_mb,
            freed_mips_mb = freed_mips >> 20,
            settle_ms,
            fg_light = light,
            "upscaler: the settings' choice taken at the title's frame reset"
        );
        if scale >= 0.98 {
            tracing::info!(
                scale,
                "upscaler: native / DLAA keeps full output resolution; at 4K this needs much more card \
                 memory than Performance/Quality — if FPS collapses, restart after the change or pick a \
                 lower upscaler mode"
            );
        }
    } else if freed_mips != 0 || settle_ms > 0.0 {
        tracing::info!(
            before_mb,
            after_mb,
            freed_mips_mb = freed_mips >> 20,
            settle_ms,
            "upscaler: frame reset prepared card memory before rebuild"
        );
    }
    // Opt-in promote finished remaking RTs; now remake the Streamline proxy
    // so FG alloc does not stack on the scale transition.
    if FG_REBUILD_AFTER_PROMOTE.swap(false, Ordering::AcqRel) {
        tracing::info!(
            "swap chain: FG rebuild after opt-in OWN→DLSS promote reset (deferred to avoid commit spike)"
        );
        crate::host::request_fg_swapchain_rebuild();
    }
}

fn card_used_mb() -> u64 {
    crate::cardmem::figures().map_or(0, |f| f.used >> 20)
}

/// Drain late-submitted GPU work before the title's reset allocates again.
/// On by default; `LARP_RESET_SETTLE=0` / `off` / `false` / `no` skips it.
fn reset_settle_ms() -> f64 {
    if !reset_settle_enabled() {
        return 0.0;
    }
    let started = std::time::Instant::now();
    crate::host::settle_for_suspend();
    started.elapsed().as_secs_f64() * 1000.0
}

fn reset_settle_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| parse_reset_settle(std::env::var("LARP_RESET_SETTLE").ok().as_deref()))
}

fn parse_reset_settle(value: Option<&str>) -> bool {
    match value.map(str::trim) {
        None | Some("") => true,
        Some(v) if matches!(v, "0" | "off" | "false" | "no") => false,
        Some(v) if matches!(v, "1" | "on" | "true" | "yes") => true,
        Some(v) => {
            tracing::warn!(
                value = v,
                "LARP_RESET_SETTLE: unknown value; leaving settle on"
            );
            true
        }
    }
}

#[cfg(test)]
mod reset_settle_tests {
    use super::parse_reset_settle;

    #[test]
    fn reset_settle_defaults_on_and_honours_off_spellings() {
        assert!(parse_reset_settle(None));
        assert!(parse_reset_settle(Some("")));
        assert!(parse_reset_settle(Some("1")));
        assert!(parse_reset_settle(Some("on")));
        assert!(!parse_reset_settle(Some("0")));
        assert!(!parse_reset_settle(Some("off")));
        assert!(!parse_reset_settle(Some("false")));
        assert!(!parse_reset_settle(Some("no")));
        assert!(parse_reset_settle(Some("maybe")));
    }
}

/// Whether frame generation needs the FidelityFX dispatch for depth / MV
/// while the chosen upscaler is the title's own (1:1 passthrough, no SR).
pub(crate) fn fg_passthrough() -> bool {
    wanted() && NOT_USED.get().is_none() && upscaler() == OWN && crate::dlssfg::asked_count() != 0
}

/// DLSS, FSR, or FG passthrough answers in place of the title's own upscaler
/// (for the detour of its pick): the layer answers the title's FidelityFX path.
pub fn answers() -> bool {
    wanted() && NOT_USED.get().is_none() && (upscaler_of(taken()) != OWN || fg_passthrough())
}

/// Frame reset for an FG Off↔On edge (or FG's temporary upscaler promote):
/// same title reset as [`request_frame_reset`], but [`resetting`] keeps the
/// held-mip cache so toggle does not thrash disk while DLSS-G allocates.
pub(crate) fn request_fg_light_frame_reset() {
    FG_LIGHT_RESET.store(true, Ordering::Release);
    request_frame_reset();
}

/// Asks the title for a frame reset so FG passthrough can create or tear
/// down a FidelityFX context when generation is toggled with OWN selected.
pub(crate) fn request_frame_reset() {
    let request = RESET_REQUEST.load(Relaxed);
    if request != 0 {
        // SAFETY: the title's global in its mapped image, a byte its own
        // code sets to 1 (`frame_reset_request`).
        unsafe { (request as *mut u8).write_volatile(1) };
        return;
    }
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(
            "upscaler: frame reset requested (OWN↔FG passthrough or upscaler change) but the title's \
             reset hook is not installed; a FidelityFX context may stay stale until restart (said once)"
        );
    }
}

/// The preset letter NGX was initialised with, if DLSS is ready.
pub fn active_preset_name() -> Option<String> {
    NGX.get().map(|ngx| preset_name(ngx.preset))
}

/// Ray Reconstruction model hint from prepare (`LARP_DLSS_RR_PRESET`).
pub fn active_rr_preset_name() -> Option<String> {
    NGX.get().map(|ngx| {
        if ngx.rr_preset == 0 {
            "default".to_owned()
        } else {
            preset_name(ngx.rr_preset)
        }
    })
}

/// Preset index Streamline SR / status should use: NGX init value, else env parse.
/// Resolves `auto` with `quality` from [`perf_quality`] when provided.
pub(crate) fn active_preset_u32() -> u32 {
    NGX.get().map(|ngx| ngx.preset).unwrap_or_else(preset)
}

/// Like [`active_preset_u32`], but `auto` becomes the quality-mode recommendation.
pub(crate) fn active_preset_for_quality(quality: i32) -> u32 {
    let asked = active_preset_u32();
    if asked == PRESET_AUTO {
        auto_preset(quality)
    } else {
        asked
    }
}

/// The render size on the path DLSS or FSR answers for an output of `width` x
/// `height`: each side the scale taken of the output's, to the nearest
/// line of the title's grid ([`GRID`]) that is not past the output's.
/// FG passthrough (OWN + frame generation) keeps the full output size.
pub fn render_size(width: i32, height: i32) -> (i32, i32) {
    if fg_passthrough() {
        return full_grid_size(width, height);
    }
    let scale = f64::from(f32::from_bits(taken() as u32));
    let side = |output: i32| {
        let lines = (f64::from(output) * scale / f64::from(GRID) + 0.5).floor() as i32;
        lines.min(output / GRID).max(1) * GRID
    };
    (side(width), side(height))
}

/// Whether NGX should receive the drawn part of the grid-sized render target,
/// excluding up to one grid row/column of aspect-ratio padding. Disabled by
/// default because titles and driver paths may rely on the full allocation.
fn crop_padding() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("LARP_DLSS_CROP_PADDING")
            .is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true"))
    })
}

/// Remove grid rounding that extends the render size past the output aspect.
/// Only crop a whole-pixel size within one grid step of the allocation.
fn crop_grid_padding(render: [u32; 2], output: [u32; 2]) -> [u32; 2] {
    let [rw, rh] = render.map(u64::from);
    let [ow, oh] = output.map(u64::from);
    if rw == 0 || rh == 0 || ow == 0 || oh == 0 {
        return render;
    }
    let padding = |side: u64, exact: u64, of: u64| {
        let fits = exact.is_multiple_of(of)
            && exact / of > 0
            && side > exact / of
            && side - exact / of <= GRID as u64;
        fits.then(|| (exact / of) as u32)
    };
    if let Some(height) = padding(rh, rw * oh, ow) {
        return [render[0], height];
    }
    if let Some(width) = padding(rw, rh * ow, oh) {
        return [width, render[1]];
    }
    render
}

/// Output snapped to [`GRID`] without downscaling — used for OWN+FG passthrough.
fn full_grid_size(width: i32, height: i32) -> (i32, i32) {
    let side = |output: i32| (output / GRID).max(1) * GRID;
    (side(width).min(width), side(height).min(height))
}

// FidelityFX API constants (`ffx_api.h`, `ffx_upscale.h`).
const FFX_OK: u32 = 0;
const FFX_ERROR: u32 = 1;
const FFX_UNKNOWN_DESCTYPE: u32 = 2;
const FFX_PARAMETER: u32 = 6;
const CREATE_UPSCALE: u64 = 0x0001_0000;
const DISPATCH_UPSCALE: u64 = 0x0001_0001;
const QUERY_PHASE_COUNT: u64 = 0x0001_0004;
const QUERY_JITTER_OFFSET: u64 = 0x0001_0005;
const QUERY_GPU_MEMORY: u64 = 0x0001_0008;
/// `FFX_UPSCALE_ENABLE_*` create flags.
const FFX_HDR: u32 = 1 << 0;
const FFX_DISPLAY_RESOLUTION_MV: u32 = 1 << 1;
const FFX_MV_JITTERED: u32 = 1 << 2;
const FFX_DEPTH_INVERTED: u32 = 1 << 3;
const FFX_AUTO_EXPOSURE: u32 = 1 << 5;

// NGX constants (`nvsdk_ngx_defs.h`).
pub(crate) const NGX_VERSION_API: u32 = 0x15;
/// `NVSDK_NGX_Feature_FrameGeneration`: what DLSS-G and ANR's provider make.
pub(crate) const NGX_FEATURE_FRAME_GENERATION: i32 = 11;
const NGX_ENGINE_CUSTOM: i32 = 0;
const NGX_FEATURE_SUPER_SAMPLING: i32 = 1;
/// `NVSDK_NGX_Feature_RayReconstruction` (`nvsdk_ngx_defs_dlssd.h`).
const NGX_FEATURE_RAY_RECONSTRUCTION: i32 = 13;
const DLSS_IS_HDR: i32 = 1 << 0;
const DLSS_MV_LOW_RES: i32 = 1 << 1;
const DLSS_MV_JITTERED: i32 = 1 << 2;
const DLSS_DEPTH_INVERTED: i32 = 1 << 3;
const DLSS_AUTO_EXPOSURE: i32 = 1 << 6;
/// `NVSDK_NGX_DLSS_Hint_Render_Preset_M`: the preset requested by default.
const PRESET_M: u32 = 13;
/// First-generation transformer preset NVIDIA recommends away from Performance
/// and Ultra Performance (DLAA / Quality / Balanced / Ultra Quality).
const PRESET_K: u32 = 11;
/// DLSS 4.5 transformer preset for Ultra Performance.
const PRESET_L: u32 = 12;
/// Menu / env `auto`: resolve per quality mode in [`preset_for`].
const PRESET_AUTO: u32 = 255;

/// `NVSDK_NGX_SUCCEED`.
pub(crate) fn succeeded(result: u32) -> bool {
    result & 0xFFF0_0000 != 0xBAD0_0000
}

/// What NGX's header says of a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResultName {
    /// The header's name for it, without the `NVSDK_NGX_Result_` or
    /// `NVSDK_NGX_Result_FAIL_` before it.
    pub name: &'static str,
    /// The header's comment on it, in short.
    pub meaning: &'static str,
}

/// The name and meaning NGX's header gives a failure (`NVSDK_NGX_Result`).
/// None: a success, or a failure the header has no name for.
///
/// From `include/nvsdk_ngx_defs.h` of NVIDIA/DLSS (commit 9981c63), lines
/// 96 to 178; each arm names the line of its value.
pub(crate) fn result_name(result: u32) -> Option<ResultName> {
    let (name, meaning) = match result {
        // Line 102.
        0xBAD0_0000 => ("Fail", "a failure of no named kind"),
        // Line 106.
        0xBAD0_0001 => (
            "FeatureNotSupported",
            "not supported by this system, card or graphics API",
        ),
        // Line 113.
        0xBAD0_0002 => (
            "PlatformError",
            "an error in the graphics API, the operating system or a library NGX uses, such as NvAPI",
        ),
        // Line 118.
        0xBAD0_0003 => (
            "FeatureAlreadyExists",
            "a feature with the same parameters exists already",
        ),
        // Line 121.
        0xBAD0_0004 => ("FeatureNotFound", "no feature of this handle was found"),
        // Line 125.
        0xBAD0_0005 => (
            "InvalidParameter",
            "a parameter had the wrong value or type, or a required one was missing",
        ),
        // Line 130.
        0xBAD0_0006 => (
            "ScratchBufferTooSmall",
            "a scratch buffer was needed, and none or too small a one was given",
        ),
        // Line 134.
        0xBAD0_0007 => ("NotInitialized", "NGX was not initialised"),
        // Line 138.
        0xBAD0_0008 => (
            "UnsupportedInputFormat",
            "an input buffer has a format that is not supported",
        ),
        // Line 143.
        0xBAD0_0009 => (
            "RWFlagMissing",
            "an output buffer does not allow unordered access",
        ),
        // Line 146.
        0xBAD0_000A => ("MissingInput", "a required input was not given"),
        // Line 150.
        0xBAD0_000B => (
            "UnableToInitializeFeature",
            "the feature could not be initialised, likely because its library was not found",
        ),
        // Line 154.
        0xBAD0_000C => ("OutOfDate", "a newer driver or feature library is needed"),
        // Line 158.
        0xBAD0_000D => ("OutOfGPUMemory", "not enough GPU memory"),
        // Line 161.
        0xBAD0_000E => (
            "UnsupportedFormat",
            "a buffer has a format that is not supported",
        ),
        // Line 165.
        0xBAD0_000F => (
            "UnableToWriteToAppDataPath",
            "NGX has no permission to write to its data folder",
        ),
        // Line 169.
        0xBAD0_0010 => (
            "UnsupportedParameter",
            "a parameter or its value is not supported by this version",
        ),
        // Line 173.
        0xBAD0_0011 => (
            "Denied",
            "NVIDIA has restricted the feature for this application",
        ),
        // Line 177.
        0xBAD0_0012 => (
            "NotImplemented",
            "not implemented in this version of NGX, the driver or the feature library",
        ),
        _ => return None,
    };
    Some(ResultName { name, meaning })
}

/// A result code as a message shows it: the number, and where the header
/// names it ([`result_name`]) the name and meaning, as in
/// `0xbad00005 (InvalidParameter: a parameter had the wrong value ...)`.
pub(crate) fn result_text(result: u32) -> String {
    match result_name(result) {
        Some(ResultName { name, meaning }) => format!("{result:#x} ({name}: {meaning})"),
        None => format!("{result:#x}"),
    }
}

/// A feature's `FeatureInitResult` capability parameter as a message shows
/// it: a result code ([`result_text`]) NGX gives as a signed integer, or
/// that NGX gave none.
pub(crate) fn init_result_text(init_result: Option<i32>) -> String {
    init_result.map_or("not given".to_owned(), |result| result_text(result as u32))
}

#[cfg(test)]
mod result_tests {
    use super::{init_result_text, result_name, result_text, succeeded};

    /// Every failure of the header's `NVSDK_NGX_Result`, in its order.
    const NAMES: [(u32, &str); 19] = [
        (0xBAD0_0000, "Fail"),
        (0xBAD0_0001, "FeatureNotSupported"),
        (0xBAD0_0002, "PlatformError"),
        (0xBAD0_0003, "FeatureAlreadyExists"),
        (0xBAD0_0004, "FeatureNotFound"),
        (0xBAD0_0005, "InvalidParameter"),
        (0xBAD0_0006, "ScratchBufferTooSmall"),
        (0xBAD0_0007, "NotInitialized"),
        (0xBAD0_0008, "UnsupportedInputFormat"),
        (0xBAD0_0009, "RWFlagMissing"),
        (0xBAD0_000A, "MissingInput"),
        (0xBAD0_000B, "UnableToInitializeFeature"),
        (0xBAD0_000C, "OutOfDate"),
        (0xBAD0_000D, "OutOfGPUMemory"),
        (0xBAD0_000E, "UnsupportedFormat"),
        (0xBAD0_000F, "UnableToWriteToAppDataPath"),
        (0xBAD0_0010, "UnsupportedParameter"),
        (0xBAD0_0011, "Denied"),
        (0xBAD0_0012, "NotImplemented"),
    ];

    #[test]
    fn every_failure_of_the_header_has_its_name() {
        for (at, (result, name)) in NAMES.into_iter().enumerate() {
            assert_eq!(result, 0xBAD0_0000 + at as u32, "{name}");
            assert!(!succeeded(result), "{name}");
            assert_eq!(
                result_name(result).map(|named| named.name),
                Some(name),
                "{result:#x}"
            );
        }
    }

    #[test]
    fn every_name_has_a_meaning_of_its_own() {
        let meanings: std::collections::BTreeSet<&str> = NAMES
            .iter()
            .filter_map(|&(result, _)| result_name(result))
            .map(|named| named.meaning)
            .collect();
        assert_eq!(meanings.len(), NAMES.len(), "{meanings:?}");
        assert!(meanings.iter().all(|meaning| !meaning.is_empty()));
    }

    #[test]
    fn a_result_the_header_names_is_shown_with_its_name_and_meaning() {
        assert_eq!(
            result_text(0xBAD0_0005),
            "0xbad00005 (InvalidParameter: a parameter had the wrong value or type, or a required one was missing)"
        );
        assert_eq!(
            result_text(0xBAD0_0000),
            "0xbad00000 (Fail: a failure of no named kind)"
        );
        assert!(result_text(0xBAD0_0012).starts_with("0xbad00012 (NotImplemented: "));
    }

    #[test]
    fn a_result_the_header_does_not_name_is_shown_as_its_number() {
        // One past the header's last, a success and a number of another library's.
        for (result, shown) in [
            (0xBAD0_0013, "0xbad00013"),
            (1, "0x1"),
            (0x8007_000E, "0x8007000e"),
        ] {
            assert_eq!(result_name(result), None, "{shown}");
            assert_eq!(result_text(result), shown);
        }
    }

    #[test]
    fn a_feature_init_result_is_shown_as_the_result_code_it_is() {
        // 0xBAD0000B as NGX gives it, in a signed integer.
        let shown = init_result_text(Some(0xBAD0_000B_u32 as i32));
        assert!(
            shown.starts_with("0xbad0000b (UnableToInitializeFeature: "),
            "{shown}"
        );
        assert_eq!(init_result_text(Some(1)), "0x1");
        assert_eq!(init_result_text(None), "not given");
    }
}

// The core's exports (`nvsdk_ngx.h`; `__cdecl`, the Win64 convention).
type InitProjectId = unsafe extern "C" fn(
    project: *const u8,
    engine: i32,
    engine_version: *const u8,
    data_path: *const u16,
    device: *mut c_void,
    version: u32,
    info: *const CommonInfo,
) -> u32;
pub(crate) type GetParams = unsafe extern "C" fn(out: *mut *mut Params) -> u32;
pub(crate) type DestroyParams = unsafe extern "C" fn(params: *mut Params) -> u32;
pub(crate) type CreateFeature = unsafe extern "C" fn(
    list: *mut c_void,
    feature: i32,
    params: *mut Params,
    handle: *mut *mut c_void,
) -> u32;
pub(crate) type EvaluateFeature = unsafe extern "C" fn(
    list: *mut c_void,
    handle: *const c_void,
    params: *const Params,
    progress: *const c_void,
) -> u32;
pub(crate) type ReleaseFeature = unsafe extern "C" fn(handle: *mut c_void) -> u32;
type LogCallback = unsafe extern "C" fn(message: *const u8, level: u32, feature: i32);

/// `NVSDK_NGX_FeatureCommonInfo`.
#[repr(C)]
struct CommonInfo {
    paths: *const *const u16,
    path_count: u32,
    internal: *mut c_void,
    log: Option<LogCallback>,
    log_level: u32,
    other_sinks_off: bool,
}

/// `NVSDK_NGX_Parameter`: a C++ object, its virtual function table first.
#[repr(C)]
pub(crate) struct Params {
    vtable: *const usize,
}

/// Where each `Set` and `Get` overload of `NVSDK_NGX_Parameter` is in its
/// table. Declared: `Set` for u64, f32, f64, u32, i32, D3D11, D3D12,
/// pointer, the same eight `Get`, then `Reset`. MSVC places the overloads
/// of one name in reverse order of declaration; which layout the core has
/// is found at start ([`probe`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    set_u32: usize,
    set_i32: usize,
    set_f32: usize,
    set_d3d12: usize,
    set_pointer: usize,
    get_u32: usize,
    get_i32: usize,
    get_f32: usize,
    name: &'static str,
}

const LAYOUTS: [Layout; 2] = [
    Layout {
        set_u32: 4,
        set_i32: 3,
        set_f32: 6,
        set_d3d12: 1,
        set_pointer: 0,
        get_u32: 12,
        get_i32: 11,
        get_f32: 14,
        name: "overloads in reverse order",
    },
    Layout {
        set_u32: 3,
        set_i32: 4,
        set_f32: 1,
        set_d3d12: 6,
        set_pointer: 7,
        get_u32: 11,
        get_i32: 12,
        get_f32: 9,
        name: "overloads in declared order",
    },
];

/// A parameter map of NGX's and the layout of its table.
#[derive(Clone, Copy)]
pub(crate) struct Map {
    pub(crate) params: *mut Params,
    pub(crate) layout: Layout,
}

impl Map {
    /// The map of an object this module (or a module beside it) lays out as
    /// MSVC lays out a `NVSDK_NGX_Parameter` subclass: its vtable first, the
    /// overloads in the reverse of their declaration order — `LAYOUTS[0]`.
    ///
    /// The map's calls write through the object's second field; only the
    /// owner of that object knows its type. `msvc` is used with the maps
    /// `anrfg` keeps.
    ///
    /// # Safety
    /// `params` points at a live object whose first word is a pointer to a
    /// table matching [`LAYOUTS`]`[0]`. The returned map and any copies
    /// may be used only while the object lives and access is serialized.
    pub(crate) unsafe fn msvc(params: *mut Params) -> Map {
        Map {
            params,
            layout: LAYOUTS[0],
        }
    }

    fn slot(&self, index: usize) -> usize {
        // SAFETY: a live map from the core; its table has 17 entries and
        // every index here is below that.
        unsafe { (*self.params).vtable.add(index).read() }
    }

    /// Empties the map (`NVSDK_NGX_Parameter::Reset`). The core's maps have
    /// it at slot 16 whatever the order of their overloads.
    pub(crate) fn reset(&self) {
        // SAFETY: the table's entry for `Reset` ([`Layout`]).
        let f: unsafe extern "C" fn(*mut Params) = unsafe { std::mem::transmute(self.slot(16)) };
        // SAFETY: a live map.
        unsafe { f(self.params) };
    }

    pub(crate) fn set_u32(&self, name: &std::ffi::CStr, value: u32) {
        // SAFETY: the table's entry for this overload ([`Layout`]).
        let f: unsafe extern "C" fn(*mut Params, *const u8, u32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_u32)) };
        // SAFETY: a live map and a terminated name.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_i32(&self, name: &std::ffi::CStr, value: i32) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, i32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_i32)) };
        // SAFETY: as `set_u32`.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_f32(&self, name: &std::ffi::CStr, value: f32) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, f32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_f32)) };
        // SAFETY: as `set_u32`.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_resource(&self, name: &std::ffi::CStr, value: *mut c_void) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, *mut c_void) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_d3d12)) };
        // SAFETY: as `set_u32`; NGX holds no reference to the resource.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    /// A pointer the feature reads at its evaluation (a matrix): it must stay
    /// valid until then.
    pub(crate) fn set_pointer(&self, name: &std::ffi::CStr, value: *const c_void) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, *const c_void) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_pointer)) };
        // SAFETY: as `set_u32`.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    /// A `Get` overload into eight bytes (wider than any of the kinds read).
    fn get(&self, index: usize, name: &std::ffi::CStr) -> Option<u64> {
        let mut out = 0u64;
        // SAFETY: the table's entry; every overload takes a pointer to at
        // most eight bytes.
        let f: unsafe extern "C" fn(*const Params, *const u8, *mut u64) -> u32 =
            unsafe { std::mem::transmute(self.slot(index)) };
        // SAFETY: a live map, a terminated name and eight writable bytes.
        let result = unsafe { f(self.params, name.as_ptr().cast(), &mut out) };
        succeeded(result).then_some(out)
    }

    pub(crate) fn get_i32(&self, name: &std::ffi::CStr) -> Option<i32> {
        self.get(self.layout.get_i32, name).map(|v| v as u32 as i32)
    }

    pub(crate) fn get_u32(&self, name: &std::ffi::CStr) -> Option<u32> {
        self.get(self.layout.get_u32, name).map(|v| v as u32)
    }
}

/// The core's functions and what init gave.
pub(crate) struct Ngx {
    pub(crate) capability: GetParams,
    pub(crate) allocate: GetParams,
    pub(crate) destroy: DestroyParams,
    pub(crate) create: CreateFeature,
    pub(crate) evaluate: EvaluateFeature,
    pub(crate) release: ReleaseFeature,
    pub(crate) layout: Layout,
    preset: u32,
    negate_jitter: bool,
    /// Ray reconstruction is there (the capability parameters say so), and
    /// its preset (`LARP_DLSS_RR_PRESET`).
    rr: bool,
    rr_preset: u32,
}

// SAFETY: function pointers into the core, and plain values.
unsafe impl Send for Ngx {}
// SAFETY: as above; calls into NGX go under [`LOCK`].
unsafe impl Sync for Ngx {}

static NGX: OnceLock<Ngx> = OnceLock::new();

/// NGX, once [`prepare`] made it ready.
pub(crate) fn ngx() -> Option<&'static Ngx> {
    NGX.get()
}

/// Whether NGX reported Ray Reconstruction (`SuperSamplingDenoising`) available.
pub fn ray_reconstruction_ready() -> bool {
    NGX.get().is_some_and(|ngx| ngx.rr)
}

/// NGX's calls are not thread-safe: every one goes under this.
static LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A UTF-16 string, terminated.
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The folders the registry names for NGX's core, in the order NVIDIA's
/// own loader reads them (`nvsdk_ngx_loader.h`): the driver's keys (a
/// driver installed into the driver store), then the older location, which
/// is the one Wine and Proton set. The loader's first source, a query of
/// the adapter for the same path, is not made.
fn core_folders() -> Vec<String> {
    [
        (
            r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Parameters\NGXCore",
            "NGXPath",
        ),
        (
            r"SYSTEM\CurrentControlSet\Services\nvlddmkm\NGXCore",
            "NGXPath",
        ),
        (r"SOFTWARE\NVIDIA Corporation\Global\NGXCore", "FullPath"),
    ]
    .into_iter()
    .filter_map(|(key, value)| registry_text(key, value))
    .collect()
}

/// A text value under `HKEY_LOCAL_MACHINE`.
fn registry_text(key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let key = wide(key);
    let value = wide(value);
    let mut buffer = vec![0u16; 1024];
    let mut bytes = (buffer.len() * 2) as u32;
    // SAFETY: terminated strings and a buffer of `bytes` bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

/// Loads NGX's core: from the registry's folders, else by name.
fn load_core() -> Result<(usize, String), String> {
    use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
    let mut tried = Vec::new();
    let named = core_folders()
        .into_iter()
        .map(|folder| format!(r"{}\_nvngx.dll", folder.trim_end_matches('\\')));
    for path in named.chain(["_nvngx.dll".to_owned(), "nvngx.dll".to_owned()]) {
        let w = wide(&path);
        // SAFETY: a terminated path.
        let module = unsafe { LoadLibraryW(w.as_ptr()) };
        if !module.is_null() {
            return Ok((module as usize, path));
        }
        tried.push(path);
    }
    Err(format!("no NGX core ({})", tried.join(", ")))
}

fn export(module: usize, name: &std::ffi::CStr) -> Result<usize, String> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    // SAFETY: a loaded module and a terminated name.
    match unsafe { GetProcAddress(module as _, name.as_ptr().cast()) } {
        Some(f) => Ok(f as usize),
        None => Err(format!("the NGX core has no {}", name.to_string_lossy())),
    }
}

/// The model folder (`LARP_DLSS_PATH`), or `dlss\` beside `larp.exe` if present:
/// NGX looks for its models there after the program's own folder.
pub(crate) fn model_folder() -> Option<String> {
    folder_of(std::env::var("LARP_DLSS_PATH").ok()).or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("dlss")))
            .filter(|d| d.is_dir())
            .map(|d| d.display().to_string())
    })
}

/// Folder named by `LARP_DLSS_NR_PATH` so NGX can find `nvngx_dlssnr.dll`
/// for official Feature 18 (#3157).
pub(crate) fn nr_model_folder() -> Option<String> {
    folder_of(std::env::var("LARP_DLSS_NR_PATH").ok())
}

/// The folder a variable of the value `value` names: none where it is not
/// set, empty or blank.
fn folder_of(value: Option<String>) -> Option<String> {
    value.filter(|folder| !folder.trim().is_empty())
}

#[cfg(test)]
#[test]
fn a_variable_that_is_unset_empty_or_blank_names_no_folder() {
    for value in [None, Some(""), Some("  "), Some("\t")] {
        assert_eq!(folder_of(value.map(str::to_owned)), None, "{value:?}");
    }
    let named = Some(r"C:\Larp\bin\dlss".to_owned());
    assert_eq!(folder_of(named.clone()), named);
}

/// NGX's own log lines (`LARP_DLSS_LOG=1`).
unsafe extern "C" fn ngx_log(message: *const u8, _level: u32, _feature: i32) {
    if message.is_null() {
        return;
    }
    // SAFETY: NGX passes a terminated string, valid for the call.
    let text = unsafe { std::ffi::CStr::from_ptr(message.cast()) };
    // This callback is registered only when LARP_DLSS_LOG=1. Keep it at INFO
    // so an opt-in NGX capture is available in ordinary release builds too;
    // the release logging cap intentionally filters DEBUG events.
    tracing::info!(
        "NGX: the library says: {}",
        text.to_string_lossy().trim_end()
    );
}

/// Which layout the core's parameter maps have: an integer and a float set
/// and read back on a map of its own. None if neither layout reads them.
fn probe(allocate: GetParams, destroy: DestroyParams) -> Option<Layout> {
    for layout in LAYOUTS {
        let mut params = std::ptr::null_mut();
        // SAFETY: the core's export; it writes the map's pointer.
        if !succeeded(unsafe { allocate(&mut params) }) || params.is_null() {
            return None;
        }
        let map = Map { params, layout };
        map.set_u32(c"larp.probe.u32", 0x1234_5678);
        map.set_f32(c"larp.probe.f32", 2.5);
        let whole = map.get_u32(c"larp.probe.u32") == Some(0x1234_5678)
            && map.get(layout.get_f32, c"larp.probe.f32").map(|v| v as u32)
                == Some(2.5f32.to_bits());
        // SAFETY: a map from `allocate`.
        unsafe { destroy(params) };
        if whole {
            return Some(layout);
        }
    }
    None
}

/// The preset asked (`LARP_DLSS_PRESET`: a letter, a number, `default` or
/// `auto`), else M.
fn preset() -> u32 {
    match std::env::var("LARP_DLSS_PRESET") {
        Ok(v) => parse_preset(&v).unwrap_or_else(|value| {
            static SAID: std::sync::Once = std::sync::Once::new();
            SAID.call_once(|| {
                tracing::warn!(
                    "LARP_DLSS_PRESET=\"{value}\" is not A to O, 0 to 15, default or auto: preset M is asked"
                );
            });
            PRESET_M
        }),
        Err(_) => PRESET_M,
    }
}

fn parse_preset(v: &str) -> Result<u32, &str> {
    let v = v.trim();
    if v.is_empty() {
        return Ok(PRESET_M);
    }
    match v.to_ascii_lowercase().as_str() {
        "auto" => Ok(PRESET_AUTO),
        "default" => Ok(0),
        _ => match v.parse::<u32>() {
            Ok(n @ 0..=15) => Ok(n),
            Ok(_) => Err(v),
            Err(_) => match v.to_ascii_uppercase().as_bytes() {
                [c @ b'A'..=b'O'] => Ok(u32::from(c - b'A') + 1),
                _ => Err(v),
            },
        },
    }
}

fn preset_name(preset: u32) -> String {
    match preset {
        0 => "default".to_owned(),
        1..=15 => char::from(b'A' + (preset - 1) as u8).to_string(),
        PRESET_AUTO => "auto".to_owned(),
        n => n.to_string(),
    }
}

/// `LARP_DLSS_RR_PRESET`: ray reconstruction's model (`default`, `d`, `e`,
/// `f`; `NVSDK_NGX_RayReconstruction_Hint_Render_Preset`: A to C are gone,
/// G on revert to the default).
fn rr_preset(name: &str) -> Option<u32> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "" | "default" | "0" => 0,
        "d" | "4" => 4,
        "e" | "5" => 5,
        "f" | "6" => 6,
        _ => return None,
    })
}

/// Explicit preset as asked, or NVIDIA's recommendation for `quality`
/// ([`perf_quality`]) when `auto` was selected.
fn preset_for(quality: i32) -> u32 {
    let asked = preset();
    if asked != PRESET_AUTO {
        return asked;
    }
    auto_preset(quality)
}

/// NVIDIA's recommended model for a [`perf_quality`] value when `auto` is asked.
fn auto_preset(quality: i32) -> u32 {
    match quality {
        0 => PRESET_M,
        3 => PRESET_L,
        _ => PRESET_K,
    }
}

/// Makes NGX ready on the host device, before the title runs: loads the
/// core, initialises it with a project identifier, asks whether DLSS is
/// there and checks the parameter maps' layout. Ok: the line to print;
/// Err: why DLSS is not used.
pub fn prepare() -> Result<String, String> {
    let _zone = larp_tracy::zone!("upscaler: prepare");
    let host = crate::host::host().ok_or("no host D3D12 device")?;
    let (module, core) = load_core()?;
    let init = export(module, c"NVSDK_NGX_D3D12_Init_ProjectID")?;
    let get_capability = export(module, c"NVSDK_NGX_D3D12_GetCapabilityParameters")?;
    let allocate = export(module, c"NVSDK_NGX_D3D12_AllocateParameters")?;
    let destroy = export(module, c"NVSDK_NGX_D3D12_DestroyParameters")?;
    let create = export(module, c"NVSDK_NGX_D3D12_CreateFeature")?;
    let evaluate = export(module, c"NVSDK_NGX_D3D12_EvaluateFeature")?;
    let release = export(module, c"NVSDK_NGX_D3D12_ReleaseFeature")?;
    // SAFETY: the core's exports, of these signatures (`nvsdk_ngx.h`).
    let (init, get_capability, allocate, destroy, create, evaluate, release): (
        InitProjectId,
        GetParams,
        GetParams,
        DestroyParams,
        CreateFeature,
        EvaluateFeature,
        ReleaseFeature,
    ) = unsafe {
        (
            std::mem::transmute::<usize, InitProjectId>(init),
            std::mem::transmute::<usize, GetParams>(get_capability),
            std::mem::transmute::<usize, GetParams>(allocate),
            std::mem::transmute::<usize, DestroyParams>(destroy),
            std::mem::transmute::<usize, CreateFeature>(create),
            std::mem::transmute::<usize, EvaluateFeature>(evaluate),
            std::mem::transmute::<usize, ReleaseFeature>(release),
        )
    };
    // Model folder, plus optional NR DLL folder (#3157) so NGX Feature 18 can resolve.
    let model = model_folder();
    let nr = nr_model_folder();
    // Kept for the run: NGX may look in the folders after init returns.
    let paths: &'static [*const u16] = Box::leak(
        [model.as_deref(), nr.as_deref()]
            .into_iter()
            .flatten()
            .map(|p| Box::leak(wide(p).into_boxed_slice()).as_ptr())
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let log = std::env::var_os("LARP_DLSS_LOG").is_some_and(|v| v == "1");
    let info: &'static CommonInfo = Box::leak(Box::new(CommonInfo {
        paths: if paths.is_empty() {
            std::ptr::null()
        } else {
            paths.as_ptr()
        },
        path_count: paths.len() as u32,
        internal: std::ptr::null_mut(),
        log: log.then_some(ngx_log as LogCallback),
        log_level: u32::from(log),
        other_sinks_off: false,
    }));
    // NGX writes its own files (logs) under this folder.
    let data = wide(&std::env::temp_dir().to_string_lossy());
    // A project identifier of ours (GUID form), engine "custom".
    const PROJECT: &std::ffi::CStr = c"6e0c1f52-5b0a-4c1e-9d63-2f1a7c9b4d10";
    // SAFETY: the export, with terminated strings, the live host device and
    // an information block that outlives the call.
    let result = unsafe {
        init(
            PROJECT.as_ptr().cast(),
            NGX_ENGINE_CUSTOM,
            c"1.0".as_ptr().cast(),
            data.as_ptr(),
            host.device.as_raw(),
            NGX_VERSION_API,
            info,
        )
    };
    if !succeeded(result) {
        return Err(format!(
            "NGX init refused ({}; core {core})",
            result_text(result)
        ));
    }
    let layout =
        probe(allocate, destroy).ok_or("NGX's parameter maps have neither known layout")?;
    let mut caps = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { get_capability(&mut caps) };
    if !succeeded(result) || caps.is_null() {
        return Err(format!(
            "NGX gave no capability parameters ({})",
            result_text(result)
        ));
    }
    let map = Map {
        params: caps,
        layout,
    };
    let available = map.get_i32(c"SuperSampling.Available");
    let old_driver = map.get_i32(c"SuperSampling.NeedsUpdatedDriver");
    let init_result = map.get_i32(c"SuperSampling.FeatureInitResult");
    // `nvsdk_ngx_defs_dlssd.h`: ray reconstruction (`nvngx_dlssd.dll`).
    let rr_available = map.get_i32(c"SuperSamplingDenoising.Available");
    let rr_old_driver = map.get_i32(c"SuperSamplingDenoising.NeedsUpdatedDriver");
    let rr_init_result = map.get_i32(c"SuperSamplingDenoising.FeatureInitResult");
    // SAFETY: a map from `get_capability`, which the caller destroys.
    unsafe { destroy(caps) };
    if old_driver.is_some_and(|v| v != 0) {
        return Err("DLSS needs a newer driver".to_owned());
    }
    if available != Some(1) {
        return Err(format!(
            "DLSS is not available (SuperSampling.Available {available:?}, FeatureInitResult {}; \
             model folder {})",
            init_result_text(init_result),
            model.as_deref().unwrap_or("none: LARP_DLSS_PATH unset")
        ));
    }
    let preset = preset();
    let negate_jitter = parse_negate_jitter(std::env::var("LARP_DLSS_JITTER").ok().as_deref());
    let rr_why = if rr_old_driver.is_some_and(|v| v != 0) {
        Some("DLSS Ray Reconstruction needs a newer driver".to_owned())
    } else if rr_available != Some(1) {
        Some(format!(
            "DLSS Ray Reconstruction is not available (SuperSamplingDenoising.Available {rr_available:?}, \
             FeatureInitResult {}; nvngx_dlssd.dll in the model folder?)",
            init_result_text(rr_init_result)
        ))
    } else {
        None
    };
    if let Some(why) = &rr_why {
        missing(DLSS_RR, why);
    }
    let rr_preset = match std::env::var("LARP_DLSS_RR_PRESET") {
        Ok(name) => rr_preset(&name).unwrap_or_else(|| {
            tracing::warn!(
                "LARP_DLSS_RR_PRESET={name}: not one of default, d, e, f; the default taken"
            );
            0
        }),
        Err(_) => 0,
    };
    let _ = NGX.set(Ngx {
        capability: get_capability,
        allocate,
        destroy,
        create,
        evaluate,
        release,
        layout,
        preset,
        negate_jitter,
        rr: rr_why.is_none(),
        rr_preset,
    });
    // Opt-in inventory (`LARP_RR_PROBE`); NR prepare is separate and opt-in.
    crate::dlssrr::probe_log();
    Ok(format!(
        "NGX core {core}, model folder {}, preset {}, parameter maps with {}{}; {}",
        model.as_deref().unwrap_or("none (the program's own)"),
        preset_name(preset),
        layout.name,
        if negate_jitter {
            ", jitter negated (LARP_DLSS_JITTER=negate)"
        } else {
            ""
        },
        match &rr_why {
            None => format!(
                "Ray Reconstruction available (dlss-rr; preset {})",
                if rr_preset == 0 {
                    "default".to_owned()
                } else {
                    preset_name(rr_preset)
                }
            ),
            Some(why) => why.clone(),
        }
    ))
}

/// `LARP_DLSS_JITTER=negate`, as [`larp_core::switch::word`] reads it.
fn parse_negate_jitter(value: Option<&str>) -> bool {
    let value = value.map(std::ffi::OsStr::new);
    larp_core::switch::word_in("LARP_DLSS_JITTER", value, &["negate"]).is_some()
}

/// The title's mode pick went through the detour: `picked` is what the
/// title's function gave, `answered` what the title is told.
pub fn mode_picked(picked: u32, answered: u32) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if picked != answered && !SAID.swap(true, Relaxed) {
        tracing::debug!(
            picked,
            answered,
            "upscaler: the title's mode pick answered with FidelityFX in place of its own, run by DLSS or FSR"
        );
    }
    FORCED.fetch_add(u64::from(picked != answered), Relaxed);
}

/// A DLSS feature and the parameter map it is evaluated with. Released
/// when the last share goes: the context's, and each host list's that
/// evaluated it ([`crate::host::HostList::hold`]), let go once it has run.
struct Feature {
    handle: usize,
    params: usize,
    history: History,
    /// Render and output size it was made for.
    render: [u32; 2],
    output: [u32; 2],
    /// Made to find the exposure itself (the context's flag, or a dispatch
    /// without an exposure texture).
    auto_exposure: bool,
    /// Ray reconstruction's (else Super Resolution's), and the camera its
    /// map points at (world to view, view to clip), kept while it lives.
    rr: bool,
    camera: Mutex<[[[f32; 4]; 4]; 2]>,
}

/// Only the dispatch following a successful evaluation can reproject from
/// this feature's history. The title's motion vectors span one frame.
#[derive(Default)]
struct History {
    /// Context dispatches start at one. Zero means the feature has no history.
    next_dispatch: AtomicU64,
}

impl History {
    /// Called under the NGX lock, together with the evaluation.
    fn needs_reset(&self, dispatch: u64, title_reset: bool) -> bool {
        title_reset || self.next_dispatch.load(Relaxed) != dispatch
    }

    /// Whether the feature has a history that `dispatch` does not follow:
    /// one or more dispatches since its last evaluation never reached NGX.
    fn skipped(&self, dispatch: u64) -> bool {
        let next = self.next_dispatch.load(Relaxed);
        next != 0 && next != dispatch
    }

    fn evaluated(&self, dispatch: u64, result: u32) {
        self.next_dispatch.store(
            if succeeded(result) {
                dispatch.wrapping_add(1)
            } else {
                0
            },
            Relaxed,
        );
    }
}

impl Drop for Feature {
    fn drop(&mut self) {
        let Some(ngx) = NGX.get() else { return };
        let _held = lock();
        // SAFETY: a handle and a map from the core, used by nothing that is
        // still to run (every list that evaluated it held a share).
        unsafe {
            let result = (ngx.release)(self.handle as *mut c_void);
            if !succeeded(result) {
                tracing::warn!(result = %result_text(result), "DLSS: a feature could not be released");
            }
            (ngx.destroy)(self.params as *mut Params);
        }
        RELEASED.fetch_add(1, Relaxed);
    }
}

/// A context the title made.
struct Context {
    flags: u32,
    max_render: [u32; 2],
    max_upscale: [u32; 2],
    feature: Mutex<Option<Arc<Feature>>>,
    /// Includes dispatches for which the title's list or inputs were unavailable.
    dispatches: AtomicU64,
    /// What the last feature that could not be made was asked for (render
    /// and output size, auto exposure, ray reconstruction): not tried again
    /// as long as the title asks the same.
    refused: Mutex<Option<([u32; 2], [u32; 2], bool, bool)>>,
    /// Made for FSR: the runtime's side ([`crate::fsr`]); none, for DLSS.
    fsr: Option<crate::fsr::Context>,
    /// Made for DLSS Ray Reconstruction: Super Resolution stands in for
    /// frames without guides or camera.
    rr: bool,
    /// OWN + frame generation: copy colour to output at 1:1 and feed FG.
    passthrough: bool,
}

/// Since the start: features made and released, the detour's answers that
/// were not the title's.
static CREATED: AtomicU64 = AtomicU64::new(0);
static RELEASED: AtomicU64 = AtomicU64::new(0);
static FORCED: AtomicU64 = AtomicU64::new(0);
/// Since the last report: evaluations, failed evaluations or creations,
/// resets asked, dispatches with nothing recorded (no host list or
/// resource), dispatches without an exposure texture, queries by type
/// (phase count, jitter, memory, other), and descriptions not known.
static EVALUATED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static RESETS: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);
static NO_EXPOSURE: AtomicU64 = AtomicU64::new(0);
/// Why the last dispatch of a ray reconstruction context went to Super
/// Resolution (`None`: it did not), for [`status`].
static RR_FELL_BACK: Mutex<Option<&'static str>> = Mutex::new(None);
/// A ray reconstruction call failed: Super Resolution for the rest of the run.
static RR_BROKEN: AtomicBool = AtomicBool::new(false);
/// Since the last report: evaluations by ray reconstruction.
static RECONSTRUCTED: AtomicU64 = AtomicU64::new(0);
static QUERIES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// The last dispatch's render and output size.
static SIZES: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
/// The jitter passed since the last report: x and y, least and most.
static JITTER: Mutex<Option<[f32; 4]>> = Mutex::new(None);
/// Diagnostics: the pre-exposure passed since the last report, least and
/// most, and how many were not finite.
#[cfg(feature = "diagnostics")]
static PRE_EXPOSURE: Mutex<Option<([f32; 2], u64)>> = Mutex::new(None);

/// Diagnostics: what a dispatch asks, as far as it stays the same from
/// frame to frame: the five resources (colour, depth, motion vectors,
/// exposure, output), the render and output sizes, a reset, and whether
/// the pre-exposure and the frame's time are finite and above 0.
#[cfg(feature = "diagnostics")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Asked {
    resources: [usize; 5],
    sizes: [u32; 4],
    reset: bool,
    sound: [bool; 2],
}

/// Diagnostics: a line at each dispatch that asks something other than the
/// one before it ([`Asked`]), the first 200: the log then has the frame at
/// which the title changed a resource, asked a reset or passed a value no
/// evaluation can use (a picture that goes black and stays so after a
/// change of scene is one of these, or is not the upscaler's).
#[cfg(feature = "diagnostics")]
fn asked(now: Asked, pre_exposure: f32, frame_ms: f32) {
    static LAST: Mutex<Option<Asked>> = Mutex::new(None);
    static SAID: AtomicU64 = AtomicU64::new(0);
    {
        let mut p = PRE_EXPOSURE.lock().unwrap_or_else(|e| e.into_inner());
        let p = p.get_or_insert(([f32::MAX, f32::MIN], 0));
        if pre_exposure.is_finite() {
            p.0 = [p.0[0].min(pre_exposure), p.0[1].max(pre_exposure)];
        } else {
            p.1 += 1;
        }
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last == Some(now) {
        return;
    }
    let first = last.is_none();
    *last = Some(now);
    drop(last);
    if first || SAID.fetch_add(1, Relaxed) >= 200 {
        return;
    }
    let [colour, depth, vectors, exposure, output] = now.resources;
    tracing::debug!(
        frame = crate::frame::current(),
        colour = format_args!("{colour:#x}"),
        depth = format_args!("{depth:#x}"),
        motion_vectors = format_args!("{vectors:#x}"),
        exposure = format_args!("{exposure:#x}"),
        output = format_args!("{output:#x}"),
        render = format_args!("{}x{}", now.sizes[0], now.sizes[1]),
        upscale = format_args!("{}x{}", now.sizes[2], now.sizes[3]),
        reset = now.reset,
        pre_exposure,
        frame_ms,
        "upscaler: a dispatch asks other than the one before it"
    );
}

fn header_type(desc: *const u8) -> u64 {
    // SAFETY: the title passes a description, its type first.
    unsafe { desc.cast::<u64>().read_unaligned() }
}

fn read<T: Copy>(desc: *const u8, offset: usize) -> T {
    // SAFETY: a field of the description the title passed, by the layout
    // of `ffx_upscale.h`.
    unsafe { desc.add(offset).cast::<T>().read_unaligned() }
}

/// `ffxCreateContext(context, description, allocator)`: a context for the
/// upscaler taken ([`upscaler_of`]), fixed for its life; with the title's
/// own taken (the title took the FidelityFX path itself), for the default.
/// A context is written whatever the runtime answered: the title does not
/// test the result (`gctx_ffx_fsr_create_context_q`).
pub extern "system" fn create_context(
    context: *mut *mut c_void,
    desc: *const u8,
    _alloc: *const c_void,
) -> u32 {
    let _zone = larp_tracy::zone!("upscaler: create context");
    if context.is_null() || desc.is_null() {
        return FFX_PARAMETER;
    }
    if header_type(desc) != CREATE_UPSCALE {
        once_unknown("create", header_type(desc));
        return FFX_UNKNOWN_DESCTYPE;
    }
    let passthrough = fg_passthrough();
    let upscaler = match upscaler_of(taken()) {
        OWN if passthrough => OWN,
        OWN => [DLSS, FSR, DITTO]
            .into_iter()
            .find(|&u| ready(u))
            .unwrap_or(DLSS),
        u => u,
    };
    let (fsr, code) = match upscaler {
        FSR | DITTO => {
            let library = if upscaler == DITTO {
                crate::ffx::Library::Ditto
            } else {
                crate::ffx::Library::Amd
            };
            let (fsr, code) = crate::fsr::create(library, desc);
            (Some(fsr), code)
        }
        _ => (None, FFX_OK),
    };
    let ctx = Context {
        flags: read(desc, 0x10),
        max_render: [read(desc, 0x14), read(desc, 0x18)],
        max_upscale: [read(desc, 0x1C), read(desc, 0x20)],
        feature: Mutex::new(None),
        dispatches: AtomicU64::new(0),
        refused: Mutex::new(None),
        fsr,
        rr: upscaler == DLSS_RR,
        passthrough: passthrough && upscaler == OWN,
    };
    // The G-buffer is watched, and the guide decode pass made, only for ray
    // reconstruction. Leaving RR also drops decode textures (VRAM residual).
    crate::gbuffer::watch(ctx.rr);
    if ctx.rr {
        RR_BROKEN.store(false, Relaxed);
        *RR_FELL_BACK.lock().unwrap_or_else(|e| e.into_inner()) = None;
        crate::rrdecode::prepare();
    } else {
        leave_ray_reconstruction();
    }
    tracing::info!(
        upscaler = if ctx.passthrough {
            "passthrough"
        } else {
            name(upscaler)
        },
        flags = format_args!("{:#x}", ctx.flags),
        hdr = ctx.flags & FFX_HDR != 0,
        depth_inverted = ctx.flags & FFX_DEPTH_INVERTED != 0,
        auto_exposure = ctx.flags & FFX_AUTO_EXPOSURE != 0,
        max_render = format_args!("{}x{}", ctx.max_render[0], ctx.max_render[1]),
        max_upscale = format_args!("{}x{}", ctx.max_upscale[0], ctx.max_upscale[1]),
        "upscaler: the title made its FidelityFX context"
    );
    // SAFETY: the title's slot for the context.
    unsafe { context.write(Box::into_raw(Box::new(ctx)).cast()) };
    code
}

/// `ffxDestroyContext(context, allocator)`.
pub extern "system" fn destroy_context(context: *mut *mut c_void, _alloc: *const c_void) -> u32 {
    if context.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: the title's slot, holding what `create_context` wrote.
    let ctx = unsafe { context.read() };
    if ctx.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: made by `create_context`; the title destroys it once.
    let ctx = unsafe { Box::from_raw(ctx.cast::<Context>()) };
    if ctx.rr {
        leave_ray_reconstruction();
    }
    drop(ctx);
    // SAFETY: the title's slot.
    unsafe { context.write(std::ptr::null_mut()) };
    tracing::debug!("upscaler: the title destroyed its FidelityFX context");
    FFX_OK
}

/// Stop RR watch/decode and clear per-run RR failure sticky state.
fn leave_ray_reconstruction() {
    crate::gbuffer::clear();
    crate::rrdecode::release();
    RR_BROKEN.store(false, Relaxed);
    *RR_FELL_BACK.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// FSR's Halton number (`ffx_fsr3upscaler.cpp` `halton`).
fn halton(index: i32, base: i32) -> f32 {
    let (mut f, mut result) = (1.0f32, 0.0f32);
    let mut current = index;
    while current > 0 {
        f /= base as f32;
        result += f * (current % base) as f32;
        current = (current as f32 / base as f32).floor() as i32;
    }
    result
}

/// `ffxQuery(context, description)`: on an FSR context the runtime's
/// answer ([`crate::fsr::query`]), else answered here.
pub extern "system" fn query(context: *mut *mut c_void, desc: *mut u8) -> u32 {
    if desc.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: the title's slot, holding what `create_context` wrote.
    let ctx = if context.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { context.read() }
    };
    if !ctx.is_null() {
        // SAFETY: made by `create_context`, alive until the title destroys
        // it.
        let ctx = unsafe { &*ctx.cast::<Context>() };
        if let Some(fsr) = &ctx.fsr
            && let Some(code) = crate::fsr::query(fsr, desc)
        {
            let i = match header_type(desc) {
                QUERY_PHASE_COUNT => 0,
                QUERY_JITTER_OFFSET => 1,
                _ => 2,
            };
            QUERIES[i].fetch_add(1, Relaxed);
            return code;
        }
    }
    let desc = desc.cast_const();
    let passthrough = !ctx.is_null() && {
        // SAFETY: made by `create_context`, alive until the title destroys it.
        unsafe { (*ctx.cast::<Context>()).passthrough }
    };
    match header_type(desc) {
        QUERY_PHASE_COUNT => {
            QUERIES[0].fetch_add(1, Relaxed);
            let render: u32 = read(desc, 0x10);
            let display: u32 = read(desc, 0x14);
            let out: *mut i32 = read(desc, 0x18);
            if render == 0 || out.is_null() {
                return FFX_PARAMETER;
            }
            // Passthrough has no temporal SR phases; 1:1 keeps a single sample.
            let count = if passthrough {
                1
            } else {
                // As FSR: 8 times the ratio of pixel areas.
                (8.0f32 * (display as f32 / render as f32).powf(2.0)) as i32
            };
            // SAFETY: the title's out pointer.
            unsafe { out.write(count) };
            FFX_OK
        }
        QUERY_JITTER_OFFSET => {
            QUERIES[1].fetch_add(1, Relaxed);
            let index: i32 = read(desc, 0x10);
            let count: i32 = read(desc, 0x14);
            let (x, y): (*mut f32, *mut f32) = (read(desc, 0x18), read(desc, 0x20));
            if count <= 0 || x.is_null() || y.is_null() {
                return FFX_PARAMETER;
            }
            // SAFETY: the title's out pointers.
            unsafe {
                if passthrough {
                    // No evaluate to unjitter; keep the colour buffer stable for FG.
                    x.write(0.0);
                    y.write(0.0);
                } else {
                    let i = index.rem_euclid(count) + 1;
                    x.write(halton(i, 2) - 0.5);
                    y.write(halton(i, 3) - 0.5);
                }
            }
            FFX_OK
        }
        QUERY_GPU_MEMORY => {
            QUERIES[2].fetch_add(1, Relaxed);
            let out: *mut u64 = read(desc, 0x10);
            if out.is_null() {
                return FFX_PARAMETER;
            }
            // SAFETY: `FfxApiEffectMemoryUsage`: total, aliasable.
            unsafe {
                out.write_unaligned(0);
                out.add(1).write_unaligned(0);
            }
            FFX_OK
        }
        other => {
            QUERIES[3].fetch_add(1, Relaxed);
            once_unknown("query", other);
            FFX_UNKNOWN_DESCTYPE
        }
    }
}

fn once_unknown(call: &str, kind: u64) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(
            call,
            kind = format_args!("{kind:#x}"),
            "DLSS: a FidelityFX description of a kind not answered (said once)"
        );
    }
}

fn once_failed(what: &str, result: u32) {
    FAILED.fetch_add(1, Relaxed);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::error!(
            what,
            result = %result_text(result),
            "DLSS: a call failed; the title's upscaled picture is not written unless fail-fill is on (said once; counted)"
        );
    }
}

/// When NGX / Streamline evaluate fails, copy colour→output so the frame is not stale
/// (`LARP_DLSS_FAIL_FILL`, default on). Set `0`/`off` to keep the previous output.
fn fail_fill_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_DLSS_FAIL_FILL")
            .ok()
            .as_deref()
            .is_some_and(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "0" | "off" | "false" | "no"
                )
            });
        if !on {
            tracing::info!(
                "upscaler: LARP_DLSS_FAIL_FILL=0; failed evaluates leave the previous output"
            );
        }
        on
    })
}

fn copy_colour_to_output(list: &crate::host::HostList, color: This, out: This) -> bool {
    const COPY_SOURCE: u32 = 0x400;
    const COPY_DEST: u32 = 0x800;
    let (Some(src), Some(dst)) = (input_resource(list, color), output_resource(list, out)) else {
        return false;
    };
    if src.as_raw() == dst.as_raw() {
        return true;
    }
    crate::list::uses(list, color, COPY_SOURCE);
    crate::list::uses(list, out, COPY_DEST);
    // SAFETY: host copies in copy states for this list.
    unsafe { list.list.CopyResource(dst, src) };
    true
}

/// Shared render/output ratio buckets for NGX `PerfQualityValue` and Streamline `DLSSMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UpscaleBucket {
    Dlaa,
    UltraQuality,
    MaxQuality,
    Balanced,
    MaxPerf,
    UltraPerf,
}

/// Bucket for a render-to-output width ratio. Grid sizes sit a little to either side.
pub(crate) fn upscale_bucket(ratio: f32) -> UpscaleBucket {
    match ratio {
        r if r >= 0.98 => UpscaleBucket::Dlaa,
        // Menu `ultra quality` ≈ 0.77; sit above MaxQuality (⅔) and below DLAA.
        r if r >= 0.74 => UpscaleBucket::UltraQuality,
        r if r >= 0.65 => UpscaleBucket::MaxQuality,
        r if r >= 0.57 => UpscaleBucket::Balanced,
        r if r >= 0.49 => UpscaleBucket::MaxPerf,
        _ => UpscaleBucket::UltraPerf,
    }
}

/// The perf-quality value for a render-to-output ratio (NGX enum).
pub(crate) fn perf_quality(ratio: f32) -> i32 {
    match upscale_bucket(ratio) {
        UpscaleBucket::Dlaa => 5,
        UpscaleBucket::UltraQuality => 4,
        UpscaleBucket::MaxQuality => 2,
        UpscaleBucket::Balanced => 1,
        UpscaleBucket::MaxPerf => 0,
        UpscaleBucket::UltraPerf => 3,
    }
}

/// Makes a feature on `list` for a render size up to `render` and an output
/// of `output`.
fn make_feature(
    ngx: &Ngx,
    ctx: &Context,
    list: *mut c_void,
    render: [u32; 2],
    output: [u32; 2],
    auto_exposure: bool,
    rr: bool,
) -> Option<Feature> {
    let _zone = larp_tracy::zone!("upscaler: make the feature");
    let mut params = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { (ngx.allocate)(&mut params) };
    if !succeeded(result) || params.is_null() {
        once_failed("allocating a parameter map", result);
        return None;
    }
    let map = Map {
        params,
        layout: ngx.layout,
    };
    let quality = perf_quality(render[0] as f32 / output[0].max(1) as f32);
    let mut flags = 0;
    if ctx.flags & FFX_HDR != 0 {
        flags |= DLSS_IS_HDR;
    }
    if ctx.flags & FFX_DISPLAY_RESOLUTION_MV == 0 {
        flags |= DLSS_MV_LOW_RES;
    }
    if ctx.flags & FFX_MV_JITTERED != 0 {
        flags |= DLSS_MV_JITTERED;
    }
    if ctx.flags & FFX_DEPTH_INVERTED != 0 {
        flags |= DLSS_DEPTH_INVERTED;
    }
    if auto_exposure {
        flags |= DLSS_AUTO_EXPOSURE;
    }
    map.set_u32(c"CreationNodeMask", 1);
    map.set_u32(c"VisibilityNodeMask", 1);
    map.set_u32(c"Width", render[0]);
    map.set_u32(c"Height", render[1]);
    map.set_u32(c"OutWidth", output[0]);
    map.set_u32(c"OutHeight", output[1]);
    map.set_i32(c"PerfQualityValue", quality);
    map.set_i32(c"DLSS.Feature.Create.Flags", flags);
    map.set_i32(c"DLSS.Enable.Output.Subrects", 0);
    map.set_i32(c"FreeMemOnReleaseFeature", 1);
    let hints = if rr {
        // `NGX_D3D12_CREATE_DLSSD_EXT` (`nvsdk_ngx_helpers_dlssd_d3d.h`):
        // denoising on, roughness in the normals' alpha, the title's depth
        // as the card wrote it.
        map.set_i32(c"DLSS.Denoise.Mode", 1);
        map.set_u32(c"DLSS.Roughness.Mode", 1);
        map.set_u32(c"DLSS.Use.HW.Depth", 1);
        [
            c"RayReconstruction.Hint.Render.Preset.DLAA",
            c"RayReconstruction.Hint.Render.Preset.Quality",
            c"RayReconstruction.Hint.Render.Preset.Balanced",
            c"RayReconstruction.Hint.Render.Preset.Performance",
            c"RayReconstruction.Hint.Render.Preset.UltraPerformance",
            c"RayReconstruction.Hint.Render.Preset.UltraQuality",
        ]
    } else {
        [
            c"DLSS.Hint.Render.Preset.DLAA",
            c"DLSS.Hint.Render.Preset.Quality",
            c"DLSS.Hint.Render.Preset.Balanced",
            c"DLSS.Hint.Render.Preset.Performance",
            c"DLSS.Hint.Render.Preset.UltraPerformance",
            c"DLSS.Hint.Render.Preset.UltraQuality",
        ]
    };
    let preset_val = if rr {
        ngx.rr_preset
    } else {
        preset_for(quality)
    };
    for hint in hints {
        map.set_u32(hint, preset_val);
    }
    let mut handle = std::ptr::null_mut();
    // (What the feature takes of the card is in no pool of the account:
    // the system's figures around its making say it.)
    let memory = |when| {
        if let Some(host) = crate::host::host() {
            host.log_video_memory(when);
        }
    };
    memory("right before the DLSS feature is made");
    // SAFETY: an open host list, a map of the core's and its out pointer.
    let feature = if rr {
        NGX_FEATURE_RAY_RECONSTRUCTION
    } else {
        NGX_FEATURE_SUPER_SAMPLING
    };
    let result = unsafe { (ngx.create)(list, feature, params, &mut handle) };
    memory("right after the DLSS feature is made");
    if !succeeded(result) || handle.is_null() {
        // SAFETY: a map from `allocate`.
        unsafe { (ngx.destroy)(params) };
        once_failed("creating the feature", result);
        return None;
    }
    CREATED.fetch_add(1, Relaxed);
    tracing::info!(
        render = format_args!("{}x{}", render[0], render[1]),
        output = format_args!("{}x{}", output[0], output[1]),
        perf_quality = quality,
        preset = preset_name(preset_val),
        flags = format_args!("{flags:#x}"),
        ray_reconstruction = rr,
        "DLSS: feature made"
    );
    Some(Feature {
        handle: handle as usize,
        params: params as usize,
        history: History::default(),
        render,
        output,
        auto_exposure,
        rr,
        camera: Mutex::new([[[0.0; 4]; 4]; 2]),
    })
}

/// A title resource's host copy, made readable as a draw's shader view is
/// (`draw.rs` `readable`): the title hands its upscaler inputs in a layout
/// shaders read them in.
fn input(list: &crate::host::HostList, resource: This) -> Option<*mut c_void> {
    input_resource(list, resource).map(ID3D12Resource::as_raw)
}

/// As [`input`], the host copy itself (for [`crate::fsr`]).
pub(crate) fn input_resource<'a>(
    list: &crate::host::HostList,
    resource: This,
) -> Option<&'a ID3D12Resource> {
    const NON_PIXEL_SHADER_RESOURCE: u32 = 0x40;
    if resource.is_null() {
        return None;
    }
    let aliased = crate::resource::alias_of(resource)
        .is_some_and(|source| crate::texture::alias(list, resource, source));
    #[cfg(feature = "diagnostics")]
    if !aliased
        && let Some(t) = crate::resource::host_resource(resource)
        && crate::texture::title_written(t)
    {
        crate::texture::used(resource);
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = aliased;
    crate::list::uses(list, resource, NON_PIXEL_SHADER_RESOURCE);
    crate::resource::host_resource(resource)
}

/// The output's host copy: the title hands its upscaler an output in the
/// unordered access layout.
fn output(list: &crate::host::HostList, resource: This) -> Option<*mut c_void> {
    output_resource(list, resource).map(ID3D12Resource::as_raw)
}

/// As [`output`], the host copy itself (for [`crate::fsr`]).
pub(crate) fn output_resource<'a>(
    list: &crate::host::HostList,
    resource: This,
) -> Option<&'a ID3D12Resource> {
    const UNORDERED_ACCESS: u32 = 0x8;
    if resource.is_null() {
        return None;
    }
    crate::list::uses(list, resource, UNORDERED_ACCESS);
    crate::resource::host_resource(resource)
}

/// What the card's time in the feature's making and evaluation goes under
/// (`crate::cardzones`).
pub(crate) const CARD_UPSCALING: &str = "layer: DLSS upscaling";

/// `ffxDispatch(context, description)`: on an FSR context the runtime's
/// dispatch ([`crate::fsr::dispatch`]), else DLSS evaluated where the
/// title's list stands.
pub extern "system" fn dispatch(context: *mut *mut c_void, desc: *const u8) -> u32 {
    let _zone = larp_tracy::zone!("upscaler: evaluate");
    if context.is_null() || desc.is_null() {
        return FFX_PARAMETER;
    }
    if header_type(desc) != DISPATCH_UPSCALE {
        once_unknown("dispatch", header_type(desc));
        return FFX_UNKNOWN_DESCTYPE;
    }
    // SAFETY: the title's slot, holding what `create_context` wrote.
    let ctx = unsafe { context.read() };
    if ctx.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: made by `create_context`, alive until the title destroys it.
    let ctx = unsafe { &*ctx.cast::<Context>() };
    let rr_selected = rr_selected(ctx.rr, asked_upscaler());
    let title_list = read::<usize>(desc, 0x10) as This;
    // `FfxApiResource`: the resource first, 0x30 bytes each.
    let resource = |offset: usize| read::<usize>(desc, offset) as This;
    let (color, depth, vectors, exposure, reactive, out) = (
        resource(0x18),
        resource(0x48),
        resource(0x78),
        resource(0xA8),
        resource(0xD8), // FFX reactive / bias hint (optional)
        resource(0x138),
    );
    let mut jitter: [f32; 2] = [read(desc, 0x168), read(desc, 0x16C)];
    if ctx.fsr.is_none() && NGX.get().is_some_and(|ngx| ngx.negate_jitter) {
        jitter = [-jitter[0], -jitter[1]];
    }
    let scale: [f32; 2] = [read(desc, 0x170), read(desc, 0x174)];
    let render: [u32; 2] = [read(desc, 0x178), read(desc, 0x17C)];
    let upscale: [u32; 2] = [read(desc, 0x180), read(desc, 0x184)];
    // Non-finite scalars would poison NGX / Streamline; treat as defaults.
    let frame_ms: f32 = {
        let v: f32 = read(desc, 0x190);
        if v.is_finite() && v > 0.0 { v } else { 16.67 }
    };
    let pre_exposure: f32 = {
        let v: f32 = read(desc, 0x194);
        if v.is_finite() && v > 0.0 { v } else { 1.0 }
    };
    let reset = read::<u8>(desc, 0x198) != 0;
    let dispatch_flags: u32 = read(desc, 0x1AC);
    if dispatch_flags != 0 && ctx.fsr.is_none() {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                flags = format_args!("{dispatch_flags:#x}"),
                "DLSS: a dispatch has FidelityFX flags DLSS has no input for (said once)"
            );
        }
    }
    for (i, v) in render.iter().chain(&upscale).enumerate() {
        SIZES[i].store(*v, Relaxed);
    }
    {
        let mut j = JITTER.lock().unwrap_or_else(|e| e.into_inner());
        let j = j.get_or_insert([f32::MAX, f32::MIN, f32::MAX, f32::MIN]);
        *j = [
            j[0].min(jitter[0]),
            j[1].max(jitter[0]),
            j[2].min(jitter[1]),
            j[3].max(jitter[1]),
        ];
    }
    {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::debug!(
                render = format_args!("{}x{}", render[0], render[1]),
                upscale = format_args!("{}x{}", upscale[0], upscale[1]),
                jitter = format_args!("{} {}", jitter[0], jitter[1]),
                motion_scale = format_args!("{} {}", scale[0], scale[1]),
                frame_ms,
                pre_exposure,
                reset,
                exposure_given = !exposure.is_null(),
                upscaler = if ctx.fsr.is_some() { "FSR" } else { "DLSS" },
                "upscaler: the title's first upscaler dispatch"
            );
        }
    }
    #[cfg(feature = "diagnostics")]
    asked(
        Asked {
            resources: [color, depth, vectors, exposure, out].map(|r| r as usize),
            sizes: [render[0], render[1], upscale[0], upscale[1]],
            reset,
            sound: [
                pre_exposure.is_finite() && pre_exposure > 0.0,
                frame_ms.is_finite() && frame_ms > 0.0,
            ],
        },
        pre_exposure,
        frame_ms,
    );
    if let Some(fsr) = &ctx.fsr {
        return crate::fsr::dispatch(fsr, ctx.flags, desc, title_list);
    }
    if ctx.passthrough {
        return dispatch_passthrough(
            ctx,
            title_list,
            color,
            depth,
            vectors,
            out,
            jitter,
            scale,
            render,
            upscale,
            reset,
            [read(desc, 0x19C), read(desc, 0x1A0)],
            read(desc, 0x1A4),
        );
    }
    // Ray Reconstruction is NGX-only (guides + feature 13); skip Streamline SR.
    if !rr_selected && crate::slsr::backend_streamline() {
        if crate::slsr::ready() {
            if crate::slsr::prefer_ngx_this_frame() {
                static SAID: AtomicBool = AtomicBool::new(false);
                if !SAID.swap(true, Relaxed) {
                    tracing::warn!(
                        "upscaler: Streamline SR failing repeatedly; preferring NGX until a periodic probe (said once)"
                    );
                }
            } else {
                let code = crate::slsr::dispatch(
                    ctx.flags,
                    title_list,
                    color,
                    depth,
                    vectors,
                    exposure,
                    reactive,
                    out,
                    jitter,
                    scale,
                    render,
                    upscale,
                    frame_ms,
                    pre_exposure,
                    reset,
                    [read(desc, 0x19C), read(desc, 0x1A0)],
                    read(desc, 0x1A4),
                );
                if code == FFX_OK {
                    return code;
                }
                FAILED.fetch_add(1, Relaxed);
                static SAID: AtomicBool = AtomicBool::new(false);
                if !SAID.swap(true, Relaxed) {
                    tracing::warn!(
                        "upscaler: Streamline SR evaluate failed; falling back to NGX for this frame (said once)"
                    );
                }
            }
            // Fall through to NGX so a bad Streamline evaluate does not leave the output stale.
        } else {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    "upscaler: Streamline SR was asked for but is not ready; falling back to NGX"
                );
            }
        }
    }
    let Some(ngx) = NGX.get() else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::error!(
                streamline = crate::slsr::backend_streamline(),
                "upscaler: no NGX Super Resolution; Streamline SR did not evaluate and there is no NGX fallback \
                 (said once)"
            );
        }
        FAILED.fetch_add(1, Relaxed);
        return FFX_ERROR;
    };
    // This changes only the NGX render subrect. It stays off by default so
    // the title's full grid-sized render allocation remains the default.
    let title_render = render;
    let render = if crop_padding() {
        crop_grid_padding(render, upscale)
    } else {
        render
    };
    if render != title_render {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::info!(
                title = format_args!("{}x{}", title_render[0], title_render[1]),
                render = format_args!("{}x{}", render[0], render[1]),
                output = format_args!("{}x{}", upscale[0], upscale[1]),
                "DLSS: cropping grid padding past the output aspect (said once)"
            );
        }
    }
    let dispatch = ctx.dispatches.fetch_add(1, Relaxed).wrapping_add(1);
    let mut code = FFX_ERROR;
    let mut ran = false;
    let (title_color, title_depth, title_vectors, title_out, title_reactive) =
        (color, depth, vectors, out, reactive);
    let planes: [f32; 2] = [read(desc, 0x19C), read(desc, 0x1A0)];
    let fov: f32 = read(desc, 0x1A4);
    let depth_inverted = ctx.flags & FFX_DEPTH_INVERTED != 0;
    crate::list::with_state(title_list, |list, state| {
        ran = true;
        let found = (
            input(list, color),
            input(list, depth),
            input(list, vectors),
            output(list, out),
        );
        let (Some(color), Some(depth), Some(vectors), Some(out)) = found else {
            SKIPPED.fetch_add(1, Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    colour = found.0.is_some(),
                    depth = found.1.is_some(),
                    motion_vectors = found.2.is_some(),
                    output = found.3.is_some(),
                    "DLSS: a dispatch recorded nothing; a resource the title named has no host copy (false), and the \
                     output keeps what it had (said once; counted)"
                );
            }
            return;
        };
        let exposure = input(list, exposure);
        if exposure.is_none() {
            NO_EXPOSURE.fetch_add(1, Relaxed);
        }
        let raw = list.list.as_raw();
        let wanted_render = [
            ctx.max_render[0].max(render[0]),
            ctx.max_render[1].max(render[1]),
        ];
        // Ray reconstruction where its guides and the title's camera are
        // there, else Super Resolution. A change of kind is a feature made
        // anew: its history starts over (the camera came or went).
        let rr_inputs = rr_selected.then(|| rr_inputs(render, planes, fov, depth_inverted));
        if let Some(inputs) = &rr_inputs {
            rr_fell_back(inputs.as_ref().err().copied());
        }
        let rr_inputs = rr_inputs.and_then(Result::ok);
        let rr = rr_inputs.is_some();
        // The feature for these sizes, made on this list if it is not yet.
        // NGX's creation records into the list (`make_feature`), failed or
        // not: the list's state is NGX's from then on.
        let mut made_here = false;
        let (feature, old) = {
            let mut slot = ctx.feature.lock().unwrap_or_else(|e| e.into_inner());
            // With no exposure texture the feature finds the exposure.
            let auto_exposure = ctx.flags & FFX_AUTO_EXPOSURE != 0 || exposure.is_none();
            let fits = slot.as_ref().is_some_and(|f| {
                f.output == upscale
                    && render[0] <= f.render[0]
                    && render[1] <= f.render[1]
                    && (f.auto_exposure || !auto_exposure)
                    && f.rr == rr
            });
            let asked = (wanted_render, upscale, auto_exposure, rr);
            let mut refused = ctx.refused.lock().unwrap_or_else(|e| e.into_inner());
            if fits {
                (slot.clone(), None)
            } else if *refused == Some(asked) {
                (None, slot.take())
            } else {
                made_here = true;
                crate::cardzones::own(list, CARD_UPSCALING);
                let made = {
                    let _held = lock();
                    make_feature(ngx, ctx, raw, wanted_render, upscale, auto_exposure, rr)
                };
                *refused = made.is_none().then_some(asked);
                let feature = made.map(Arc::new);
                let old = std::mem::replace(&mut *slot, feature.clone());
                (feature, old)
            }
        };
        // The context's share of a feature replaced goes outside the lock.
        drop(old);
        let Some(feature) = feature else {
            if rr {
                // Super Resolution from the next frame on, not no picture.
                rr_broke("its feature could not be made");
            }
            if made_here {
                // A failed creation may have set heaps, a root signature or
                // a pipeline of NGX's: the title's next draw sets its own.
                state.after_foreign(list);
                crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
            }
            return;
        };
        // The guides, decoded on this list right before the evaluation.
        let guides = match &rr_inputs {
            Some((guides, _)) => match rr_guides(list, guides, render) {
                Ok(outputs) => Some(outputs),
                Err(why) => {
                    // An RR feature without guides is not evaluated: this
                    // frame keeps the last picture, the next ones go to
                    // Super Resolution.
                    rr_broke(why);
                    state.after_foreign(list);
                    crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
                    return;
                }
            },
            None => None,
        };
        let map = Map {
            params: feature.params as *mut Params,
            layout: ngx.layout,
        };
        crate::cardzones::own(list, CARD_UPSCALING);
        let (result, reset) = {
            let _held = lock();
            if feature.history.skipped(dispatch) && !reset {
                // Said for the first few: a release build counts resets nowhere else.
                static SAID: AtomicU64 = AtomicU64::new(0);
                if SAID.fetch_add(1, Relaxed) < 3 {
                    tracing::info!(
                        dispatch,
                        "DLSS: history restarted, the upscaler did not get the dispatch before this one (said 3 times at most)"
                    );
                }
            }
            let reset = feature.history.needs_reset(dispatch, reset);
            if let (Some(outputs), Some((_, camera))) = (&guides, &rr_inputs) {
                map.set_resource(c"DLSS.Input.DiffuseAlbedo", outputs.albedo.as_raw());
                map.set_resource(c"DLSS.Input.SpecularAlbedo", outputs.specular.as_raw());
                // Normals with roughness in their alpha (made packed).
                map.set_resource(c"GBuffer.Normals", outputs.normal_roughness.as_raw());
                let mut kept = feature.camera.lock().unwrap_or_else(|e| e.into_inner());
                *kept = *camera;
                // The feature's own copy: it lives as long as the map.
                let [to_view, to_clip] = &*kept;
                map.set_pointer(c"WorldToViewMatrix", to_view.as_ptr().cast());
                map.set_pointer(c"ViewToClipMatrix", to_clip.as_ptr().cast());
            }
            let bias = input(list, title_reactive);
            map.set_resource(c"Color", color);
            map.set_resource(c"Output", out);
            map.set_resource(c"Depth", depth);
            map.set_resource(c"MotionVectors", vectors);
            map.set_resource(c"ExposureTexture", exposure.unwrap_or(std::ptr::null_mut()));
            map.set_resource(c"Bias.Current.Color", bias.unwrap_or(std::ptr::null_mut()));
            map.set_f32(c"Jitter.Offset.X", jitter[0]);
            map.set_f32(c"Jitter.Offset.Y", jitter[1]);
            map.set_f32(c"MV.Scale.X", if scale[0] == 0.0 { 1.0 } else { scale[0] });
            map.set_f32(c"MV.Scale.Y", if scale[1] == 0.0 { 1.0 } else { scale[1] });
            map.set_i32(c"Reset", i32::from(reset));
            map.set_f32(c"Sharpness", 0.0);
            map.set_u32(c"DLSS.Render.Subrect.Dimensions.Width", render[0]);
            map.set_u32(c"DLSS.Render.Subrect.Dimensions.Height", render[1]);
            map.set_f32(
                c"DLSS.Pre.Exposure",
                if pre_exposure == 0.0 {
                    1.0
                } else {
                    pre_exposure
                },
            );
            map.set_f32(c"DLSS.Exposure.Scale", 1.0);
            map.set_f32(c"FrameTimeDeltaInMsec", frame_ms);
            // SAFETY: an open host list, a live feature and its map.
            let result = unsafe {
                (ngx.evaluate)(
                    raw,
                    feature.handle as *const c_void,
                    map.params,
                    std::ptr::null(),
                )
            };
            feature.history.evaluated(dispatch, result);
            (result, reset)
        };
        // NGX left the list in a state of its own.
        state.after_foreign(list);
        // The list's run needs the feature: released only after it.
        list.hold(Box::new(feature));
        if succeeded(result) {
            EVALUATED.fetch_add(1, Relaxed);
            RECONSTRUCTED.fetch_add(u64::from(rr), Relaxed);
            RESETS.fetch_add(u64::from(reset), Relaxed);
            code = FFX_OK;
            crate::sharpen::record(list, state, out, ctx.flags & FFX_HDR != 0);
            // The frame's depth, motion vectors and camera, for the frame
            // generated at its present.
            crate::dlssfg::dispatched(
                list,
                title_list,
                &crate::dlssfg::Dispatched {
                    depth: title_depth,
                    vectors: title_vectors,
                    render,
                    upscale,
                    vectors_scale: scale,
                    jitter,
                    reset,
                    planes,
                    fov,
                    depth_inverted,
                    vectors_jittered: ctx.flags & FFX_MV_JITTERED != 0,
                    vectors_at_output: ctx.flags & FFX_DISPLAY_RESOLUTION_MV != 0,
                },
            );
        } else if rr {
            rr_broke("an evaluation failed");
        } else {
            once_failed("evaluating", result);
            if fail_fill_enabled() && copy_colour_to_output(list, title_color, title_out) {
                static SAID: AtomicBool = AtomicBool::new(false);
                if !SAID.swap(true, Relaxed) {
                    tracing::warn!(
                        "DLSS: evaluate failed; colour copied to output for this frame (LARP_DLSS_FAIL_FILL)"
                    );
                }
                // Still feed FG inputs so passthrough-quality frames can interpolate.
                crate::dlssfg::dispatched(
                    list,
                    title_list,
                    &crate::dlssfg::Dispatched {
                        depth: title_depth,
                        vectors: title_vectors,
                        render,
                        upscale,
                        vectors_scale: scale,
                        jitter,
                        reset: true,
                        planes,
                        fov,
                        depth_inverted,
                        vectors_jittered: ctx.flags & FFX_MV_JITTERED != 0,
                        vectors_at_output: ctx.flags & FFX_DISPLAY_RESOLUTION_MV != 0,
                    },
                );
                code = FFX_OK;
            }
        }
        crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
    });
    if !ran {
        SKIPPED.fetch_add(1, Relaxed);
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                list = format_args!("{:#x}", title_list as usize),
                "DLSS: a dispatch recorded nothing; the list the title named has no host list, and the output keeps \
                 what it had (said once; counted)"
            );
        }
    }
    code
}

/// Notes why this dispatch is not ray reconstruction's; a line when that
/// changes.
fn rr_fell_back(why: Option<&'static str>) {
    let was = std::mem::replace(
        &mut *RR_FELL_BACK.lock().unwrap_or_else(|e| e.into_inner()),
        why,
    );
    if was != why {
        match why {
            Some(why) => {
                tracing::info!("DLSS Ray Reconstruction: Super Resolution in its place ({why})")
            }
            None => tracing::info!("DLSS Ray Reconstruction: it does the upscaling"),
        }
    }
}

fn rr_broke(why: &'static str) {
    if !RR_BROKEN.swap(true, Relaxed) {
        tracing::warn!(
            "DLSS Ray Reconstruction failed ({why}); DLSS Super Resolution does the upscaling from now on"
        );
    }
}

/// The G-buffer's guide targets and the title's camera (world to view, view
/// to clip) for a `render`-sized dispatch, or why ray reconstruction cannot
/// do it.
fn rr_inputs(
    render: [u32; 2],
    planes: [f32; 2],
    fov: f32,
    depth_inverted: bool,
) -> Result<(crate::gbuffer::Guides, [[[f32; 4]; 4]; 2]), &'static str> {
    if RR_BROKEN.load(Relaxed) {
        return Err("a ray reconstruction call failed earlier in the run");
    }
    if !crate::rrdecode::ready() {
        return Err("the guide decode pass is not made (yet)");
    }
    let guides = crate::gbuffer::guides(render)?;
    let camera = crate::dlssfg::camera_matrices(planes, fov, depth_inverted)
        .ok_or("no title camera that fits the dispatch (the camera hook)")?;
    Ok((guides, camera))
}

/// The guides decoded on `list` from the G-buffer's targets.
fn rr_guides(
    list: &crate::host::HostList,
    guides: &crate::gbuffer::Guides,
    render: [u32; 2],
) -> Result<Arc<crate::rrdecode::Outputs>, &'static str> {
    let [albedo, normals, specular] = guides.targets.map(|t| input_resource(list, t));
    let (Some(albedo), Some(normals), Some(specular)) = (albedo, normals, specular) else {
        return Err("a G-buffer target has no host copy");
    };
    crate::rrdecode::record(
        list,
        [albedo, normals, specular],
        guides.albedo_srgb,
        render,
    )
}

/// 1:1 colour copy for OWN + frame generation: no NGX / FSR evaluate.
fn dispatch_passthrough(
    ctx: &Context,
    title_list: This,
    color: This,
    depth: This,
    vectors: This,
    out: This,
    jitter: [f32; 2],
    scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    reset: bool,
    planes: [f32; 2],
    fov: f32,
) -> u32 {
    const COPY_SOURCE: u32 = 0x400;
    const COPY_DEST: u32 = 0x800;
    let mut code = FFX_ERROR;
    let mut ran = false;
    let (title_depth, title_vectors) = (depth, vectors);
    crate::list::with_state(title_list, |list, state| {
        ran = true;
        let has_color = input_resource(list, color).is_some();
        let has_out = output_resource(list, out).is_some();
        let (Some(src), Some(dst)) = (input_resource(list, color), output_resource(list, out))
        else {
            SKIPPED.fetch_add(1, Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    colour = has_color,
                    output = has_out,
                    "upscaler: FG passthrough recorded nothing; a resource has no host copy (said once)"
                );
            }
            return;
        };
        crate::list::uses(list, color, COPY_SOURCE);
        crate::list::uses(list, out, COPY_DEST);
        if src.as_raw() != dst.as_raw() {
            // SAFETY: host copies in copy states for this list.
            unsafe { list.list.CopyResource(dst, src) };
        }
        state.after_foreign(list);
        crate::dlssfg::dispatched(
            list,
            title_list,
            &crate::dlssfg::Dispatched {
                depth: title_depth,
                vectors: title_vectors,
                render,
                upscale,
                vectors_scale: scale,
                jitter,
                reset,
                planes,
                fov,
                depth_inverted: ctx.flags & FFX_DEPTH_INVERTED != 0,
                vectors_jittered: ctx.flags & FFX_MV_JITTERED != 0,
                vectors_at_output: ctx.flags & FFX_DISPLAY_RESOLUTION_MV != 0,
            },
        );
        code = FFX_OK;
    });
    if !ran {
        SKIPPED.fetch_add(1, Relaxed);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::{
        DLSS_RR, GRID, History, crop_grid_padding, full_grid_size, parse_negate_jitter, rr_selected,
    };

    const NGX_SUCCESS: u32 = 1;
    const NGX_FAIL: u32 = 0xBAD0_0000;

    #[test]
    fn leaving_rr_takes_effect_before_the_context_is_recreated() {
        assert!(rr_selected(true, DLSS_RR));
        assert!(!rr_selected(true, super::DLSS));
        assert!(!rr_selected(true, super::OWN));
        assert!(!rr_selected(true, u32::MAX));
        assert!(!rr_selected(false, DLSS_RR));
    }

    #[test]
    fn passthrough_render_size_keeps_near_full_output() {
        // 1080 is not a multiple of GRID(16) → snap down then clamp to output.
        assert_eq!(full_grid_size(1920, 1080), (1920, 1072));
        assert_eq!(full_grid_size(1920, 1088), (1920, 1088));
        assert_eq!(
            full_grid_size(1919, 1079),
            ((1919 / GRID) * GRID, (1079 / GRID) * GRID)
        );
        assert_eq!(full_grid_size(1, 1), (1, 1));
    }

    #[test]
    fn crop_padding_only_removes_grid_rounding_beyond_output_aspect() {
        assert_eq!(crop_grid_padding([1920, 1088], [3840, 2160]), [1920, 1080]);
        assert_eq!(crop_grid_padding([1536, 656], [2560, 1080]), [1536, 648]);
        assert_eq!(crop_grid_padding([1936, 1080], [3840, 2160]), [1920, 1080]);
        assert_eq!(crop_grid_padding([1920, 1080], [3840, 2160]), [1920, 1080]);
        assert_eq!(crop_grid_padding([1712, 960], [2560, 1440]), [1712, 960]);
        assert_eq!(crop_grid_padding([1000, 576], [2560, 1440]), [1000, 576]);
        assert_eq!(crop_grid_padding([1920, 1200], [3840, 2160]), [1920, 1200]);
        assert_eq!(crop_grid_padding([1920, 1072], [3840, 2160]), [1920, 1072]);
        assert_eq!(crop_grid_padding([0, 1088], [3840, 2160]), [0, 1088]);
        assert_eq!(crop_grid_padding([1920, 1088], [0, 0]), [1920, 1088]);
    }

    #[test]
    fn parse_preset_accepts_letters_and_numbers() {
        use super::{PRESET_M, parse_preset_value};
        assert_eq!(parse_preset_value("M"), 13);
        assert_eq!(parse_preset_value("a"), 1);
        assert_eq!(parse_preset_value("14"), 14);
        assert_eq!(parse_preset_value(" 15 "), 15);
        assert_eq!(parse_preset_value("P"), PRESET_M);
        assert_eq!(parse_preset_value(""), PRESET_M);
        assert_eq!(parse_preset_value("auto"), 255);
        assert_eq!(parse_preset_value(" DEFAULT "), 0);
        assert_eq!(parse_preset_value("0"), 0);
        // Numeric 255 is not an NGX preset; only the explicit local `auto`
        // keyword denotes the internal quality-mode sentinel.
        for invalid in ["16", "99", "255", "4294967295", "-1", "1.5", "KL"] {
            assert_eq!(parse_preset_value(invalid), PRESET_M, "{invalid}");
            assert_eq!(super::parse_preset(invalid), Err(invalid));
        }
        assert_eq!(super::parse_preset(" z "), Err("z"));
    }

    #[test]
    fn auto_preset_follows_the_quality_mode() {
        use super::{auto_preset, preset_name};
        for quality in [5, 2, 1, 4] {
            assert_eq!(preset_name(auto_preset(quality)), "K", "{quality}");
        }
        assert_eq!(preset_name(auto_preset(0)), "M");
        assert_eq!(preset_name(auto_preset(3)), "L");
    }

    #[test]
    fn perf_quality_buckets_match_common_ratios() {
        use super::{UpscaleBucket, perf_quality, upscale_bucket};
        assert_eq!(upscale_bucket(1.0), UpscaleBucket::Dlaa);
        assert_eq!(upscale_bucket(0.77), UpscaleBucket::UltraQuality);
        assert_eq!(upscale_bucket(1280.0 / 1920.0), UpscaleBucket::MaxQuality);
        assert_eq!(upscale_bucket(0.58), UpscaleBucket::Balanced);
        assert_eq!(upscale_bucket(0.5), UpscaleBucket::MaxPerf);
        assert_eq!(upscale_bucket(0.33), UpscaleBucket::UltraPerf);
        assert_eq!(perf_quality(1.0), 5);
        assert_eq!(perf_quality(0.77), 4);
        assert_eq!(perf_quality(1280.0 / 1920.0), 2);
        assert_eq!(perf_quality(0.58), 1);
        assert_eq!(perf_quality(0.5), 0);
        assert_eq!(perf_quality(0.33), 3);
    }

    #[test]
    fn negate_jitter_flag_trims_environment_whitespace() {
        assert!(parse_negate_jitter(Some("negate")));
        assert!(parse_negate_jitter(Some(" negate \r\n")));
        assert!(!parse_negate_jitter(None));
        assert!(!parse_negate_jitter(Some("")));
        assert!(!parse_negate_jitter(Some("on")));
        assert!(!parse_negate_jitter(Some("negated")));
    }

    #[test]
    fn negate_jitter_word_ignores_case() {
        assert!(parse_negate_jitter(Some("NEGATE")));
        assert!(parse_negate_jitter(Some(" Negate\r")));
    }

    #[test]
    fn a_missed_dispatch_resets_history_once() {
        let history = History::default();
        assert!(history.needs_reset(1, false));
        history.evaluated(1, NGX_SUCCESS);
        assert!(!history.needs_reset(2, false));
        // Dispatch 2 has no host list or input, so NGX never sees it.
        assert!(history.needs_reset(3, false));
        history.evaluated(3, NGX_SUCCESS);
        assert!(!history.needs_reset(4, false));
    }

    #[test]
    fn a_failed_camera_cut_is_retried_on_the_next_evaluation() {
        let history = History::default();
        history.evaluated(1, NGX_SUCCESS);
        assert!(history.needs_reset(2, true));
        history.evaluated(2, NGX_FAIL);
        assert!(history.needs_reset(3, false));
        history.evaluated(3, NGX_FAIL);
        assert!(history.needs_reset(4, false));
        history.evaluated(4, NGX_SUCCESS);
        assert!(!history.needs_reset(5, false));
        assert!(History::default().needs_reset(5, false));
    }

    #[test]
    fn only_a_history_a_dispatch_does_not_follow_counts_as_skipped() {
        let history = History::default();
        // A new feature and one whose evaluation failed have no history to skip from.
        assert!(!history.skipped(1));
        history.evaluated(1, NGX_SUCCESS);
        assert!(!history.skipped(2));
        assert!(history.skipped(3));
        history.evaluated(3, NGX_FAIL);
        assert!(!history.skipped(4));
    }
}

/// The report's line (diagnostics builds): what was counted since the last.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    if NGX.get().is_none()
        && !crate::fsr::ready(crate::ffx::Library::Amd)
        && !crate::fsr::ready(crate::ffx::Library::Ditto)
    {
        return;
    }
    let per = |v: &AtomicU64| v.swap(0, Relaxed) as f64 / frames;
    let jitter = JITTER.lock().unwrap_or_else(|e| e.into_inner()).take();
    let jitter = jitter.map_or("none".to_owned(), |j| {
        format!("x {:.3}..{:.3}, y {:.3}..{:.3}", j[0], j[1], j[2], j[3])
    });
    let s: Vec<u32> = SIZES.iter().map(|v| v.load(Relaxed)).collect();
    let pre = PRE_EXPOSURE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    let pre = pre.map_or("none".to_owned(), |(p, bad)| {
        format!("{}..{}, {bad} not finite", p[0], p[1])
    });
    let fsr = crate::fsr::report(frames);
    tracing::debug!(
        "  upscaler (LARP_UPSCALER) per frame: DLSS {:.2} evaluated ({:.2} by Ray Reconstruction), {:.2} failed, {:.2} resets, {:.2} dispatches \
         with nothing recorded (no host list or resource), {:.2} without an exposure texture; {fsr}; queries {:.2} \
         phase counts, {:.2} jitters, {:.2} memory, {:.2} other; jitter passed {jitter}; pre-exposure passed {pre}; \
         last render {}x{}, output {}x{}; since the start {} DLSS features made, {} released, {} mode picks answered \
         with FidelityFX",
        per(&EVALUATED),
        per(&RECONSTRUCTED),
        per(&FAILED),
        per(&RESETS),
        per(&SKIPPED),
        per(&NO_EXPOSURE),
        per(&QUERIES[0]),
        per(&QUERIES[1]),
        per(&QUERIES[2]),
        per(&QUERIES[3]),
        s[0],
        s[1],
        s[2],
        s[3],
        CREATED.load(Relaxed),
        RELEASED.load(Relaxed),
        FORCED.load(Relaxed),
    );
}
