//! Live configuration, environment overrides, and hot-reloaded `dlss5.ini`
//! for DLSS 5 Neural Rendering (`crate::dlssnr`).
//!
//! Precedence (highest wins):
//! 1. Live `F10` / `F11` changes made after the last `dlss5.ini` reload (or
//!    re-applied when `dlss5.ini` changes on disk — whichever changed last).
//! 2. `dlss5.ini` beside `settings.ini` (polled at most once per second via
//!    file mtime, zero per-frame disk I/O).
//! 3. `settings.ini` (`dlss_nr*` keys via `larp_hle::settings`).
//! 4. Environment variables: `LARP_DLSS_NR` (on/off), `LARP_DLSS_NR_PATH` (DLL),
//!    plus opt-in `LARP_DLSS_NR_HDR` / `LARP_DLSS_NR_HDR_CURVE` for the HDR10 bridge.
//! 5. Safe defaults (`enabled = false`, Preset B, Remix-recommended strengths).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

/// Debounce window before create-time changes (`preset`, `passes`, `format`)
/// rebuild the NGX feature, preventing driver latch exhaustion while scrolling
/// values in `F10`.
pub(crate) const REBUILD_DEBOUNCE: Duration = Duration::from_millis(250);

/// How often `dlss5.ini` mtime is checked for live edits.
const INI_POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Auto,
    Direct,
    Ngx,
}

impl Backend {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "direct" | "compat" | "opennr" => Some(Self::Direct),
            "ngx" | "official" | "driver" => Some(Self::Ngx),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Direct => "direct",
            Self::Ngx => "ngx",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Default = 0,
    A = 1,
    B = 2,
}

impl Preset {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "default" => Some(Self::Default),
            "1" | "a" | "preset_a" | "main" => Some(Self::A),
            "2" | "b" | "preset_b" | "fast" | "light" => Some(Self::B),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            0 => Self::Default,
            1 => Self::A,
            _ => Self::B,
        }
    }

    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Default => "Def",
            Self::A => "A",
            Self::B => "B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Default = 0,
    Natural = 1,
    Cinematic = 2,
}

impl Style {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "default" | "a" => Some(Self::Default),
            "1" | "natural" | "b" => Some(Self::Natural),
            "2" | "cinematic" | "c" => Some(Self::Cinematic),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            1 => Self::Natural,
            2 => Self::Cinematic,
            _ => Self::Default,
        }
    }

    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Default => "Def",
            Self::Natural => "Nat",
            Self::Cinematic => "Cin",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskBlend {
    None = 0,
    Mean = 1,
    Min = 2,
    Max = 3,
}

impl MaskBlend {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "none" => Some(Self::None),
            "1" | "mean" => Some(Self::Mean),
            "2" | "min" => Some(Self::Min),
            "3" | "max" => Some(Self::Max),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            0 => Self::None,
            1 => Self::Mean,
            3 => Self::Max,
            _ => Self::Min,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorFormat {
    Fp16,
    Rgba8,
}

impl ColorFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fp16" | "rgba16f" | "f16" | "16" => Some(Self::Fp16),
            "rgba8" | "u8" | "8" | "unorm8" => Some(Self::Rgba8),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Direct = 0,
    Mix = 1,
    Ratio = 2,
}

impl BlendMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "direct" | "replace" => Some(Self::Direct),
            "1" | "mix" | "lerp" | "blend" => Some(Self::Mix),
            "2" | "ratio" | "luma" => Some(Self::Ratio),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            1 => Self::Mix,
            2 => Self::Ratio,
            _ => Self::Direct,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthMode {
    Engine = 0,
    Inverted = 1,
    Normal = 2,
    Off = 3,
}

impl DepthMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "engine" | "auto" => Some(Self::Engine),
            "1" | "inverted" | "inv" | "reversed" => Some(Self::Inverted),
            "2" | "normal" | "non_inverted" | "forward" => Some(Self::Normal),
            "3" | "off" | "none" | "disabled" => Some(Self::Off),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            1 => Self::Inverted,
            2 => Self::Normal,
            3 => Self::Off,
            _ => Self::Engine,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MvecMode {
    Engine = 0,
    Invert = 1,
    InvertX = 2,
    InvertY = 3,
    Zero = 4,
    Off = 5,
}

impl MvecMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "engine" | "auto" => Some(Self::Engine),
            "1" | "invert" | "flip" => Some(Self::Invert),
            "2" | "invert_x" | "flip_x" => Some(Self::InvertX),
            "3" | "invert_y" | "flip_y" => Some(Self::InvertY),
            "4" | "zero" => Some(Self::Zero),
            "5" | "off" | "none" | "disabled" => Some(Self::Off),
            _ => None,
        }
    }

    pub const fn from_code(v: u32) -> Self {
        match v {
            1 => Self::Invert,
            2 => Self::InvertX,
            3 => Self::InvertY,
            4 => Self::Zero,
            5 => Self::Off,
            _ => Self::Engine,
        }
    }
}

/// Max sequential NGX Feature-18 evaluations per real frame.
pub const MAX_PASSES: u32 = 3;

/// Create-time / evaluate tuning for one NR pass (latched at CreateFeature on
/// `nvngx_dlssnr.dll` 310.9.16).
#[derive(Debug, Clone, PartialEq)]
pub struct LayerTune {
    pub style: Style,
    pub intensity: f32,
    pub local_tone: f32,
    pub local_structure: f32,
    pub auto_mask: bool,
    pub skin_structure: f32,
    /// Where this pass sits in the frame: `false` (`after_sr`, default) runs
    /// it on the pre-HUD picture, the HUD being laid back over its result;
    /// `true` (`before_fg`) runs it with the HUD in the picture. Once a pass
    /// includes the HUD, later passes keep it (the HUD cannot be taken out).
    pub include_hud: bool,
}

