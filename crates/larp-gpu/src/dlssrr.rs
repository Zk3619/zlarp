//! DLSS Ray Reconstruction (RR / DLSSD) readiness — **not wired**.
//!
//! Formal evaluate / menu switch stay off until the RR investigation gate
//! (`docs/dlss-rr-investigation-gate-2026-12-08.zh-CN.md`) clears material
//! inputs. This module only inventories runtime files, Streamline plugin
//! presence, and the guide-buffer gaps versus today's SR path.

use std::path::PathBuf;
use std::sync::OnceLock;

/// NGX feature id used by NVIDIA Ray Reconstruction providers (guide /
/// community mappings). Confirmed at CreateFeature time when RR is wired;
/// not a public stable ABI guarantee across driver OTAs.
pub const NGX_FEATURE_RAY_RECONSTRUCTION: i32 = 12;

/// Guide buffers RR needs beyond the current SR set (Color / Depth / MV /
/// Exposure / Bias). None of these are bound yet.
pub const MISSING_GUIDE_BUFFERS: &[&str] = &[
    "albedo (diffuse reflectance)",
    "specular albedo",
    "normals",
    "roughness (or packed normal+roughness)",
    "optional: specular motion vectors / hit distance",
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
    ("BUFFER_SCALING_INPUT_COLOR (3)", "FFX dispatch color @ 0x18"),
    ("BUFFER_DEPTH (0)", "FFX dispatch depth @ 0x48"),
    ("BUFFER_MOTION_VECTORS (1)", "FFX dispatch MV @ 0x78"),
    ("BUFFER_SCALING_OUTPUT_COLOR (4)", "FFX dispatch output @ 0x138"),
    ("BUFFER_EXPOSURE (13)", "optional @ 0xA8"),
    ("BUFFER_BIAS_CURRENT_COLOR_HINT (29)", "optional FFX reactive @ 0xD8"),
];

/// Candidate integration seams for a future RR prototype (still off by default).
pub const PROTOTYPE_ACCESS_POINTS: &[&str] = &[
    "dlss::dispatch — hijack FFX upscale dispatch; FG already captured depth/MV in dlssfg::dispatched",
    "slsr::evaluate — mirror slsr tags with FEATURE_DLSS_RR + BUFFER_ALBEDO|NORMALS|… (needs guide textures)",
    "dlssnr::apply in host.rs / dlssfg.rs — post-tonemap insert before FG; wrong stage for RR but shows queue/list hook",
    "gbuf_material_bind_instances_q → tableslots — per-draw material texture-index tables (indices into view heap, not proved GBuffer RTs)",
    "heapfeed::Event::Material — uploads material constant pool bytes when instances finalize (layouts/constants, not SRVs)",
    "Title PIX markers via list.rs / pix::wire — e.g. GBufferResolve naming; correlate passes with bind tables in diagnostics",
];

/// In-repo investigation entry points (diagnostics / hooks), not proof of
/// bindable resources.
pub const INVESTIGATION_HOOKS: &[&str] = &[
    "tableslots: gbuf_material_bind_instances_q + RT hit record material tables",
    "heapfeed::Event::Material (material constant uploads)",
    "host list PIX begin \"GBuffer\" (naming clue only)",
    "slfg::abi FEATURE_DLSS_RR / BUFFER_ALBEDO|SPECULAR_ALBEDO|NORMALS|ROUGHNESS",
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
        "RR probe: heapfeed Event::Material (material constant pool upload; carries CB layouts/texture slot indices, not guide-buffer SRVs — compare to shader reflection)"
    );
}

/// `nvngx_dlssd.dll` beside the DLSS model folder (shipped, **not wired**).
pub fn model_dll_present() -> bool {
    crate::dlss::model_folder()
        .map(PathBuf::from)
        .is_some_and(|d| d.join("nvngx_dlssd.dll").is_file())
}

/// Streamline `sl.dlss_d.dll` next to the interposer (optional; not in the
/// default FULL manifest until RR ships).
pub fn streamline_plugin_present() -> bool {
    crate::slfg::rr_plugin_present()
}

/// Whether RR evaluate is available. Always false until inputs and CreateFeature
/// are wired; probes only affect logging.
pub fn wired() -> bool {
    false
}

/// Honest status for menus / logs. Empty unless `LARP_RR_PROBE=1` so everyday
/// HUD stays quiet.
pub fn status() -> String {
    if !env_probe() && !std::env::var_os("LARP_RR").is_some_and(|v| !v.is_empty() && v != "0") {
        return String::new();
    }
    inventory_note()
}

/// Full readiness note (also used by reports when probing).
pub fn inventory_note() -> String {
    let mut parts = Vec::with_capacity(6);
    parts.push(larp_core::i18n::text("status.rr_not_wired").to_owned());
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
    parts.push(larp_core::i18n::format(
        "status.rr_missing_guides",
        &[&MISSING_GUIDE_BUFFERS.len()],
    ));
    parts.join(" ")
}

/// One-shot log when `LARP_RR_PROBE=1`: file presence, model-folder search
/// paths, and investigation hooks. Still does **not** CreateFeature or bind
/// guides (gate: `docs/dlss-rr-investigation-gate-2026-12-08.zh-CN.md`).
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
        missing_guides = MISSING_GUIDE_BUFFERS.len(),
        missing = MISSING_GUIDE_BUFFERS.join("; "),
        rr_required = RR_REQUIRED_GEOMETRY.join("; "),
        rr_optional = RR_OPTIONAL_OR_SR.join("; "),
        "DLSS-RR probe: not wired; guide buffers unbound"
    );
    for (tag, source) in SR_BOUND_BUFFER_TAGS {
        tracing::info!(target: "dlssrr", tag, source, "RR probe: SR path binds today");
    }
    for hook in INVESTIGATION_HOOKS {
        tracing::info!(target: "dlssrr", "RR investigation hook: {hook}");
    }
    for point in PROTOTYPE_ACCESS_POINTS {
        tracing::info!(target: "dlssrr", "RR prototype seam: {point}");
    }
    tracing::info!(
        target: "dlssrr",
        "RR probe checklist: required=[{}]; optional/SR=[{}]; still missing material guides + noisy-color source; with diagnostics watch tableslots bind logs + PIX pass names; no menu switch until verified",
        RR_REQUIRED_GEOMETRY.join(", "),
        RR_OPTIONAL_OR_SR.join(", "),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rr_stays_unwired_and_lists_guide_gaps() {
        assert!(!wired());
        assert!(MISSING_GUIDE_BUFFERS.len() >= 4);
        assert!(RR_REQUIRED_GEOMETRY.len() >= 7);
        assert!(!SR_BOUND_BUFFER_TAGS.is_empty());
        assert!(!PROTOTYPE_ACCESS_POINTS.is_empty());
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
