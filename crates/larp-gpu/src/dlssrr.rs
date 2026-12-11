//! DLSS Ray Reconstruction (RR / DLSSD) inventory and probe helpers.
//!
//! The live path is NGX feature 13 via [`crate::dlss`] (`LARP_UPSCALER=dlss-rr`
//! / F10): G-buffer watch ([`crate::gbuffer`]), guide decode
//! ([`crate::rrdecode`]), CreateFeature / Evaluate with Super Resolution
//! fallback when guides or camera are missing. This module keeps readiness
//! probes (`LARP_RR_PROBE`) and the Streamline plugin inventory.

use std::path::PathBuf;
use std::sync::OnceLock;

/// `NVSDK_NGX_Feature_RayReconstruction` (`nvsdk_ngx_defs_dlssd.h`).
pub const NGX_FEATURE_RAY_RECONSTRUCTION: i32 = 13;

/// Guide buffers RR needs beyond the SR set; produced from the title's
/// deferred G-buffer through [`crate::rrdecode`] when `dlss-rr` is taken.
pub const GUIDE_BUFFERS: &[&str] = &[
    "albedo (diffuse reflectance)",
    "specular albedo",
    "normals + roughness (packed)",
];

/// RR inputs that must come from the title (per Streamline DLSS_RR guide).
pub const RR_REQUIRED_GEOMETRY: &[&str] = &[
    "diffuse albedo",
    "specular albedo",
    "world-space normals (or packed normal+roughness)",
    "roughness (if not packed with normals)",
    "noisy / pre-denoise color",
    "depth",
    "motion vectors",
];

/// RR inputs the guide treats as optional or already partially on the SR path.
pub const RR_OPTIONAL_OR_SR: &[&str] = &[
    "exposure (SR binds when FFX dispatch provides it)",
    "reactive / bias color hint (SR binds from FFX 0xD8 when present)",
    "specular motion vectors",
    "hit distance",
];

/// What today's DLSS / Streamline SR evaluate already tags (`slsr::evaluate`).
pub const SR_BOUND_BUFFER_TAGS: &[(&str, &str)] = &[
    (
        "BUFFER_SCALING_INPUT_COLOR (3)",
        "FFX dispatch color @ 0x18",
    ),
    ("BUFFER_DEPTH (0)", "FFX dispatch depth @ 0x48"),
    ("BUFFER_MOTION_VECTORS (1)", "FFX dispatch MV @ 0x78"),
    (
        "BUFFER_SCALING_OUTPUT_COLOR (4)",
        "FFX dispatch output @ 0x138",
    ),
    ("BUFFER_EXPOSURE (13)", "optional @ 0xA8"),
    (
        "BUFFER_BIAS_CURRENT_COLOR_HINT (29)",
        "optional FFX reactive @ 0xD8",
    ),
];

fn env_probe() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("LARP_RR_PROBE")
            .ok()
            .is_some_and(|v| matches!(v.trim(), "1" | "on" | "true" | "yes"))
    })
}

/// One-shot when the fed heap sees the first material-constants upload.
pub(crate) fn probe_material_upload(bytes: usize) {
    if !env_probe() {
        return;
    }
    static SAID: OnceLock<()> = OnceLock::new();
    if SAID.set(()).is_err() {
        return;
    }
    tracing::info!(
        target: "dlssrr",
        bytes,
        "RR probe: heapfeed Event::Material (material constant pool upload; RR guides come from deferred RTs via gbuffer/rrdecode)"
    );
}

/// `nvngx_dlssd.dll` beside the DLSS model folder.
pub fn model_dll_present() -> bool {
    crate::dlss::model_folder()
        .map(PathBuf::from)
        .is_some_and(|d| d.join("nvngx_dlssd.dll").is_file())
}

/// Streamline `sl.dlss_d.dll` next to the interposer (optional; NGX path
/// does not need it).
pub fn streamline_plugin_present() -> bool {
    crate::slfg::rr_plugin_present()
}