impl Default for LayerTune {
    fn default() -> Self {
        Self {
            // Safe colour defaults: `natural`, no local tone mapping.
            style: Style::Natural,
            intensity: 1.0,
            local_tone: 0.0,
            local_structure: 0.8,
            auto_mask: true,
            skin_structure: 0.5,
            include_hud: false,
        }
    }
}

/// Complete DLSS 5 Neural Rendering configuration snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub backend: Backend,
    pub dll_path: Option<PathBuf>,
    pub allow_unverified: bool,
    pub preset: Preset,
    /// Which layer F10 appearance knobs edit (`0..MAX_PASSES-1`).
    pub edit_layer: u32,
    /// Per-pass model tuning; only the first [`Self::passes`] entries are used.
    pub layers: [LayerTune; MAX_PASSES as usize],
    pub mask_blend: MaskBlend,
    pub passes: u32,
    pub color_format: ColorFormat,
    pub blend_mode: BlendMode,
    pub mix_amount: f32,
    pub depth_mode: DepthMode,
    pub mvec_mode: MvecMode,
    pub mvec_scale_mul: [f32; 2],
    pub compare_split: f32,
    pub hud_delta_gain: f32,
    pub control_mask_rgb: Option<[f32; 3]>,
    /// Under Upscaler `dlss-rr`, keep feeding **engine** MVs into NR.
    /// Default off (Magpie-like): NR still runs on RR's picture, but binds zero
    /// MVs — engine MVs are pre-RR and ghost lights. `on` forces engine MVs
    /// (experimental; expect light trails with FG).
    pub stack_with_rr: bool,
    /// HDR bridge (`LARP_DLSS_NR_HDR`, `hdr_bridge`): with an HDR10 picture, NR
    /// works on a tone-mapped SDR copy (#3190).
    pub hdr_bridge: bool,
    /// `LARP_DLSS_NR_HDR_CURVE`, `hdr_bridge_curve`: `channel` (default) or `maxrgb`.
    pub hdr_bridge_max_rgb: bool,
}

impl Config {
    /// Layer F10 is editing (clamped).
    pub fn edit(&self) -> &LayerTune {
        &self.layers[self.edit_layer.min(MAX_PASSES - 1) as usize]
    }

    pub fn edit_mut(&mut self) -> &mut LayerTune {
        let i = self.edit_layer.min(MAX_PASSES - 1) as usize;
        &mut self.layers[i]
    }

    /// Tuning for evaluate/create pass `i` (clamped into the active set).
    pub fn layer(&self, i: usize) -> &LayerTune {
        let n = self.passes.clamp(1, MAX_PASSES) as usize;
        &self.layers[i.min(n.saturating_sub(1)).min(MAX_PASSES as usize - 1)]
    }

    fn layer_for_ini_key(&mut self, key: &str) -> &mut LayerTune {
        let idx = if let Some(rest) = key.strip_prefix("pass") {
            rest.chars()
                .next()
                .and_then(|c| c.to_digit(10))
                .map(|n| n as usize)
                .unwrap_or(0)
        } else {
            0
        };
        &mut self.layers[idx.min(MAX_PASSES as usize - 1)]
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            backend: Backend::Auto,
            dll_path: None,
            allow_unverified: false,
            preset: Preset::B,
            edit_layer: 0,
            layers: std::array::from_fn(|_| LayerTune::default()),
            mask_blend: MaskBlend::Min,
            passes: 1,
            color_format: ColorFormat::Fp16,
            // A 60% mix keeps the title's grade under Mix/Ratio resolve.
            blend_mode: BlendMode::Mix,
            mix_amount: 0.6,
            depth_mode: DepthMode::Engine,
            mvec_mode: MvecMode::Engine,
            mvec_scale_mul: [1.0, 1.0],
            compare_split: 0.0,
            hud_delta_gain: 64.0,
            control_mask_rgb: None,
            stack_with_rr: false,
            hdr_bridge: false,
            hdr_bridge_max_rgb: false,
        }
    }
}

/// Fields whose change requires rebuilding the NGX feature handle.
///
/// In `nvngx_dlssnr.dll` `310.9.16`, the model latches its tuning parameters
/// (`Style`, `Intensity`, `LocalToneStrength`, `LocalStructureStrength`,
/// `SkinStructureStrength`, `UseAutoMask`) at `CreateFeature(18)` time; values
/// written only at `EvaluateFeature` are ignored by the `310.9.16` runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LayerBuild {
    pub style: Style,
    pub intensity_q: u16,
    pub local_tone_q: u16,
    pub local_structure_q: u16,
    pub auto_mask: bool,
    pub skin_structure_q: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BuildKey {
    pub preset: Preset,
    pub layers: [LayerBuild; MAX_PASSES as usize],
    pub passes: u32,
    pub color_format: ColorFormat,
}

fn quantize_u16(v: f32) -> u16 {
    (v.clamp(0.0, 2.0) * 1000.0).round() as u16
}

fn quantize_skin(v: f32) -> i16 {
    if v < 0.0 {
        -1
    } else {
        (v.clamp(0.0, 2.0) * 1000.0).round() as i16
    }
}

