//! Optional DLSS Super Resolution through NVIDIA Streamline (`sl.dlss`).
//!
//! Default remains direct NGX in [`crate::dlss`]. Enable with
//! `LARP_SR_BACKEND=streamline` (or F10 `sr_backend`) when Streamline is
//! loaded with `sl.dlss.dll`. Frame generation stays on [`crate::slfg`] /
//! [`crate::dlssfg`] independently.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::core::Interface;

use crate::object::This;
use crate::slfg::abi;

/// Separate from FG's viewport 0 so dual Streamline SR+FG does not share tags.
const VIEWPORT_SR: u32 = 1;
const FFX_OK: u32 = 0;
const FFX_ERROR: u32 = 1;
const FFX_HDR: u32 = 1 << 0;
const FFX_DISPLAY_RESOLUTION_MV: u32 = 1 << 1;
const FFX_MV_JITTERED: u32 = 1 << 2;
const FFX_DEPTH_INVERTED: u32 = 1 << 3;
const FFX_AUTO_EXPOSURE: u32 = 1 << 5;

/// Whether SR is asked to use Streamline (`LARP_SR_BACKEND=streamline` / `sl`).
pub fn backend_streamline() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_SR_BACKEND")
            .ok()
            .as_deref()
            .is_some_and(|v| {
                matches!(
                    larp_core::switch::word_in(
                        "LARP_SR_BACKEND",
                        Some(std::ffi::OsStr::new(v)),
                        &["ngx", "streamline", "sl"]
                    ),
                    Some("streamline" | "sl")
                )
            });
        if on {
            tracing::info!(
                "upscaler: Streamline SR backend asked for (LARP_SR_BACKEND=streamline)"
            );
        }
        on
    })
}

static SR_READY: AtomicBool = AtomicBool::new(false);
static WHY_NOT: OnceLock<String> = OnceLock::new();
/// Consecutive failed Streamline evaluates (cleared on success).
static EVAL_FAILS: AtomicU64 = AtomicU64::new(0);
/// Frames that skipped Streamline while preferring NGX (for periodic probes).
static NGX_PREFERS: AtomicU64 = AtomicU64::new(0);
/// Period counters for [`line`].
static PERIOD_OK: AtomicU64 = AtomicU64::new(0);
static PERIOD_FAIL: AtomicU64 = AtomicU64::new(0);
/// Streamline SR ran without a hooked camera (identity matrices).
static NO_CAMERA: AtomicBool = AtomicBool::new(false);
/// Next expected dispatch index after a successful evaluate (0 = no history).
static NEXT_DISPATCH: AtomicU64 = AtomicU64::new(0);
static DISPATCHES: AtomicU64 = AtomicU64::new(0);
/// Previous camera matrices for temporal reprojection (updated after each success).
static PREV_VIEW: Mutex<Option<SrView>> = Mutex::new(None);
/// Serialises Streamline SR set_options / constants / tags / evaluate. The title
/// can record several upscaler lists at once (`late`); concurrent
/// `slEvaluateFeature` on viewport 1 produced `0xbad00005` floods.
static EVAL: Mutex<()> = Mutex::new(());
/// Monotonic Streamline frame index for SR (not `frame::current()` — that
/// collides when several dispatches share one title frame, yielding
/// `duplicated constants` then failed evaluates).
static SR_FRAME: AtomicU64 = AtomicU64::new(1);
/// Last `slDLSSSetOptions` fingerprint so we do not thrash on every dispatch.
static LAST_OPTIONS: Mutex<Option<(u32, u32, u32, u32, u32, bool, bool)>> = Mutex::new(None);

#[derive(Clone, Copy)]
struct SrView {
    to_clip: abi::Float4x4,
    from_clip: abi::Float4x4,
    to_world: abi::Float4x4,
    from_world: abi::Float4x4,
}

/// Streamline reported DLSS SR feature functions after device hand-over.
pub(crate) fn ready() -> bool {
    SR_READY.load(Acquire)
}

pub(crate) fn set_ready(ok: bool) {
    SR_READY.store(ok, Release);
}

pub(crate) fn set_unavailable(why: String) {
    let _ = WHY_NOT.set(why);
    SR_READY.store(false, Release);
}

