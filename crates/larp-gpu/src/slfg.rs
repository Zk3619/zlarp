//! DLSS Frame Generation and Reflex through NVIDIA Streamline: the second
//! frame generation backend, ported from Darner (`darner-gpu::streamline`,
//! its Linux/NVIDIA fork "ultimate"), where it is the path that shows
//! generated frames under Proton.
//!
//! `LARP_FG_BACKEND` picks the backend of DLSS frame generation:
//!
//! - `streamline` (explicitly selected, or preferred for a loaded MFG Unlocker): Streamline's `sl.interposer.dll`
//!   and its plugins (`sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`,
//!   `sl.common.dll`) are loaded from a folder; `nvngx_dlssg.dll` may live
//!   beside them or in the DLSS model folder (`LARP_DLSS_PATH` / `<exe>\dlss`)
//!   ([`dir`]) when the host device is made; the direct queue is made through
//!   Streamline's device proxy and the swap chain through its DXGI factory
//!   proxy, so the swap chain is Streamline's and DLSS-G generates and paces
//!   the frames itself at each of our presents. Every present is tagged with
//!   the copies of the frame's depth and motion vectors that
//!   [`crate::dlssfg`] takes at the title's upscaler dispatch, and with
//!   constants made from the dispatch projection and motion vectors. Reflex's sleep and PCL markers
//!   ([`crate::reflex`]) go through Streamline (DLSS-G needs them).
//! - `ngx` (the default, on Windows and under Wine alike): larp's own path, NGX's frame generation
//!   evaluated by the layer and paced by its own thread ([`crate::dlssfg`]).
//!
//! `LARP_STREAMLINE_DIR` names the folder; without it the first of
//! `<exe>\streamline` and `<exe>\dlss` that
//! holds `sl.interposer.dll`. `LARP_STREAMLINE_VERIFY=0` skips the
//! signature check of the interposer. `LARP_STREAMLINE_LOG=<folder>`:
//! Streamline's own verbose log there. `LARP_SL_BUFFERS` (2..8, default 4,
//! or 3 when `LARP_REFLEX_SLEEP=0`): back buffers while Streamline owns it.
//!
//! How many frames are generated follows the layer's frame generation
//! setting (its menu: 2x to 6x), within what DLSS-G says this card gives.
//! Anything missing leaves our plain present as it was, with a warning.
//!
//! With MFG Unlocker asked for (`LARP_MFG_UNLOCKER`), `LARP_FG_BACKEND` not
//! set and Streamline's files found ([`find_runtime`]), `larp run` picks
//! this backend itself ([`prefer`]): the unlocker lets DLSS frame generation
//! through only once Streamline has started (`slInit`, `slSetD3DDevice`),
//! and refuses every creation on the `ngx` path (`0xBAD00001`).
//!
//! Without `LARP_FG_BACKEND=streamline` (or that pick) nothing of this module runs:
//! [`init`] is not called, nothing is loaded, and every hook in
//! `crate::host`, `crate::dlssfg` and `crate::reflex` sees it as off.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

pub(crate) mod abi;

use std::ffi::{CStr, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::Interface;

const INTERPOSER: &str = "sl.interposer.dll";
/// The project id NGX is given (engine "custom", no NVIDIA application id).
const PROJECT_ID: &CStr = c"4e1b7a3c-52d9-4f60-8c2e-91a7d3b5f04c";
const ENGINE_VERSION: &CStr = c"larp 0.1";
/// Frame generation wants viewport 0.
const VIEWPORT_FG: u32 = 0;
/// `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`: the state of rest of
/// the input copies of `crate::dlssfg`.
const INPUT_STATE: u32 = 0x40;

macro_rules! once {
    ($level:ident, $($arg:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::$level!($($arg)*));
    }};
}

/// Whether a backend value selects Streamline (or its `sl` alias).
fn is_streamline_backend(value: &str) -> bool {
    matches!(
        larp_core::switch::word_in(
            "LARP_FG_BACKEND",
            Some(std::ffi::OsStr::new(value)),
            &["ngx", "streamline", "sl"]
        ),
        Some("streamline" | "sl")
    )
}

/// Whether DLSS frame generation goes through Streamline: only with
/// `LARP_FG_BACKEND=streamline` (or `sl`), or when `larp run` picked it for
/// MFG Unlocker ([`prefer`]). Else larp's own NGX path, on Windows and
/// under Wine alike.
pub fn backend_streamline() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_FG_BACKEND")
            .ok()
            .as_deref()
            .is_some_and(is_streamline_backend);
        if on {
            tracing::info!(
                "frame generation: Streamline backend asked for (LARP_FG_BACKEND=streamline)"
            );
        }
        on || PREFERRED.load(Acquire)
    })
}

/// Streamline is loaded for FG and/or optional SR ([`crate::slsr`]).
pub fn wants_streamline() -> bool {
    backend_streamline() || crate::slsr::backend_streamline()
}

#[cfg(test)]
mod backend_tests {
    use super::is_streamline_backend;

    #[test]
    fn accepts_streamline_name_and_short_alias() {
        for value in [
            "streamline",
            "STREAMLINE",
            " Streamline ",
            "sl",
            "SL",
            " Sl ",
        ] {
            assert!(is_streamline_backend(value), "{value:?}");
        }
    }

    #[test]
    fn keeps_ngx_as_default_for_other_values() {
        assert!(!Option::<&str>::None.is_some_and(is_streamline_backend));
        for value in ["", "ngx", "0", "streamline-extra"] {
            assert!(!is_streamline_backend(value), "{value:?}");
        }
    }
}

/// [`prefer`] was called.
static PREFERRED: AtomicBool = AtomicBool::new(false);

/// Picks the Streamline backend without `LARP_FG_BACKEND`: `larp run` does
/// when MFG Unlocker is asked for, the variable is not set and
/// [`find_runtime`] found Streamline (the unlocker lets DLSS frame
/// generation through only after Streamline's start). Call before the host
/// device is made; later it changes nothing.
pub fn prefer() {
    PREFERRED.store(true, Release);
}

struct Library(windows_sys::Win32::Foundation::HMODULE);

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: this owns the reference LoadLibraryExW took.
        unsafe { windows_sys::Win32::Foundation::FreeLibrary(self.0) };
    }
}

// SAFETY: a module handle.
unsafe impl Send for Library {}
// SAFETY: as above.
unsafe impl Sync for Library {}

pub(crate) struct Sl {
    _library: Library,
    init: abi::SlInit,
    is_feature_supported: abi::SlIsFeatureSupported,
    set_feature_loaded: abi::SlSetFeatureLoaded,
    free_resources: abi::SlFreeResources,
    pub(crate) set_tag_for_frame: abi::SlSetTagForFrame,
    get_feature_requirements: abi::SlGetFeatureRequirements,
    get_feature_version: abi::SlGetFeatureVersion,
    upgrade_interface: abi::SlUpgradeInterface,
    pub(crate) set_constants: abi::SlSetConstants,
    get_native_interface: abi::SlGetNativeInterface,
    get_feature_function: abi::SlGetFeatureFunction,
    get_new_frame_token: abi::SlGetNewFrameToken,
    set_d3d_device: abi::SlSetD3DDevice,
    evaluate_feature: abi::SlEvaluateFeature,
}

static SL: OnceLock<Sl> = OnceLock::new();

#[derive(Clone, Copy, Default)]
struct Functions {
    dlssg_set_options: Option<abi::SlDlssgSetOptions>,
    dlssg_get_state: Option<abi::SlDlssgGetState>,
    reflex_set_options: Option<abi::SlReflexSetOptions>,
    reflex_sleep: Option<abi::SlReflexSleep>,
    pcl_set_marker: Option<abi::SlPclSetMarker>,
    dlss_set_options: Option<abi::SlDlssSetOptions>,
}

static FUNCTIONS: Mutex<Option<Functions>> = Mutex::new(None);
/// slInit said DLSS-G and Reflex are supported on this adapter.
static SUPPORTED: AtomicBool = AtomicBool::new(false);
/// `slSetFeatureLoaded(DLSS_G)` — plugin loaded even while mode is Off.
static DLSSG_PLUGIN_LOADED: AtomicBool = AtomicBool::new(false);
/// The device was handed over and the functions found.
static FG_READY: AtomicBool = AtomicBool::new(false);
static REFLEX_READY: AtomicBool = AtomicBool::new(false);
/// Our swap chain is Streamline's proxy.
static SWAP_CHAIN_PROXIED: AtomicBool = AtomicBool::new(false);
/// A swap chain (proxy or native) has been created at least once this run.
static SWAP_CHAIN_EVER: AtomicBool = AtomicBool::new(false);
/// Why Streamline is not in, for the menu's status.
static WHY_NOT: OnceLock<String> = OnceLock::new();
/// Adapter used for the pre-device feature checks.
static CHECKED_ON: OnceLock<windows::Win32::Foundation::LUID> = OnceLock::new();

struct Proxies {
    _device: ID3D12Device,
    queue: ID3D12CommandQueue,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Proxies {}
// SAFETY: as above.
unsafe impl Sync for Proxies {}

static PROXIES: OnceLock<Proxies> = OnceLock::new();

/// Frame generation through Streamline can run: device and swap chain are
/// its proxies.
pub(crate) fn live() -> bool {
    FG_READY.load(Acquire) && SWAP_CHAIN_PROXIED.load(Acquire)
}

/// Whether any Streamline-aware swap chain has been made (for skipping a
/// startup Off→On rebuild before the first presenter exists).
pub(crate) fn swap_chain_was_made() -> bool {
    SWAP_CHAIN_EVER.load(Acquire)
}

/// Reflex goes through Streamline ([`crate::reflex`]).
pub(crate) fn reflex_ready() -> bool {
    REFLEX_READY.load(Acquire)
}

/// The back buffers of a swap chain Streamline owns.
///
/// 2x FG keeps the established shallow 3/4-buffer queue; higher MFG needs six
/// slots for generated bursts. Explicit `LARP_SL_BUFFERS` always wins. Re-read
/// on each swap-chain remake (§18 Off↔On) so Off→On does not keep the Off count.
pub(crate) fn buffers() -> u32 {
    static ENV: OnceLock<Option<u32>> = OnceLock::new();
    if let Some(n) = ENV.get_or_init(|| {
        std::env::var("LARP_SL_BUFFERS")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|n| (2..=8).contains(n))
    }) {
        return *n;
    }
    // asked_count = generated frames (1 = 2x … 5 = 6x). Dynamic targets up to 6x.
    let asked = crate::dlssfg::asked_count()
        .max(crate::dlssfg::streamline_requested_count())
        .max(if crate::dlssfg::asked_dynamic() { 5 } else { 0 });
    default_buffers(asked, crate::reflex::sleep_is_enabled())
}

fn default_buffers(asked: u32, reflex_sleep: bool) -> u32 {
    if asked >= 2 {
        6
    } else if reflex_sleep {
        4
    } else {
        3
    }
}

/// The folder Streamline is loaded from: `LARP_STREAMLINE_DIR`, else the
/// first of the usual places that holds the interposer.
pub fn dir() -> Option<PathBuf> {
    if let Some(v) = std::env::var_os("LARP_STREAMLINE_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(v));
    }
    usual_dirs()
        .into_iter()
        .find(|d| d.join(INTERPOSER).is_file())
}

/// The usual places of Streamline's folder, in the order they are tried.
fn usual_dirs() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        candidates.push(exe_dir.join("streamline"));
        candidates.push(exe_dir.join("dlss"));
    }
    if let Some(dlss) = std::env::var_os("LARP_DLSS_PATH").filter(|v| !v.is_empty()) {
        candidates.push(PathBuf::from(dlss));
    }
    candidates
}

/// Plugins required when frame generation uses Streamline.
const FG_PLUGINS: [&str; 4] = [
    "sl.common.dll",
    "sl.dlss_g.dll",
    "sl.reflex.dll",
    "sl.pcl.dll",
];
/// Extra model DLL expected beside FG plugins (loaded by `sl.dlss_g`).
const FG_MODEL: &str = "nvngx_dlssg.dll";
/// Plugin required when super resolution uses Streamline.
const SR_PLUGIN: &str = "sl.dlss.dll";
/// Plugin required when Ray Reconstruction uses Streamline (not loaded by default).
const RR_PLUGIN: &str = "sl.dlss_d.dll";

/// A file of Streamline's that is not there, and the folders it was looked
/// for in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingFile {
    pub file: &'static str,
    pub searched: Vec<PathBuf>,
}

fn required_plugin_files() -> Vec<&'static str> {
    let files = plugins_for(
        backend_streamline(),
        crate::slsr::backend_streamline(),
        false,
    );
    if files.is_empty() {
        // Discovery used before backends are known: ask for the FG set.
        return plugins_for(true, false, false);
    }
    files
}