/// Whether NGX reported Ray Reconstruction available at prepare time.
pub fn wired() -> bool {
    crate::dlss::ray_reconstruction_ready()
}

/// Honest status for menus / logs. Empty unless probing so everyday HUD
/// stays quiet; the upscaler status line covers live RR / SR fallback.
pub fn status() -> String {
    if !env_probe() && !std::env::var_os("LARP_RR").is_some_and(|v| !v.is_empty() && v != "0") {
        return String::new();
    }
    inventory_note()
}

/// Full readiness note (also used by reports when probing).
pub fn inventory_note() -> String {
    let mut parts = Vec::with_capacity(4);
    parts.push(
        "DLSS Ray Reconstruction: NGX path (dlss-rr / feature 13); falls back to Super Resolution without guides."
            .to_owned(),
    );
    parts.push(if model_dll_present() {
        larp_core::i18n::text("status.rr_model_present").to_owned()
    } else {
        larp_core::i18n::text("status.rr_model_missing").to_owned()
    });
    parts.push(if streamline_plugin_present() {
        larp_core::i18n::text("status.rr_streamline_plugin_present").to_owned()
    } else {
        larp_core::i18n::text("status.rr_streamline_plugin_missing").to_owned()
    });
    parts.push(format!("guides: {}", GUIDE_BUFFERS.join(", ")));
    parts.join(" ")
}

/// One-shot log when `LARP_RR_PROBE=1`: file presence and wiring note.
pub fn probe_log() {
    if !env_probe() {
        return;
    }
    let model = crate::dlss::model_folder().map(PathBuf::from);
    let model_dll = model.as_ref().map(|d| d.join("nvngx_dlssd.dll"));
    tracing::info!(
        model_folder = model.as_ref().map(|p| p.display().to_string()),
        model_dll = model_dll.as_ref().map(|p| p.display().to_string()),
        model_dll_present = model_dll_present(),
        streamline_plugin = streamline_plugin_present(),
        ngx_feature = NGX_FEATURE_RAY_RECONSTRUCTION,
        sl_feature = crate::slfg::abi::FEATURE_DLSS_RR,
        ngx_rr = crate::dlss::ray_reconstruction_ready(),
        guides = GUIDE_BUFFERS.join("; "),
        "DLSS-RR probe: NGX CreateFeature/Evaluate wired via dlss-rr; Streamline RR plugin optional"
    );
    for (tag, source) in SR_BOUND_BUFFER_TAGS {
        tracing::info!(target: "dlssrr", tag, source, "RR probe: SR path binds today");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rr_feature_id_matches_ngx_header() {
        assert_eq!(NGX_FEATURE_RAY_RECONSTRUCTION, 13);
        assert!(GUIDE_BUFFERS.len() >= 3);
        assert!(RR_REQUIRED_GEOMETRY.len() >= 7);
        assert!(!SR_BOUND_BUFFER_TAGS.is_empty());
        assert_eq!(crate::slfg::abi::FEATURE_DLSS_RR, 1001);
        assert_eq!(crate::slfg::abi::BUFFER_ALBEDO, 7);
        assert_eq!(crate::slfg::abi::BUFFER_SPECULAR_ALBEDO, 8);
        assert_eq!(crate::slfg::abi::BUFFER_NORMALS, 5);
        assert_eq!(crate::slfg::abi::BUFFER_ROUGHNESS, 6);
        assert_eq!(crate::slfg::abi::BUFFER_NORMAL_ROUGHNESS, 14);
    }

    #[test]
    fn plugins_for_rr_is_opt_in() {
        assert!(!crate::slfg::plugins_for(false, true, false).contains(&"sl.dlss_d.dll"));
        assert!(crate::slfg::plugins_for(false, false, true).contains(&"sl.dlss_d.dll"));
    }
}