/// True after one or more consecutive failed Streamline evaluates.
pub(crate) fn evaluate_failing() -> bool {
    EVAL_FAILS.load(Relaxed) != 0
}

/// Whether Streamline SR has failed enough times that NGX is the preferred fill.
pub(crate) fn preferring_ngx_fallback() -> bool {
    EVAL_FAILS.load(Relaxed) >= 3
}

/// After several consecutive SL SR failures, skip Streamline and let NGX fill
/// until a periodic probe — avoids paying for two evaluates every frame while
/// still recovering if Streamline becomes healthy again.
///
/// Advances the probe counter; call only from the dispatch path (not status).
pub(crate) fn prefer_ngx_this_frame() -> bool {
    const PROBE_EVERY: u64 = 64;
    if !preferring_ngx_fallback() {
        return false;
    }
    // Count skips even when we do not enter [`dispatch`], so probes still advance.
    let n = NGX_PREFERS.fetch_add(1, Relaxed);
    n % PROBE_EVERY != 0
}

/// Menu / status line when Streamline SR was selected.
pub fn status_note() -> Option<String> {
    if !backend_streamline() {
        return None;
    }
    if let Some(why) = WHY_NOT.get() {
        return Some(larp_core::i18n::format(
            "status.sr_streamline_unavailable",
            &[&crate::dlss::unavailable_reason(why)],
        ));
    }
    if !ready() {
        return Some(larp_core::i18n::text("status.sr_streamline_not_ready").to_owned());
    }
    if evaluate_failing() {
        let mut note = larp_core::i18n::text("status.sr_streamline_evaluate_failed").to_owned();
        if preferring_ngx_fallback() {
            note.push(' ');
            note.push_str(larp_core::i18n::text("status.sr_streamline_prefer_ngx"));
        }
        return Some(note);
    }
    let mut note = larp_core::i18n::text("status.sr_streamline_ready").to_owned();
    if NO_CAMERA.load(Relaxed) {
        note.push(' ');
        note.push_str(larp_core::i18n::text("status.sr_streamline_no_camera"));
    }
    Some(note)
}

fn dlss_mode(render: [u32; 2], output: [u32; 2]) -> u32 {
    let ratio = render[0] as f32 / output[0].max(1) as f32;
    match crate::dlss::upscale_bucket(ratio) {
        crate::dlss::UpscaleBucket::Dlaa => abi::DLSS_MODE_DLAA,
        crate::dlss::UpscaleBucket::UltraQuality => abi::DLSS_MODE_ULTRA_QUALITY,
        crate::dlss::UpscaleBucket::MaxQuality => abi::DLSS_MODE_MAX_QUALITY,
        crate::dlss::UpscaleBucket::Balanced => abi::DLSS_MODE_BALANCED,
        crate::dlss::UpscaleBucket::MaxPerf => abi::DLSS_MODE_MAX_PERF,
        crate::dlss::UpscaleBucket::UltraPerf => abi::DLSS_MODE_ULTRA_PERF,
    }
}

fn preset_u32(render: [u32; 2], output: [u32; 2]) -> u32 {
    let quality = crate::dlss::perf_quality(render[0] as f32 / output[0].max(1) as f32);
    crate::dlss::active_preset_for_quality(quality)
}

fn motion_extent(vectors_at_output: bool, render: [u32; 2], upscale: [u32; 2]) -> abi::Extent {
    abi::Extent::sized(if vectors_at_output { upscale } else { render })
}

fn mvec_scale_for(
    scale: [f32; 2],
    vectors_at_output: bool,
    render: [u32; 2],
    upscale: [u32; 2],
) -> [f32; 2] {
    let sx = if scale[0] == 0.0 { 1.0 } else { scale[0] };
    let sy = if scale[1] == 0.0 { 1.0 } else { scale[1] };
    let size = if vectors_at_output { upscale } else { render };
    [sx / size[0].max(1) as f32, sy / size[1].max(1) as f32]
}

fn f4(m: [[f64; 4]; 4]) -> abi::Float4x4 {
    m.map(|row| row.map(|v| v as f32))
}

fn mul4(a: &abi::Float4x4, b: &abi::Float4x4) -> abi::Float4x4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn mul4_chain(mats: &[&abi::Float4x4]) -> abi::Float4x4 {
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    mats.iter().fold(identity, |acc, m| mul4(&acc, m))
}