/// Plugin / model files needed for the selected Streamline backends.
///
/// `want_rr` adds `sl.dlss_d.dll` for Ray Reconstruction. RR stays off by
/// default ([`crate::dlssrr`]); callers must opt in explicitly.
pub(crate) fn plugins_for(want_fg: bool, want_sr: bool, want_rr: bool) -> Vec<&'static str> {
    let mut files = Vec::new();
    if want_fg {
        files.extend_from_slice(&FG_PLUGINS);
        files.push(FG_MODEL);
    }
    if want_sr {
        if !files.iter().any(|f| *f == "sl.common.dll") {
            files.push("sl.common.dll");
        }
        files.push(SR_PLUGIN);
    }
    if want_rr {
        if !files.iter().any(|f| *f == "sl.common.dll") {
            files.push("sl.common.dll");
        }
        files.push(RR_PLUGIN);
    }
    files
}

/// Whether `sl.dlss_d.dll` sits beside the Streamline interposer (RR plugin present).
pub fn rr_plugin_present() -> bool {
    dir().is_some_and(|d| d.join(RR_PLUGIN).is_file())
}

fn find_runtime_with(files: &[&'static str]) -> Result<PathBuf, MissingFile> {
    let Some(dir) = dir().filter(|d| d.join(INTERPOSER).is_file()) else {
        let searched = match std::env::var_os("LARP_STREAMLINE_DIR").filter(|v| !v.is_empty()) {
            Some(v) => vec![PathBuf::from(v)],
            None => usual_dirs(),
        };
        return Err(MissingFile {
            file: INTERPOSER,
            searched,
        });
    };
    // `nvngx_dlssg.dll` may sit only in the DLSS model folder: `slInit` already
    // gets both via [`plugin_search_paths`] (same as `nvngx_dlss` / issue #1080).
    let dlss_dir = crate::dlss::model_folder()
        .map(PathBuf::from)
        .filter(|d| d.is_dir());
    let present = |file: &str| {
        dir.join(file).is_file()
            || (file == FG_MODEL
                && dlss_dir
                    .as_ref()
                    .is_some_and(|d| d.join(FG_MODEL).is_file()))
    };
    match files.iter().copied().find(|file| !present(file)) {
        Some(file) => {
            let mut searched = vec![dir];
            if file == FG_MODEL
                && let Some(dlss) = dlss_dir
                && !same_path(&searched[0], &dlss)
            {
                searched.push(dlss);
            }
            Err(MissingFile { file, searched })
        }
        None => Ok(dir),
    }
}

/// The folder [`dir`] gives if the interposer and every plugin required by
/// the selected Streamline backends are in it.
pub fn find_runtime() -> Result<PathBuf, MissingFile> {
    find_runtime_with(&required_plugin_files())
}

/// FG plugin set only (for MFG Unlocker auto-select). Ignores SR-only env.
pub fn find_fg_runtime() -> Result<PathBuf, MissingFile> {
    let mut files = FG_PLUGINS.to_vec();
    files.push(FG_MODEL);
    find_runtime_with(&files)
}

/// Loads Streamline for FG and/or SR; call once, before the host device is
/// made, and only with [`wants_streamline`]. Fails soft: logged, and the
/// plain present / NGX SR stay.
pub(crate) fn init() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if !wants_streamline() {
            return;
        }
        match load_and_init() {
            Ok(()) => {}
            Err(why) => {
                tracing::warn!("Streamline ({why}); NGX / plain present stay");
                let _ = WHY_NOT.set(why.clone());
                if crate::slsr::backend_streamline() {
                    crate::slsr::set_unavailable(why);
                }
            }
        }
    });
}

fn load_and_init() -> Result<(), String> {
    // Verify interposer + every plugin required by the selected backends before LoadLibrary.
    let dir = find_runtime().map_err(|m| {
        let looked = if m.searched.is_empty() {
            "no candidate folders".to_owned()
        } else {
            m.searched
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!("missing {} (looked in: {looked})", m.file)
    })?;
    let path = std::path::absolute(dir.join(INTERPOSER)).map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err(format!("no {INTERPOSER} in {}", dir.display()));
    }
    if std::env::var("LARP_STREAMLINE_VERIFY").is_ok_and(|v| v.trim() == "0") {
        tracing::warn!(
            "Streamline: the interposer's signature is not checked (LARP_STREAMLINE_VERIFY=0)"
        );
    } else {
        verify_signature(&path)?;
    }
    let loaded = load(&path)?;
    let _ = SL.set(loaded);
    let sl = SL.get().ok_or("Streamline was loaded twice")?;
    let dlss_dir = crate::dlss::model_folder()
        .map(PathBuf::from)
        .filter(|d| d.is_dir());
    let search_dirs = plugin_search_paths(&dir, dlss_dir.as_deref());
    let wide_dirs: Vec<Vec<u16>> = search_dirs.iter().map(|p| wide(p)).collect();
    let paths: Vec<*const u16> = wide_dirs.iter().map(|w| w.as_ptr()).collect();
    let log_dir = std::env::var_os("LARP_STREAMLINE_LOG")
        .filter(|v| !v.is_empty() && v != "0")
        .map(PathBuf::from);
    let log_wide = log_dir.as_deref().map(wide);
    let want_fg = backend_streamline();
    let want_sr = crate::slsr::backend_streamline();
    let mut features = Vec::with_capacity(4);
    if want_fg {
        features.extend_from_slice(&[abi::FEATURE_DLSS_G, abi::FEATURE_REFLEX, abi::FEATURE_PCL]);
    }
    if want_sr {
        features.push(abi::FEATURE_DLSS);
    }
    if features.is_empty() {
        return Err("no Streamline features requested".into());
    }
    let preferences = abi::Preferences {
        base: abi::BaseStructure::new(abi::PREFERENCES, 1),
        show_console: false,
        log_level: if log_dir.is_some() {
            abi::LOG_VERBOSE
        } else {
            abi::LOG_DEFAULT
        },
        paths_to_plugins: paths.as_ptr(),
        num_paths_to_plugins: paths.len() as u32,
        path_to_logs_and_data: log_wide.as_ref().map_or(std::ptr::null(), |w| w.as_ptr()),
        allocate_callback: std::ptr::null(),
        release_callback: std::ptr::null(),
        log_message_callback: Some(log_message),
        // No downloads (OTA): only what is in the folder runs.
        // DXGI factory proxy is only required when FG owns the swap chain.
        flags: abi::DISABLE_CL_STATE_TRACKING
            | abi::DISABLE_DEBUG_TEXT
            | abi::USE_MANUAL_HOOKING
            | abi::USE_FRAME_BASED_RESOURCE_TAGGING
            | if want_fg {
                abi::USE_DXGI_FACTORY_PROXY
            } else {
                0
            },
        features_to_load: features.as_ptr(),
        num_features_to_load: features.len() as u32,
        application_id: 0,
        engine: abi::ENGINE_CUSTOM,
        engine_version: ENGINE_VERSION.as_ptr(),
        project_id: PROJECT_ID.as_ptr(),
        render_api: abi::RENDER_API_D3D12,
    };
    // SAFETY: a filled preferences structure; the library copies what it keeps.
    let code = unsafe { (sl.init)(&preferences, abi::SDK_VERSION) };
    if code != 0 {
        return Err(format!(
            "slInit failed: {} ({code})",
            abi::result_name(code)
        ));
    }
    let adapter = default_adapter();
    let luid = adapter.as_ref().map(|a| a.1);
    if let Some(luid) = luid {
        let _ = CHECKED_ON.set(luid);
    }
    let supported = |feature: u32, name: &str| -> bool {
        let Some(luid) = luid else { return false };
        let info = abi::AdapterInfo {
            base: abi::BaseStructure::new(abi::ADAPTER_INFO, 1),
            device_luid: std::ptr::from_ref(&luid).cast(),
            device_luid_size: size_of_val(&luid) as u32,
            vk_physical_device: std::ptr::null_mut(),
        };
        // SAFETY: an adapter description that lives through the call.
        let code = unsafe { (sl.is_feature_supported)(feature, &info) };
        let needs = requirements(sl, feature);
        if code == abi::RESULT_OK {
            tracing::info!(
                requirements = needs,
                "Streamline: {name} is supported on this GPU"
            );
            true
        } else {
            tracing::warn!(
                requirements = needs,
                "Streamline: {name} is not supported here: {} ({code})",
                abi::result_name(code)
            );
            false
        }
    };
    let framegen = want_fg && supported(abi::FEATURE_DLSS_G, "DLSS Frame Generation");
    let reflex = want_fg && supported(abi::FEATURE_REFLEX, "Reflex");
    let sr = want_sr && supported(abi::FEATURE_DLSS, "DLSS Super Resolution");
    if want_sr && !sr {
        crate::slsr::set_unavailable(
            "DLSS Super Resolution is not supported on this adapter".into(),
        );
    }
    tracing::info!(
        library = %path.display(),
        adapter = adapter.as_ref().map_or("?", |a| a.0.as_str()),
        framegen,
        reflex,
        sr,
        "Streamline loaded (manual hooking, no downloads)"
    );
    let can_fg = want_fg && framegen && reflex;
    let can_sr = want_sr && sr;
    if !can_fg && !can_sr {
        return Err("no supported Streamline feature on this adapter (see above)".into());
    }
    if want_fg && !can_fg {
        tracing::warn!("Streamline: DLSS-G / Reflex unavailable; FG stays on NGX / plain present");
    }
    SUPPORTED.store(true, Release);
    Ok(())
}

fn requirements(sl: &Sl, feature: u32) -> String {
    // SAFETY: plain data; pointers null, counts zero.
    let mut r: abi::FeatureRequirements = unsafe { std::mem::zeroed() };
    r.base = abi::BaseStructure::new(abi::FEATURE_REQUIREMENTS, 2);
    // SAFETY: a structure to fill.
    if unsafe { (sl.get_feature_requirements)(feature, &mut r) } != 0 {
        return "?".into();
    }
    format!(
        "OS {} (needs {}), driver {} (needs {}){}{}",
        r.os_version_detected,
        r.os_version_required,
        r.driver_version_detected,
        r.driver_version_required,
        if r.flags & abi::REQUIRES_HARDWARE_SCHEDULING != 0 {
            ", hardware GPU scheduling"
        } else {
            ""
        },
        if r.flags & abi::REQUIRES_VSYNC_OFF != 0 {
            ", v-sync off"
        } else {
            ""
        },
    )
}

fn default_adapter() -> Option<(String, windows::Win32::Foundation::LUID)> {
    // SAFETY: plain factory and adapter queries.
    unsafe {
        let mut listed = Vec::new();
        if let Ok(factory) = CreateDXGIFactory2::<IDXGIFactory6>(DXGI_CREATE_FACTORY_FLAGS(0)) {
            // As in create_host_device: the order ends at the first error.
            while let Ok(adapter) = factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                listed.len() as u32,
                DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
            ) {
                listed.push(adapter.GetDesc1().ok());
            }
        }
        let desc = match first_tried(&listed) {
            // A card without a description is tried there too; it has no
            // LUID to check here.
            Some(at) => listed[at]?,
            None => CreateDXGIFactory1::<IDXGIFactory1>()
                .ok()?
                .EnumAdapters1(0)
                .ok()?
                .GetDesc1()
                .ok()?,
        };
        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        Some((
            String::from_utf16_lossy(&desc.Description[..len]),
            desc.AdapterLuid,
        ))
    }
}

/// The place of the first card of `listed` that `create_host_device` tries:
/// not a software adapter (a card without a description is tried too).
fn first_tried(listed: &[Option<DXGI_ADAPTER_DESC1>]) -> Option<usize> {
    listed.iter().position(|desc| {
        desc.is_none_or(|desc| desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) == 0)
    })
}

unsafe extern "C" fn log_message(kind: u32, message: *const c_char) {
    if message.is_null() {
        return;
    }
    // SAFETY: a NUL-terminated message for the call.
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    let text = text.trim_end();
    // (Every plugin in the folder that was not asked for says so.)
    if text.contains("since it is was not requested by the host") {
        return;
    }
    static SAID: AtomicU64 = AtomicU64::new(0);
    match kind {
        abi::LOG_ERROR | abi::LOG_WARN => {
            // A bound: Streamline repeats itself every frame when unhappy.
            let n = SAID.fetch_add(1, Relaxed);
            if n < 200 || n.is_multiple_of(1000) {
                if kind == abi::LOG_ERROR {
                    tracing::error!(target: "streamline", "{text}");
                } else {
                    tracing::warn!(target: "streamline", "{text}");
                }
            }
        }
        _ => tracing::debug!(target: "streamline", "{text}"),
    }
}

fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Plugin and NGX feature search folders passed to `slInit`: Streamline's own
/// folder always comes first (so Streamline loads its plugins from there),
/// followed by the DLSS model folder (`LARP_DLSS_PATH` / `<exe>\dlss`) when
/// distinct. Streamline's `sl.common` forwards all `paths_to_plugins` entries
/// to `NVSDK_NGX_FeatureCommonInfo::PathListInfo` on `slSetD3DDevice`, so
/// omitting the DLSS folder causes larp's subsequent NGX DLSS Super Resolution
/// init to fail with `0xBAD00004` (`FeatureNotFound`) unless `nvngx_dlss.dll`
/// is duplicated into `<exe>\streamline` (issue #1080).
fn plugin_search_paths(streamline_dir: &Path, dlss_dir: Option<&Path>) -> Vec<PathBuf> {
    let primary =
        std::path::absolute(streamline_dir).unwrap_or_else(|_| streamline_dir.to_path_buf());
    let mut dirs = vec![primary.clone()];
    if let Some(dlss) = dlss_dir {
        let secondary = std::path::absolute(dlss).unwrap_or_else(|_| dlss.to_path_buf());
        if !same_path(&primary, &secondary) {
            dirs.push(secondary);
        }
    }
    dirs
}