fn layer_build(layer: &LayerTune) -> LayerBuild {
    LayerBuild {
        style: layer.style,
        intensity_q: quantize_u16(layer.intensity),
        local_tone_q: quantize_u16(layer.local_tone),
        local_structure_q: quantize_u16(layer.local_structure),
        auto_mask: layer.auto_mask,
        skin_structure_q: quantize_skin(layer.skin_structure),
    }
}

impl Config {
    pub(crate) fn build_key(&self) -> BuildKey {
        BuildKey {
            preset: self.preset,
            layers: std::array::from_fn(|i| layer_build(&self.layers[i])),
            passes: self.passes.clamp(1, MAX_PASSES),
            color_format: self.color_format,
        }
    }

    /// True if any evaluate-time NGX input changed (meaning we should pulse
    /// `DLSSNR.Reset = 1` for one frame).
    pub(crate) fn eval_changed(&self, other: &Self) -> bool {
        self.layers != other.layers
            || self.edit_layer != other.edit_layer
            || self.mask_blend != other.mask_blend
            || self.depth_mode != other.depth_mode
            || self.mvec_mode != other.mvec_mode
            || (self.mvec_scale_mul[0] - other.mvec_scale_mul[0]).abs() > 1e-4
            || (self.mvec_scale_mul[1] - other.mvec_scale_mul[1]).abs() > 1e-4
            || self.control_mask_rgb != other.control_mask_rgb
            || self.stack_with_rr != other.stack_with_rr
            || self.hdr_bridge != other.hdr_bridge
            || self.hdr_bridge_max_rgb != other.hdr_bridge_max_rgb
    }

    /// True when evaluate needs real depth / MVs (not the 64×64 zero fallbacks).
    ///
    /// `rr_active`: Upscaler is Ray Reconstruction — unless [`Self::stack_with_rr`],
    /// MVs are forced to zero (same-domain as Magpie without optical flow).
    pub(crate) fn wants_engine_guides(&self, rr_active: bool) -> bool {
        let depth = !matches!(self.depth_mode, DepthMode::Off);
        let mvec = !matches!(
            self.effective_mvec_mode(rr_active),
            MvecMode::Off | MvecMode::Zero
        );
        depth || mvec
    }

    /// MVec mode after RR fusion (Magpie-like zero under RR unless `stack_with_rr`).
    pub(crate) fn effective_mvec_mode(&self, rr_active: bool) -> MvecMode {
        if rr_active && !self.stack_with_rr {
            match self.mvec_mode {
                MvecMode::Off => MvecMode::Off,
                _ => MvecMode::Zero,
            }
        } else {
            self.mvec_mode
        }
    }

    pub(crate) fn apply_env(&mut self) {
        self.apply_env_with(|k| std::env::var(k).ok());
    }

    pub(crate) fn apply_env_with(&mut self, get: impl Fn(&str) -> Option<String>) {
        if let Some(v) = get("LARP_DLSS_NR").and_then(|s| parse_bool(&s)) {
            self.enabled = v;
        }
        if let Some(v) = get("LARP_DLSS_NR_PATH")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
        {
            self.dll_path = Some(PathBuf::from(v));
        }
        if let Some(v) = get("LARP_DLSS_NR_HDR").and_then(|s| parse_bool(&s)) {
            self.hdr_bridge = v;
        }
        if let Some(v) = get("LARP_DLSS_NR_HDR_CURVE").and_then(|s| parse_curve(&s)) {
            self.hdr_bridge_max_rgb = v;
        }
    }

