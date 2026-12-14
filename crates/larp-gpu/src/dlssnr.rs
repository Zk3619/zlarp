//! Native DLSS 5 Neural Rendering (`DLSS-NR`, NGX Feature `18`) integration.
//!
//! Runs post-tonemap on display-encoded SDR frames right before frame
//! generation or presentation. Each pass is placed by its `include_hud`
//! (`after_sr`, the default: the upscaled pre-HUD picture, the HUD laid back
//! over its result; or `before_fg`: the HUD goes through the network too),
//! reusing `crate::dlssfg`'s captured render-resolution depth and motion
//! vectors.
//!
//! HDR10 (`LARP_HDR=1`): without the bridge NR reads PQ/BT.2020 codes as SDR.
//! With `LARP_DLSS_NR_HDR=1` (`hdr_bridge` in `dlss5.ini`; off by default) the
//! picture is tone-mapped to SDR for NR and only NR's change is brought back
//! in linear light ([`bridge`]).
//!
//! External seam (4 call sites):
//! - `apps/larp/src/run.rs` -> [`prepare`]
//! - `crates/larp-gpu/src/dlssfg.rs` & `hudless.rs` -> [`active`], [`apply`], [`before_resize`]
//! - `crates/larp-gpu/src/host.rs` -> [`apply`], [`before_resize`]
//! - `crates/larp-gpu/src/overlay/perf.rs` -> [`perf_line`]

// The Rust copy of the bridge's shader math is only run by the tests.
#[cfg_attr(not(test), allow(dead_code))]
mod bridge;
pub mod config;
pub(crate) mod runtime;
mod shaders;
mod timing;

use std::any::Any;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use crate::dlss::{Map, Params, succeeded};
use crate::host::{Host, transition};

use self::config::{
    BlendMode, BuildKey, ColorFormat, Config, DepthMode, MAX_PASSES, MaskBlend, MvecMode, Preset,
    Style,
};
use self::runtime::{DiscoveredDll, Runtime};

const FAILURES_TO_DISABLE: u32 = 3;

/// Startup readiness discovered by [`prepare`].
struct Prepared {
    dll: Option<DiscoveredDll>,
    /// Driver `_nvngx.dll` already reports Feature 18 available.
    official: bool,
    summary: String,
}

static PREPARED: OnceLock<Prepared> = OnceLock::new();
/// True once [`prepare`] confirms either official NGX Feature 18 or a usable
/// `nvngx_dlssnr.dll` exists on disk.
static READY: AtomicBool = AtomicBool::new(false);
/// Circuit-breaker flag (set after `FAILURES_TO_DISABLE` consecutive evaluate
/// failures; cleared when the user toggles DLSS 5 off->on or sets `force_rebuild`).
static TRIPPED: AtomicBool = AtomicBool::new(false);

static EVALUATED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

/// Called once at startup after `crate::dlss::prepare()`. Never downloads any
/// binary, never calls `LoadLibraryExW`, and allocates no GPU resources until
/// the user explicitly enables DLSS 5, keeping `dlss_nr = off` zero-cost.
pub fn prepare(data_dir: Option<&Path>) -> String {
    let cfg = config::store().snapshot();
    let official_available = runtime::probe_official_ngx().unwrap_or(false);
    let dll = runtime::discover_dll(cfg.dll_path.as_deref(), data_dir).and_then(|path| {
        match runtime::inspect_dll(&path) {
            Ok(info) => Some(info),
            Err(why) => {
                tracing::warn!("dlssnr: {why}");
                None
            }
        }
    });

    // READY must match what Runtime::open will accept. An unverified DLL with
    // allow_unverified=off is kept for the status line, but must not arm
    // active()/F11 — otherwise enable trips init_failed and stays dead.
    let usable = dll_is_usable(official_available, dll.as_ref(), cfg.allow_unverified);
    READY.store(usable, Ordering::Relaxed);

    let summary = match (official_available, &dll) {
        (true, _) => "ready (official driver NGX Feature 18)".to_owned(),
        (false, Some(info))
            if info.build == runtime::KnownBuild::Unknown && !cfg.allow_unverified =>
        {
            format!(
                "refused by default (unverified SHA-256 {}… at {}; set allow_unverified=on in dlss5.ini to allow)",
                &info.sha256[..12],
                info.path.display()
            )
        }
        (false, Some(info)) => format!(
            "ready (direct compat: {}, SHA-256 {}…, {})",
            info.build.label(),
            &info.sha256[..12],
            info.path.display()
        ),
        (false, None) => {
            let hint = data_dir
                .map(|d| {
                    d.join("runtime")
                        .join("nvngx_dlssnr.dll")
                        .display()
                        .to_string()
                })
                .unwrap_or_else(|| "LarpData\\runtime\\nvngx_dlssnr.dll".to_owned());
            format!(
                "unavailable (place openNR 310.9.16 nvngx_dlssnr.dll at {hint} or set LARP_DLSS_NR_PATH)"
            )
        }
    };

    tracing::info!(
        official_available,
        ready = usable,
        dll = dll.as_ref().map(|d| d.path.display().to_string()),
        sha256 = dll.as_ref().map(|d| d.sha256.as_str()),
        "dlssnr: {summary}"
    );
    let _ = PREPARED.set(Prepared {
        dll,
        official: official_available,
        summary: summary.clone(),
    });
    summary
}

/// Registers the `dlss5.ini` path beside `settings.ini` for 1 Hz hot-reload.
pub fn set_settings_path(settings_path: &Path) {
    let ini = config::default_ini_path(settings_path);
    config::store().set_ini_path(ini);
}

/// Fast lock-free predicate for hot paths (`dlssfg::dispatched`, `hudless::wanted`, `present`).
#[inline]
pub fn active() -> bool {
    READY.load(Ordering::Relaxed) && !TRIPPED.load(Ordering::Relaxed) && config::enabled_fast()
}

pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}

// ---------- Live F10 / settings.ini / hotkey controls ----------