fn same_path(a: &Path, b: &Path) -> bool {
    if let (Ok(ca), Ok(cb)) = (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        return ca == cb;
    }
    let norm = |p: &Path| {
        p.to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_ascii_lowercase()
    };
    norm(a) == norm(b)
}

/// The interposer is NVIDIA's, by its Authenticode signature.
fn verify_signature(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::Security::WinTrust::*;
    let file = wide(path);
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: file.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: filled structures that live through both calls.
    let code = unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: as above; closes the state the first call opened.
    unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "{} is not validly signed ({:#x}; LARP_STREAMLINE_VERIFY=0 skips the check)",
            path.display(),
            code as u32
        ))
    }
}

fn load(path: &Path) -> Result<Sl, String> {
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LoadLibraryExW,
    };
    let file = wide(path);
    // Its own folder and System32 only, never the current folder.
    // SAFETY: a NUL-terminated full path.
    let module = unsafe {
        LoadLibraryExW(
            file.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        return Err(format!(
            "{INTERPOSER} did not load ({})",
            std::io::Error::last_os_error()
        ));
    }
    let library = Library(module);
    let find = |name: &CStr| {
        // SAFETY: a loaded module and a NUL-terminated name.
        unsafe { GetProcAddress(module, name.as_ptr().cast()) }
            .map(|f| f as *const c_void)
            .ok_or_else(|| format!("{INTERPOSER} has no {}", name.to_string_lossy()))
    };
    macro_rules! get {
        ($name:literal, $t:ty) => {
            // SAFETY: the export of that name has the header's signature.
            unsafe { std::mem::transmute::<*const c_void, $t>(find($name)?) }
        };
    }
    Ok(Sl {
        init: get!(c"slInit", abi::SlInit),
        is_feature_supported: get!(c"slIsFeatureSupported", abi::SlIsFeatureSupported),
        set_feature_loaded: get!(c"slSetFeatureLoaded", abi::SlSetFeatureLoaded),
        free_resources: get!(c"slFreeResources", abi::SlFreeResources),
        set_tag_for_frame: get!(c"slSetTagForFrame", abi::SlSetTagForFrame),
        get_feature_requirements: get!(c"slGetFeatureRequirements", abi::SlGetFeatureRequirements),
        get_feature_version: get!(c"slGetFeatureVersion", abi::SlGetFeatureVersion),
        upgrade_interface: get!(c"slUpgradeInterface", abi::SlUpgradeInterface),
        set_constants: get!(c"slSetConstants", abi::SlSetConstants),
        get_native_interface: get!(c"slGetNativeInterface", abi::SlGetNativeInterface),
        get_feature_function: get!(c"slGetFeatureFunction", abi::SlGetFeatureFunction),
        get_new_frame_token: get!(c"slGetNewFrameToken", abi::SlGetNewFrameToken),
        set_d3d_device: get!(c"slSetD3DDevice", abi::SlSetD3DDevice),
        evaluate_feature: get!(c"slEvaluateFeature", abi::SlEvaluateFeature),
        _library: library,
    })
}

fn log_version(sl: &Sl, feature: u32, name: &str) {
    let mut version = abi::FeatureVersion {
        base: abi::BaseStructure::new(abi::FEATURE_VERSION, 1),
        version_sl: abi::Version::default(),
        version_ngx: abi::Version::default(),
    };
    // SAFETY: a structure to fill.
    let code = unsafe { (sl.get_feature_version)(feature, &mut version) };
    if code == 0 {
        tracing::info!(streamline = %version.version_sl, ngx = %version.version_ngx, "Streamline: {name} loaded");
    }
}

/// The host device is made: it is handed to Streamline, and the direct
/// queue is made through Streamline's device proxy. The native queue behind
/// that proxy is returned for the host's own submissions (the swap chain is
/// made on the proxy, [`swap_chain_factory`]); `None`: the host makes its
/// queue as before.
pub(crate) fn device_made(device: &ID3D12Device) -> Option<ID3D12CommandQueue> {
    if !SUPPORTED.load(Acquire) {
        return None;
    }
    // SAFETY: the native device is live for this call.
    if let Some(why) = another_card(CHECKED_ON.get().copied(), unsafe {
        device.GetAdapterLuid()
    }) {
        SUPPORTED.store(false, Release);
        crate::slsr::set_unavailable(why.clone());
        tracing::warn!("Streamline: {why}; the native presentation path stays active");
        let _ = WHY_NOT.set(why);
        return None;
    }
    let sl = SL.get()?;
    // SAFETY: the native device.
    let code = unsafe { (sl.set_d3d_device)(device.as_raw()) };
    if code != 0 {
        tracing::warn!(
            "Streamline: slSetD3DDevice failed: {} ({code}); frame generation through it stays off",
            abi::result_name(code)
        );
        return None;
    }
    let function = |feature: u32, name: &CStr| -> Option<*mut c_void> {
        let mut f = std::ptr::null_mut();
        // SAFETY: a NUL-terminated name and an out pointer.
        let code = unsafe { (sl.get_feature_function)(feature, name.as_ptr(), &mut f) };
        if code != 0 || f.is_null() {
            tracing::warn!(
                "Streamline: no {} ({}, {code})",
                name.to_string_lossy(),
                abi::result_name(code)
            );
            return None;
        }
        Some(f)
    };
    macro_rules! f {
        ($feature:expr, $name:literal, $t:ty) => {
            // SAFETY: the function of that name has the header's signature.
            function($feature, $name).map(|f| unsafe { std::mem::transmute::<*mut c_void, $t>(f) })
        };
    }
    let functions = Functions {
        dlssg_set_options: f!(
            abi::FEATURE_DLSS_G,
            c"slDLSSGSetOptions",
            abi::SlDlssgSetOptions
        ),
        dlssg_get_state: f!(
            abi::FEATURE_DLSS_G,
            c"slDLSSGGetState",
            abi::SlDlssgGetState
        ),
        reflex_set_options: f!(
            abi::FEATURE_REFLEX,
            c"slReflexSetOptions",
            abi::SlReflexSetOptions
        ),
        reflex_sleep: f!(abi::FEATURE_REFLEX, c"slReflexSleep", abi::SlReflexSleep),
        pcl_set_marker: f!(abi::FEATURE_PCL, c"slPCLSetMarker", abi::SlPclSetMarker),
        dlss_set_options: f!(
            abi::FEATURE_DLSS,
            c"slDLSSSetOptions",
            abi::SlDlssSetOptions
        ),
    };
    if backend_streamline() {
        log_version(sl, abi::FEATURE_DLSS_G, "DLSS Frame Generation");
        log_version(sl, abi::FEATURE_REFLEX, "Reflex");
    }
    if crate::slsr::backend_streamline() {
        log_version(sl, abi::FEATURE_DLSS, "DLSS Super Resolution");
    }
    let reflex = functions.reflex_set_options.is_some()
        && functions.reflex_sleep.is_some()
        && functions.pcl_set_marker.is_some();
    let have_fg = backend_streamline()
        && reflex
        && functions.dlssg_set_options.is_some()
        && functions.dlssg_get_state.is_some();
    let have_sr = crate::slsr::backend_streamline() && functions.dlss_set_options.is_some();
    *FUNCTIONS.lock().unwrap_or_else(|e| e.into_inner()) = Some(functions);
    DLSSG_PLUGIN_LOADED.store(have_fg, Release);
    REFLEX_READY.store(reflex && backend_streamline(), Release);
    crate::slsr::set_ready(have_sr);
    if crate::slsr::backend_streamline() && !have_sr {
        crate::slsr::set_unavailable("slDLSSSetOptions was not exported".into());
    }
    let queue = if have_fg {
        proxied_queue(sl, device)
    } else {
        None
    };
    FG_READY.store(queue.is_some(), Release);
    if backend_streamline() && queue.is_none() {
        tracing::warn!(
            "Streamline: DLSS Frame Generation stays off: the device hand-over did not complete"
        );
    }
    queue
}

fn functions() -> std::sync::MutexGuard<'static, Option<Functions>> {
    FUNCTIONS.lock().unwrap_or_else(|e| e.into_inner())
}

/// ProgrammingGuideDLSS_G §18: unload the DLSS-G *plugin* while Off so the
/// swap chain is truly native (no off-screen copy + queue sync). Mode Off alone
/// is not enough — the plugin must be unloaded via `slSetFeatureLoaded`.
/// Caller has released the old swap chain and drained its Present/GPU work.
pub(crate) fn set_dlssg_plugin_loaded(loaded: bool) -> bool {
    let Some(sl) = SL.get() else { return !loaded };
    if !FG_READY.load(Acquire) && loaded {
        // Device hand-over never completed; nothing to reload.
        return false;
    }
    if DLSSG_PLUGIN_LOADED.load(Acquire) == loaded {
        return !loaded
            || functions()
                .as_ref()
                .is_some_and(|f| f.dlssg_set_options.is_some() && f.dlssg_get_state.is_some());
    }
    // SAFETY: interposer export; feature id from the Streamline headers.
    let code = unsafe { (sl.set_feature_loaded)(abi::FEATURE_DLSS_G, loaded) };
    tracing::info!(
        loaded,
        code,
        result = abi::result_name(code),
        "Streamline: slSetFeatureLoaded(DLSS_G) for swap-chain rebuild (§18)"
    );
    if code != abi::RESULT_OK {
        return false;
    }
    DLSSG_PLUGIN_LOADED.store(loaded, Release);
    let mut slot = functions();
    let Some(fns) = slot.as_mut() else {
        return !loaded;
    };
    if loaded {
        let resolve = |name: &CStr| -> Option<*mut c_void> {
            let mut f = std::ptr::null_mut();
            // SAFETY: NUL-terminated name and out pointer.
            let code =
                unsafe { (sl.get_feature_function)(abi::FEATURE_DLSS_G, name.as_ptr(), &mut f) };
            if code != 0 || f.is_null() {
                None
            } else {
                Some(f)
            }
        };
        // SAFETY: header signatures for the reloaded plugin exports.
        fns.dlssg_set_options = resolve(c"slDLSSGSetOptions")
            .map(|f| unsafe { std::mem::transmute::<*mut c_void, abi::SlDlssgSetOptions>(f) });
        fns.dlssg_get_state = resolve(c"slDLSSGGetState")
            .map(|f| unsafe { std::mem::transmute::<*mut c_void, abi::SlDlssgGetState>(f) });
        if fns.dlssg_set_options.is_none() || fns.dlssg_get_state.is_none() {
            tracing::warn!("Streamline: DLSS-G plugin reloaded but SetOptions/GetState missing");
            return false;
        }
    } else {
        fns.dlssg_set_options = None;
        fns.dlssg_get_state = None;
    }
    true
}

/// Hooks used by [`crate::slsr`] after a successful device hand-over.
pub(crate) fn sr_hooks() -> Option<(&'static Sl, abi::SlDlssSetOptions, abi::SlEvaluateFeature)> {
    let sl = SL.get()?;
    let set = functions().as_ref()?.dlss_set_options?;
    Some((sl, set, sl.evaluate_feature))
}

/// A Streamline frame token for SR evaluate (same numbering as FG).
pub(crate) fn sr_frame_token(frame: u32) -> Option<*mut abi::FrameToken> {
    frame_token(SL.get()?, frame)
}

fn another_card(
    checked: Option<windows::Win32::Foundation::LUID>,
    made: windows::Win32::Foundation::LUID,
) -> Option<String> {
    let checked = checked?;
    (checked != made)
        .then(|| "the device was made on a different card from the one checked".to_owned())
}

#[cfg(test)]
mod card_tests {
    use super::{another_card, first_tried};
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Graphics::Dxgi::{DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE};

    fn luid(low: u32) -> LUID {
        LUID {
            LowPart: low,
            HighPart: 0,
        }
    }

    fn card(low: u32, software: bool) -> DXGI_ADAPTER_DESC1 {
        DXGI_ADAPTER_DESC1 {
            AdapterLuid: luid(low),
            Flags: if software {
                DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32
            } else {
                0
            },
            ..Default::default()
        }
    }

    /// #617: checked on the integrated GPU, device made on the dedicated one.
    #[test]
    fn streamline_stays_out_when_the_device_is_on_another_card() {
        assert_eq!(another_card(Some(luid(1)), luid(1)), None);
        assert_eq!(another_card(None, luid(1)), None);
        assert!(
            another_card(Some(luid(2)), luid(1)).is_some_and(|why| why.contains("different card"))
        );
    }