    /// Parses a `dlss5.ini` body into `self`, returning one-shot flags
    /// `(force_rebuild, force_reset)`.
    pub(crate) fn apply_ini_text(&mut self, text: &str) -> (bool, bool) {
        let mut force_rebuild = false;
        let mut force_reset = false;
        for raw in text.lines() {
            let line = raw
                .split('#')
                .next()
                .unwrap_or("")
                .split(';')
                .next()
                .unwrap_or("")
                .trim();
            if line.is_empty() || (line.starts_with('[') && line.ends_with(']')) {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if val.is_empty()
                || val.eq_ignore_ascii_case("default")
                    && matches!(key.as_str(), "dll_path" | "control_mask_rgb")
            {
                continue;
            }
            match key.as_str() {
                "enabled" => {
                    if let Some(b) = parse_bool(val) {
                        self.enabled = b;
                    }
                }
                "backend" => {
                    if let Some(b) = Backend::parse(val) {
                        self.backend = b;
                    }
                }
                "dll_path" => {
                    let trimmed = val.trim_matches('"');
                    if !trimmed.is_empty() {
                        self.dll_path = Some(PathBuf::from(trimmed));
                    }
                }
                "allow_unverified" => {
                    if let Some(b) = parse_bool(val) {
                        self.allow_unverified = b;
                    }
                }
                "preset" => {
                    if let Some(p) = Preset::parse(val) {
                        self.preset = p;
                    }
                }
                "style" | "pass0_style" | "pass1_style" | "pass2_style" => {
                    if let Some(s) = Style::parse(val) {
                        self.layer_for_ini_key(&key).style = s;
                    }
                }
                "intensity" | "pass0_intensity" | "pass1_intensity" | "pass2_intensity" => {
                    if let Some(f) = parse_strength(val) {
                        self.layer_for_ini_key(&key).intensity = f;
                    }
                }
                "local_tone" | "pass0_local_tone" | "pass1_local_tone" | "pass2_local_tone" => {
                    if let Some(f) = parse_strength(val) {
                        self.layer_for_ini_key(&key).local_tone = f;
                    }
                }
                "local_structure"
                | "pass0_local_structure"
                | "pass1_local_structure"
                | "pass2_local_structure" => {
                    if let Some(f) = parse_strength(val) {
                        self.layer_for_ini_key(&key).local_structure = f;
                    }
                }
                "auto_mask" | "pass0_auto_mask" | "pass1_auto_mask" | "pass2_auto_mask" => {
                    if let Some(b) = parse_bool(val) {
                        self.layer_for_ini_key(&key).auto_mask = b;
                    }
                }
                "skin_structure"
                | "pass0_skin_structure"
                | "pass1_skin_structure"
                | "pass2_skin_structure" => {
                    if let Some(f) = parse_skin(val) {
                        self.layer_for_ini_key(&key).skin_structure = f;
                    }
                }
                "include_hud"
                | "pass0_include_hud"
                | "pass1_include_hud"
                | "pass2_include_hud" => {
                    if let Some(b) = parse_bool(val) {
                        self.layer_for_ini_key(&key).include_hud = b;
                    }
                }
                "place"
                | "pass0_place"
                | "pass1_place"
                | "pass2_place"
                | "placement"
                | "pass0_placement"
                | "pass1_placement"
                | "pass2_placement" => {
                    let key = key.replace("placement", "place");
                    if let Some(b) = parse_place(val) {
                        self.layer_for_ini_key(&key).include_hud = b;
                    }
                }
                "edit_layer" | "layer" => {
                    if let Some(n) = val
                        .trim_start_matches("pass")
                        .parse::<u32>()
                        .ok()
                        .or_else(|| val.parse().ok())
                    {
                        // F10 / ini: 1..3 display, or 0..2 index.
                        self.edit_layer = if (1..=MAX_PASSES).contains(&n) {
                            n - 1
                        } else {
                            n.min(MAX_PASSES - 1)
                        };
                    }
                }
                "mask_blend" => {
                    if let Some(m) = MaskBlend::parse(val) {
                        self.mask_blend = m;
                    }
                }
                "passes" => {
                    if let Some(n) = val.parse::<u32>().ok() {
                        self.passes = n.clamp(1, MAX_PASSES);
                    }
                }
                "color_format" => {
                    if let Some(f) = ColorFormat::parse(val) {
                        self.color_format = f;
                    }
                }
                "blend_mode" => {
                    if let Some(m) = BlendMode::parse(val) {
                        self.blend_mode = m;
                    }
                }
                "mix_amount" => {
                    if let Some(f) = parse_unit(val) {
                        self.mix_amount = f;
                    }
                }
                "depth_mode" => {
                    if let Some(m) = DepthMode::parse(val) {
                        self.depth_mode = m;
                    }
                }
                "mvec_mode" => {
                    if let Some(m) = MvecMode::parse(val) {
                        self.mvec_mode = m;
                    }
                }
                "mvec_scale_x" => {
                    if let Some(f) = parse_finite(val) {
                        self.mvec_scale_mul[0] = f.clamp(-16.0, 16.0);
                    }
                }
                "mvec_scale_y" => {
                    if let Some(f) = parse_finite(val) {
                        self.mvec_scale_mul[1] = f.clamp(-16.0, 16.0);
                    }
                }
                "compare_split" => {
                    if let Some(f) = parse_unit(val) {
                        self.compare_split = f;
                    }
                }
                "hud_delta_gain" => {
                    if let Some(f) = parse_finite(val) {
                        self.hud_delta_gain = f.clamp(1.0, 256.0);
                    }
                }
                "hdr_bridge" => {
                    if let Some(b) = parse_bool(val) {
                        self.hdr_bridge = b;
                    }
                }
                "hdr_bridge_curve" => {
                    if let Some(b) = parse_curve(val) {
                        self.hdr_bridge_max_rgb = b;
                    }
                }
                "control_mask_rgb" => {
                    if matches!(val.to_ascii_lowercase().as_str(), "off" | "none" | "0") {
                        self.control_mask_rgb = None;
                    } else if let Some(rgb) = parse_rgb(val) {
                        self.control_mask_rgb = Some(rgb);
                    }
                }
                "stack_with_rr" | "allow_rr_stack" | "rr_stack" => {
                    if let Some(b) = parse_bool(val) {
                        self.stack_with_rr = b;
                    }
                }
                "force_rebuild" => {
                    if parse_bool(val) == Some(true) {
                        force_rebuild = true;
                    }
                }
                "force_reset" => {
                    if parse_bool(val) == Some(true) {
                        force_reset = true;
                    }
                }
                _ => {}
            }
        }
        (force_rebuild, force_reset)
    }
}

pub(crate) fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// `place`: `before_fg` -> true (the HUD goes through the pass),
/// `after_sr` -> false (the pass sees the pre-HUD picture); `on`/`off` and
/// `1`/`0` are taken as [`parse_bool`] does.
fn parse_place(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "before_fg" | "before-fg" | "before fg" | "before" | "hud" => Some(true),
        "after_sr" | "after-sr" | "after sr" | "after" | "pre_hud" | "no_hud" => Some(false),
        other => parse_bool(other),
    }
}

/// `hdr_bridge_curve`: `maxrgb` -> true, `channel` -> false.
fn parse_curve(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "maxrgb" | "max_rgb" | "max-rgb" => Some(true),
        "channel" | "perchannel" | "per_channel" | "per-channel" => Some(false),
        _ => None,
    }
}