/// Same composition as FG `View::clip_to_clip_of`: clip→view→world→other view→other clip.
fn clip_to_clip_of(a: &SrView, b: &SrView) -> abi::Float4x4 {
    mul4_chain(&[&a.from_clip, &a.to_world, &b.from_world, &b.to_clip])
}

fn camera_world(
    m: [[f32; 4]; 4],
) -> (
    abi::Float4x4,
    abi::Float4x4,
    [f32; 3],
    [f32; 3],
    [f32; 3],
    [f32; 3],
) {
    let right = [m[0][0], m[0][1], m[0][2]];
    let up = [m[1][0], m[1][1], m[1][2]];
    let back = [m[2][0], m[2][1], m[2][2]];
    let at = [m[3][0], m[3][1], m[3][2]];
    let forward = [-back[0], -back[1], -back[2]];
    let to_world = [
        [right[0], right[1], right[2], 0.0],
        [up[0], up[1], up[2], 0.0],
        [back[0], back[1], back[2], 0.0],
        [at[0], at[1], at[2], 1.0],
    ];
    let dot = |p: [f32; 3], a: [f32; 3]| p[0] * a[0] + p[1] * a[1] + p[2] * a[2];
    let from_world = [
        [right[0], up[0], back[0], 0.0],
        [right[1], up[1], back[1], 0.0],
        [right[2], up[2], back[2], 0.0],
        [-dot(at, right), -dot(at, up), -dot(at, back), 1.0],
    ];
    (to_world, from_world, right, up, forward, at)
}

/// Constants for SR evaluate: prefer the hooked camera; never touch FG's submitted slot.
fn sr_constants(
    jitter: [f32; 2],
    scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    reset: bool,
    depth_inverted: bool,
    vectors_jittered: bool,
    vectors_at_output: bool,
) -> (abi::Constants, SrView) {
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mvec_scale = mvec_scale_for(scale, vectors_at_output, render, upscale);
    let aspect_fallback = render[0].max(1) as f32 / render[1].max(1) as f32;

    let (view, near, far, fov, aspect, right, up, forward, at) = if let Some(cam) =
        crate::dlssfg::camera_now()
    {
        NO_CAMERA.store(false, Relaxed);
        let near = cam.near.min(cam.far).max(1e-4);
        let far = cam.far.max(cam.near).max(near + 1e-3);
        let fov = (cam.fov_degrees.to_radians()).clamp(0.05, 3.0);
        let aspect = if cam.aspect > 0.1 && cam.aspect < 10.0 {
            cam.aspect
        } else {
            aspect_fallback
        };
        let sx = 1.0 / ((fov * 0.5).tan() * aspect);
        let sy = 1.0 / (fov * 0.5).tan();
        let (a, b) = if depth_inverted {
            (near / (far - near), near * far / (far - near))
        } else {
            (far / (near - far), near * far / (near - far))
        };
        let to_clip = f4([
            [sx as f64, 0.0, 0.0, 0.0],
            [0.0, sy as f64, 0.0, 0.0],
            [0.0, 0.0, a as f64, -1.0],
            [0.0, 0.0, b as f64, 0.0],
        ]);
        let from_clip = f4([
            [1.0 / sx as f64, 0.0, 0.0, 0.0],
            [0.0, 1.0 / sy as f64, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0 / b as f64],
            [0.0, 0.0, -1.0, a as f64 / b as f64],
        ]);
        let (to_world, from_world, right, up, forward, at) = camera_world(cam.matrix);
        (
            SrView {
                to_clip,
                from_clip,
                to_world,
                from_world,
            },
            near,
            far,
            fov,
            aspect,
            right,
            up,
            forward,
            at,
        )
    } else {
        if !NO_CAMERA.swap(true, Relaxed) {
            tracing::warn!(
                "Streamline SR: no camera hook; using identity matrices (said once until a camera is seen)"
            );
        }
        (
            SrView {
                to_clip: identity,
                from_clip: identity,
                to_world: identity,
                from_world: identity,
            },
            0.1,
            10000.0,
            1.0,
            aspect_fallback,
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, 0.0],
        )
    };

    let (clip_to_prev, prev_to_clip, force_reset) = {
        let slot = PREV_VIEW.lock().unwrap_or_else(|e| e.into_inner());
        match slot.as_ref() {
            Some(prev) if !reset => (
                clip_to_clip_of(&view, prev),
                clip_to_clip_of(prev, &view),
                false,
            ),
            _ => (identity, identity, true),
        }
    };

    let constants = abi::Constants {
        base: abi::BaseStructure::new(abi::CONSTANTS, 2),
        camera_view_to_clip: view.to_clip,
        clip_to_camera_view: view.from_clip,
        clip_to_lens_clip: identity,
        clip_to_prev_clip: clip_to_prev,
        prev_clip_to_clip: prev_to_clip,
        jitter_offset: jitter,
        mvec_scale,
        camera_pinhole_offset: [0.0, 0.0],
        camera_pos: at,
        camera_up: up,
        camera_right: right,
        camera_fwd: forward,
        camera_near: near,
        camera_far: far,
        camera_fov: fov,
        camera_aspect_ratio: aspect,
        motion_vectors_invalid_value: 0.0,
        depth_inverted: abi::boolean(depth_inverted),
        camera_motion_included: abi::TRUE,
        motion_vectors_3d: abi::FALSE,
        reset: abi::boolean(reset || force_reset),
        orthographic_projection: abi::FALSE,
        motion_vectors_dilated: abi::FALSE,
        motion_vectors_jittered: abi::boolean(vectors_jittered),
        min_relative_linear_depth_object_separation: 40.0,
    };
    (constants, view)
}