    #[test]
    fn the_first_hardware_card_of_the_order_is_checked() {
        let order = [
            Some(card(9, true)),
            Some(card(1, false)),
            Some(card(2, false)),
        ];
        assert_eq!(first_tried(&order), Some(1));
        // A card without a description is tried, as create_host_device does.
        assert_eq!(first_tried(&[Some(card(9, true)), None]), Some(1));
        assert_eq!(first_tried(&[Some(card(9, true))]), None);
        assert_eq!(first_tried(&[]), None);
    }
}

fn proxied_queue(sl: &Sl, device: &ID3D12Device) -> Option<ID3D12CommandQueue> {
    let mut raw = device.as_raw();
    // SAFETY: an owned reference of ours; on success `raw` is a new proxy
    // that holds its own reference to the device.
    let code = unsafe { (sl.upgrade_interface)(&mut raw) };
    if code != 0 || raw.is_null() || raw == device.as_raw() {
        tracing::warn!(
            "Streamline: the device was not upgraded: {} ({code})",
            abi::result_name(code)
        );
        return None;
    }
    // SAFETY: the proxy's one reference, now ours.
    let proxy_device = unsafe { ID3D12Device::from_raw(raw) };
    let desc = D3D12_COMMAND_QUEUE_DESC {
        Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
        ..Default::default()
    };
    // SAFETY: plain queue creation through the proxy.
    let proxy_queue: ID3D12CommandQueue = match unsafe { proxy_device.CreateCommandQueue(&desc) } {
        Ok(q) => q,
        Err(e) => {
            tracing::warn!(error = %e, "Streamline: no queue from the device proxy");
            return None;
        }
    };
    let mut native = std::ptr::null_mut();
    // SAFETY: a proxy queue; the native one comes back with a reference.
    let code = unsafe { (sl.get_native_interface)(proxy_queue.as_raw(), &mut native) };
    if code != 0 || native.is_null() {
        tracing::warn!(
            "Streamline: no native queue behind the proxy: {} ({code})",
            abi::result_name(code)
        );
        return None;
    }
    // SAFETY: the reference slGetNativeInterface added.
    let native = unsafe { ID3D12CommandQueue::from_raw(native) };
    tracing::info!(
        "Streamline: the direct queue was made through the device proxy (frame generation)"
    );
    let _ = PROXIES.set(Proxies {
        _device: proxy_device,
        queue: proxy_queue,
    });
    Some(native)
}

/// Streamline's proxy direct queue (swap-chain Present queue), when FG proxies
/// are live. Used to `Wait` a graphics fence before Present so staging→back
/// sync stays on the GPU timeline instead of a CPU `WaitForSingleObject`.
pub(crate) fn proxy_queue() -> Option<ID3D12CommandQueue> {
    live()
        .then(|| PROXIES.get().map(|p| p.queue.clone()))
        .flatten()
}

/// Streamline's proxy of `factory` and its proxy of the direct queue, for
/// the swap chain; `None` where frame generation through it is not ready
/// **or FG is currently off**.
///
/// NVIDIA ProgrammingGuideDLSS_G §18: keeping the proxy while DLSS-G is Off
/// forces an off-screen copy + queue sync on every Present (native stuck near
/// half rate until sleep/pacer slowly recovers). Only upgrade when FG is asked.
pub(crate) fn swap_chain_factory(
    factory: &IDXGIFactory2,
) -> Option<(IDXGIFactory2, ID3D12CommandQueue)> {
    if !FG_READY.load(Acquire) {
        return None;
    }
    if crate::dlssfg::streamline_requested_count() == 0 && !crate::dlssfg::asked_dynamic() {
        return None;
    }
    let sl = SL.get()?;
    let queue = PROXIES.get()?.queue.clone();
    let mut raw = factory.as_raw();
    // SAFETY: as for the device: a new proxy with its own reference.
    let code = unsafe { (sl.upgrade_interface)(&mut raw) };
    if code != 0 || raw.is_null() || raw == factory.as_raw() {
        tracing::warn!(
            "Streamline: the DXGI factory was not upgraded: {} ({code})",
            abi::result_name(code)
        );
        FG_READY.store(false, Release);
        return None;
    }
    // SAFETY: the proxy's reference, now ours.
    Some((unsafe { IDXGIFactory2::from_raw(raw) }, queue))
}

/// Proxy / native swap chain COM released (FG rebuild). Clears [`live`] so
/// Present tagging stops before [`set_dlssg_plugin_loaded`] runs.
pub(crate) fn swap_chain_dropped() {
    SWAP_CHAIN_PROXIED.store(false, Release);
}

pub(crate) fn swap_chain_made(proxied: bool, error: Option<&windows::core::Error>) {
    SWAP_CHAIN_PROXIED.store(proxied, Release);
    SWAP_CHAIN_EVER.store(true, Release);
    if proxied {
        tracing::info!(
            buffers = buffers(),
            "Streamline: our swap chain is Streamline's proxy; DLSS Frame Generation runs on its presents"
        );
    } else if let Some(error) = error {
        // Failed upgrade — keep FG_READY so a later FG On can retry the proxy.
        tracing::warn!(
            error = %error,
            "Streamline: the swap chain could not be made through the proxy; using a native chain"
        );
    } else {
        // Intentional native chain while FG is Off (§18). Do not clear FG_READY:
        // the device proxy stays; only the swap chain leaves proxy mode.
        tracing::info!("Streamline: swap chain is native while frame generation is off");
    }
}

fn frame_token(sl: &Sl, index: u32) -> Option<*mut abi::FrameToken> {
    let mut token = std::ptr::null_mut();
    // SAFETY: an out pointer and an index.
    let code = unsafe { (sl.get_new_frame_token)(&mut token, &index) };
    (code == 0 && !token.is_null()).then_some(token)
}

/// Frame numbers given to Streamline are 32-bit and never 0.
fn index(frame: u64) -> u32 {
    (frame as u32).max(1)
}

// Reflex through Streamline, for `crate::reflex` (same frame numbers, same
// marker kinds: SL's PCL markers are NVAPI's).

/// `slReflexSetOptions`: 0 off, 1 low latency, 2 with boost. The SL result.
pub(crate) fn reflex_set(mode: u32) -> i32 {
    let Some(set) = functions().as_ref().and_then(|f| f.reflex_set_options) else {
        return -1;
    };
    let options = abi::ReflexOptions {
        base: abi::BaseStructure::new(abi::REFLEX_OPTIONS, 1),
        mode,
        frame_limit_us: 0,
        // Keep false unless the title itself emits a full marker timeline;
        // OptiScaler/NVIDIA samples only set true when game markers are real.
        use_markers_to_optimize: false,
        virtual_key: 0,
        id_thread: 0,
    };
    // SAFETY: filled options.
    unsafe { set(&options) }
}

/// `slReflexSleep` for frame `frame`.
pub(crate) fn reflex_sleep(frame: u64) -> i32 {
    let (Some(sl), Some(sleep)) = (SL.get(), functions().as_ref().and_then(|f| f.reflex_sleep))
    else {
        return -1;
    };
    let Some(token) = frame_token(sl, index(frame)) else {
        return -1;
    };
    // SAFETY: a live frame token.
    unsafe { sleep(token) }
}

/// `slPCLSetMarker` of `kind` (NVAPI's numbering) for frame `frame`.
pub(crate) fn pcl_marker(frame: u64, kind: u32) -> i32 {
    let (Some(sl), Some(marker)) = (
        SL.get(),
        functions().as_ref().and_then(|f| f.pcl_set_marker),
    ) else {
        return -1;
    };
    let Some(token) = frame_token(sl, index(frame)) else {
        return -1;
    };
    // SAFETY: a live frame token.
    unsafe { marker(kind, token) }
}

// Frame generation at the present.

#[derive(Default)]
struct State {
    /// Sizes of the last successfully tagged and enabled frame.
    previous_sizes: Option<[[u32; 2]; 3]>,
    /// Next tagged present must Reset once (after menu / FG was turned off).
    force_reset: bool,
    /// Frame generation on, and the frames generated to each it was asked.
    on: bool,
    generated: u32,
    /// Streamline `DLSSGMode::eDynamic` is active.
    dynamic: bool,
    /// Last `dynamic_target_frame_rate` written (bits of f32).
    dynamic_fps_bits: u32,
    /// `DlssgState.is_dynamic_mfg_supported` once known (`None` = not queried).
    dynamic_supported: Option<bool>,
    /// The most the card generates natively, as DLSS-G reported (0 not asked yet).
    native_most: u32,
    /// A failed capability query must never be promoted by an unlocker.
    capability_known: bool,
    /// Effective most frames generated after MFG unlocker policy (0 not asked yet).
    most: u32,
    /// True after `slDLSSGSetOptions` stepped down from a rejected higher count.
    stepped_down: bool,
    /// When it stepped down, so the asked count is tried again after
    /// [`STEP_DOWN_RETRY`] instead of never ([`State::retry_step_down`]).
    stepped_down_at: Option<Instant>,
    /// Next `switch` must re-issue `slDLSSGSetOptions` (stuck FG / present error).
    needs_rearm: bool,
    /// Consecutive untagged presents while FG is still wanted. Keeping FG
    /// On with null depth/MV/HUDLess tags flashed hair/lights; Off (retain)
    /// on the first miss — see [`UNTAGGED_OFF_AFTER`].
    untagged_streak: u32,
    /// The camera watch: a hard shot cut Resets the history once (cinematic
    /// multi-cam); a fast pan, a sprint or a fast vehicle does not, however
    /// long a frame runs ([`CutWatch`]).
    cut: CutWatch,
    /// Presents left to keep FG Off (with retain) after a shot cut so no
    /// interpolated frames bridge two unrelated cameras (black-bar ghosts).
    cut_skip: u32,
    /// Last known depth/MV render size for `DlssgOptions::mvec_depth_*`
    /// (upscaler internal). Unset until the first tagged present.
    last_mvec_depth: Option<[u32; 2]>,
    /// Input reservations, retired only after the GPU finishes reading them.
    kept: Vec<InputLease>,
    /// Fallback for SDK versions which do not return an input-completion fence.
    input_completion: Option<(ID3D12Fence, u64)>,
}

struct InputLease {
    _resource: Box<dyn std::any::Any + Send>,
    completion: Option<(ID3D12Fence, u64)>,
}

impl State {
    /// A count DLSS-G refused once is not refused forever: card memory freed,
    /// the feature remade, another area loaded. Pinned to the fallback for the
    /// whole run, the menu's 6x quietly ran at 2x — exactly the "multi-frame
    /// generation gains little / does not take effect" a player sees, with no
    /// line saying why. So the asked count is tried again a while later; if
    /// the SDK still refuses it, it steps down again and waits another while.
    fn retry_step_down(&mut self) {
        if !self.stepped_down
            || self
                .stepped_down_at
                .is_some_and(|at| at.elapsed() < STEP_DOWN_RETRY)
        {
            return;
        }
        self.stepped_down = false;
        self.stepped_down_at = None;
        tracing::info!(
            "Streamline: trying the asked frame generation count again after a step down"
        );
    }

    fn retire_inputs(&mut self) {
        self.kept.retain(|lease| {
            lease.completion.as_ref().is_none_or(|(fence, value)| {
                // SAFETY: the lease owns a reference to the completion fence.
                let done = unsafe { fence.GetCompletedValue() };
                done == u64::MAX || done < *value
            })
        });
    }

    fn complete_inputs(&mut self, raw: *mut c_void, value: u64) {
        if self.kept.iter().all(|lease| lease.completion.is_some()) {
            self.retire_inputs();
            return;
        }
        // GetState supplies a borrowed D3D12 fence. Take our own COM reference;
        // never assume that returning from Present means its GPU reads ended.
        let completion = if !raw.is_null() && value != 0 {
            // SAFETY: the successful SDK query returned this ID3D12Fence.
            unsafe { ID3D12Fence::from_raw_borrowed(&raw) }.map(|f| (f.clone(), value))
        } else {
            // Default queue parallelism blocks the presenting queue behind FG.
            // A marker on that same queue also covers temporary Off presents.
            crate::host::host().and_then(|host| {
                if self.input_completion.is_none() {
                    // SAFETY: plain fence creation on the live device.
                    let fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.ok()?;
                    self.input_completion = Some((fence, 0));
                }
                let (fence, next) = self.input_completion.as_mut()?;
                let value = *next + 1;
                let queue = proxy_queue().unwrap_or_else(|| host.graphics_queue().clone());
                // SAFETY: marker after this Present's work on its actual queue.
                unsafe { queue.Signal(&*fence, value) }.ok()?;
                *next = value;
                Some((fence.clone(), value))
            })
        };
        if let Some(completion) = completion {
            for lease in &mut self.kept {
                if lease.completion.is_none() {
                    lease.completion = Some(completion.clone());
                }
            }
        }
        self.retire_inputs();
    }
}

/// Keep DLSS-G armed through this many untagged presents before Off.
/// One–two misses are common when depth/MV lag a hard look; flipping Off
/// each time hitching the turn and costing native FPS on the next On.
/// Off (with retain) on the first untagged present. Staying On for several
/// presents with null tags made DLSS-G invent lighting on hair edges.
const UNTAGGED_OFF_AFTER: u32 = 1;