fn update_live(f: impl FnOnce(&mut Config)) {
    let mut s = config::store();
    s.update(Instant::now(), f);
    if s.snapshot().enabled {
        s.ensure_template();
    }
}

pub fn ask_enabled(on: bool) {
    if !on {
        TRIPPED.store(false, Ordering::Relaxed);
        timing::clear();
    } else {
        // Retry LoadLibrary after allow_unverified / a fixed DLL path: a prior
        // refuse must not stick for the whole process.
        if TRIPPED.swap(false, Ordering::Relaxed) {
            tracing::info!("dlssnr: re-armed after previous error");
        }
        clear_session_init_failed();
        refresh_ready();
    }
    update_live(|c| c.enabled = on);
}

fn dll_is_usable(
    official_available: bool,
    dll: Option<&runtime::DiscoveredDll>,
    allow_unverified: bool,
) -> bool {
    official_available
        || dll.is_some_and(|info| info.build != runtime::KnownBuild::Unknown || allow_unverified)
}

#[cfg(test)]
#[test]
fn unverified_dll_is_not_ready_until_allow_unverified() {
    let unknown = runtime::DiscoveredDll {
        path: std::path::PathBuf::from("nvngx_dlssnr.dll"),
        sha256: "A8A237A967469C455A84654932B513AB656FBAA1E0C44504B1E1BF0890F902B8".into(),
        build: runtime::KnownBuild::Unknown,
    };
    assert!(!dll_is_usable(false, Some(&unknown), false));
    assert!(dll_is_usable(false, Some(&unknown), true));
    assert!(dll_is_usable(true, Some(&unknown), false));
    assert!(!dll_is_usable(false, None, true));
}

/// Recompute [`READY`] from the prepared discovery + current `allow_unverified`.
pub(crate) fn refresh_ready() {
    let Some(prep) = PREPARED.get() else {
        return;
    };
    let allow = config::store().snapshot().allow_unverified;
    let usable = dll_is_usable(prep.official, prep.dll.as_ref(), allow);
    let was = READY.swap(usable, Ordering::Relaxed);
    if was != usable {
        tracing::info!(
            ready = usable,
            allow_unverified = allow,
            "dlssnr: readiness updated"
        );
    }
}

/// `dlss5.ini` flipped `allow_unverified` (or force_rebuild): clear a stuck
/// refuse and re-arm so the next enable/present can LoadLibrary again.
pub(crate) fn on_trust_or_rebuild_changed() {
    clear_session_init_failed();
    TRIPPED.store(false, Ordering::Relaxed);
    refresh_ready();
}

fn clear_session_init_failed() {
    if let Some(session) = lock_session().as_mut() {
        session.init_failed = false;
    }
}

/// Advances `dlss5.ini` / rebuild debounce even when NR is not evaluating
/// this frame (so Off-time edits and settle windows are not stuck).
pub(crate) fn poll_config() {
    config::store().poll(Instant::now());
}

pub fn toggle() -> bool {
    let next = !config::store().snapshot().enabled;
    ask_enabled(next);
    tracing::info!(enabled = next, "dlssnr: toggled live (F11)");
    next
}

pub fn cycle_split() -> f32 {
    let mut next = 0.0;
    update_live(|c| {
        next = if c.compare_split > 0.05 { 0.0 } else { 0.5 };
        c.compare_split = next;
    });
    tracing::info!(
        compare_split = next,
        "dlssnr: split-screen A/B toggled (Ctrl+F11)"
    );
    next
}

pub fn ask_preset(code: u32) {
    update_live(|c| c.preset = Preset::from_code(code));
}

pub fn ask_edit_layer(layer: u32) {
    update_live(|c| {
        // F10 shows 1..3; accept 0..2 as well.
        c.edit_layer = if (1..=MAX_PASSES).contains(&layer) {
            layer - 1
        } else {
            layer.min(MAX_PASSES - 1)
        };
    });
}

/// `layer` is 0-based (`0..MAX_PASSES`): `on` puts the HUD in the pass's
/// picture (`before_fg`), off leaves it on the pre-HUD picture (`after_sr`).
pub fn ask_include_hud_on(layer: u32, on: bool) {
    with_layer(layer, |l| l.include_hud = on);
}

/// `layer` is 0-based (`0..MAX_PASSES`).
fn with_layer(layer: u32, f: impl FnOnce(&mut config::LayerTune)) {
    update_live(|c| {
        let i = layer.min(MAX_PASSES - 1) as usize;
        f(&mut c.layers[i]);
    });
}

pub fn ask_style(code: u32) {
    ask_style_on(0, code);
}

pub fn ask_style_on(layer: u32, code: u32) {
    with_layer(layer, |l| l.style = Style::from_code(code));
}

pub fn ask_intensity(v: f64) {
    ask_intensity_on(0, v);
}

pub fn ask_intensity_on(layer: u32, v: f64) {
    with_layer(layer, |l| l.intensity = (v as f32).clamp(0.0, 2.0));
}

pub fn ask_local_tone(v: f64) {
    ask_local_tone_on(0, v);
}

pub fn ask_local_tone_on(layer: u32, v: f64) {
    with_layer(layer, |l| l.local_tone = (v as f32).clamp(0.0, 2.0));
}

pub fn ask_local_structure(v: f64) {
    ask_local_structure_on(0, v);
}

pub fn ask_local_structure_on(layer: u32, v: f64) {
    with_layer(layer, |l| l.local_structure = (v as f32).clamp(0.0, 2.0));
}

pub fn ask_auto_mask(on: bool) {
    ask_auto_mask_on(0, on);
}

pub fn ask_auto_mask_on(layer: u32, on: bool) {
    with_layer(layer, |l| l.auto_mask = on);
}

pub fn ask_skin_structure(v: f64) {
    ask_skin_structure_on(0, v);
}

pub fn ask_skin_structure_on(layer: u32, v: f64) {
    with_layer(layer, |l| {
        let f = v as f32;
        l.skin_structure = if f < 0.0 { -1.0 } else { f.clamp(0.0, 2.0) };
    });
}