fn remember_view(view: SrView) {
    *PREV_VIEW.lock().unwrap_or_else(|e| e.into_inner()) = Some(view);
}

fn clear_clip_history() {
    *PREV_VIEW.lock().unwrap_or_else(|e| e.into_inner()) = None;
    NEXT_DISPATCH.store(0, Relaxed);
}

/// Evaluate DLSS SR through Streamline on the title's upscaler dispatch list.
pub(crate) fn dispatch(
    flags: u32,
    title_list: This,
    color: This,
    depth: This,
    vectors: This,
    exposure: This,
    reactive: This,
    out: This,
    jitter: [f32; 2],
    scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    // Streamline Constants have no FrameTimeDeltaInMsec; NGX sets it on evaluate.
    _frame_ms: f32,
    pre_exposure: f32,
    reset: bool,
    planes: [f32; 2],
    fov: f32,
) -> u32 {
    if !ready() {
        return FFX_ERROR;
    }
    let depth_inverted = flags & FFX_DEPTH_INVERTED != 0;
    let vectors_jittered = flags & FFX_MV_JITTERED != 0;
    let vectors_at_output = flags & FFX_DISPLAY_RESOLUTION_MV != 0;
    let mut code = FFX_ERROR;
    let (title_depth, title_vectors) = (depth, vectors);
    crate::list::with_state(title_list, |list, state| {
        let found = (
            crate::dlss::input_resource(list, color),
            crate::dlss::input_resource(list, depth),
            crate::dlss::input_resource(list, vectors),
            crate::dlss::output_resource(list, out),
        );
        let (Some(color_r), Some(depth_r), Some(vectors_r), Some(out_r)) = found else {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!("Streamline SR: a dispatch missed a host resource (said once)");
            }
            return;
        };
        let exposure_r = crate::dlss::input_resource(list, exposure);
        let reactive_r = crate::dlss::input_resource(list, reactive);
        let auto_exposure = flags & FFX_AUTO_EXPOSURE != 0 || exposure_r.is_none();
        crate::cardzones::own(list, crate::dlss::CARD_UPSCALING);
        let dispatch = DISPATCHES.fetch_add(1, Relaxed).wrapping_add(1);
        let ok = evaluate(
            list.list.as_raw(),
            color_r,
            depth_r,
            vectors_r,
            exposure_r,
            reactive_r,
            out_r,
            jitter,
            scale,
            render,
            upscale,
            pre_exposure,
            auto_exposure,
            flags & FFX_HDR != 0,
            reset,
            depth_inverted,
            vectors_jittered,
            vectors_at_output,
            dispatch,
        );
        state.after_foreign(list);
        if ok {
            crate::sharpen::record(list, state, out_r.as_raw(), flags & FFX_HDR != 0);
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
                    vectors_jittered,
                    vectors_at_output,
                },
            );
            code = FFX_OK;
        }
        crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
    });
    code
}