fn parse_finite(s: &str) -> Option<f32> {
    let f = s.trim().parse::<f32>().ok()?;
    f.is_finite().then_some(f)
}

fn parse_unit(s: &str) -> Option<f32> {
    let trimmed = s.trim();
    if let Some(pct) = trimmed.strip_suffix('%') {
        return parse_finite(pct).map(|v| (v / 100.0).clamp(0.0, 1.0));
    }
    parse_finite(trimmed).map(|v| v.clamp(0.0, 1.0))
}

fn parse_strength(s: &str) -> Option<f32> {
    let trimmed = s.trim();
    if let Some(pct) = trimmed.strip_suffix('%') {
        return parse_finite(pct).map(|v| (v / 100.0).clamp(0.0, 2.0));
    }
    parse_finite(trimmed).map(|v| v.clamp(0.0, 2.0))
}

fn parse_skin(s: &str) -> Option<f32> {
    let trimmed = s.trim();
    if trimmed.eq_ignore_ascii_case("follow") || trimmed.eq_ignore_ascii_case("auto") {
        return Some(-1.0);
    }
    if let Some(pct) = trimmed.strip_suffix('%') {
        let v = parse_finite(pct)? / 100.0;
        return Some(if v < 0.0 { -1.0 } else { v.clamp(0.0, 2.0) });
    }
    let v = parse_finite(trimmed)?;
    Some(if v < 0.0 { -1.0 } else { v.clamp(0.0, 2.0) })
}

fn parse_rgb(s: &str) -> Option<[f32; 3]> {
    let parts: Vec<f32> = s.split(',').filter_map(parse_unit).collect();
    if parts.len() == 3 {
        Some([parts[0], parts[1], parts[2]])
    } else {
        None
    }
}

/// Default template written to `dlss5.ini` on first enable if the file does
/// not already exist, so every live-tunable variable is self-documented.
pub(crate) const INI_TEMPLATE: &str = "\
# DLSS 5 Neural Rendering (DLSS-NR) live configuration for larp
# Edited values reload automatically within ~1 second while the game is running.
# Lines starting with '#' are comments; leave commented to follow F10 / settings.ini.

[dlss5]
# enabled = off
# backend = auto             # auto | direct (RTX 40/30/20 openNR) | ngx (RTX 50 official)
# dll_path =                 # optional explicit path to nvngx_dlssnr.dll
# allow_unverified = off     # allow non-golden SHA-256 nvngx_dlssnr.dll builds

# Model & Quality (create-time; debounced 250ms rebuild)
# preset = B                 # B (fast 310.9.16 lightweight) | A (main) | default
# passes = 1                 # 1 | 2 | 3 (sequential Feature-18 evaluations)
# color_format = fp16        # fp16 | rgba8
# edit_layer = 1             # which layer F10 appearance knobs edit (1..3)

# Appearance — unprefixed keys set pass 0; pass1_* / pass2_* are independent
# style = natural            # default | natural | cinematic
# intensity = 1.00           # 0.00..1.00
# local_tone = 0.00          # 0.00..1.00
# local_structure = 0.80     # 0.00..1.00
# auto_mask = on             # on | off (built-in character/skin mask)
# skin_structure = 0.50      # follow (-1) | 0.00..1.00
# pass1_intensity = 1.00
# pass1_style = natural
# pass1_local_tone = 0.00
# pass1_local_structure = 0.80
# pass1_auto_mask = on
# pass1_skin_structure = 0.50
# pass2_intensity = 1.00
# pass2_style = natural
# mask_blend = min           # min | none | mean | max (shared)
# control_mask_rgb = off     # off | r,g,b (e.g. 1.0,1.0,1.0)

# Composition & Guide Buffers (live testing switches)
# blend_mode = mix           # direct | mix | ratio
# mix_amount = 0.60          # 0.00..1.00 (used when blend_mode = mix or ratio)
# depth_mode = engine        # engine | inverted | normal | off
# mvec_mode = engine         # engine | invert | invert_x | invert_y | zero | off
# mvec_scale_x = 1.0         # extra multiplier on engine MVecScaleX
# mvec_scale_y = 1.0         # extra multiplier on engine MVecScaleY
# include_hud = off          # placement of pass 0: off = after_sr (upscaled pre-HUD picture,
#                            # HUD laid back over the result) | on = before_fg (the HUD goes
#                            # through the network too). `place = after_sr | before_fg` is the
#                            # same switch by name.
# pass1_include_hud = off    # placement of pass 1 (same values; kept once a pass includes the HUD)
# pass2_include_hud = off    # placement of pass 2 (same values)
# stack_with_rr = off        # Magpie-like fusion under Upscaler dlss-rr:
#                            # off (default): NR still runs; MVs forced to zero (pre-RR engine
#                            # MVs ghost lights). on: keep engine MVs (experimental trails).
# hud_delta_gain = 64.0      # single-plane HUD re-composite sensitivity (1..256)
# compare_split = 0.0        # 0.0..1.0 (left = original, right = DLSS 5; Ctrl+F11 toggles 0.5)

# HDR10 (LARP_HDR=1)
# hdr_bridge = off           # on: NR gets a tone-mapped SDR copy of the PQ picture and only its change is brought back
# hdr_bridge_curve = channel # maxrgb: the shoulder keeps colour ratios (NR saturation change)

# One-shot debug triggers (set to 1 and save to trigger once)
# force_rebuild = 0
# force_reset = 0
";