/// How long a count DLSS-G stepped down from is kept before the asked one is
/// tried again ([`State::retry_step_down`]).
const STEP_DOWN_RETRY: std::time::Duration = std::time::Duration::from_secs(30);

/// Why a frame was not tagged / switched for Streamline FG (#3318-style counters).
static WHY_NO_INPUTS: AtomicU64 = AtomicU64::new(0);
static WHY_TAG_FAIL: AtomicU64 = AtomicU64::new(0);
static WHY_SWITCH_FAIL: AtomicU64 = AtomicU64::new(0);
static WHY_REARM: AtomicU64 = AtomicU64::new(0);

static STATE: Mutex<Option<State>> = Mutex::new(None);
static FG_PER: AtomicU32 = AtomicU32::new(1);
static FG_STATUS: AtomicU32 = AtomicU32::new(0);
static TAGGED: AtomicU64 = AtomicU64::new(0);
static UNTAGGED: AtomicU64 = AtomicU64::new(0);
static SHOWN: AtomicU64 = AtomicU64::new(0);
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// `sl::Resource` for a live D3D12 texture, with 2D metadata filled from `GetDesc`
/// (community #3140). Callers that only have a raw pointer may still use
/// [`abi::Resource::texture`] and leave metadata zero.
pub(crate) fn resource_from_texture(texture: &ID3D12Resource, state: u32) -> abi::Resource {
    // SAFETY: COM pointer owned by the caller for the duration of tagging.
    let desc = unsafe { texture.GetDesc() };
    abi::Resource::texture(texture.as_raw(), state).with_desc(
        desc.Width as u32,
        desc.Height,
        desc.Format.0 as u32,
        desc.MipLevels as u32,
        desc.DepthOrArraySize as u32,
    )
}

/// Before the present of frame `frame` (its Reflex number) of a picture of
/// `size` (the back buffer's): the frame's constants and tags, and frame
/// generation switched as the layer's setting asks. Call only on a swap
/// chain that is Streamline's ([`live`]).
///
/// `hudless` is the colour without the title's interface ([`crate::hudless`]),
/// when captured; tagged as `BUFFER_HUDLESS_COLOR` so DLSS-G excludes UI.
/// Hold the `Arc` (not a bare COM clone): the HUDLess pool frees a slot when
/// `Arc::strong_count == 1`, so dropping the Arc at Present let the next copy
/// overwrite a texture Streamline was still reading — FG then locked onto a
/// smeared colour while the real back buffer looked fine.
pub(crate) fn before_present(
    frame: u64,
    size: [u32; 2],
    hudless: Option<std::sync::Arc<ID3D12Resource>>,
) {
    if !live() {
        return;
    }
    let Some(sl) = SL.get() else { return };
    let Some(functions) = functions().as_ref().copied() else {
        return;
    };
    PRESENTS.fetch_add(1, Relaxed);
    let (anr, wanted) = crate::dlssfg::streamline_request();
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = state.get_or_insert_with(State::default);
    state.retire_inputs();
    // Always consume this present's input, including off / ANR / missing Reflex.
    let inputs = crate::dlssfg::for_streamline(wanted != 0 && frame != 0 && !anr, frame);
    let previous_sizes = state.previous_sizes.take();
    if frame == 0 || anr {
        // Reflex is not active: no frame number, no markers, no generation.
        if wanted != 0 {
            once!(
                warn,
                "Streamline: a present without a Reflex frame number (Reflex refused?): frame generation needs Reflex"
            );
        }
        switch(&functions, state, false, wanted, size, None);
        return;
    }
    let Some(token) = frame_token(sl, index(frame)) else {
        once!(warn, frame, "Streamline: no frame token");
        switch(&functions, state, false, wanted, size, None);
        return;
    };
    let viewport = abi::ViewportHandle::new(VIEWPORT_FG);
    let sizes = inputs.as_ref().map(|f| [f.render, f.vectors_size, size]);
    // Drop HUDLess when it does not match the back buffer — a mismatched
    // tag shimmers scene lighting under 3x FG on mid-tier cards.
    let hudless = hudless.filter(|t| {
        // SAFETY: live capture texture.
        let d = unsafe { t.GetDesc() };
        d.Width == u64::from(size[0]) && d.Height == size[1]
    });
    // HUDLess must belong to this present. Reusing the preceding present's
    // colour with current depth/motion vectors makes thin geometry (especially
    // hair) shimmer or flash white when the camera or lighting moves.
    let mut hudless_res = hudless
        .as_ref()
        .map(|t| resource_from_texture(t.as_ref(), INPUT_STATE));
    // HUDLess capture is optional (and can be explicitly disabled). Missing
    // colour must not suppress otherwise valid depth/MV and leave FG off.
    let tagged = match &inputs {
        Some(f) => {
            // Resolution / menu gap, plus discontinuous camera shot cuts
            // (built-in cinematic multi-cam). History Reset clears black-bar
            // ghosts. Do **not** Off-skip: at dynamic MFG that Off→On thrash
            // re-runs SetOptions, spikes present_ms (log max ~180ms), and
            // flashes hair/lighting. The watch judges a step against the
            // motion the presents before it showed, so a fast pan, a sprint
            // and a fast vehicle stay below it (a fixed metre threshold used
            // to reset every long frame of one — the picture jumped while the
            // camera turned in a moving car, [`CutWatch`]).
            let cut = state.cut.observe(f.pose, Instant::now());
            if cut {
                state.force_reset = true;
                once!(
                    info,
                    "Streamline: camera shot cut — FG history Reset (no Off-skip; keeps dynamic MFG armed)"
                );
            }
            // The first tagged input after FG was off starts a new temporal
            // sequence. Do not seed the SDK with history from before startup,
            // even when the render and output sizes happen to be unchanged.
            let reset = state.force_reset
                || (wanted != 0 && !state.on)
                || sizes_jumped(previous_sizes, sizes)
                || cut;
            let constants = f.constants(reset);
            let mut depth = resource_from_texture(&f.depth, INPUT_STATE);
            let mut vectors = resource_from_texture(&f.vectors, INPUT_STATE);
            let mut tags = vec![
                abi::ResourceTag::new(
                    &mut depth,
                    abi::BUFFER_DEPTH,
                    abi::VALID_UNTIL_PRESENT,
                    abi::Extent::sized(f.render),
                ),
                abi::ResourceTag::new(
                    &mut vectors,
                    abi::BUFFER_MOTION_VECTORS,
                    abi::VALID_UNTIL_PRESENT,
                    abi::Extent::sized(f.vectors_size),
                ),
            ];
            if let Some(hud) = hudless_res.as_mut() {
                tags.push(abi::ResourceTag::new(
                    hud,
                    abi::BUFFER_HUDLESS_COLOR,
                    abi::VALID_UNTIL_PRESENT,
                    abi::Extent::sized(size),
                ));
            } else {
                // Clear the previous colour tag; never pair cached HUDLess
                // from another present with this frame's depth/MV.
                tags.push(abi::ResourceTag::new(
                    std::ptr::null_mut(),
                    abi::BUFFER_HUDLESS_COLOR,
                    abi::VALID_UNTIL_PRESENT,
                    abi::Extent::sized(size),
                ));
            }
            let tagged = tag_frame(
                // SAFETY: constants for this frame and viewport.
                || unsafe { (sl.set_constants)(&constants, token, &viewport) },
                // SAFETY: the tags reference live inputs whose writes preceded this present.
                || unsafe {
                    (sl.set_tag_for_frame)(
                        token,
                        &viewport,
                        tags.as_ptr(),
                        tags.len() as u32,
                        std::ptr::null_mut(),
                    )
                },
            );
            if tagged {
                once!(
                    info,
                    render = ?f.render,
                    motion_vectors = ?f.vectors_size,
                    back_buffer = ?size,
                    hudless = hudless.is_some(),
                    camera = f.has_camera(),
                    near = constants.camera_near,
                    far = constants.camera_far,
                    fov = constants.camera_fov,
                    depth_inverted = constants.depth_inverted,
                    jitter = ?constants.jitter_offset,
                    mvec_scale = ?constants.mvec_scale,
                    "Streamline: the first frame with depth and motion vectors tagged"
                );
            }
            tagged
        }
        None => {
            WHY_NO_INPUTS.fetch_add(1, Relaxed);
            false
        }
    };
    // Menus / gaps: Off (retain) on the first untagged present. FG needs
    // matching depth and motion vectors; HUDLess is optional.
    // `cut_skip` remains for older paths.
    let enable = if wanted == 0 {
        state.untagged_streak = 0;
        state.cut_skip = 0;
        false
    } else if state.cut_skip > 0 {
        state.cut_skip -= 1;
        state.untagged_streak = 0;
        false
    } else if tagged {
        state.untagged_streak = 0;
        true
    } else {
        state.untagged_streak = state.untagged_streak.saturating_add(1);
        state.on && state.untagged_streak < UNTAGGED_OFF_AFTER
    };
    if !tagged && state.on && enable {
        // Only null tags when FG would stay On without fresh inputs (should be
        // rare with UNTAGGED_OFF_AFTER=1). Prefer Off+retain over null tags.
        let tags = [
            abi::BUFFER_DEPTH,
            abi::BUFFER_MOTION_VECTORS,
            abi::BUFFER_HUDLESS_COLOR,
        ]
        .map(|kind| {
            abi::ResourceTag::new(
                std::ptr::null_mut(),
                kind,
                abi::VALID_UNTIL_PRESENT,
                abi::Extent::sized(size),
            )
        });
        // SAFETY: null tags invalidate the corresponding resources for this frame.
        unsafe {
            (sl.set_tag_for_frame)(
                token,
                &viewport,
                tags.as_ptr(),
                tags.len() as u32,
                std::ptr::null_mut(),
            )
        };
    }
    if tagged {
        TAGGED.fetch_add(1, Relaxed);
    } else {
        UNTAGGED.fetch_add(1, Relaxed);
        if inputs.is_some() {
            WHY_TAG_FAIL.fetch_add(1, Relaxed);
        }
    }
    let mvec_depth = inputs.as_ref().map(|f| f.render);
    if let Some(f) = inputs {
        state.kept.push(InputLease { _resource: f.keep, completion: None });
        if let Some(hud) = hudless {
            // Keep the Arc so the HUDLess pool does not reuse this slot.
            state.kept.push(InputLease { _resource: Box::new(hud), completion: None });
        }
    }
    let was_on = state.on;
    switch(&functions, state, enable, wanted, size, mvec_depth);
    // Menu Off needs a Reset on the next On. Brief untagged Off+retain must
    // not — recovering with Reset every miss flashed hair under FG alone.
    if was_on && !state.on && wanted == 0 {
        state.force_reset = true;
    }
    // The camera watch advanced on the tagged present itself
    // ([`CutWatch::observe`]), including cut-skip Off frames, so the next
    // shot is compared to this camera and not the pre-cut one.
    if tagged && state.on {
        state.force_reset = false;
        state.previous_sizes = sizes;
    } else if !enable {
        state.previous_sizes = if wanted != 0 { previous_sizes } else { None };
        if wanted == 0 {
            state.cut.forget();
        }
    } else {
        state.previous_sizes = previous_sizes;
    }
}

/// True when render / MV / back-buffer extents jumped enough to need a
/// history Reset. Ignores ±8 px DRS chatter that otherwise resets every
/// frame and flickers shadows on mid-tier 3x FG. Wider (±16) left mid-range
/// history stale and looked soft/blurry.
fn sizes_jumped(previous: Option<[[u32; 2]; 3]>, now: Option<[[u32; 2]; 3]>) -> bool {
    let (Some(prev), Some(cur)) = (previous, now) else {
        return previous != now;
    };
    prev.iter()
        .zip(cur)
        .any(|(a, b)| a[0].abs_diff(b[0]) > 8 || a[1].abs_diff(b[1]) > 8)
}

/// The step between two cameras: how far the eye went (metres), how far the
/// look turned (degrees), and how far the field of view changed (degrees).
#[derive(Clone, Copy, Default)]
struct Step {
    distance: f32,
    degrees: f32,
    fov: f32,
}

impl Step {
    fn between(previous: crate::dlssfg::StreamlinePose, now: crate::dlssfg::StreamlinePose) -> Self {
        let dot = (previous.look[0] * now.look[0]
            + previous.look[1] * now.look[1]
            + previous.look[2] * now.look[2])
            .clamp(-1.0, 1.0);
        let dx = previous.pos[0] - now.pos[0];
        let dy = previous.pos[1] - now.pos[1];
        let dz = previous.pos[2] - now.pos[2];
        Step {
            distance: (dx * dx + dy * dy + dz * dz).sqrt(),
            degrees: dot.acos().to_degrees(),
            fov: (previous.fov_degrees - now.fov_degrees).abs(),
        }
    }
}