fn evaluate(
    cmd: *mut c_void,
    color: &ID3D12Resource,
    depth: &ID3D12Resource,
    vectors: &ID3D12Resource,
    exposure: Option<&ID3D12Resource>,
    reactive: Option<&ID3D12Resource>,
    output: &ID3D12Resource,
    jitter: [f32; 2],
    scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    pre_exposure: f32,
    auto_exposure: bool,
    hdr: bool,
    reset: bool,
    depth_inverted: bool,
    vectors_jittered: bool,
    vectors_at_output: bool,
    dispatch: u64,
) -> bool {
    let Some((sl, set_options, evaluate)) = crate::slfg::sr_hooks() else {
        return false;
    };
    let _eval = EVAL.lock().unwrap_or_else(|e| e.into_inner());
    // Own Streamline frame index: `frame::current()` is shared by FG Present and
    // by every late-path SR dispatch in the same title frame → eErrorDuplicatedConstants.
    let frame = SR_FRAME.fetch_add(1, Relaxed).max(1) as u32;
    let Some(token) = crate::slfg::sr_frame_token(frame) else {
        return false;
    };
    let next = NEXT_DISPATCH.load(Relaxed);
    let history_gap = next != 0 && next != dispatch;
    let reset = reset || history_gap;
    if history_gap {
        static SAID: AtomicU64 = AtomicU64::new(0);
        if SAID.fetch_add(1, Relaxed) < 3 {
            tracing::info!(
                dispatch,
                "Streamline SR: history restarted after a skipped dispatch"
            );
        }
        clear_clip_history();
    }

    let mode = dlss_mode(render, upscale);
    let preset = preset_u32(render, upscale);
    let mut options = abi::DlssOptions::new(mode, upscale, preset);
    options.color_buffers_hdr = abi::boolean(hdr);
    options.use_auto_exposure = abi::boolean(auto_exposure);
    options.pre_exposure = if pre_exposure == 0.0 {
        1.0
    } else {
        pre_exposure
    };
    let viewport = abi::ViewportHandle::new(VIEWPORT_SR);
    let fingerprint = (
        mode,
        preset,
        upscale[0],
        upscale[1],
        render[0] ^ (render[1] << 16),
        hdr,
        auto_exposure,
    );
    let need_options = {
        let mut last = LAST_OPTIONS.lock().unwrap_or_else(|e| e.into_inner());
        if *last == Some(fingerprint) {
            false
        } else {
            *last = Some(fingerprint);
            true
        }
    };
    if need_options {
        // SAFETY: Streamline feature function with filled options.
        let code = unsafe { set_options(&viewport, &options) };
        if code != 0 {
            once_sl_fail("slDLSSSetOptions", code);
            *LAST_OPTIONS.lock().unwrap_or_else(|e| e.into_inner()) = None;
            return false;
        }
    }

    let input_state = 0x40u32; // NON_PIXEL_SHADER_RESOURCE
    let output_state = 0x8u32; // UNORDERED_ACCESS
    let mut color_res = crate::slfg::resource_from_texture(color, input_state);
    let mut depth_res = crate::slfg::resource_from_texture(depth, input_state);
    let mut mv_res = crate::slfg::resource_from_texture(vectors, input_state);
    let mut out_res = crate::slfg::resource_from_texture(output, output_state);
    let mut exposure_res = exposure.map(|e| crate::slfg::resource_from_texture(e, input_state));
    let mut reactive_res = reactive.map(|e| crate::slfg::resource_from_texture(e, input_state));
    let extent_in = abi::Extent::sized(render);
    let extent_out = abi::Extent::sized(upscale);
    let extent_mv = motion_extent(vectors_at_output, render, upscale);
    let mut tags = [
        abi::ResourceTag::new(
            &mut color_res,
            abi::BUFFER_SCALING_INPUT_COLOR,
            abi::VALID_UNTIL_EVALUATE,
            extent_in,
        ),
        abi::ResourceTag::new(
            &mut depth_res,
            abi::BUFFER_DEPTH,
            abi::VALID_UNTIL_EVALUATE,
            extent_in,
        ),
        abi::ResourceTag::new(
            &mut mv_res,
            abi::BUFFER_MOTION_VECTORS,
            abi::VALID_UNTIL_EVALUATE,
            extent_mv,
        ),
        abi::ResourceTag::new(
            &mut out_res,
            abi::BUFFER_SCALING_OUTPUT_COLOR,
            abi::VALID_UNTIL_EVALUATE,
            extent_out,
        ),
        // The two optional tags are filled below. They are outside
        // `tag_count` unless their resources are present.
        abi::ResourceTag::new(
            &mut out_res,
            abi::BUFFER_SCALING_OUTPUT_COLOR,
            abi::VALID_UNTIL_EVALUATE,
            extent_out,
        ),
        abi::ResourceTag::new(
            &mut out_res,
            abi::BUFFER_SCALING_OUTPUT_COLOR,
            abi::VALID_UNTIL_EVALUATE,
            extent_out,
        ),
    ];
    let mut tag_count = 4;
    if let Some(ref mut exp) = exposure_res {
        tags[tag_count] = abi::ResourceTag::new(
            exp,
            abi::BUFFER_EXPOSURE,
            abi::VALID_UNTIL_EVALUATE,
            abi::Extent::sized([1, 1]),
        );
        tag_count += 1;
    }
    if let Some(ref mut bias) = reactive_res {
        tags[tag_count] = abi::ResourceTag::new(
            bias,
            abi::BUFFER_BIAS_CURRENT_COLOR_HINT,
            abi::VALID_UNTIL_EVALUATE,
            extent_in,
        );
        tag_count += 1;
    }

    // Built at upscaler dispatch (before present): do not call
    // `dlssfg::for_streamline`, which consumes the submitted FG inputs.
    let (constants, view) = sr_constants(
        jitter,
        scale,
        render,
        upscale,
        reset,
        depth_inverted,
        vectors_jittered,
        vectors_at_output,
    );

    // SAFETY: live token and viewport; Streamline copies what it needs.
    let code = unsafe { (sl.set_constants)(&constants, token, &viewport) };
    // Duplicated = this token already has constants (FG Present or a prior SR
    // attempt). Still tag + evaluate; aborting here left every late list
    // falling through to NGX while sl.dlss kept throwing 0xbad00005.
    if code != 0 && code != abi::RESULT_DUPLICATED_CONSTANTS {
        once_sl_fail("slSetConstants", code);
        return false;
    }
    let code = unsafe {
        (sl.set_tag_for_frame)(
            token,
            &viewport,
            tags.as_ptr(),
            tag_count as u32,
            std::ptr::null_mut(),
        )
    };
    if code != 0 {
        once_sl_fail("slSetTagForFrame", code);
        return false;
    }
    let viewport_input = &viewport.base as *const abi::BaseStructure;
    let inputs = [viewport_input];
    // SAFETY: command list open for recording; feature DLSS and its viewport input are live.
    let code = unsafe {
        evaluate(
            abi::FEATURE_DLSS,
            token,
            inputs.as_ptr(),
            inputs.len() as u32,
            cmd,
        )
    };
    // `RESULT_WARN_OUT_OF_VRAM` (39) is a soft warning: evaluate still wrote
    // the upscale. Treating it as a hard fail made every frame fall through to
    // NGX (double SR cost) → severe FPS drop at 4K+FG (play.log code=39).
    if code != 0 && code != abi::RESULT_WARN_OUT_OF_VRAM {
        once_sl_fail("slEvaluateFeature", code);
        EVAL_FAILS.fetch_add(1, Relaxed);
        PERIOD_FAIL.fetch_add(1, Relaxed);
        NEXT_DISPATCH.store(0, Relaxed);
        clear_clip_history();
        return false;
    }
    if code == abi::RESULT_WARN_OUT_OF_VRAM {
        static SAID: AtomicU64 = AtomicU64::new(0);
        if SAID.fetch_add(1, Relaxed) < 3 {
            tracing::warn!(
                "Streamline SR: out of VRAM warning; keeping SL output (not falling through to NGX)"
            );
        }
    }
    EVAL_FAILS.store(0, Relaxed);
    NGX_PREFERS.store(0, Relaxed);
    PERIOD_OK.fetch_add(1, Relaxed);
    remember_view(view);
    NEXT_DISPATCH.store(dispatch.wrapping_add(1), Relaxed);
    true
}