pub fn ask_mask_blend(code: u32) {
    update_live(|c| c.mask_blend = MaskBlend::from_code(code));
}

pub fn ask_passes(count: u32) {
    update_live(|c| {
        c.passes = count.clamp(1, MAX_PASSES);
        c.edit_layer = c.edit_layer.min(c.passes.saturating_sub(1));
    });
}

pub fn ask_blend_mode(code: u32) {
    update_live(|c| c.blend_mode = BlendMode::from_code(code));
}

pub fn ask_mix_amount(v: f64) {
    update_live(|c| c.mix_amount = (v as f32).clamp(0.0, 1.0));
}

pub fn ask_depth_mode(code: u32) {
    update_live(|c| c.depth_mode = DepthMode::from_code(code));
}

pub fn ask_mvec_mode(code: u32) {
    update_live(|c| c.mvec_mode = MvecMode::from_code(code));
}

pub fn ask_compare_split(v: f64) {
    update_live(|c| c.compare_split = (v as f32).clamp(0.0, 1.0));
}

fn rr_active() -> bool {
    crate::dlss::upscaler() == crate::dlss::DLSS_RR
}

/// Status string for the `F10` settings menu help area.
pub fn status() -> String {
    let cfg = config::store().snapshot();
    if TRIPPED.load(Ordering::Relaxed) {
        return "DLSS 5 stopped after errors (see play.log; toggle Off/On to retry)".to_owned();
    }
    let Some(prep) = PREPARED.get() else {
        return "DLSS 5: not initialized".to_owned();
    };
    if !READY.load(Ordering::Relaxed) {
        return format!("DLSS 5: {}", prep.summary);
    }
    if !cfg.enabled {
        return format!("DLSS 5 off — {} (F11 toggles live)", prep.summary);
    }
    if lock_session().as_ref().is_some_and(|s| s.init_failed) {
        return format!(
            "DLSS 5 on but runtime failed — {} (see play.log; fix DLL / allow_unverified, then toggle Off/On)",
            prep.summary
        );
    }
    let gpu = timing::eval_ms()
        .map(|ms| format!(", {ms:.2} ms GPU"))
        .unwrap_or_default();
    let delta = timing::delta_pct()
        .map(|d| format!(", delta {d:.2}%"))
        .unwrap_or_default();
    let split = if cfg.compare_split > 0.01 {
        format!(", split {}%", (cfg.compare_split * 100.0).round() as u32)
    } else {
        String::new()
    };
    let rr = if rr_active() {
        if cfg.stack_with_rr {
            ", RR+engine MV"
        } else {
            ", RR+zero MV"
        }
    } else {
        ""
    };
    let edit = cfg.edit();
    format!(
        "DLSS 5 active: Preset {}, L{} {}, {}%{}{}{}{}{}",
        cfg.preset.short_name(),
        cfg.edit_layer + 1,
        edit.style.short_name(),
        (edit.intensity * 100.0).round() as u32,
        if cfg.passes > 1 {
            format!(" ({}x)", cfg.passes.clamp(1, MAX_PASSES))
        } else {
            String::new()
        },
        rr,
        split,
        gpu,
        delta
    )
}

/// Concise 1-line string for the `F9` performance overlay (`None` when inactive).
pub(crate) fn perf_line() -> Option<String> {
    if !active() {
        return None;
    }
    let cfg = config::store().snapshot();
    let edit = cfg.edit();
    let pct = (edit.intensity * 100.0).round() as u32;
    let ms = match (timing::eval_ms(), timing::total_ms()) {
        (Some(e), Some(t)) => format!("{e:.1}/{t:.1} ms"),
        (Some(e), None) => format!("{e:.1} ms"),
        _ => "warming".to_owned(),
    };
    let delta = timing::delta_pct()
        .map(|d| format!("  d={d:.2}%"))
        .unwrap_or_default();
    Some(format!(
        "{}/L{}/{} {}%  {ms}{delta}",
        cfg.preset.short_name(),
        cfg.edit_layer + 1,
        edit.style.short_name(),
        pct
    ))
}

// ---------- GPU Feature, Surface Pool, and Per-Frame Orchestration ----------

/// Guide buffers forwarded from the frame's upscaler dispatch (if captured).
pub(crate) struct Guides<'a> {
    pub depth: &'a ID3D12Resource,
    pub vectors: &'a ID3D12Resource,
    pub render: [u32; 2],
    pub vectors_size: [u32; 2],
    pub vectors_scale: [f32; 2],
    pub depth_inverted: bool,
    pub reset: bool,
}

/// Result of [`apply`]: caller keeps `keep_alive` until its command list fence
/// completes on the GPU.
pub(crate) struct Applied {
    /// Enhanced picture (in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`):
    /// the pre-HUD frame, or the frame with the HUD when a pass included it.
    pub bare: ID3D12Resource,
    /// Enhanced frame with untouched HUD re-composited (only when `shown_with_hud`
    /// differed from `bare_in` and no pass included the HUD; in
    /// `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`).
    pub with_hud: Option<ID3D12Resource>,
    /// Fence-retirable guard holding textures & feature handles used on `list`.
    pub keep_alive: Box<dyn Any + Send>,
}

struct NrFeature {
    runtime: Arc<Runtime>,
    handles: Vec<(usize, usize)>, // (handle, params) per pass
    size: [u32; 2],
    build: BuildKey,
    rebuild_epoch: u64,
}

// SAFETY: NGX handles & params are accessed exclusively under `crate::dlss::lock()`.
unsafe impl Send for NrFeature {}
unsafe impl Sync for NrFeature {}

impl Drop for NrFeature {
    fn drop(&mut self) {
        for (handle, params) in self.handles.drain(..) {
            self.runtime.release_feature(handle);
            let _held = crate::dlss::lock();
            self.runtime.destroy_params(params as *mut Params);
        }
    }
}