/// Live configuration state shared across UI, hotkeys, and render threads.
pub(crate) struct Store {
    config: Config,
    ini_path: Option<PathBuf>,
    ini_mtime: Option<SystemTime>,
    last_poll: Option<Instant>,
    template_written: bool,
    pub(crate) eval_epoch: u64,
    pub(crate) rebuild_epoch: u64,
    pub(crate) applied_build: BuildKey,
    pub(crate) pending_rebuild_at: Option<Instant>,
    pub(crate) force_rebuild: bool,
    pub(crate) force_reset: bool,
}

impl Store {
    fn new() -> Self {
        let mut config = Config::default();
        config.apply_env();
        let applied_build = config.build_key();
        Self {
            config,
            ini_path: None,
            ini_mtime: None,
            last_poll: None,
            template_written: false,
            eval_epoch: 0,
            rebuild_epoch: 0,
            applied_build,
            pending_rebuild_at: None,
            force_rebuild: false,
            force_reset: false,
        }
    }

    pub(crate) fn snapshot(&self) -> Config {
        self.config.clone()
    }

    /// Updates config via `mutate`, recording whether evaluate reset or
    /// debounced feature rebuild is needed.
    pub(crate) fn update(&mut self, now: Instant, mutate: impl FnOnce(&mut Config)) {
        let before = self.config.clone();
        mutate(&mut self.config);
        self.record_diff(&before, now, false, false);
    }

    fn record_diff(
        &mut self,
        before: &Config,
        now: Instant,
        force_rebuild: bool,
        force_reset: bool,
    ) {
        if self.config.eval_changed(before) || force_reset {
            self.eval_epoch = self.eval_epoch.wrapping_add(1);
            self.force_reset |= force_reset;
        }
        // Off→On: pulse Reset so temporal state does not carry across the gap.
        if self.config.enabled && !before.enabled {
            self.eval_epoch = self.eval_epoch.wrapping_add(1);
            self.force_reset = true;
        }
        let enabled_edge = self.config.enabled != before.enabled;
        let next_key = self.config.build_key();
        if next_key != self.applied_build || force_rebuild {
            self.pending_rebuild_at = Some(now + REBUILD_DEBOUNCE);
            if force_rebuild {
                self.force_rebuild = true;
            }
        }
        ENABLED_FAST.store(self.config.enabled, Ordering::Relaxed);
        // Conservative: ignore RR for the atomic (RR forces zero MV at use sites).
        WANTS_GUIDES_FAST.store(self.config.wants_engine_guides(false), Ordering::Relaxed);
        // Like Streamline FG's disable_now: drop already-queued FG pictures that
        // still carry the previous NR look, without waiting for the pacer.
        if enabled_edge {
            crate::dlssfg::request_nr_invalidate();
        }
    }

    /// Called once per frame on the present path: polls `dlss5.ini` at most
    /// once per second and advances debounced rebuilds when due.
    ///
    /// Must run even while NR is off so a create-time edit made while disabled
    /// can settle its 250 ms window before the next On.
    pub(crate) fn poll(&mut self, now: Instant) {
        let should_poll = self
            .last_poll
            .is_none_or(|t| now.duration_since(t) >= INI_POLL_INTERVAL);
        if should_poll {
            self.last_poll = Some(now);
            self.reload_ini_if_changed(now);
        }
        if let Some(due) = self.pending_rebuild_at
            && now >= due
        {
            self.pending_rebuild_at = None;
            self.applied_build = self.config.build_key();
            self.rebuild_epoch = self.rebuild_epoch.wrapping_add(1);
            // Rebuild is live: flush FG pictures made with the previous feature.
            crate::dlssfg::request_nr_invalidate();
        }
    }

    pub(crate) fn set_ini_path(&mut self, path: PathBuf) {
        self.ini_path = Some(path);
        self.ini_mtime = None;
        self.last_poll = None;
        self.reload_ini_if_changed(Instant::now());
    }

    pub(crate) fn ensure_template(&mut self) {
        if self.template_written {
            return;
        }
        let Some(path) = &self.ini_path else { return };
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::write(path, INI_TEMPLATE).is_ok() {
                tracing::info!(path = %path.display(), "dlssnr: wrote live config template dlss5.ini");
                self.ini_mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
            }
        }
        self.template_written = true;
    }

    fn reload_ini_if_changed(&mut self, now: Instant) {
        let Some(path) = self.ini_path.clone() else {
            return;
        };
        let Ok(meta) = std::fs::metadata(&path) else {
            return;
        };
        let Ok(mtime) = meta.modified() else { return };
        if self.ini_mtime == Some(mtime) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        self.ini_mtime = Some(mtime);
        let before = self.config.clone();
        let (force_rebuild, force_reset) = self.config.apply_ini_text(&text);
        let trust_changed = self.config.allow_unverified != before.allow_unverified;
        self.record_diff(&before, now, force_rebuild, force_reset);
        if self.config != before || force_rebuild || force_reset {
            tracing::info!(
                path = %path.display(),
                enabled = self.config.enabled,
                preset = self.config.preset.short_name(),
                style = self.config.layers[0].style.short_name(),
                intensity = self.config.layers[0].intensity,
                split = self.config.compare_split,
                allow_unverified = self.config.allow_unverified,
                force_rebuild,
                force_reset,
                "dlssnr: reloaded live configuration from dlss5.ini"
            );
        }
        if trust_changed || force_rebuild {
            crate::dlssnr::on_trust_or_rebuild_changed();
        }
    }
}