/// A line for the frame-rate report while Streamline SR was selected.
#[allow(dead_code)] // called from copystat when the diagnostics feature is on
pub(crate) fn line(frames: f64) {
    if !backend_streamline() {
        return;
    }
    let ok = PERIOD_OK.swap(0, Relaxed);
    let fail = PERIOD_FAIL.swap(0, Relaxed);
    if ok + fail == 0 {
        return;
    }
    tracing::debug!(
        ready = ready(),
        failing = evaluate_failing(),
        no_camera = NO_CAMERA.load(Relaxed),
        "  Streamline SR: {:.2} ok, {:.2} failed per title frame (said once each period)",
        ok as f64 / frames.max(1.0),
        fail as f64 / frames.max(1.0),
    );
}

fn once_sl_fail(what: &str, code: i32) {
    static N: AtomicU64 = AtomicU64::new(0);
    if N.fetch_add(1, Relaxed) < 3 {
        tracing::warn!(
            what,
            code,
            name = abi::result_name(code),
            "Streamline SR: call failed (said 3 times at most)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{
        SrView, VIEWPORT_SR, clip_to_clip_of, dlss_mode, motion_extent, mul4, mvec_scale_for,
    };
    use crate::slfg::abi;

    #[test]
    fn mode_buckets_match_perf_quality_ratios() {
        assert_eq!(dlss_mode([1920, 1080], [1920, 1080]), abi::DLSS_MODE_DLAA);
        assert_eq!(
            dlss_mode([1480, 832], [1920, 1080]),
            abi::DLSS_MODE_ULTRA_QUALITY
        ); // ≈0.77
        assert_eq!(
            dlss_mode([1280, 720], [1920, 1080]),
            abi::DLSS_MODE_MAX_QUALITY
        );
        assert_eq!(dlss_mode([960, 540], [1920, 1080]), abi::DLSS_MODE_MAX_PERF);
    }

    #[test]
    fn sr_viewport_differs_from_fg_zero() {
        assert_ne!(VIEWPORT_SR, 0);
    }

    #[test]
    fn motion_extent_follows_display_resolution_flag() {
        let render = [960, 540];
        let upscale = [1920, 1080];
        assert_eq!(
            motion_extent(false, render, upscale),
            abi::Extent::sized(render)
        );
        assert_eq!(
            motion_extent(true, render, upscale),
            abi::Extent::sized(upscale)
        );
    }

    #[test]
    fn mvec_scale_uses_motion_buffer_size() {
        let scale = [1.0, 1.0];
        let render = [960, 540];
        let upscale = [1920, 1080];
        assert_eq!(
            mvec_scale_for(scale, false, render, upscale),
            [1.0 / 960.0, 1.0 / 540.0]
        );
        assert_eq!(
            mvec_scale_for(scale, true, render, upscale),
            [1.0 / 1920.0, 1.0 / 1080.0]
        );
        assert_eq!(
            mvec_scale_for([0.0, 0.0], false, render, upscale),
            [1.0 / 960.0, 1.0 / 540.0]
        );
    }

    /// NGX FG/SR keep FFX raw scales (`0→1`); Streamline divides by buffer size.
    /// Both conventions are intentional — do not “unify” without a ghosting repro.
    #[test]
    fn streamlines_mvec_scale_is_not_the_raw_ffx_scale() {
        let ffx = [1.0_f32, 1.0];
        let sl = mvec_scale_for(ffx, false, [960, 540], [1920, 1080]);
        assert_ne!(sl, ffx);
        assert!((sl[0] - 1.0 / 960.0).abs() < 1e-6);
    }

    #[test]
    fn mul4_identity_left() {
        let id = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let m = [
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 4.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        assert_eq!(mul4(&id, &m), m);
    }

    #[test]
    fn clip_to_clip_of_identity_views_is_identity() {
        let id = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let view = SrView {
            to_clip: id,
            from_clip: id,
            to_world: id,
            from_world: id,
        };
        assert_eq!(clip_to_clip_of(&view, &view), id);
    }
}