struct Surfaces {
    size: [u32; 2],
    nr_format: DXGI_FORMAT,
    out_format: DXGI_FORMAT,
    /// Ping-pong textures for NR input/output (at rest in `NON_PIXEL_SHADER_RESOURCE`).
    nr_a: ID3D12Resource,
    nr_b: ID3D12Resource,
    /// Optional constant `ControlMask` (`R8G8B8A8_UNORM`, at rest in `NON_PIXEL_SHADER_RESOURCE`).
    mask: ID3D12Resource,
    /// Zeroed fallback guide textures (`64x64`) so `DLSSNR.Depth` and `DLSSNR.MVec`
    /// are never passed as `NULL` (menus, loading screens, or `depth=off`/`mvec=off`).
    zero_depth: ID3D12Resource,
    zero_mvec: ID3D12Resource,
    /// Double-buffered resolved outputs (at rest in `NON_PIXEL_SHADER_RESOURCE`).
    out_bare: [ID3D12Resource; 2],
    out_hud: [ID3D12Resource; 2],
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Surfaces {}
unsafe impl Sync for Surfaces {}

struct Session {
    runtime: Option<Arc<Runtime>>,
    init_failed: bool,
    feature: Option<Arc<NrFeature>>,
    surfaces: Option<Arc<Surfaces>>,
    timer: Option<timing::GpuTimer>,
    next_out: usize,
    last_eval_epoch: u64,
    last_log: Instant,
    failures: u32,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// Serialises Direct/`openNR` EvaluateFeature calls only (not NGX core). Kept separate
/// from [`crate::dlss::lock`] so late presents do not stall on DLSS/RR evaluate.
static DIRECT_EVAL: Mutex<()> = Mutex::new(());

fn lock_session() -> std::sync::MutexGuard<'static, Option<Session>> {
    SESSION.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether NR needs captured engine depth / MVs this frame (else zero guides).
/// When false and NR is the only consumer, [`crate::dlssfg::dispatched`] skips the copies.
#[inline]
pub(crate) fn wants_engine_guides() -> bool {
    if !active() {
        return false;
    }
    // Fast path when ini already says neither depth nor MV; RR zero-MV may still
    // need depth — fall through to a snapshot only when guides might be wanted.
    if !config::wants_guides_fast() {
        return false;
    }
    let cfg = config::store().snapshot();
    cfg.wants_engine_guides(rr_active())
}

fn make_uav_texture(size: [u32; 2], format: DXGI_FORMAT) -> Option<ID3D12Resource> {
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
    crate::dlssfg::texture(&desc, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)
}

fn make_zero_guide(format: DXGI_FORMAT) -> Option<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: 64,
        Height: 64,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Flags: D3D12_RESOURCE_FLAG_NONE,
        ..Default::default()
    };
    crate::dlssfg::texture(&desc, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)
}

impl Surfaces {
    fn new(size: [u32; 2], nr_format: DXGI_FORMAT, out_format: DXGI_FORMAT) -> Option<Self> {
        Some(Self {
            size,
            nr_format,
            out_format,
            nr_a: make_uav_texture(size, nr_format)?,
            nr_b: make_uav_texture(size, nr_format)?,
            mask: make_uav_texture(size, DXGI_FORMAT_R8G8B8A8_UNORM)?,
            zero_depth: make_zero_guide(DXGI_FORMAT_R32_FLOAT)?,
            zero_mvec: make_zero_guide(DXGI_FORMAT_R16G16_FLOAT)?,
            out_bare: [
                make_uav_texture(size, out_format)?,
                make_uav_texture(size, out_format)?,
            ],
            out_hud: [
                make_uav_texture(size, out_format)?,
                make_uav_texture(size, out_format)?,
            ],
        })
    }
}

fn set_model_tuning(map: &Map, cfg: &Config, pass_idx: usize) {
    let layer = cfg.layer(pass_idx);
    map.set_f32(c"DLSSNR.Intensity", layer.intensity);
    map.set_u32(c"DLSSNR.Style", layer.style as u32);
    map.set_f32(c"DLSSNR.LocalToneStrength", layer.local_tone);
    map.set_f32(c"DLSSNR.LocalStructureStrength", layer.local_structure);
    map.set_f32(c"DLSSNR.SkinStructureStrength", layer.skin_structure);
    map.set_u32(c"DLSSNR.UseAutoMask", u32::from(layer.auto_mask));
}