/// A step this far past what the presents before showed is a cut, whatever
/// the frame time: a camera cannot accelerate that fast in one frame.
const CUT_OUTLIER: f32 = 4.0;
/// What is always a cut, however fast the camera was already moving.
const CUT_DISTANCE_CEILING_M: f32 = 30.0;
const CUT_TURN_CEILING_DEG: f32 = 170.0;
const CUT_FOV_CEILING_DEG: f32 = 40.0;
/// What is a cut where nothing of the motion before is known, per 60 Hz
/// frame: a staged multi-cam teleport, a reverse look, a hard FOV jump.
const CUT_DISTANCE_FLOOR_M: f32 = 3.0;
const CUT_TURN_FLOOR_DEG: f32 = 90.0;
const CUT_FOV_FLOOR_DEG: f32 = 12.0;
/// A long frame cannot be told from a fast camera: the floors grow with the
/// frame time up to this many 60 Hz frames.
const FLOOR_FRAMES: f32 = 8.0;
/// The frame time the floors are stated for (one 60 Hz frame, seconds).
const FRAME_S: f32 = 1.0 / 60.0;

/// The camera watch across tagged presents: what the last camera was, when it
/// was, and how fast the presents before this one moved.
///
/// A cut is a *discontinuity*, not a large step. Fixed thresholds in world
/// units called every long frame of a fast vehicle a staged camera — 0.7 m a
/// frame at 60 m/s, far more when a frame runs long — and reset DLSS-G's
/// history. The reset is what a player sees as the picture jumping while the
/// camera turns in a moving car: the frames right after it are extrapolated
/// from no history at all. So a step is judged against the motion the
/// presents before it showed (metres, degrees and FOV degrees a second), and
/// only a step far past that — or past an absolute ceiling — is a cut.
#[derive(Clone, Copy, Default)]
struct CutWatch {
    pose: Option<crate::dlssfg::StreamlinePose>,
    at: Option<Instant>,
    /// Motion of the presents before this one, a second.
    speed: f32,
    turn: f32,
    fov: f32,
    /// Tagged presents since the last camera. The first camera after a gap
    /// adopts without a Reset: comparing across it looked like a hard cut and
    /// flashed hair and lights under FG alone.
    gap: u32,
}

impl CutWatch {
    /// Takes this present's camera (`None`: the frame had none) and says
    /// whether it is a cut from the one before.
    fn observe(&mut self, now: Option<crate::dlssfg::StreamlinePose>, at: Instant) -> bool {
        let Some(now) = now else {
            // A one-frame missing camera hook is common (viewport swap, menu):
            // keep the last camera and catch a real jump when it comes back.
            self.gap = self.gap.saturating_add(1);
            return false;
        };
        let Some(previous) = self.pose else {
            self.adopt(now, at);
            return false;
        };
        let elapsed = self
            .at
            .map_or(0.0, |last| at.saturating_duration_since(last).as_secs_f32());
        // The camera came back after a gap, or two presents share an instant:
        // there is nothing to compare the step with. Adopt, never reset.
        if self.gap > 0 || elapsed <= 0.0 {
            self.adopt(now, at);
            return false;
        }
        let step = Step::between(previous, now);
        let cut = self.is_cut(step, elapsed);
        // A cut starts the history anew: the motion before it says nothing of
        // the motion after, so the next step must not be judged by it.
        if cut {
            self.speed = 0.0;
            self.turn = 0.0;
            self.fov = 0.0;
        } else {
            self.speed = learn(self.speed, step.distance / elapsed);
            self.turn = learn(self.turn, step.degrees / elapsed);
            self.fov = learn(self.fov, step.fov / elapsed);
        }
        self.adopt(now, at);
        cut
    }

    /// Whether `step` over `elapsed` seconds is a cut, the camera having moved
    /// as the presents before it did.
    fn is_cut(&self, step: Step, elapsed: f32) -> bool {
        // A long frame moves the camera further without the camera having
        // jumped, so what is "large" grows with the frame time, up to a point.
        let frames = (elapsed / FRAME_S).clamp(1.0, FLOOR_FRAMES);
        let floor = |per_frame: f32| per_frame * frames;
        let expected = |rate: f32| rate * elapsed * CUT_OUTLIER;
        let pos_cut = step.distance > floor(CUT_DISTANCE_FLOOR_M).max(expected(self.speed))
            || step.distance > CUT_DISTANCE_CEILING_M;
        let look_cut = step.degrees > floor(CUT_TURN_FLOOR_DEG).max(expected(self.turn))
            || step.degrees > CUT_TURN_CEILING_DEG;
        let fov_cut = step.fov > floor(CUT_FOV_FLOOR_DEG).max(expected(self.fov))
            || step.fov > CUT_FOV_CEILING_DEG;
        // Large yaw plus a step — a staged camera, not a follow-cam orbit. The
        // step is judged against the motion before, as everywhere above.
        let staged = step.degrees > 60.0
            && step.distance > 1.0_f32.max(expected(self.speed));
        pos_cut || look_cut || fov_cut || staged
    }

    fn adopt(&mut self, pose: crate::dlssfg::StreamlinePose, at: Instant) {
        self.pose = Some(pose);
        self.at = Some(at);
        self.gap = 0;
    }

    /// Frame generation is off: nothing of the camera before it is a
    /// continuation of what comes next.
    fn forget(&mut self) {
        *self = CutWatch::default();
    }
}

/// A rate a second learned from one step: a faster step is taken at once (a
/// fast pan must not be judged by the slow frames before it), a slower one
/// only partly, so one frame's pause does not hide the next frame's jump.
fn learn(before: f32, now: f32) -> f32 {
    if now > before { now } else { before * 0.6 + now * 0.4 }
}

/// Release DLSS-G after Present and GPU work have drained. A retained temporary
/// Off still owns SDK allocations: explicitly free them before another chain or
/// title render target is allocated. Keep inputs alive if shutdown fails.
pub(crate) fn disable_now() -> bool {
    if !live() {
        return true;
    }
    let Some(set_options) = functions().as_ref().and_then(|f| f.dlssg_set_options) else {
        return false;
    };
    let Some(sl) = SL.get() else { return false };
    let mut slot = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = slot.as_mut() else {
        drop(slot);
        crate::reflex::reset_pacing_after_fg();
        return true;
    };
    if state.on || state.generated != 0 || state.native_most != 0 || !state.kept.is_empty() {
        let viewport = abi::ViewportHandle::new(VIEWPORT_FG);
        let mut options = abi::DlssgOptions::new(abi::DLSSG_OFF);
        // No RETAIN, including when the preceding mode was temporary Off.
        options.flags = 0;
        options.num_frames_to_generate = 1;
        options.num_back_buffers = buffers();
        // SAFETY: the caller has drained Present/GPU work; no concurrent SL calls.
        let code = unsafe { set_options(&viewport, &options) };
        tracing::info!(
            code,
            result = abi::result_name(code),
            "Streamline: DLSS Frame Generation set Off before resource release"
        );
        if code != abi::RESULT_OK && code != abi::RESULT_WARN_OUT_OF_VRAM {
            return false;
        }
        // SAFETY: Off was applied and all work using this viewport has drained.
        let code = unsafe { (sl.free_resources)(abi::FEATURE_DLSS_G, &viewport) };
        if code != abi::RESULT_OK {
            tracing::error!(
                code,
                result = abi::result_name(code),
                "Streamline: DLSS-G resource release failed; retaining inputs and deferring rebuild"
            );
            return false;
        }
        tracing::info!("Streamline: DLSS-G viewport resources explicitly released");
        *state = State {
            force_reset: true,
            ..State::default()
        };
    }
    FG_PER.store(1, Relaxed);
    drop(slot);
    crate::dlssfg::discard_streamline_inputs();
    // Bounce Reflex Off→current so sleep is not stuck on FG GPU times.
    crate::reflex::reset_pacing_after_fg();
    true
}

/// Menu turned FG on: ensure Reflex Low Latency is applied before the next
/// Present tags DLSS-G (avoids "Reflex not seen" → deep queue after Off→On).
pub(crate) fn arm_reflex_for_fg() {
    if !live() || !reflex_ready() {
        return;
    }
    crate::reflex::reassert();
}

fn tag_frame(set_constants: impl FnOnce() -> i32, set_tags: impl FnOnce() -> i32) -> bool {
    let code = set_constants();
    if code != abi::RESULT_OK {
        once!(
            warn,
            "Streamline: slSetConstants: {} ({code})",
            abi::result_name(code)
        );
        return false;
    }
    let code = set_tags();
    if code != abi::RESULT_OK {
        once!(
            warn,
            "Streamline: slSetTagForFrame: {} ({code})",
            abi::result_name(code)
        );
    }
    code == abi::RESULT_OK
}