/// Fast lock-free check used on hot paths (`dlssfg::dispatched`, `hudless::wanted`).
static ENABLED_FAST: AtomicBool = AtomicBool::new(false);
/// Fast lock-free: NR wants engine depth/MV copies ([`Config::wants_engine_guides`]).
static WANTS_GUIDES_FAST: AtomicBool = AtomicBool::new(true);

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

pub(crate) fn store() -> std::sync::MutexGuard<'static, Store> {
    STORE
        .get_or_init(|| {
            let s = Store::new();
            ENABLED_FAST.store(s.config.enabled, Ordering::Relaxed);
            WANTS_GUIDES_FAST.store(s.config.wants_engine_guides(false), Ordering::Relaxed);
            Mutex::new(s)
        })
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[inline]
pub(crate) fn enabled_fast() -> bool {
    // Ensure env-driven default has been read at least once.
    if STORE.get().is_none() {
        drop(store());
    }
    ENABLED_FAST.load(Ordering::Relaxed)
}

#[inline]
pub(crate) fn wants_guides_fast() -> bool {
    if STORE.get().is_none() {
        drop(store());
    }
    WANTS_GUIDES_FAST.load(Ordering::Relaxed)
}

pub(crate) fn default_ini_path(settings_path: &Path) -> PathBuf {
    settings_path.with_file_name("dlss5.ini")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_sets_only_switch_and_path_and_ini_covers_all_tuning_knobs() {
        let mut cfg = Config::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.preset, Preset::B);
        assert_eq!(cfg.layers[0].style, Style::Natural);
        assert!(cfg.layers[0].local_tone.abs() < 1e-6);
        assert_eq!(cfg.blend_mode, BlendMode::Mix);
        assert!((cfg.mix_amount - 0.6).abs() < 1e-6);
        assert!((cfg.layers[0].local_structure - 0.8).abs() < 1e-6);

        // Switch, DLL path, and HDR bridge come from the environment; model
        // tuning names are ignored so dlss5.ini / F10 stay the place to tune.
        cfg.apply_env_with(|k| match k {
            "LARP_DLSS_NR" => Some("1".into()),
            "LARP_DLSS_NR_PATH" => Some(r"C:\nr\nvngx_dlssnr.dll".into()),
            "LARP_DLSS_NR_PRESET" => Some("A".into()),
            "LARP_DLSS_NR_STYLE" => Some("cinematic".into()),
            "LARP_DLSS_NR_ALLOW_UNVERIFIED" => Some("1".into()),
            _ => None,
        });
        assert!(cfg.enabled);
        assert_eq!(cfg.dll_path, Some(PathBuf::from(r"C:\nr\nvngx_dlssnr.dll")));
        assert_eq!(cfg.preset, Preset::B);
        assert_eq!(cfg.layers[0].style, Style::Natural);
        assert!(!cfg.allow_unverified);
        assert!(!cfg.hdr_bridge);

        let (rebuild, reset) = cfg.apply_ini_text(
            "
            [dlss5]
            # comment
            enabled = on
            preset = B
            style = natural
            intensity = 0.65
            local_tone = 0.45
            local_structure = 0.85
            auto_mask = off
            skin_structure = 0.4
            mask_blend = max
            blend_mode = ratio
            mix_amount = 0.75
            depth_mode = inverted
            mvec_mode = invert_y
            mvec_scale_x = -1.0
            mvec_scale_y = 2.0
            hud_delta_gain = 48
            control_mask_rgb = 1.0, 0.5, 0.25
            force_rebuild = 1
            force_reset = true
            ",
        );
        assert!(rebuild);
        assert!(reset);
        assert_eq!(cfg.preset, Preset::B);
        assert_eq!(cfg.layers[0].style, Style::Natural);
        assert!((cfg.layers[0].intensity - 0.65).abs() < 1e-6);
        assert!((cfg.layers[0].local_tone - 0.45).abs() < 1e-6);
        assert!((cfg.layers[0].local_structure - 0.85).abs() < 1e-6);
        assert!(!cfg.layers[0].auto_mask);
        assert!((cfg.layers[0].skin_structure - 0.4).abs() < 1e-6);
        assert_eq!(cfg.mask_blend, MaskBlend::Max);
        assert_eq!(cfg.blend_mode, BlendMode::Ratio);
        assert!((cfg.mix_amount - 0.75).abs() < 1e-6);
        assert_eq!(cfg.depth_mode, DepthMode::Inverted);
        assert_eq!(cfg.mvec_mode, MvecMode::InvertY);
        assert_eq!(cfg.mvec_scale_mul, [-1.0, 2.0]);
        assert!((cfg.hud_delta_gain - 48.0).abs() < 1e-6);
        assert_eq!(cfg.control_mask_rgb, Some([1.0, 0.5, 0.25]));
    }

    #[test]
    fn preset_and_model_tuning_are_debounced_while_guide_change_resets_immediately() {
        let mut s = Store::new();
        let t0 = Instant::now();

        // Guide-only change bumps eval_epoch immediately and does not schedule rebuild.
        s.update(t0, |c| c.mvec_mode = MvecMode::Invert);
        assert_eq!(s.eval_epoch, 1);
        assert_eq!(s.rebuild_epoch, 0);
        assert!(s.pending_rebuild_at.is_none());

        // Rapid create-time/tuning changes reset the 250ms debounce window.
        s.update(t0 + Duration::from_millis(10), |c| c.preset = Preset::A);
        s.poll(t0 + Duration::from_millis(200));
        assert_eq!(s.rebuild_epoch, 0);

        s.update(t0 + Duration::from_millis(200), |c| {
            c.passes = 2;
            c.layers[0].intensity = 1.25;
        });
        s.poll(t0 + Duration::from_millis(400));
        assert_eq!(s.rebuild_epoch, 0);

        // Once 250ms elapse without another edit, rebuild_epoch advances once.
        s.poll(t0 + Duration::from_millis(460));
        assert_eq!(s.rebuild_epoch, 1);
        assert_eq!(s.applied_build.preset, Preset::A);
        assert_eq!(s.applied_build.passes, 2);
        assert_eq!(s.applied_build.layers[0].intensity_q, 1250);
    }

    #[test]
    fn passes_accept_three_and_per_layer_ini_keys() {
        let mut cfg = Config::default();
        let (_, _) = cfg.apply_ini_text(
            "
            passes = 3
            intensity = 0.5
            pass1_intensity = 0.75
            pass2_style = cinematic
            pass2_local_tone = 0.2
            edit_layer = 2
            ",
        );
        assert_eq!(cfg.passes, 3);
        assert!((cfg.layers[0].intensity - 0.5).abs() < 1e-6);
        assert!((cfg.layers[1].intensity - 0.75).abs() < 1e-6);
        assert_eq!(cfg.layers[2].style, Style::Cinematic);
        assert!((cfg.layers[2].local_tone - 0.2).abs() < 1e-6);
        assert_eq!(cfg.edit_layer, 1);
        assert_eq!(cfg.build_key().passes, 3);
    }

    #[test]
    fn hdr_bridge_option_parses_and_is_off_by_default() {
        assert!(!Config::default().hdr_bridge);
        let mut cfg = Config::default();
        cfg.apply_env_with(|k| (k == "LARP_DLSS_NR_HDR").then(|| "1".into()));
        assert!(cfg.hdr_bridge);
        cfg.apply_env_with(|k| (k == "LARP_DLSS_NR_HDR").then(|| "off".into()));
        assert!(!cfg.hdr_bridge);
        cfg.apply_env_with(|k| (k == "LARP_DLSS_NR_HDR").then(|| "maybe".into()));
        assert!(!cfg.hdr_bridge, "an unreadable value leaves it as it was");
        cfg.apply_ini_text("[dlss5]\nhdr_bridge = on\n");
        assert!(cfg.hdr_bridge);
        assert!(INI_TEMPLATE.contains("# hdr_bridge = off"));
    }

    #[test]
    fn hdr_bridge_curve_parses_and_is_per_channel_by_default() {
        assert!(!Config::default().hdr_bridge_max_rgb);
        let mut cfg = Config::default();
        cfg.apply_env_with(|k| (k == "LARP_DLSS_NR_HDR_CURVE").then(|| "MaxRGB".into()));
        assert!(cfg.hdr_bridge_max_rgb);
        cfg.apply_env_with(|k| (k == "LARP_DLSS_NR_HDR_CURVE").then(|| "bogus".into()));
        assert!(
            cfg.hdr_bridge_max_rgb,
            "an unreadable value leaves it as it was"
        );
        cfg.apply_ini_text("[dlss5]\nhdr_bridge_curve = channel\n");
        assert!(!cfg.hdr_bridge_max_rgb);
        assert!(INI_TEMPLATE.contains("# hdr_bridge_curve = channel"));
    }

    #[test]
    fn stack_with_rr_defaults_off_and_parses_from_ini() {
        assert!(
            !Config::default().stack_with_rr,
            "default Magpie-like: zero MVs under RR, NR still runs"
        );
        let mut cfg = Config::default();
        cfg.apply_ini_text("[dlss5]\nstack_with_rr = on\n");
        assert!(cfg.stack_with_rr);
        cfg.apply_ini_text("allow_rr_stack = off\n");
        assert!(!cfg.stack_with_rr);
        cfg.apply_ini_text("rr_stack = 1\n");
        assert!(cfg.stack_with_rr);
        assert!(INI_TEMPLATE.contains("# stack_with_rr = off"));
    }

    #[test]
    fn include_hud_and_place_parse_per_pass_from_ini() {
        let mut cfg = Config::default();
        assert!(!cfg.layers[0].include_hud && !cfg.layers[1].include_hud);
        cfg.apply_ini_text(
            "[dlss5]\ninclude_hud = on\npass1_include_hud = off\npass2_place = before_fg\n",
        );
        assert!(cfg.layers[0].include_hud);
        assert!(!cfg.layers[1].include_hud);
        assert!(cfg.layers[2].include_hud);
        cfg.apply_ini_text("[dlss5]\nplace = after_sr\n");
        assert!(!cfg.layers[0].include_hud);
        assert!(INI_TEMPLATE.contains("# include_hud = off"));
    }

    #[test]
    fn wants_engine_guides_and_rr_forces_zero_mvec_like_magpie() {
        let mut cfg = Config::default();
        assert!(
            cfg.wants_engine_guides(false),
            "defaults use engine depth+MV"
        );
        assert_eq!(cfg.effective_mvec_mode(true), MvecMode::Zero);
        assert!(
            cfg.wants_engine_guides(true),
            "RR zero-MV still needs depth copies by default"
        );
        cfg.apply_ini_text("depth_mode = off\nmvec_mode = zero\n");
        assert!(!cfg.wants_engine_guides(false));
        cfg.apply_ini_text("mvec_mode = engine\n");
        assert!(cfg.wants_engine_guides(false));
        cfg.stack_with_rr = true;
        assert_eq!(cfg.effective_mvec_mode(true), MvecMode::Engine);
    }
}