fn create_nr_feature(
    runtime: &Arc<Runtime>,
    list: &ID3D12GraphicsCommandList,
    size: [u32; 2],
    cfg: &Config,
    build: BuildKey,
    rebuild_epoch: u64,
) -> Result<NrFeature, String> {
    let passes = build.passes.clamp(1, MAX_PASSES) as usize;
    let mut handles = Vec::with_capacity(passes);
    for pass_idx in 0..passes {
        let _held = crate::dlss::lock();
        let map = runtime.allocate_params()?;
        // `nvngx_dlssnr.dll` 310.9.16 latches all tuning parameters at CreateFeature(18)
        // time (see OptiScaler DlssNr_Proxy.cpp); every key must be populated BEFORE create.
        map.set_u32(c"CreationNodeMask", 1);
        map.set_u32(c"VisibilityNodeMask", 1);
        map.set_u32(c"Width", size[0]);
        map.set_u32(c"Height", size[1]);
        map.set_u32(c"OutWidth", size[0]);
        map.set_u32(c"OutHeight", size[1]);
        map.set_u32(c"DLSSNR.Enabled", 1);
        map.set_u32(c"DLSSNR.Width", size[0]);
        map.set_u32(c"DLSSNR.Height", size[1]);
        map.set_u32(c"DLSSNR.Hint.Render.Preset", build.preset as u32);
        map.set_f32(c"DLSSNR.ScalingRatio", 1.0);
        set_model_tuning(&map, cfg, pass_idx);
        map.set_u32(c"DLSSNR.UICorrection", 1);
        map.set_resource(c"DLSSNR.ControlMask", std::ptr::null_mut());
        map.set_resource(c"DLSSNR.UI", std::ptr::null_mut());
        map.set_resource(c"DLSSNR.UIAlpha", std::ptr::null_mut());
        map.set_resource(c"DLSSNR.Backbuffer", std::ptr::null_mut());
        for zero_key in [
            c"DLSSNR.UISubrectBaseX",
            c"DLSSNR.UISubrectBaseY",
            c"DLSSNR.UISubrectWidth",
            c"DLSSNR.UISubrectHeight",
            c"DLSSNR.UIAlphaSubrectBaseX",
            c"DLSSNR.UIAlphaSubrectBaseY",
            c"DLSSNR.UIAlphaSubrectWidth",
            c"DLSSNR.UIAlphaSubrectHeight",
            c"DLSSNR.BackbufferSubrectBaseX",
            c"DLSSNR.BackbufferSubrectBaseY",
            c"DLSSNR.BackbufferSubrectWidth",
            c"DLSSNR.BackbufferSubrectHeight",
        ] {
            map.set_u32(zero_key, 0);
        }
        match runtime.create_feature(list, map.params) {
            Ok(handle) => handles.push((handle, map.params as usize)),
            Err(code) => {
                runtime.destroy_params(map.params);
                drop(_held);
                for (h, p) in handles.drain(..) {
                    runtime.release_feature(h);
                    let _reheld = crate::dlss::lock();
                    runtime.destroy_params(p as *mut Params);
                }
                return Err(format!(
                    "CreateFeature(18, pass {pass_idx}) failed ({code:#x}) for {}x{} Preset {}",
                    size[0],
                    size[1],
                    build.preset.short_name()
                ));
            }
        }
    }
    tracing::info!(
        size = format_args!("{}x{}", size[0], size[1]),
        preset = build.preset.short_name(),
        passes,
        layer0 = cfg.layers[0].style.short_name(),
        intensity0 = cfg.layers[0].intensity,
        format = ?build.color_format,
        backend = %runtime.summary(),
        "dlssnr: feature created"
    );
    Ok(NrFeature {
        runtime: runtime.clone(),
        handles,
        size,
        build,
        rebuild_epoch,
    })
}

fn set_subrect(map: &Map, prefix: &str, size: [u32; 2]) {
    use std::ffi::CString;
    for (suffix, val) in [
        ("SubrectBaseX", 0u32),
        ("SubrectBaseY", 0u32),
        ("SubrectWidth", size[0]),
        ("SubrectHeight", size[1]),
    ] {
        if let Ok(name) = CString::new(format!("{prefix}{suffix}")) {
            map.set_u32(&name, val);
        }
    }
}