fn switch(
    functions: &Functions,
    state: &mut State,
    on: bool,
    wanted: u32,
    size: [u32; 2],
    mvec_depth: Option<[u32; 2]>,
) {
    let Some(set_options) = functions.dlssg_set_options else {
        return;
    };
    let viewport = abi::ViewportHandle::new(VIEWPORT_FG);
    let want_dynamic = on && wanted != 0 && crate::dlssfg::asked_dynamic();
    // Dynamic MFG target = displayed FPS Streamline should aim for.
    // Explicit `LARP_DYNAMIC_MFG_FPS` wins; `0` / unset = the monitor refresh
    // (ProgrammingGuide / our env docs). Never pass 0.0 into SetOptions — that
    // left eDynamic stuck at the num_frames ceiling instead of tracking Hz.
    let dynamic_fps = {
        let asked = crate::dlssfg::dynamic_target_fps();
        if asked > 0.0 {
            asked
        } else {
            crate::dxgi::host_refresh() as f32
        }
    };
    let dynamic_fps_bits = dynamic_fps.to_bits();
    let on = on && wanted != 0;
    // Depth/MV footprint for FG resource sizing. Prefer this present's render
    // size (upscaler internal); fall back to last known, then back-buffer.
    if let Some(m) = mvec_depth.filter(|m| m[0] > 0 && m[1] > 0) {
        state.last_mvec_depth = Some(m);
    }
    let mvec = state.last_mvec_depth.unwrap_or(size);
    if on && state.native_most == 0 {
        crate::mfg::try_unlock_loaded_providers();
        let mut options = abi::DlssgOptions::new(abi::DLSSG_ON);
        options.num_back_buffers = buffers();
        options.color_width = size[0];
        options.color_height = size[1];
        options.mvec_depth_width = mvec[0];
        options.mvec_depth_height = mvec[1];
        let mut s = abi::DlssgState::default();
        // SAFETY: a structure to fill, options informing the estimate.
        let code = functions
            .dlssg_get_state
            .map_or(-1, |get| unsafe { get(&viewport, &mut s, &options) });
        crate::mfg::try_unlock_loaded_providers();
        let native_most = if code == 0 {
            s.num_frames_to_generate_max.clamp(1, 5)
        } else {
            1
        };
        state.native_most = native_most;
        state.capability_known = code == 0;
        state.most = effective_streamline_max(native_most, state.capability_known);
        if code == 0 {
            state.dynamic_supported = Some(s.is_dynamic_mfg_supported != 0);
        }
        tracing::info!(
            most = state.most,
            native_most,
            dynamic_mfg = state.dynamic_supported,
            code,
            "Streamline: DLSS Frame Generation: most frames generated to each on this card"
        );
    } else if on && state.native_most != 0 {
        state.retry_step_down();
        let refreshed = effective_streamline_max(state.native_most, state.capability_known);
        if refreshed != state.most {
            state.most = refreshed;
        }
    }
    // Dynamic MFG only when the runtime reports support; otherwise keep a fixed ceiling.
    let use_dynamic = want_dynamic && state.dynamic_supported != Some(false);
    let generated = if on { wanted.min(state.most.max(1)) } else { 0 };
    if on == state.on
        && generated == state.generated
        && use_dynamic == state.dynamic
        && (!use_dynamic || dynamic_fps_bits == state.dynamic_fps_bits)
        && !state.needs_rearm
    {
        return;
    }
    if state.needs_rearm {
        WHY_REARM.fetch_add(1, Relaxed);
        state.needs_rearm = false;
    }
    if on {
        crate::mfg::try_unlock_loaded_providers();
    }
    // Retain only while FG may come back soon (still wanted, or turning On).
    // User Off (wanted == 0) must release or pacing / smear linger for seconds.
    let retain = on || wanted != 0;
    let try_set = |enable: bool, gen_count: u32, dynamic: bool, retain: bool| -> i32 {
        let mode = if !enable {
            abi::DLSSG_OFF
        } else if dynamic {
            abi::DLSSG_DYNAMIC
        } else {
            abi::DLSSG_ON
        };
        let mut options = abi::DlssgOptions::new(mode);
        // Ceiling for dynamic mode; fixed count otherwise. Avoid thrashing rebuilds.
        options.num_frames_to_generate = gen_count.max(1);
        options.flags = if retain {
            abi::DLSSG_RETAIN_RESOURCES_WHEN_OFF
        } else {
            0
        };
        options.num_back_buffers = buffers();
        options.color_width = size[0];
        options.color_height = size[1];
        // Tell DLSS-G the depth/MV footprint (render size under an upscaler).
        // Leaving these 0 made FG size as if inputs matched the back buffer.
        options.mvec_depth_width = mvec[0];
        options.mvec_depth_height = mvec[1];
        options.dynamic_target_frame_rate = if dynamic { dynamic_fps } else { 0.0 };
        options.on_error_callback = Some(present_error);
        // SAFETY: filled options for viewport 0, on the presenting thread.
        unsafe { set_options(&viewport, &options) }
    };
    let was_on = state.on;
    let code = try_set(on, generated, use_dynamic, retain);
    tracing::info!(
        on,
        dynamic = use_dynamic,
        target_fps = dynamic_fps,
        asked_target = crate::dlssfg::dynamic_target_fps(),
        times = if on { generated + 1 } else { 1 },
        mvec_depth = ?mvec,
        color = ?size,
        code,
        result = abi::result_name(code),
        "Streamline: DLSS Frame Generation switched"
    );
    if on && !was_on && code == abi::RESULT_OK {
        // Opt-in LARP_FG_OWN_DLSS: retry OWN→DLSS Quality if NGX was not ready
        // at ask time. Default keeps the user's upscaler.
        if crate::dlss::upscaler() == crate::dlss::OWN
            && crate::dlss::promote_for_streamline_fg()
            && swap_chain_was_made()
        {
            crate::dlss::defer_fg_swapchain_rebuild_after_promote();
        }
        // D3D Present blocks until FG GPU finishes (eBlockPresentingClientQueue).
        // DlssgOptions.color_* is always the back-buffer / output size; an
        // upscaler only shrinks mvec/depth (and the title's render). FG still
        // generates at full output res — so Present often stays ≈20–25ms @1080p
        // even with DLSS Performance/Ultra Performance (measured).
        if crate::dlss::upscaler() == crate::dlss::OWN {
            once!(
                warn,
                width = size[0],
                height = size[1],
                "Streamline: FG without an upscaler — Present waits on full-res FG GPU (color=output). DLSS/FSR lowers title+mvec/depth cost but FG color stays output-sized; native FPS may still be Present-bound"
            );
        } else {
            once!(
                info,
                width = size[0],
                height = size[1],
                "Streamline: FG color size follows the swap chain (output); upscaler only reduces mvec/depth / title render — Present can remain ~frame-time while MFG runs at output resolution"
            );
        }
    }
    if code == abi::RESULT_OK || code == abi::RESULT_WARN_OUT_OF_VRAM {
        if on && !was_on {
            crate::mfg::try_unlock_loaded_providers();
            // `force_reset` already set when we turned Off; arm Reflex from ask().
            state.untagged_streak = 0;
        }
        if !on && was_on {
            state.untagged_streak = 0;
            // SetOptions is not a GPU completion signal. after_present retires
            // reservations using the SDK fence; disable_now frees after idle.
        }
        state.on = on;
        state.generated = generated;
        state.dynamic = on && use_dynamic;
        state.dynamic_fps_bits = if state.dynamic { dynamic_fps_bits } else { 0 };
        if on && use_dynamic && state.dynamic_supported.is_none() {
            // Confirm support after a successful eDynamic SetOptions.
            state.dynamic_supported = Some(true);
        }
        if on && !state.stepped_down && !crate::mfg::gate_patched() {
            crate::mfg::try_unlock_loaded_providers();
            let unlocked = effective_streamline_max(state.native_most, state.capability_known);
            if unlocked > state.most {
                state.most = unlocked;
                tracing::info!(
                    most = state.most,
                    "Streamline: DLSS Frame Generation: Ada MFG gate unlocked after provider load"
                );
            }
        }
        if !on {
            FG_PER.store(1, Relaxed);
            state.dynamic = false;
        }
        return;
    }
    if on && use_dynamic {
        // Runtime rejected eDynamic: remember and fall through to fixed mode once.
        state.dynamic_supported = Some(false);
        tracing::warn!(
            code,
            result = abi::result_name(code),
            "Streamline: dynamic MFG refused; falling back to fixed multiplier"
        );
        let code = try_set(true, generated, false, true);
        if code == abi::RESULT_OK || code == abi::RESULT_WARN_OUT_OF_VRAM {
            state.on = true;
            state.generated = generated;
            state.dynamic = false;
            state.dynamic_fps_bits = 0;
            return;
        }
    }
    if on && generated > 1 {
        let mut fallbacks = Vec::with_capacity(2);
        let native = state.native_most.clamp(1, 5);
        if generated > native {
            fallbacks.push(native);
        }
        let last = fallbacks.last().copied().unwrap_or(generated);
        if last > 1 {
            fallbacks.push(1);
        }
        for fallback in fallbacks {
            let code = try_set(true, fallback, false, true);
            tracing::warn!(
                requested_times = generated + 1,
                fallback_times = fallback + 1,
                code,
                result = abi::result_name(code),
                "Streamline: slDLSSGSetOptions stepped down generated frames"
            );
            if code == abi::RESULT_OK || code == abi::RESULT_WARN_OUT_OF_VRAM {
                state.on = true;
                state.generated = fallback;
                state.most = state.most.min(fallback);
                state.stepped_down = true;
                state.stepped_down_at = Some(Instant::now());
                state.dynamic = false;
                state.dynamic_fps_bits = 0;
                return;
            }
        }
    }
    WHY_SWITCH_FAIL.fetch_add(1, Relaxed);
    // Leave needs_rearm so the next present retries SetOptions (stuck FG).
    state.needs_rearm = true;
}

unsafe extern "C" fn present_error(error: *const i32) {
    // SAFETY: the error for the call.
    let code = unsafe { error.as_ref() }.copied().unwrap_or(0);
    once!(
        warn,
        hresult = format_args!("{:#x}", code as u32),
        "Streamline: DLSS Frame Generation: a present failed"
    );
    if let Ok(mut slot) = STATE.lock()
        && let Some(state) = slot.as_mut()
    {
        state.needs_rearm = true;
    }
}

/// Read `slDLSSGGetState` after every DXGI Present, on the Present worker.
///
/// Streamline documents this call as not thread-safe and requires the Present
/// thread for its input-completion fence. The frame count is since the previous
/// query, so sampling every eighth Present cannot yield a per-frame multiplier.
pub(crate) fn after_present_on_present_thread() {
    if !live() {
        return;
    }
    let Some(get_state) = functions().as_ref().and_then(|f| f.dlssg_get_state) else {
        return;
    };
    let (on, configured) = STATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map_or((false, false), |s| (s.on, s.native_most != 0));
    if !configured {
        FG_PER.store(1, Relaxed);
        return;
    }
    let mut state = abi::DlssgState::default();
    let viewport = abi::ViewportHandle::new(VIEWPORT_FG);
    // SAFETY: a structure to fill, no options.
    let code = unsafe { get_state(&viewport, &mut state, std::ptr::null()) };
    static LAST_QUERY_CODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
    let previous_code = LAST_QUERY_CODE.swap(code, Relaxed);
    if code != abi::RESULT_OK && code != abi::RESULT_WARN_OUT_OF_VRAM {
        FG_PER.store(1, Relaxed);
        if code != previous_code {
            tracing::warn!(
                code,
                result = abi::result_name(code),
                "Streamline: DLSS-G actual presentation query failed"
            );
        }
        return;
    }
    if code == abi::RESULT_WARN_OUT_OF_VRAM && code != previous_code {
        tracing::warn!(
            "Streamline: DLSS-G is over its VRAM budget; reading reported presentation counts"
        );
    }
    // Consume counters during temporary Off too, so the next On cannot count
    // those native presents as extra generated frames.
    let presented = if on {
        state.num_frames_actually_presented.max(1)
    } else {
        1
    };
    FG_PER.store(presented, Relaxed);
    SHOWN.fetch_add(u64::from(state.num_frames_actually_presented), Relaxed);
    if on && state.num_frames_actually_presented > 1 {
        crate::host::frames_generated();
    }
    let before = FG_STATUS.swap(state.status, Relaxed);
    // Sample actual SDK output once a second, including a healthy-looking
    // status with no generated frames. Proxy creation/SetOptions alone cannot
    // establish that FG is producing frames.
    static LAST_REPORT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut last = LAST_REPORT.lock().unwrap_or_else(|e| e.into_inner());
    if state.status != before || last.is_none_or(|t| t.elapsed().as_secs() >= 1) {
        let asked = crate::dlssfg::streamline_requested_count();
        let presented = state.num_frames_actually_presented;
        let tagged = TAGGED.swap(0, Relaxed);
        let untagged = UNTAGGED.swap(0, Relaxed);
        let asked_times = if asked == 0 { 0 } else { asked + 1 };
        // The one line that says whether a multiplier is *running*, not merely
        // asked for: the SDK's own count of pictures shown to each of the
        // title's, and how many of the title's presents it could be given.
        // "asked 6x, presented 2x" is the "MFG gains little" a player reports;
        // untagged presents are the other way it happens (FG off on each).
        tracing::info!(
            asked = asked_times,
            presented,
            tagged,
            untagged,
            status = format_args!("{:#x}", state.status),
            "frame generation by DLSS-G: {presented} pictures shown to each of the title's frames, \
             {asked_times}x asked; {tagged} presents tagged, {untagged} without inputs, since the \
             last line"
        );
        crate::agent_dbg::log(
            "FG",
            "slfg.rs:actual_present",
            "DLSS-G SDK presentation result",
            &format!(
                "{{\"asked\":{asked},\"presented\":{presented},\"status\":{},\"tagged\":{tagged},\"untagged\":{untagged},\"result\":{code}}}",
                state.status,
            ),
        );
        *last = Some(std::time::Instant::now());
    }
    drop(last);
    if state.status != before {
        tracing::warn!(
            status = format_args!("{:#x}", state.status),
            "Streamline: DLSS Frame Generation status changed (0 ok, 1 output too small, 2 Reflex not seen, 4 HDR format, 8 constants invalid, 16 back buffer index not asked)"
        );
    }
    if let Ok(mut slot) = STATE.lock()
        && let Some(s) = slot.as_mut()
    {
        s.complete_inputs(
            state.inputs_processing_completion_fence,
            state.last_present_inputs_processing_completion_fence_value,
        );
        if s.dynamic_supported.is_none() {
            s.dynamic_supported = Some(state.is_dynamic_mfg_supported != 0);
        }
        // Rearm only when status *becomes* bad (#2014). Sticky non-zero status
        // used to SetOptions every present, toggled FG, and flickered (also
        // costs native FPS). Edge-triggered keeps one retry without thrash.
        if state.status != 0 && s.on && before == 0 {
            s.needs_rearm = true;
            // The next Present applies the rearm on this same serialized
            // worker, avoiding an unrelated thread calling Streamline APIs.
        }
    }
}

/// Before the swap chain's buffers are made again: frame generation off
/// without retaining resources (asked on again at the next present).
///
/// Must free FG VRAM here — retain-Off left 4K FG colour/depth/MV alive
/// while ResizeBuffers + upscaler remakes allocated at the new size and
/// blew commit (play.log: 4K→1080p with DLSS+FG hang → 0x80000003).
pub(crate) fn resizing() {
    // Same full release as menu Off: clear kept inputs and force a Reset
    // when FG comes back at the new buffer size.
    disable_now();
}

/// A title frame reset is about to remake render targets / DLSS, including
/// FG-only toggles with unchanged output size. Free old FG allocations first.
///
/// Safe no-op when FG is not live. Next Present re-arms if FG is still asked.
pub fn release_for_resolution_change() {
    if !live() {
        return;
    }
    tracing::info!("Streamline: releasing frame generation before title render-target remake");
    crate::host::release_fg_for_frame_reset();
}

/// Frames shown for each of the title's, as DLSS-G last said (1: none
/// generated).
pub fn shown_per_frame() -> u32 {
    if live() { FG_PER.load(Relaxed) } else { 1 }
}

/// For the layer's menu: what Streamline FG does, or why it does not.
///
/// When Streamline was asked for but is not live, still returns a note so the
/// caller can append NGX FG status (see [`crate::dlssfg::status`]).
pub(crate) fn status() -> Option<String> {
    if !backend_streamline() {
        return None;
    }
    if let Some(why) = WHY_NOT.get() {
        let mut said = larp_core::i18n::format(
            "status.streamline_unavailable",
            &[&crate::dlss::unavailable_reason(why)],
        );
        said.push(' ');
        said.push_str(larp_core::i18n::text("status.streamline_ngx_fallback"));
        return Some(said);
    }
    if !live() {
        let mut said = larp_core::i18n::text("status.streamline_not_active").to_owned();
        said.push(' ');
        said.push_str(larp_core::i18n::text("status.streamline_ngx_fallback"));
        return Some(said);
    }
    let want_dynamic = crate::dlssfg::asked_dynamic();
    let asked = crate::dlssfg::asked_count();
    let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut said = match state.as_ref() {
        Some(s) if s.on && s.dynamic => {
            let target = crate::dlssfg::dynamic_target_fps();
            let target_text = if target > 0.0 {
                larp_core::i18n::format("status.streamline_dynamic_fps", &[&format!("{target:.0}")])
            } else {
                larp_core::i18n::text("status.streamline_dynamic_refresh").to_owned()
            };
            larp_core::i18n::format(
                "status.streamline_dynamic",
                &[&target_text, &FG_PER.load(Relaxed)],
            )
        }
        Some(s) if s.on => {
            // Show the menu's asked multiplier immediately; `s.generated` lags
            // until the next present applies SetOptions (looked like "previous x").
            let ceiling = s.most.max(1);
            let configured = if asked == 0 {
                s.generated + 1
            } else {
                asked.min(ceiling) + 1
            };
            let mut line = larp_core::i18n::format(
                "status.streamline_active",
                &[&configured, &FG_PER.load(Relaxed)],
            );
            if asked != 0 && asked != s.generated {
                line.push(' ');
                line.push_str(&larp_core::i18n::format(
                    "status.fg_next_present",
                    &[&"DLSS-G"],
                ));
            }
            if want_dynamic {
                line.push(' ');
                match s.dynamic_supported {
                    Some(false) => line.push_str(&larp_core::i18n::format(
                        "status.streamline_dynamic_unsupported",
                        &[&configured],
                    )),
                    None => {
                        line.push_str(larp_core::i18n::text("status.streamline_dynamic_checking"))
                    }
                    Some(true) => {}
                }
            }
            line
        }
        _ if want_dynamic => match state.as_ref().and_then(|s| s.dynamic_supported) {
            Some(false) => larp_core::i18n::format("status.streamline_dynamic_unsupported", &[&1]),
            _ => {
                let mut line = larp_core::i18n::text("status.streamline_waiting").to_owned();
                line.push(' ');
                line.push_str(larp_core::i18n::text("status.streamline_dynamic_checking"));
                line
            }
        },
        _ => larp_core::i18n::text("status.streamline_waiting").to_owned(),
    };
    drop(state);
    if let Some(note) = crate::mfg::status_note() {
        said.push(' ');
        said.push_str(&note);
    }
    Some(said)
}

/// A line for the frame-rate report.
#[allow(dead_code)]
pub(crate) fn line(frames: f64) {
    if !live() {
        return;
    }
    let presents = PRESENTS.swap(0, Relaxed);
    if presents == 0 {
        return;
    }
    tracing::debug!(
        no_inputs = WHY_NO_INPUTS.swap(0, Relaxed),
        tag_fail = WHY_TAG_FAIL.swap(0, Relaxed),
        switch_fail = WHY_SWITCH_FAIL.swap(0, Relaxed),
        rearm = WHY_REARM.swap(0, Relaxed),
        shown = SHOWN.swap(0, Relaxed),
        status = format_args!("{:#x}", FG_STATUS.load(Relaxed)),
        "  Streamline frame generation: {presents} presents ({:.2} per title frame)",
        presents as f64 / frames.max(1.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streamline_buffer_defaults_keep_2x_shallow_and_mfg_roomy() {
        assert_eq!(default_buffers(0, false), 3);
        assert_eq!(default_buffers(1, false), 3);
        assert_eq!(default_buffers(0, true), 4);
        assert_eq!(default_buffers(1, true), 4);
        assert_eq!(default_buffers(2, false), 6);
        assert_eq!(default_buffers(5, true), 6);
    }

    #[test]
    fn generation_requires_constants_and_resource_tags_from_the_same_frame() {
        assert!(!tag_frame(
            || -1,
            || panic!("must not submit tags if constants were refused")
        ));
        assert!(!tag_frame(|| abi::RESULT_OK, || -1));
        assert!(tag_frame(|| abi::RESULT_OK, || abi::RESULT_OK));
    }

    #[test]
    fn size_jumps_ignore_small_drs_chatter() {
        let a = [[1920, 1080], [1920, 1080], [2560, 1440]];
        let b = [[1920, 1080], [1920, 1080], [2560, 1440]];
        let c = [[1928, 1080], [1920, 1080], [2560, 1440]];
        let d = [[1900, 1080], [1920, 1080], [2560, 1440]];
        assert!(!sizes_jumped(Some(a), Some(b)));
        assert!(!sizes_jumped(Some(a), Some(c)));
        assert!(sizes_jumped(Some(a), Some(d)));
        assert!(sizes_jumped(None, Some(a)));
    }

    #[test]
    fn untagged_off_waits_out_brief_gaps() {
        // First miss must Off (retain): generating with null tags flashes hair.
        assert_eq!(UNTAGGED_OFF_AFTER, 1);
    }

    fn pose(look_z: f32, look_x: f32, pos: [f32; 3], fov: f32) -> crate::dlssfg::StreamlinePose {
        let len = (look_z * look_z + look_x * look_x).sqrt();
        crate::dlssfg::StreamlinePose {
            look: [look_x / len, 0.0, look_z / len],
            pos,
            fov_degrees: fov,
        }
    }

    /// The presents of a test, a 60 Hz frame apart from `base`.
    fn frame(base: Instant, n: u32) -> Instant {
        base + std::time::Duration::from_micros(16_667 * u64::from(n))
    }

    /// A watch that has seen `pose` at frame 0, and that frame's instant.
    fn watching(pose: crate::dlssfg::StreamlinePose) -> (CutWatch, Instant) {
        let base = Instant::now();
        let mut watch = CutWatch::default();
        assert!(!watch.observe(Some(pose), base), "the first camera adopts");
        (watch, base)
    }

    #[test]
    fn shot_cut_ignores_fast_pan_keeps_flip_and_teleport() {
        let a = pose(1.0, 0.0, [0.0, 0.0, 0.0], 70.0);
        let glance = pose(1.0, 0.2, [0.3, 0.0, 0.0], 70.0); // ~11°, small move
        let pan = pose(1.0, 0.84, [0.0, 0.0, 0.0], 70.0); // ~40° — keep FG history
        let flip = pose(-1.0, 0.1, [0.0, 0.0, 0.0], 70.0); // ~180°
        let teleport = pose(1.0, 0.0, [5.0, 0.0, 0.0], 70.0);
        let fov = pose(1.0, 0.0, [0.0, 0.0, 0.0], 83.0);
        for (step, cut) in [
            (glance, false),
            (pan, false),
            (flip, true),
            (teleport, true),
            (fov, true),
        ] {
            let (mut watch, base) = watching(a);
            assert_eq!(watch.observe(Some(step), frame(base, 1)), cut, "{step:?}");
        }
        let (mut watch, base) = watching(a);
        assert!(
            !watch.observe(None, frame(base, 1)),
            "missing pose for one present must not Reset FG (hair/light flash)"
        );
        assert!(!CutWatch::default().observe(Some(a), base));
    }

    #[test]
    fn pose_gap_skips_shot_cut_on_first_recover() {
        // Mirrors before_present: after a hook gap, adopt the camera without a
        // Reset, then judge the next step against it.
        let a = pose(1.0, 0.0, [0.0, 0.0, 0.0], 70.0);
        let flip = pose(-1.0, 0.1, [0.0, 0.0, 0.0], 70.0);
        let (mut watch, base) = watching(a);
        assert!(!watch.observe(None, frame(base, 1)), "the camera hook missed a frame");
        assert!(
            !watch.observe(Some(flip), frame(base, 2)),
            "first pose after a gap must not Reset FG"
        );
        let (mut watch, base) = watching(a);
        assert!(
            watch.observe(Some(flip), frame(base, 1)),
            "same flip still cuts once the camera is continuous"
        );
    }

    #[test]
    fn a_fast_car_is_not_a_shot_cut_however_long_the_frame() {
        // 60 m/s: 1 m a 60 Hz frame, 7 m after a 116 ms hitch. The old 3 m
        // threshold called each of these a staged camera and reset the history
        // — the picture jumping while the camera turns in a moving car.
        let base = Instant::now();
        let mut watch = CutWatch::default();
        let mut pos = [0.0f32; 3];
        assert!(!watch.observe(Some(pose(1.0, 0.0, pos, 70.0)), base));
        let mut at = base;
        for (n, metres) in [1.0f32, 1.0, 1.0, 1.0, 7.0, 1.0, 1.0].into_iter().enumerate() {
            at = at + std::time::Duration::from_micros(if metres > 5.0 { 116_667 } else { 16_667 });
            pos[0] += metres;
            // A little yaw each frame, as a car turning: never a hard cut.
            let look_x = 0.02 * (n as f32 + 1.0);
            assert!(
                !watch.observe(Some(pose(1.0, look_x, pos, 70.0)), at),
                "frame {n} at {metres} m must not Reset FG"
            );
        }
        // A teleport still cuts, even from a fast car.
        pos[0] += 40.0;
        assert!(watch.observe(Some(pose(1.0, 0.0, pos, 70.0)), at + std::time::Duration::from_micros(16_667)));
    }

    #[test]
    fn a_slow_camera_still_cuts_on_a_small_jump() {
        // Standing still: a 5 m staged camera is a cut, as before.
        let (mut watch, base) = watching(pose(1.0, 0.0, [0.0, 0.0, 0.0], 70.0));
        assert!(watch.observe(Some(pose(1.0, 0.0, [5.0, 0.0, 0.0], 70.0)), frame(base, 1)));
        // And a 40° pan while standing still is not.
        let (mut watch, base) = watching(pose(1.0, 0.0, [0.0, 0.0, 0.0], 70.0));
        assert!(!watch.observe(Some(pose(1.0, 0.84, [0.0, 0.0, 0.0], 70.0)), frame(base, 1)));
    }
}

fn effective_streamline_max(native: u32, known: bool) -> u32 {
    capability_limit(native, known, crate::mfg::effective_max_generated)
}

fn capability_limit(native: u32, known: bool, unlock: impl FnOnce(u32) -> u32) -> u32 {
    if known { unlock(native).clamp(1, 5) } else { 1 }
}

#[cfg(test)]
mod capability_tests {
    #[test]
    fn accepted_fallback_survives_disable_and_reenable() {
        unsafe extern "C" fn set_options(
            _viewport: *const super::abi::ViewportHandle,
            options: *const super::abi::DlssgOptions,
        ) -> i32 {
            // SAFETY: switch supplies initialized options for this synchronous call.
            let options = unsafe { &*options };
            if options.num_frames_to_generate == 1 {
                super::abi::RESULT_OK
            } else {
                -1
            }
        }
        let functions = super::Functions {
            dlssg_set_options: Some(set_options),
            ..Default::default()
        };
        // A provider advertised five frames but previously accepted only one.
        let mut state = super::State {
            native_most: 5,
            capability_known: true,
            most: 1,
            stepped_down: true,
            ..Default::default()
        };
        for on in [true, false, true] {
            super::switch(
                &functions,
                &mut state,
                on,
                5,
                [1920, 1080],
                Some([1280, 720]),
            );
            assert_eq!(state.on, on);
            assert_eq!(state.most, 1);
            assert_eq!(state.generated, u32::from(on));
            assert!(state.stepped_down);
        }
    }

    #[test]
    fn failed_query_cannot_be_promoted_after_lazy_provider_load() {
        assert_eq!(
            super::capability_limit(1, false, |_| panic!("unknown capability must not unlock")),
            1
        );
        assert_eq!(super::capability_limit(1, true, |_| 5), 5);
        assert_eq!(super::capability_limit(1, true, |_| 99), 5);
        assert_eq!(super::capability_limit(1, true, |_| 0), 1);
    }
}

#[cfg(test)]
mod plugin_path_tests {
    use super::*;

    #[test]
    fn plugin_search_paths_includes_distinct_dlss_folder_second() {
        let sl = Path::new(r"C:\Larp\bin\streamline");
        let dlss = Path::new(r"C:\Larp\bin\dlss");
        let paths = plugin_search_paths(sl, Some(dlss));
        assert_eq!(paths.len(), 2);
        assert!(same_path(&paths[0], sl));
        assert!(same_path(&paths[1], dlss));
    }

    #[test]
    fn plugin_search_paths_deduplicates_same_folder_and_omits_none() {
        let sl = Path::new(r"C:\Larp\bin\streamline");
        let sl_variant = Path::new(r"c:/larp/bin/streamline/");
        assert_eq!(plugin_search_paths(sl, Some(sl_variant)).len(), 1);
        assert_eq!(plugin_search_paths(sl, None).len(), 1);
    }

    #[test]
    fn plugins_for_sr_only_needs_common_and_dlss() {
        let files = plugins_for(false, true, false);
        assert_eq!(files, ["sl.common.dll", "sl.dlss.dll"]);
    }

    #[test]
    fn plugins_for_fg_only_keeps_generation_set() {
        let files = plugins_for(true, false, false);
        assert!(files.contains(&"sl.dlss_g.dll"));
        assert!(files.contains(&"nvngx_dlssg.dll"));
        assert!(!files.contains(&"sl.dlss.dll"));
    }

    #[test]
    fn plugins_for_both_dedupes_common() {
        let files = plugins_for(true, true, false);
        assert_eq!(files.iter().filter(|f| **f == "sl.common.dll").count(), 1);
        assert!(files.contains(&"sl.dlss.dll"));
        assert!(files.contains(&"sl.dlss_g.dll"));
    }

    #[test]
    fn plugins_for_rr_adds_dlss_d_without_loading_by_default() {
        let files = plugins_for(false, false, true);
        assert_eq!(files, ["sl.common.dll", "sl.dlss_d.dll"]);
        assert!(!plugins_for(true, true, false).contains(&"sl.dlss_d.dll"));
    }
}