/// Evaluates DLSS 5 Neural Rendering into `list` on `GRAPHICS`.
///
/// Preconditions:
/// - `bare_in` is in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE` (display-encoded SDR, pre-HUD).
/// - `shown_with_hud`, if provided, is also in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`.
/// - `guides`, if provided, has `depth` and `vectors` in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`.
///
/// Leaves all input textures in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`.
pub(crate) fn apply(
    host: &Host,
    list: &ID3D12GraphicsCommandList,
    size: [u32; 2],
    src_format: DXGI_FORMAT,
    bare_in: &ID3D12Resource,
    shown_with_hud: Option<&ID3D12Resource>,
    guides: Option<&Guides<'_>>,
) -> Option<Applied> {
    if !READY.load(Ordering::Relaxed) || TRIPPED.load(Ordering::Relaxed) {
        return None;
    }
    let (cfg, applied_build, eval_epoch, rebuild_epoch, force_reset) = {
        let mut s = config::store();
        s.poll(Instant::now());
        let cfg = s.snapshot();
        if !cfg.enabled {
            return None;
        }
        s.ensure_template();
        let force_reset = std::mem::take(&mut s.force_reset);
        if std::mem::take(&mut s.force_rebuild) {
            s.rebuild_epoch = s.rebuild_epoch.wrapping_add(1);
        }
        (
            cfg,
            s.applied_build,
            s.eval_epoch,
            s.rebuild_epoch,
            force_reset,
        )
    };
    // Magpie-like RR+NR fusion: keep NR running on RR's picture; force zero MVs
    // unless `stack_with_rr` (engine MVs are pre-RR and ghost lights / FG trails).
    let mvec_mode = cfg.effective_mvec_mode(rr_active());
    if rr_active() && mvec_mode == MvecMode::Zero {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "dlssnr: with Upscaler dlss-rr, using zero MVs (Magpie-like; pre-RR engine MVs ghost lights). \
                 stack_with_rr=on keeps engine MVs."
            );
        }
    }

    let shaders = match shaders::shared(&host.device) {
        Ok(s) => s,
        Err(why) => {
            tracing::error!("dlssnr: {why}; disabling for this session");
            TRIPPED.store(true, Ordering::Relaxed);
            return None;
        }
    };

    // Where each pass sits: a pass with `include_hud` (or any earlier pass
    // with it) sees the HUD in its picture. Without a separate pre-HUD frame
    // (`shown_with_hud` absent) every pass sees the HUD: the picture it is
    // given already carries it.
    let passes = cfg.passes.clamp(1, MAX_PASSES) as usize;
    let mut hud_in = [false; MAX_PASSES as usize];
    let mut hud_seen = shown_with_hud.is_none();
    for (i, slot) in hud_in.iter_mut().enumerate().take(passes) {
        hud_seen |= cfg.layer(i).include_hud;
        *slot = hud_seen;
    }
    if (1..passes).any(|i| hud_in[i] && !hud_in[i - 1]) && !shaders.hud_merge_ready() {
        // No HUD merge pass: include the HUD from the first pass instead.
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "dlssnr: HUD merge pass unavailable; before_fg passes include the HUD from pass 1"
            );
        }
        hud_in = [true; MAX_PASSES as usize];
    }
    let hud_first = hud_in[0];
    let hud_final = hud_in[passes - 1];

    let mut guard = lock_session();
    let session = guard.get_or_insert_with(|| Session {
        runtime: None,
        init_failed: false,
        feature: None,
        surfaces: None,
        timer: host
            .graphics_timestamp_frequency()
            .and_then(|f| timing::GpuTimer::new(&host.device, f)),
        next_out: 0,
        last_eval_epoch: eval_epoch,
        last_log: Instant::now(),
        failures: 0,
    });

    if session.runtime.is_none() {
        if session.init_failed {
            return None;
        }
        let discovered = PREPARED.get().and_then(|p| p.dll.as_ref());
        match Runtime::open(&cfg, discovered) {
            Ok(rt) => {
                tracing::info!(backend = %rt.summary(), "dlssnr: runtime initialized");
                session.runtime = Some(Arc::new(rt));
            }
            Err(why) => {
                tracing::error!("dlssnr: runtime init failed: {why}");
                session.init_failed = true;
                TRIPPED.store(true, Ordering::Relaxed);
                return None;
            }
        }
    }
    let runtime = session.runtime.as_ref()?.clone();

    let nr_format = match applied_build.color_format {
        ColorFormat::Fp16 => DXGI_FORMAT_R16G16B16A16_FLOAT,
        ColorFormat::Rgba8 => DXGI_FORMAT_R8G8B8A8_UNORM,
    };
    let out_format = crate::host::swap_format(src_format).unwrap_or(DXGI_FORMAT_R8G8B8A8_UNORM);
    let build = applied_build;

    let mut retired: Vec<Box<dyn Any + Send>> = Vec::new();
    let surfaces_ok = session
        .surfaces
        .as_ref()
        .is_some_and(|s| s.size == size && s.nr_format == nr_format && s.out_format == out_format);
    if !surfaces_ok {
        if let Some(old) = session.surfaces.take() {
            retired.push(Box::new(old));
        }
        session.surfaces = Surfaces::new(size, nr_format, out_format).map(Arc::new);
    }
    let surfaces = session.surfaces.as_ref()?.clone();

    let feature_ok = session
        .feature
        .as_ref()
        .is_some_and(|f| f.size == size && f.build == build && f.rebuild_epoch == rebuild_epoch);
    if !feature_ok {
        if let Some(old) = session.feature.take() {
            retired.push(Box::new(old));
        }
        match create_nr_feature(&runtime, list, size, &cfg, build, rebuild_epoch) {
            Ok(feat) => {
                session.feature = Some(Arc::new(feat));
                // Creation commands must execute on the GPU before the first EvaluateFeature(18);
                // skip evaluate on this 1 creation frame and evaluate starting on the next frame.
                session.last_eval_epoch = eval_epoch.wrapping_sub(1);
                return None;
            }
            Err(why) => {
                tracing::error!("dlssnr: {why}");
                session.failures += 1;
                FAILED.fetch_add(1, Ordering::Relaxed);
                if session.failures >= FAILURES_TO_DISABLE {
                    TRIPPED.store(true, Ordering::Relaxed);
                }
                return None;
            }
        }
    }
    let feature = session.feature.as_ref()?.clone();

    let out_slot = session.next_out % 2;
    session.next_out = session.next_out.wrapping_add(1);
    let reset =
        force_reset || session.last_eval_epoch != eval_epoch || guides.is_some_and(|g| g.reset);
    session.last_eval_epoch = eval_epoch;

    let bridge_on = bridge::wanted(
        cfg.hdr_bridge,
        crate::hdr::hdr_active(),
        src_format == DXGI_FORMAT_R10G10B10A2_UNORM,
    ) && shaders.bridge_ready();
    let hdr_bridge = bridge_on.then(|| {
        let max_nits = crate::hdr::display_info().map_or(1000.0, |[_, max, _]| max);
        bridge::Params {
            max_rgb: cfg.hdr_bridge_max_rgb,
            ..bridge::Params::new(crate::hdr::paper_white(), max_nits)
        }
    });
    if let Some(b) = &hdr_bridge {
        static SAID: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
        let curve = 1 + u8::from(b.max_rgb);
        if SAID.swap(curve, Ordering::Relaxed) != curve {
            tracing::info!(
                paper_white = b.paper_white,
                white_rel = b.white_rel,
                knee = b.knee,
                fade = format_args!("{}..{}", b.fade_lo, b.fade_hi),
                curve = if b.max_rgb { "maxrgb" } else { "channel" },
                "dlssnr: HDR bridge on (PQ picture tone mapped for NR, its change brought back in linear light)"
            );
        }
    }

    let timer_sample = session.timer.as_mut().map(|t| t.begin(list));
    let timer_slot = timer_sample.map(|(slot, _)| slot);
    let measure_delta = timer_sample.is_some_and(|(_, measure)| measure);
    let delta_uav = measure_delta
        .then(|| session.timer.as_ref().map(|t| t.delta_uav().clone()))
        .flatten();

    // PASS 0 (PASS 2 with the HDR bridge): prepare display-encoded SDR input into `surfaces.nr_a`.
    let write_mask = cfg.control_mask_rgb.is_some();
    // SAFETY: open command list; resources start in `NON_PIXEL_SHADER_RESOURCE`.
    unsafe {
        if write_mask {
            list.ResourceBarrier(&[
                transition(
                    &surfaces.nr_a,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                ),
                transition(
                    &surfaces.mask,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                ),
            ]);
        } else {
            list.ResourceBarrier(&[transition(
                &surfaces.nr_a,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )]);
        }
    }
    // Pass 0 reads the picture with the HUD when it is placed before it
    // (`before_fg`); the resolve step compares against the same picture the
    // chain started from, and lays the HUD back over it only when no pass
    // had it (the HUD is untouched by the network then).
    let prep_src = if hud_first {
        shown_with_hud.unwrap_or(bare_in)
    } else {
        bare_in
    };
    let nr_orig = if hud_final {
        shown_with_hud.unwrap_or(bare_in)
    } else {
        bare_in
    };
    shaders.record_prep(
        &host.device,
        list,
        size,
        prep_src,
        src_format,
        &surfaces.nr_a,
        nr_format,
        write_mask.then_some(&surfaces.mask),
        cfg.control_mask_rgb,
        delta_uav.as_ref(),
        hdr_bridge.as_ref(),
    );
    // SAFETY: transition prepared input back to SRV for NGX evaluate.
    unsafe {
        if write_mask {
            list.ResourceBarrier(&[
                transition(
                    &surfaces.nr_a,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
                transition(
                    &surfaces.mask,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
            ]);
        } else {
            list.ResourceBarrier(&[transition(
                &surfaces.nr_a,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )]);
        }
    }

    // Evaluate 1 to 3 DLSS-NR passes (ping-ponging nr_a <-> nr_b). A pass
    // placed `before_fg` after passes placed `after_sr` first gets the HUD
    // delta laid onto the last pass's picture in the free surface.
    if let (Some(t), Some(slot)) = (session.timer.as_ref(), timer_slot) {
        t.mark_eval_start(list, slot);
    }
    let Some(ngx) = crate::dlss::ngx() else {
        return None;
    };
    let mut eval_error: Option<u32> = None;
    let mut result: &ID3D12Resource = &surfaces.nr_a;
    let mut hud_in_picture = hud_first;

    for (pass_idx, &(handle, params_raw)) in feature.handles.iter().enumerate() {
        if pass_idx > 0 && hud_in[pass_idx.min(passes - 1)] && !hud_in_picture {
            let dst = if std::ptr::eq(result.as_raw(), surfaces.nr_a.as_raw()) {
                &surfaces.nr_b
            } else {
                &surfaces.nr_a
            };
            // SAFETY: `dst` is the free ping-pong surface, in SRV state; the
            // merge writes it as a UAV and it returns to SRV for NGX.
            unsafe {
                list.ResourceBarrier(&[transition(
                    dst,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                )]);
            }
            shaders.record_hud_merge(
                &host.device,
                list,
                size,
                bare_in,
                src_format,
                result,
                nr_format,
                dst,
                shown_with_hud.unwrap_or(bare_in),
                cfg.hud_delta_gain,
                hdr_bridge.as_ref(),
            );
            // SAFETY: as above: back to SRV for the next NGX evaluate.
            unsafe {
                list.ResourceBarrier(&[transition(
                    dst,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                )]);
            }
            result = dst;
            hud_in_picture = true;
        }
        let in_tex = result;
        let out_tex = if std::ptr::eq(in_tex.as_raw(), surfaces.nr_a.as_raw()) {
            &surfaces.nr_b
        } else {
            &surfaces.nr_a
        };

        // SAFETY: output enters UAV for NGX evaluate.
        unsafe {
            list.ResourceBarrier(&[transition(
                out_tex,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )]);
        }

        let res = {
            let map = Map {
                params: params_raw as *mut Params,
                layout: ngx.layout,
            };
            // NGX Parameter Set* is not free-threaded with DLSS/RR. Hold the
            // NGX lock only for that (and OfficialNgx evaluate). Direct/openNR
            // EvaluateFeature is a different DLL — keeping NGX lock across it
            // stalls the title list's RR evaluate under late presents.
            {
                let _held = crate::dlss::lock();
                map.set_resource(c"DLSSNR.Color", in_tex.as_raw());
                map.set_resource(c"DLSSNR.Output", out_tex.as_raw());
                set_subrect(&map, "DLSSNR.Color", size);
                set_subrect(&map, "DLSSNR.Output", size);

                // Depth: always a valid non-null resource (fallback 64x64 zero).
                let (depth_res, depth_size, depth_inv) = match (cfg.depth_mode, guides) {
                    (DepthMode::Off, _) | (_, None) => (&surfaces.zero_depth, [64, 64], 0u32),
                    (DepthMode::Engine, Some(g)) => {
                        (g.depth, g.render, u32::from(g.depth_inverted))
                    }
                    (DepthMode::Inverted, Some(g)) => (g.depth, g.render, 1u32),
                    (DepthMode::Normal, Some(g)) => (g.depth, g.render, 0u32),
                };
                map.set_resource(c"DLSSNR.Depth", depth_res.as_raw());
                map.set_u32(c"DLSSNR.DepthInverted", depth_inv);
                set_subrect(&map, "DLSSNR.Depth", depth_size);

                // Motion vectors: always a valid non-null resource (fallback 64x64 zero).
                let (mvec_res, mvec_size, mv_scale) = match (mvec_mode, guides) {
                    (MvecMode::Off, _) | (_, None) => {
                        (&surfaces.zero_mvec, [64, 64], [0.0f32, 0.0])
                    }
                    (MvecMode::Zero, Some(_)) => (&surfaces.zero_mvec, [64, 64], [0.0, 0.0]),
                    (mode, Some(g)) => {
                        let base = [
                            if g.vectors_scale[0] == 0.0 {
                                1.0
                            } else {
                                g.vectors_scale[0]
                            },
                            if g.vectors_scale[1] == 0.0 {
                                1.0
                            } else {
                                g.vectors_scale[1]
                            },
                        ];
                        let sign = match mode {
                            MvecMode::Invert => [-1.0, -1.0],
                            MvecMode::InvertX => [-1.0, 1.0],
                            MvecMode::InvertY => [1.0, -1.0],
                            _ => [1.0, 1.0],
                        };
                        (
                            g.vectors,
                            g.vectors_size,
                            [
                                base[0] * sign[0] * cfg.mvec_scale_mul[0],
                                base[1] * sign[1] * cfg.mvec_scale_mul[1],
                            ],
                        )
                    }
                };
                map.set_resource(c"DLSSNR.MVec", mvec_res.as_raw());
                map.set_f32(c"DLSSNR.MVecScaleX", mv_scale[0]);
                map.set_f32(c"DLSSNR.MVecScaleY", mv_scale[1]);
                set_subrect(&map, "DLSSNR.MVec", mvec_size);

                if write_mask {
                    map.set_resource(c"DLSSNR.ControlMask", surfaces.mask.as_raw());
                    set_subrect(&map, "DLSSNR.ControlMask", size);
                    map.set_u32(c"DLSSNR.MaskBlendMode", cfg.mask_blend as u32);
                } else {
                    map.set_resource(c"DLSSNR.ControlMask", std::ptr::null_mut());
                }

                map.set_u32(c"DLSSNR.Enabled", 1);
                map.set_u32(c"DLSSNR.Width", size[0]);
                map.set_u32(c"DLSSNR.Height", size[1]);
                map.set_u32(c"DLSSNR.Reset", u32::from(reset));
                set_model_tuning(&map, &cfg, pass_idx);

                if runtime.evaluate_needs_ngx_lock() {
                    runtime.evaluate_feature(list, handle, map.params)
                } else {
                    // Release NGX lock before the Direct DLL evaluate so RR on
                    // the title list is not stalled by late present overlap.
                    drop(_held);
                    let _direct = DIRECT_EVAL.lock().unwrap_or_else(|e| e.into_inner());
                    runtime.evaluate_feature(list, handle, map.params)
                }
            }
        };

        // SAFETY: restore output to SRV for next pass or resolve shader.
        unsafe {
            list.ResourceBarrier(&[transition(
                out_tex,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )]);
        }

        if !succeeded(res) {
            eval_error = Some(res);
            break;
        }
        result = out_tex;
    }

    if let (Some(t), Some(slot)) = (session.timer.as_ref(), timer_slot) {
        t.mark_eval_end(list, slot);
    }

    if let Some(code) = eval_error {
        if let (Some(t), Some(slot)) = (session.timer.as_mut(), timer_slot) {
            t.end(list, slot, false);
        }
        FAILED.fetch_add(1, Ordering::Relaxed);
        session.failures += 1;
        tracing::error!(
            result = format_args!("{code:#x}"),
            failures = session.failures,
            "dlssnr: EvaluateFeature(18) failed"
        );
        if session.failures >= FAILURES_TO_DISABLE {
            tracing::error!(
                "dlssnr: {FAILURES_TO_DISABLE} consecutive failures; disabling DLSS 5 (toggle F11 or F10 to retry)"
            );
            TRIPPED.store(true, Ordering::Relaxed);
        }
        return None;
    }

    session.failures = 0;
    EVALUATED.fetch_add(1, Ordering::Relaxed);

    // PASS 1: resolve NR output (+ optional single-plane HUD re-composite + split-screen A/B).
    let nr_result = result;
    let dst_bare = &surfaces.out_bare[out_slot];
    let dst_hud = &surfaces.out_hud[out_slot];
    // The HUD is laid back over the result only when no pass had it in its
    // picture; a pass placed `before_fg` rendered the HUD too.
    let hud_pair = if hud_final {
        None
    } else {
        shown_with_hud.map(|src_hud| (src_hud, dst_hud))
    };

    // SAFETY: transition resolved output(s) to UAV, run resolve pass, restore to SRV.
    unsafe {
        if hud_pair.is_some() {
            list.ResourceBarrier(&[
                transition(
                    dst_bare,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                ),
                transition(
                    dst_hud,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                ),
            ]);
        } else {
            list.ResourceBarrier(&[transition(
                dst_bare,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )]);
        }
    }

    shaders.record_resolve(
        &host.device,
        list,
        size,
        nr_orig,
        src_format,
        nr_result,
        nr_format,
        dst_bare,
        out_format,
        hud_pair,
        delta_uav.as_ref(),
        cfg.blend_mode as u32,
        cfg.mix_amount,
        cfg.compare_split,
        cfg.hud_delta_gain,
        hdr_bridge.as_ref(),
    );

    // SAFETY: transition resolved output(s) back to SRV for caller (`dlssfg` or `host` present).
    unsafe {
        if hud_pair.is_some() {
            list.ResourceBarrier(&[
                transition(
                    dst_bare,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
                transition(
                    dst_hud,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                ),
            ]);
        } else {
            list.ResourceBarrier(&[transition(
                dst_bare,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )]);
        }
    }

    if let (Some(t), Some(slot)) = (session.timer.as_mut(), timer_slot) {
        t.end(list, slot, measure_delta);
    }

    if session.last_log.elapsed() >= std::time::Duration::from_secs(5) {
        session.last_log = Instant::now();
        let depth_fmt = guides
            .map(|g| unsafe { g.depth.GetDesc().Format.0 })
            .unwrap_or(0);
        let mvec_fmt = guides
            .map(|g| unsafe { g.vectors.GetDesc().Format.0 })
            .unwrap_or(0);
        tracing::info!(
            evaluated = EVALUATED.load(Ordering::Relaxed),
            eval_ms = timing::eval_ms()
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "?".into()),
            total_ms = timing::total_ms()
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "?".into()),
            delta_pct = timing::delta_pct()
                .map(|v| format!("{v:.2}%"))
                .unwrap_or_else(|| "?".into()),
            guides = guides.is_some(),
            depth_fmt,
            mvec_fmt,
            hudless = hud_pair.is_some(),
            include_hud = hud_final,
            preset = cfg.preset.short_name(),
            style = cfg.layers[0].style.short_name(),
            intensity = cfg.layers[0].intensity,
            local_tone = cfg.layers[0].local_tone,
            local_structure = cfg.layers[0].local_structure,
            "dlssnr: running"
        );
    }

    retired.push(Box::new((feature, surfaces.clone())));
    Some(Applied {
        bare: dst_bare.clone(),
        with_hud: hud_pair.map(|_| dst_hud.clone()),
        keep_alive: Box::new(retired),
    })
}

/// Drops resolution-dependent DLSS-NR feature handles and surfaces after the
/// caller has drained `GRAPHICS` / `present_queue` before `ResizeBuffers`.
pub(crate) fn before_resize() {
    let mut guard = lock_session();
    if let Some(session) = guard.as_mut() {
        session.feature = None;
        session.surfaces = None;
        timing::clear();
    }
}
