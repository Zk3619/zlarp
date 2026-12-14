//! The title's graphics settings the layer offers the player (the
//! settings file and the menu over the game, `larp_hle::settings`):
//! where each lies in the title's settings block, its type, the values
//! offered, and when a change reaches the picture.
//!
//! The block (0x6F8 bytes) is the one `frame_settings_mgr_apply` takes
//! and makes current: a profile part at +0x10 and the system part at
//! +0x450, whose graphics part is at +0x460, its advanced graphics part
//! at +0x4E0 and its video part at +0x628. Offsets here are of the
//! block, as read in the title's code.

/// The size of a settings block.
pub const BLOCK_SIZE: usize = 0x6F8;

/// Release fallback; an explicit F10 choice is independent of worker count.
pub const ASYNC_COMPUTE_DEFAULT: bool = false;

/// How a field is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool,
    U32,
    I32,
    F32,
}

/// One of DLSS's features whose model can be chosen before the layer starts.
///
/// NGX and Streamline each fix a feature's model when they initialise, so a
/// change reaches the picture at the next start, and the choice is kept as the
/// text of its row (`auto`, `J`, `d` …) in the settings file, where the layer's
/// own menu reads the same key and the environment goes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// Super Resolution, `LARP_DLSS_PRESET` (`larp_gpu::dlss`).
    SuperResolution,
    /// Frame generation, `LARP_FG_PRESET` (`larp_gpu::dlssfg`).
    FrameGeneration,
    /// Ray Reconstruction, `LARP_DLSS_RR_PRESET` (`larp_gpu::dlss`).
    RayReconstruction,
}

/// One of the subtitle layout options handled by `larp_gpu::overlay`.
/// Grouping them behind one `Target` keeps the settings parser and menu
/// plumbing small while each key still has its own choices and i18n text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleLayoutField {
    SpeakerPasserby,
    SpeakerPolice,
    SpeakerSwat,
    SpeakerAir,
    SpeakerRadio,
    SpeakerMusic,
    TopZone,
    TopFilter,
    TopMargin,
    BottomMargin,
    TopHeight,
    BottomHeight,
    LyricsSide,
    LyricsStyle,
    LyricsAlign,
    LyricsFixedZone,
    Karaoke,
}

impl SubtitleLayoutField {
    /// The value written for a fresh settings file.
    pub const fn layer_default(self) -> &'static str {
        use SubtitleLayoutField::*;
        match self {
            SpeakerPasserby
            | SpeakerPolice
            | SpeakerSwat
            | SpeakerAir
            | SpeakerRadio
            | SpeakerMusic => "on",
            TopZone => "off",
            TopFilter => "police",
            TopMargin | BottomMargin => "4%",
            TopHeight | BottomHeight => "18%",
            LyricsSide => "off",
            LyricsStyle => "scroll",
            LyricsAlign => "center",
            LyricsFixedZone => "bottom",
            Karaoke => "on",
        }
    }
}

/// What an option sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A field of the title's settings block, at this offset.
    Field {
        at: usize,
        kind: Kind,
    },
    /// A startup-only optimization selected through an environment variable.
    StartupEnv {
        env: &'static str,
        default_on: bool,
    },
    /// The render size while an upscaler of ours answers the title's, as
    /// a part of the output size (`apps/larp` `fsr_render_size`).
    UpscalerScale,
    /// The driver's low latency mode (`larp_gpu::reflex`): 0 off, 1 on,
    /// 2 on with boost.
    Reflex,
    /// What answers the title's upscaler (`larp_gpu::dlss`): 0 the
    /// title's own, 1 DLSS, 2 FSR, 3 DittoSR.
    Upscaler,
    /// DLSS Ray Reconstruction on top of DLSS Super Resolution
    /// (`larp_gpu::dlss`): 0 off, 1 on. DLSS's denoiser, not an upscaler of
    /// its own: it applies only while `upscaler` is DLSS.
    DlssRr,
    /// The upscaled picture's sharpening (`larp_gpu::sharpen`): 0 off
    /// to 1.
    Sharpening,
    /// Live exposure brightness offset in EV (`larp_gpu::planes`): -2.0 to +2.0.
    Exposure,
    /// HDR10 output, SDR paper white and display peak luminance.
    HdrOutput,
    HdrPaperWhite,
    HdrPeakNits,
    HudPlacement,
    HudScale,
    /// The pictures frame generation makes to each of the title's frames
    /// (`larp_gpu::dlssfg`): 0 none, 1 to 5, or negative for Streamline dynamic MFG.
    FrameGeneration,
    /// What generates them (`larp_gpu::dlssfg`): 1 DLSS, 2 FSR.
    FrameGenerator,
    /// The levels below the title's choice every streamed texture is asked
    /// for (`larp_gpu::cardmem` `ask_texture_drop`): 0 to 2.
    TextureDetail,
    /// Opt-in NVAPI CPU-Visible VRAM (CVV) for NVIDIA GPUs with Resizable BAR /
    /// expanded BAR1 (> 256 MiB) when D3D12 `GPU_UPLOAD` is unavailable: 0 off, 1 on.
    NvapiCvv,
    /// The title's first-person view (`larp_hle::firstperson`): 0 off,
    /// 1 on.
    FirstPerson,
    /// Gameplay FOV at 16:9, independently selected for each camera context.
    Fov(FovView),
    Vignette,
    FilmGrain,
    LensFlares,
    /// DLSS 5 Neural Rendering (`larp_gpu::dlssnr`) live knobs (#3157).
    DlssNr,
    DlssNrPreset,
    /// The model one of DLSS's features uses, chosen before the layer starts
    /// ([`Model`]). Each runtime fixes its model when it initialises, so this
    /// is written to the settings file and read at the next start
    /// (`apps/larp` `menu_choices`), the same key the layer's own menu uses.
    DlssModel(Model),
    /// Legacy "edit layer" selector; look menu uses per-layer rows instead.
    DlssNrLayer,
    /// Layer 1 appearance (also legacy keys without `_l1_`).
    DlssNrStyle,
    DlssNrIntensity,
    DlssNrLocalTone,
    DlssNrLocalStructure,
    DlssNrAutoMask,
    DlssNrSkinStructure,
    /// Per-pass appearance: `0` = layer 1, `1` = layer 2, `2` = layer 3.
    DlssNrPassStyle(u8),
    DlssNrPassIntensity(u8),
    DlssNrPassLocalTone(u8),
    DlssNrPassLocalStructure(u8),
    DlssNrPassAutoMask(u8),
    DlssNrPassSkinStructure(u8),
    DlssNrMaskBlend,
    DlssNrPasses,
    DlssNrBlend,
    DlssNrMix,
    DlssNrDepth,
    DlssNrMvec,
    DlssNrSplit,
    /// Where each NR pass sits in the frame: 0 after the upscaler, before the
    /// HUD is composed (`after_sr`, the default); 1 just before Frame
    /// Generation, with the HUD in the picture (`before_fg`).
    DlssNrPlace,
    /// Per-pass placement: `0` = layer 1, `1` = layer 2, `2` = layer 3.
    DlssNrPassPlace(u8),
    /// Skip only the startup intro, selected before Bink imports are bound.
    SkipIntro,
    /// Keep the host window above other windows outside DXGI exclusive mode.
    WindowTopmost,
    /// Detach the Windows input method from game windows.
    BlockIme,
    /// Display language for the layer's menu, overlay and advisor
    /// (`larp_core::i18n`): index into `LANGUAGE_TAGS`, or `None` for auto.
    Language,
    /// Translation pack for game subtitles (LocalizationPlus): 0 = zh-Hans,
    /// 1 = zh-Hant, 2 = the untranslated original. Read at startup before the
    /// capture thread is created; `auto` follows the layer's language.
    SubtitleLanguage,
    /// Whether game subtitles show the untranslated original above the
    /// translation (`larp_gpu::overlay`): 0 off, 1 on.
    SubtitleBilingual,
    /// Whether game subtitles are drawn on a dark plate
    /// (`larp_gpu::overlay`): 0 off, 1 on.
    SubtitleBackground,
    /// That plate's opacity as a fraction, 0 to 1.
    SubtitleBackdrop,
    /// Speaker labels, the second band, band geometry and lyric presentation.
    SubtitleLayout(SubtitleLayoutField),
    /// Number of title recording workers, including its five built-in workers.
    RecordingWorkers,
    /// A size, two u32 fields of the title's settings block: the width at
    /// `width_at`, the height at `height_at`. Its choices' values are
    /// [`size`]'s.
    OutputSize {
        width_at: usize,
        height_at: usize,
    },
    /// Composite draw distance scale (`lod_scale`, `grass_lod`, and inverse
    /// `small_cull_threshold` for `< 100%`) applied to un-overridden fields.
    DrawScale,
    /// Live ambient & scenario pedestrian crowd density (`larp_hle::population`).
    CrowdDensity,
    /// Live road & parked vehicle traffic density (`larp_hle::population`).
    TrafficDensity,
}

impl Target {
    /// The text of what the layer does with one of its own options left
    /// at default; `None` for a field of the title's, whose default is the
    /// title's value.
    pub const fn layer_default(self) -> Option<&'static str> {
        match self {
            Target::Field {
                at: 0x4f0,
                kind: Kind::Bool,
            } => Some(if ASYNC_COMPUTE_DEFAULT { "on" } else { "off" }),
            Target::StartupEnv { default_on, .. } => Some(if default_on { "on" } else { "off" }),
            Target::RecordingWorkers => Some("auto"),
            Target::Field { .. } | Target::OutputSize { .. } => None,
            Target::Upscaler => Some("DLSS where the card has it, else FSR"),
            Target::DlssRr => Some("off"),
            Target::UpscalerScale => Some("performance"),
            Target::Sharpening => Some("off"),
            Target::Exposure => Some("0.0 EV"),
            Target::HdrOutput => Some("off"),
            Target::HdrPaperWhite => Some("150 nits"),
            Target::HdrPeakNits => Some("the display's own"),
            Target::HudPlacement => Some("centered"),
            Target::HudScale => Some("100%"),
            Target::Reflex => Some("on"),
            Target::FrameGeneration => Some("off"),
            Target::FrameGenerator => Some("DLSS where the card has it, else FSR"),
            Target::TextureDetail => Some("full"),
            Target::NvapiCvv => Some("off"),
            Target::Language => Some("auto"),
            Target::SubtitleLanguage => Some("auto"),
            Target::SubtitleBilingual => Some("off"),
            Target::SubtitleBackground => Some("on"),
            Target::SubtitleBackdrop => Some("85%"),
            Target::SubtitleLayout(field) => Some(field.layer_default()),
            Target::FirstPerson => Some("off"),
            Target::Fov(_) => None,
            Target::Vignette | Target::FilmGrain | Target::LensFlares => Some("on"),
            Target::DlssNr => Some("off"),
            Target::DlssNrPreset => Some("B (fast)"),
            Target::DlssModel(_) => Some("auto"),
            Target::DlssNrLayer => Some("1"),
            Target::DlssNrStyle | Target::DlssNrPassStyle(_) => Some("natural"),
            Target::DlssNrIntensity | Target::DlssNrPassIntensity(_) => Some("1.0"),
            Target::DlssNrLocalTone | Target::DlssNrPassLocalTone(_) => Some("0.0"),
            Target::DlssNrLocalStructure | Target::DlssNrPassLocalStructure(_) => Some("0.8"),
            Target::DlssNrAutoMask | Target::DlssNrPassAutoMask(_) => Some("on"),
            Target::DlssNrSkinStructure | Target::DlssNrPassSkinStructure(_) => Some("0.5"),
            Target::DlssNrMaskBlend => Some("min"),
            Target::DlssNrPasses => Some("1x"),
            Target::DlssNrBlend => Some("mix"),
            Target::DlssNrMix => Some("0.6"),
            Target::DlssNrDepth => Some("engine"),
            Target::DlssNrMvec => Some("engine"),
            Target::DlssNrSplit => Some("off"),
            Target::DlssNrPlace | Target::DlssNrPassPlace(_) => Some("after_sr"),
            Target::SkipIntro | Target::WindowTopmost => Some("off"),
            Target::BlockIme => Some("on"),
            Target::DrawScale | Target::CrowdDensity | Target::TrafficDensity => Some("100%"),
        }
    }

    /// Whether it sets fields of the title's settings block (else it is one
    /// of the layer's own options).
    pub const fn in_block(self) -> bool {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } | Target::DrawScale => true,
            Target::StartupEnv { .. }
            | Target::UpscalerScale
            | Target::Reflex
            | Target::Upscaler
            | Target::DlssRr
            | Target::Sharpening
            | Target::HudPlacement
            | Target::HudScale
            | Target::Exposure
            | Target::HdrOutput
            | Target::HdrPaperWhite
            | Target::HdrPeakNits
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::NvapiCvv
            | Target::FirstPerson
            | Target::Fov(_)
            | Target::Vignette
            | Target::FilmGrain
            | Target::LensFlares
            | Target::DlssNr
            | Target::DlssNrPreset
            | Target::DlssModel(_)
            | Target::DlssNrLayer
            | Target::DlssNrStyle
            | Target::DlssNrIntensity
            | Target::DlssNrLocalTone
            | Target::DlssNrLocalStructure
            | Target::DlssNrAutoMask
            | Target::DlssNrSkinStructure
            | Target::DlssNrPassStyle(_)
            | Target::DlssNrPassIntensity(_)
            | Target::DlssNrPassLocalTone(_)
            | Target::DlssNrPassLocalStructure(_)
            | Target::DlssNrPassAutoMask(_)
            | Target::DlssNrPassSkinStructure(_)
            | Target::DlssNrMaskBlend
            | Target::DlssNrPasses
            | Target::DlssNrBlend
            | Target::DlssNrMix
            | Target::DlssNrDepth
            | Target::DlssNrMvec
            | Target::DlssNrSplit
            | Target::DlssNrPlace
            | Target::DlssNrPassPlace(_)
            | Target::SkipIntro
            | Target::WindowTopmost
            | Target::BlockIme
            | Target::Language
            | Target::SubtitleLanguage
            | Target::SubtitleBilingual
            | Target::SubtitleBackground
            | Target::SubtitleBackdrop
            | Target::SubtitleLayout(_)
            | Target::RecordingWorkers
            | Target::CrowdDensity
            | Target::TrafficDensity => false,
        }
    }
}

/// The gameplay views that each have a field of view of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FovView {
    ThirdOnFoot,
    ThirdVehicle,
    FirstOnFoot,
    FirstVehicle,
}

/// A size as one number, a [`Choice`]'s value for [`Target::OutputSize`]:
/// width x 65536 + height. Both sides are below 65536, so the number is
/// below 2^32 and an f64 holds it exactly; [`size_of`] gives the two back.
pub const fn size(width: u32, height: u32) -> f64 {
    (width as u64 * 65536 + height as u64) as f64
}

/// The width and the height of a number made by [`size`].
pub fn size_of(v: f64) -> (u32, u32) {
    let n = v as u64;
    ((n >> 16) as u32, (n & 0xFFFF) as u32)
}

/// When a changed value reaches the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// While it runs: the title does not list the field among those
    /// whose change needs a restart (`frame_settings_needs_restart_cmp`),
    /// and the change goes the way the title's own changes go (its
    /// settings manager's set, then its commit at the manager's update).
    Now,
    /// While it runs, by the title's frame reset: the title lists the
    /// field among those whose change it keeps apart
    /// (`frame_settings_needs_restart_cmp`). Its settings manager's set
    /// puts such a change into its restart-pending block and asks for a
    /// frame reset; at the next frame boundary the render thread commits
    /// the block, gives the alias pool back, runs the 48 callbacks that
    /// make the targets, pools and passes again from the current
    /// settings, and builds the pool anew (the frame reset).
    /// The change goes to the same set as one that takes
    /// effect at once.
    Reset,
    /// At the next start, for the reason given: the field's only reader
    /// runs once.
    Start(&'static str),
}

/// The page of the menu and the section of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Fields whose effect was read in the title's code, and the layer's
    /// own option.
    Picture,
    /// Subtitles: language, speakers, the two bands and the lyric list.
    /// Sits right after the display page in the menu.
    Subtitle,
    /// CPU, scheduling and startup performance options.
    Performance,
    /// Fields the title reads whose effect on this host is not known.
    Untested,
}

/// One value offered: its text in the file and the menu, and the number
/// stored (as the field's kind; for one of the layer's own options, as its
/// [`Target`] says).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub text: &'static str,
    pub value: f64,
}

/// One option of the file and the menu.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// The file's key (ours, not the title's).
    pub key: &'static str,
    pub page: Page,
    pub label: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    pub target: Target,
    pub choices: &'static [Choice],
    pub when: When,
    /// An environment variable that sets the same thing and wins over
    /// the file.
    pub env: Option<&'static str>,
}

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

const SWITCH: &[Choice] = &[c("off", 0.0), c("on", 1.0)];
const DRAW_SCALE: &[Choice] = &[
    c("20%", 0.20),
    c("30%", 0.30),
    c("40%", 0.40),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
const DENSITY_SCALE: &[Choice] = &[
    c("0%", 0.0),
    c("10%", 0.10),
    c("25%", 0.25),
    c("40%", 0.40),
    c("50%", 0.50),
    c("65%", 0.65),
    c("75%", 0.75),
    c("85%", 0.85),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
/// The title's quality levels (its enum table 0x146D70D18 also has
/// Custom 4 and Special 5, which are not offered).
const QUALITY: &[Choice] = &[
    c("low", 0.0),
    c("medium", 1.0),
    c("high", 2.0),
    c("ultra", 3.0),
];

const FOV: &[Choice] = &[
    c("80", 80.0),
    c("85", 85.0),
    c("90", 90.0),
    c("95", 95.0),
    c("100", 100.0),
    c("105", 105.0),
    c("110", 110.0),
    c("115", 115.0),
    c("120", 120.0),
];

const fn fov(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    view: FovView,
) -> Setting {
    Setting {
        key,
        page: Page::Picture,
        label,
        about,
        target: Target::Fov(view),
        choices: FOV,
        when: When::Now,
        env: None,
    }
}

const fn field(at: usize, kind: Kind) -> Target {
    Target::Field { at, kind }
}

const fn untested(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting {
        key,
        page: Page::Untested,
        label,
        about,
        target: field(at, kind),
        choices,
        when,
        env: None,
    }
}

/// Keys of options renamed so that the file's key spells the menu's label
/// (old key, current key). A settings file with an old key still loads: the
/// line is read, and saved again, under the current key.
pub const RENAMED_KEYS: &[(&str, &str)] = &[
    ("lod_scale", "object_detail_distance"),
    ("tex_lod_scale_global", "texture_distance_all"),
    ("tex_lod_scale_mat_high", "texture_distance_high_mat"),
    ("tex_lod_scale_mat_med", "texture_distance_medium_mat"),
    ("tex_lod_scale_mat_low", "texture_distance_low_mat"),
    ("tex_lod_scale_buildings", "texture_distance_buildings"),
    ("tex_lod_scale_objects", "texture_distance_objects"),
    ("tex_lod_scale_hd", "texture_distance_hd_models"),
    ("tex_lod_scale_orphan_hd", "texture_distance_lone_hd"),
    ("tex_lod_scale_lod", "texture_distance_distant"),
    ("tex_lod_scale_slod1", "texture_distance_far_1"),
    ("tex_lod_scale_slod2", "texture_distance_far_2"),
    ("tex_lod_scale_slod3", "texture_distance_far_3"),
    ("tex_lod_scale_slod4", "texture_distance_far_4"),
    ("max_tex_upgrades_per_frame", "texture_upgrades_a_frame"),
    ("decoration_resolution_shift", "decoration_texture_shift"),
    ("manual_mip_bias", "texture_level_bias"),
    ("ped_max_texture_quality", "people_texture_limit"),
    ("ped_prop_max_texture_quality", "people_props_texture_limit"),
    ("vehicle_max_texture_quality", "vehicle_texture_limit"),
    ("weapon_max_texture_quality", "weapon_texture_limit"),
];

/// The current key of a renamed option's old key; none for any other key.
pub fn renamed_key(key: &str) -> Option<&'static str> {
    RENAMED_KEYS
        .iter()
        .find(|(old, _)| *old == key)
        .map(|&(_, new)| new)
}

/// Every option, in the order of the file and the menu. Left out of the
/// title's graphics, advanced graphics and video parts: what the layer's
/// presentation decides on this host (adapter and output, the other
/// resolutions, refresh rate, the window, triple buffering) and the HDR
/// fields (the layer's swap chain is not an HDR one).
pub const SETTINGS: &[Setting] = &[
    Setting {
        key: "language",
        page: Page::Picture,
        label: "Language",
        about: "Display language for the menu, performance overlay and advisor. Takes effect immediately.",
        target: Target::Language,
        choices: &[
            c("en", 0.0),
            c("de", 1.0),
            c("fr", 2.0),
            c("pl", 3.0),
            c("tr", 4.0),
            c("zh-CN", 5.0),
            c("zh-TW", 6.0),
            c("es", 7.0),
            c("pt-BR", 8.0),
            c("ru", 9.0),
            c("it", 10.0),
        ],
        when: When::Now,
        env: Some("LARP_LANGUAGE"),
    },
    Setting {
        key: "game_subtitles",
        page: Page::Subtitle,
        label: "Game subtitles",
        about: "Show translated subtitles for radio, NPC speech, music lyrics and police scanner (LocalizationPlus). Requires the subtitle data pack installed beside the trainer's saved data. On by default; takes effect on next start.",
        target: Target::StartupEnv {
            env: "LARP_SUBTITLES",
            default_on: true,
        },
        choices: SWITCH,
        when: When::Start("the audio capture thread starts before the title"),
        env: Some("LARP_SUBTITLES"),
    },
    Setting {
        key: "game_subtitle_language",
        page: Page::Subtitle,
        label: "Subtitle language",
        about: "Translation pack for game subtitles: Simplified Chinese, Traditional Chinese, or the untranslated original. `auto` follows the menu language, so a Chinese game shows Chinese subtitles. Takes effect on next start. LARP_SUBTITLE_LANGUAGE overrides this.",
        target: Target::SubtitleLanguage,
        choices: &[
            c("auto", 0.0),
            c("zh-Hans", 1.0),
            c("zh-Hant", 2.0),
            c("original", 3.0),
        ],
        when: When::Start("the subtitle engine opens its translation pack before the title"),
        env: Some("LARP_SUBTITLE_LANGUAGE"),
    },
    Setting {
        key: "game_subtitle_bilingual",
        page: Page::Subtitle,
        label: "Bilingual subtitles",
        about: "Show the untranslated line below the translation. Off by default: one language, the subtitle language above. Takes effect immediately.",
        target: Target::SubtitleBilingual,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_BILINGUAL"),
    },
    Setting {
        key: "game_subtitle_background",
        page: Page::Subtitle,
        label: "Subtitle background",
        about: "Draw a dark plate behind game subtitles. On by default. Turn off to show the text alone. Takes effect immediately.",
        target: Target::SubtitleBackground,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_BACKGROUND"),
    },
    Setting {
        key: "game_subtitle_backdrop",
        page: Page::Subtitle,
        label: "Subtitle background opacity",
        about: "How opaque that plate is. 85% by default. Takes effect immediately; no effect with the background off.",
        target: Target::SubtitleBackdrop,
        choices: &[
            c("25%", 0.25),
            c("50%", 0.50),
            c("70%", 0.70),
            c("85%", 0.85),
            c("100%", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SUBTITLE_BACKDROP"),
    },
    Setting {
        key: "game_subtitle_speaker_passerby",
        page: Page::Subtitle,
        label: "Passer-by labels",
        about: "Prefix street dialogue with a random 'Passer-by A:' label in Veyra's label colours. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerPasserby),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_PASSERBY"),
    },
    Setting {
        key: "game_subtitle_speaker_police",
        page: Page::Subtitle,
        label: "Police labels",
        about: "Prefix police dispatch and officer lines with their role, in Veyra's role colour. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerPolice),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_POLICE"),
    },
    Setting {
        key: "game_subtitle_speaker_swat",
        page: Page::Subtitle,
        label: "SWAT labels",
        about: "Prefix tactical-unit lines with a 'SWAT' label. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerSwat),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_SWAT"),
    },
    Setting {
        key: "game_subtitle_speaker_air",
        page: Page::Subtitle,
        label: "Air unit labels",
        about: "Prefix air support and air dispatch lines with their role. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerAir),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_AIR"),
    },
    Setting {
        key: "game_subtitle_speaker_radio",
        page: Page::Subtitle,
        label: "Radio labels",
        about: "Prefix radio and podcast lines with 'Radio:', in Veyra's pink. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerRadio),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_RADIO"),
    },
    Setting {
        key: "game_subtitle_speaker_music",
        page: Page::Subtitle,
        label: "Music labels",
        about: "Prefix song lyrics with 'Music:'. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::SpeakerMusic),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_SPEAKER_MUSIC"),
    },
    Setting {
        key: "game_subtitle_top_zone",
        page: Page::Subtitle,
        label: "Upper subtitle area",
        about: "Draw a second subtitle band at the top of the screen. Off by default; the centre stays clear. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::TopZone),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_TOP_ZONE"),
    },
    Setting {
        key: "game_subtitle_top_filter",
        page: Page::Subtitle,
        label: "Upper area filter",
        about: "What the upper band shows: police traffic only, or every cue. Police by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::TopFilter),
        choices: &[c("police", 0.0), c("all", 1.0)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_TOP_FILTER"),
    },
    Setting {
        key: "game_subtitle_top_margin",
        page: Page::Subtitle,
        label: "Upper area edge gap",
        about: "Distance from the top edge to the upper band, as a share of screen height. 4% by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::TopMargin),
        choices: &[c("0%", 0.0), c("2%", 0.02), c("4%", 0.04), c("6%", 0.06), c("8%", 0.08)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_TOP_MARGIN"),
    },
    Setting {
        key: "game_subtitle_bottom_margin",
        page: Page::Subtitle,
        label: "Lower area edge gap",
        about: "Distance from the bottom edge to the lower band, as a share of screen height. 4% by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::BottomMargin),
        choices: &[c("0%", 0.0), c("2%", 0.02), c("4%", 0.04), c("6%", 0.06), c("8%", 0.08)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_BOTTOM_MARGIN"),
    },
    Setting {
        key: "game_subtitle_top_height",
        page: Page::Subtitle,
        label: "Upper area height",
        about: "Maximum height of the upper band, as a share of screen height. 18% by default; both bands are clamped so they never overlap. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::TopHeight),
        choices: &[c("10%", 0.10), c("15%", 0.15), c("18%", 0.18), c("25%", 0.25), c("30%", 0.30)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_TOP_HEIGHT"),
    },
    Setting {
        key: "game_subtitle_bottom_height",
        page: Page::Subtitle,
        label: "Lower area height",
        about: "Maximum height of the lower band, as a share of screen height. 18% by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::BottomHeight),
        choices: &[c("10%", 0.10), c("15%", 0.15), c("18%", 0.18), c("25%", 0.25), c("30%", 0.30)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_BOTTOM_HEIGHT"),
    },
    Setting {
        key: "game_subtitle_lyrics_side",
        page: Page::Subtitle,
        label: "Side lyric list",
        about: "A vertically centred lyric list against the left or right edge. Off by default, so the game stays clear. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::LyricsSide),
        choices: &[c("off", 0.0), c("left", 1.0), c("right", 2.0)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_LYRICS_SIDE"),
    },
    Setting {
        key: "game_subtitle_lyrics_style",
        page: Page::Subtitle,
        label: "Lyric style",
        about: "Scrolling list, split two lines, centred two lines, or a single line. The two-line and single forms sit in one horizontal band. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::LyricsStyle),
        choices: &[
            c("scroll", 0.0),
            c("split duo", 1.0),
            c("centred duo", 2.0),
            c("single", 3.0),
        ],
        when: When::Now,
        env: Some("LARP_SUBTITLE_LYRICS_STYLE"),
    },
    Setting {
        key: "game_subtitle_lyrics_align",
        page: Page::Subtitle,
        label: "Lyric alignment",
        about: "Left, centre or right alignment inside the lyric band. Centre by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::LyricsAlign),
        choices: &[c("left", 0.0), c("center", 1.0), c("right", 2.0)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_LYRICS_ALIGN"),
    },
    Setting {
        key: "game_subtitle_lyrics_fixed",
        page: Page::Subtitle,
        label: "Lyric band",
        about: "Which horizontal band carries the split-duo, centred-duo and single lyric forms: the upper or lower one. Lower by default.",
        target: Target::SubtitleLayout(SubtitleLayoutField::LyricsFixedZone),
        choices: &[c("top", 0.0), c("bottom", 1.0)],
        when: When::Now,
        env: Some("LARP_SUBTITLE_LYRICS_FIXED"),
    },
    Setting {
        key: "game_subtitle_karaoke",
        page: Page::Subtitle,
        label: "Karaoke fill",
        about: "Fill the current lyric line as its cue plays, in Veyra's highlight colour. On by default. Takes effect immediately.",
        target: Target::SubtitleLayout(SubtitleLayoutField::Karaoke),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_SUBTITLE_KARAOKE"),
    },
    Setting {
        key: "resolution",
        page: Page::Picture,
        label: "Resolution",
        about: "Output resolution and dependent render targets. Supported builds apply changes at a renderer reset, including custom aspect ratios.",
        // video.resolutionFullscreen: frame_settings_fill_device_cfg copies
        // it into the device config and takes the mode of that size from
        // the title's own fixed list. The verified live-output patches use
        // mutable settings overrides and UI pool budgets, so custom sizes
        // can be committed at a frame reset with back-buffer recreation.
        target: Target::OutputSize {
            width_at: 0x654,
            height_at: 0x658,
        },
        choices: &[
            c("3840x2160", size(3840, 2160)),
            c("5120x1440", size(5120, 1440)),
            c("3440x1440", size(3440, 1440)),
            c("3840x1200", size(3840, 1200)),
            c("2560x1440", size(2560, 1440)),
            c("1920x1080", size(1920, 1080)),
            c("1664x936", size(1664, 936)),
            c("1280x720", size(1280, 720)),
        ],
        when: When::Reset,
        env: Some("LARP_RESOLUTION"),
    },
    Setting {
        key: "block_ime",
        page: Page::Picture,
        label: "Block input method",
        about: "Prevent input method composition and candidate windows while playing. On by default; changes apply immediately and are saved. Turn off to allow IME input in game windows.",
        target: Target::BlockIme,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_IME_DETACH"),
    },
    Setting {
        key: "window_topmost",
        page: Page::Picture,
        label: "Always on top",
        about: "Keep the window above other windows in windowed and borderless modes. Off by default; changes apply immediately and are saved. DXGI manages exclusive fullscreen; the preference resumes on exit.",
        target: Target::WindowTopmost,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_rate",
        page: Page::Picture,
        label: "Frame-rate cap",
        about: "Maximum native frames per second. Default: unlimited (0). Vertical sync can impose a separate limit; generated frames are additional.",
        // video.frameRateLimit: display apply also derives a timer minimum
        // from this value. apps/larp/src/timing.rs removes that coupling on
        // verified retail builds; the presentation interval stays intact.
        target: field(0x660, Kind::U32),
        choices: &[
            c("unlimited", 0.0),
            c("30", 30.0),
            c("40", 40.0),
            c("60", 60.0),
            c("90", 90.0),
            c("120", 120.0),
            c("144", 144.0),
            c("165", 165.0),
            c("240", 240.0),
        ],
        when: When::Now,
        env: Some("LARP_FRAME_RATE"),
    },
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "Upscaler",
        about: "What upscales the picture: NVIDIA DLSS, AMD FSR (FSR 4 on the AMD cards that have it, else FSR 3.1), or DittoSR (dittosr beside larp.exe, or LARP_DITTOSR_PATH), in place of the title's own, which renders at two thirds of the output size (off). Ray Reconstruction is DLSS's own switch, below.",
        target: Target::Upscaler,
        choices: &[
            c("off", 0.0),
            c("dlss", 1.0),
            c("fsr", 2.0),
            c("dittosr", 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER"),
    },
    Setting {
        key: "dlss_rr",
        page: Page::Picture,
        label: "Ray Reconstruction",
        about: "NVIDIA DLSS Ray Reconstruction: DLSS's denoiser for ray-traced lighting and reflections, in place of DLSS Super Resolution's own (needs nvngx_dlssd.dll in the model folder; frames without G-buffer guides or the camera hook fall back to Super Resolution for that frame, and create/evaluate failure stays on SR for the run). Applies only while the upscaler is DLSS: with FSR, DittoSR or the title's own upscaler the switch is ignored.",
        target: Target::DlssRr,
        choices: SWITCH,
        when: When::Reset,
        env: Some("LARP_DLSS_RR"),
    },
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "Upscaler mode",
        about: "Render size while DLSS, FSR, DittoSR or DLSS-RR upscales, each side as a part of the output's: native 1 (DLAA / anti-aliasing alone — full output resolution, heavy at 4K), ultra quality 0.77, quality 0.667, balanced 0.58, performance 0.5, ultra performance 0.333, to the nearest multiple of 16 pixels. Prefer changing this before play; a live jump to native at 4K can briefly overshoot card memory.",
        target: Target::UpscalerScale,
        choices: &[
            c("native", 1.0),
            c("ultra quality", 0.77),
            c("quality", 2.0 / 3.0),
            c("balanced", 0.58),
            c("performance", 0.5),
            c("ultra performance", 1.0 / 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER_SCALE"),
    },
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "Upscaler sharpening",
        about: "Sharpening of the upscaled picture: FSR's own under FSR, NVIDIA Image Scaling's under DLSS / DLSS-RR, none with the title's own upscaler. DittoSR sharpens by its own dittosr.ini (sharpness). The title's own sharpening never runs with an upscaler.",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "hud_placement",
        page: Page::Picture,
        label: "HUD placement",
        about: "Experimental radar placement on native ultrawide output.",
        target: Target::HudPlacement,
        choices: &[c("centered", 0.0), c("screen edges", 1.0)],
        when: When::Now,
        env: Some("LARP_HUD_PLACEMENT"),
    },
    Setting {
        key: "hud_scale",
        page: Page::Picture,
        label: "HUD scale",
        about: "Experimental radar size, anchored at the bottom left.",
        target: Target::HudScale,
        choices: &[
            c("50%", 0.5),
            c("75%", 0.75),
            c("100%", 1.0),
            c("125%", 1.25),
            c("150%", 1.5),
        ],
        when: When::Now,
        env: Some("LARP_HUD_SCALE"),
    },
    Setting {
        key: "exposure",
        page: Page::Picture,
        label: "Exposure (EV)",
        about: "Live brightness offset in EV for the finished picture (-2.0 to +2.0 EV). Works immediately without restarting.",
        target: Target::Exposure,
        choices: &[
            c("-2.0", -2.0),
            c("-1.5", -1.5),
            c("-1.0", -1.0),
            c("-0.75", -0.75),
            c("-0.5", -0.5),
            c("-0.25", -0.25),
            c("0.0", 0.0),
            c("+0.25", 0.25),
            c("+0.5", 0.5),
            c("+0.75", 0.75),
            c("+1.0", 1.0),
            c("+1.5", 1.5),
            c("+2.0", 2.0),
        ],
        when: When::Now,
        env: Some("LARP_EXPOSURE"),
    },
    Setting {
        key: "hdr",
        page: Page::Picture,
        label: "HDR10 output",
        about: "The picture as HDR10 on a display Windows has in HDR mode; the title then makes its own HDR picture. Off is the SDR picture.",
        target: Target::HdrOutput,
        choices: SWITCH,
        when: When::Start(
            "the display is told to the title, and the swap chain's colour space chosen, once at start",
        ),
        env: Some("LARP_HDR"),
    },
    Setting {
        key: "hdr_paper_white",
        page: Page::Picture,
        label: "HDR paper white (nits)",
        about: "How bright the SDR parts (the HUD and the menus) are on an HDR10 output. Works immediately without restarting.",
        target: Target::HdrPaperWhite,
        choices: &[
            c("80", 80.0),
            c("100", 100.0),
            c("120", 120.0),
            c("150", 150.0),
            c("203", 203.0),
            c("250", 250.0),
            c("300", 300.0),
            c("400", 400.0),
            c("500", 500.0),
        ],
        when: When::Now,
        env: Some("LARP_HDR_PAPER_WHITE"),
    },
    Setting {
        key: "hdr_peak_nits",
        page: Page::Picture,
        label: "HDR peak brightness (nits)",
        about: "The display's peak brightness as the title is told it, which its HDR tone mapping aims at. Default is what the display reports.",
        target: Target::HdrPeakNits,
        choices: &[
            c("400", 400.0),
            c("600", 600.0),
            c("800", 800.0),
            c("1000", 1000.0),
            c("1500", 1500.0),
            c("2000", 2000.0),
            c("4000", 4000.0),
        ],
        when: When::Start("the display is told to the title once, at start"),
        env: Some("LARP_HDR_MAX_NITS"),
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "Frame generation",
        about: "Pictures generated between the title's frames: fixed 2x–6x, or Dynamic (Streamline picks the rate toward the display refresh, or LARP_DYNAMIC_MFG_FPS). Dynamic needs the Streamline FG backend. FSR and DittoSR make one. Works with DLSS, FSR, DittoSR, or the title's own upscaler via 1:1 FG passthrough.",
        target: Target::FrameGeneration,
        choices: &[
            c("off", 0.0),
            c("2x", 1.0),
            c("3x", 2.0),
            c("4x", 3.0),
            c("5x", 4.0),
            c("6x", 5.0),
            c("dynamic", -1.0),
        ],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "Frame generator",
        about: "What generates the pictures between the title's frames: NVIDIA DLSS frame generation, AMD FSR's, MVFG, the layer's own (any card, up to 6x), DittoSR's (its ini's frame_gen=1), ANR's (a separate install, using the layer's own pacing), experimental Intel XeSS Frame Generation (XeFG; choose xefg) at 2x on native Windows AMD (restart when switching; user-supplied Intel XeSS SDK DLLs in bin/xess), or MAKO on Linux. Each works with each upscaler except XeFG, which uses its own swap chain.",
        target: Target::FrameGenerator,
        choices: &[
            c("dlss", 1.0),
            c("fsr", 2.0),
            c("mvfg", 3.0),
            c("ditto", 4.0),
            c("anr", 5.0),
            c("xefg", 6.0),
            c("mako", 7.0),
        ],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
    Setting {
        key: "reflex",
        page: Page::Picture,
        label: "NVIDIA Reflex",
        about: "The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards.",
        target: Target::Reflex,
        choices: &[c("off", 0.0), c("on", 1.0), c("boost", 2.0)],
        when: When::Now,
        env: Some("LARP_REFLEX"),
    },
    Setting {
        key: "texture_detail",
        page: Page::Picture,
        label: "Texture detail",
        about: "Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the panel, F9).",
        target: Target::TextureDetail,
        choices: &[
            c("full", 0.0),
            c("1 level down", 1.0),
            c("2 levels down", 2.0),
        ],
        when: When::Now,
        env: Some("LARP_TEXTURE_DETAIL"),
    },
    Setting {
        key: "draw_scale",
        page: Page::Picture,
        label: "Draw distance scale",
        about: "Scales object and grass detail distances and raises small-object culling below 100% to cut CPU draw calls live. Default 100% leaves the title's distances unchanged.",
        target: Target::DrawScale,
        choices: DRAW_SCALE,
        when: When::Now,
        env: Some("LARP_DRAW_SCALE"),
    },
    Setting {
        key: "crowd_density",
        page: Page::Picture,
        label: "Crowd density",
        about: "Scales ambient pedestrian and scenario spawn density live (0% to 150%) to cut CPU AI and draw load. Default 100% leaves ambient crowds unchanged. Game build 1.0.2.1 only.",
        target: Target::CrowdDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_CROWD_DENSITY"),
    },
    Setting {
        key: "traffic_density",
        page: Page::Picture,
        label: "Traffic density",
        about: "Scales road and parked vehicle spawn density live (0% to 150%) to cut CPU simulation and draw load. Default 100% leaves traffic unchanged. Game build 1.0.2.1 only.",
        target: Target::TrafficDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_TRAFFIC_DENSITY"),
    },
    Setting {
        key: "nvapi_cvv",
        page: Page::Picture,
        label: "NVAPI CPU-Visible VRAM (CVV)",
        about: "Opt-in NVIDIA NVAPI CPU-visible VRAM for NVIDIA GPUs with Resizable BAR / expanded BAR1 (> 256 MiB) when D3D12 GPU_UPLOAD is unavailable (e.g. RTX 20 Turing or Windows 10 / pre-24H2 RTX 30/40/50). Off by default; takes effect on next start.",
        target: Target::NvapiCvv,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("host GPU upload buffers are chosen once at device startup"),
        env: Some("LARP_CVV"),
    },
    Setting {
        key: "dlss_nr",
        page: Page::Picture,
        label: "DLSS 5 Neural Rendering",
        about: "Runs DLSS 5 Neural Rendering (NGX Feature 18) post-tonemap between Super Resolution and Frame Generation. Each layer's placement row chooses whether it sees the picture before the HUD (after_sr) or the HUD too (before_fg). F11 toggles live; fine overrides live in dlss5.ini.",
        target: Target::DlssNr,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DLSS_NR"),
    },
    Setting {
        key: "dlss_nr_preset",
        page: Page::Picture,
        label: "DLSS 5 preset",
        about: "Neural network preset: B is the fast lightweight model, A is the main model. Rebuilds after settle.",
        target: Target::DlssNrPreset,
        choices: &[c("B (fast)", 2.0), c("A (main)", 1.0), c("auto", 0.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_preset",
        page: Page::Picture,
        label: "DLSS model",
        about: "The model DLSS Super Resolution runs: auto is NVIDIA's recommendation for the quality mode (M from Quality up), J to O are the transformer models, A to I the older CNN ones. NGX fixes a model when the layer starts, so this is read at the next start; the F10 menu's row is the same setting, and LARP_DLSS_PRESET wins over both.",
        target: Target::DlssModel(Model::SuperResolution),
        choices: &[
            c("auto", 0.0),
            c("J", 1.0),
            c("K", 2.0),
            c("L", 3.0),
            c("M", 4.0),
            c("A", 5.0),
            c("B", 6.0),
            c("C", 7.0),
            c("D", 8.0),
            c("E", 9.0),
            c("F", 10.0),
            c("G", 11.0),
            c("H", 12.0),
            c("I", 13.0),
            c("N", 14.0),
            c("O", 15.0),
        ],
        when: When::Start("NGX fixes DLSS's model when the layer starts"),
        env: Some("LARP_DLSS_PRESET"),
    },
    Setting {
        key: "dlss_rr_preset",
        page: Page::Picture,
        label: "DLSS Ray Reconstruction model",
        about: "The model DLSS Ray Reconstruction runs: D, E and F (NVIDIA's runtime no longer offers A to C). Read at the next start, as DLSS's own model is; LARP_DLSS_RR_PRESET wins over this and the F10 menu's row.",
        target: Target::DlssModel(Model::RayReconstruction),
        choices: &[c("auto", 0.0), c("D", 1.0), c("E", 2.0), c("F", 3.0)],
        when: When::Start("NGX fixes Ray Reconstruction's model when the layer starts"),
        env: Some("LARP_DLSS_RR_PRESET"),
    },
    Setting {
        key: "fg_preset",
        page: Page::Picture,
        label: "DLSS Frame Generation model",
        about: "The model DLSS frame generation runs. Neither NGX's frame generation nor Streamline publishes a model preset, so the layer keeps this row for a runtime that does and says plainly that it was not applied — it never claims a model it did not set. Read at the next start; LARP_FG_PRESET wins over this and the F10 menu's row.",
        target: Target::DlssModel(Model::FrameGeneration),
        choices: &[c("auto", 0.0), c("A", 1.0), c("B", 2.0), c("C", 3.0)],
        when: When::Start("a frame generation model would be fixed when the layer starts"),
        env: Some("LARP_FG_PRESET"),
    },
    Setting {
        key: "dlss_nr_passes",
        page: Page::Picture,
        label: "DLSS 5 passes",
        about: "Sequential NR passes per real frame (1–3). Raising the count reveals another layer section below with its own knobs. 1x recommended.",
        target: Target::DlssNrPasses,
        choices: &[c("1x", 1.0), c("2x", 2.0), c("3x", 3.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_place",
        page: Page::Picture,
        label: "Layer 1 placement",
        about: "Where pass 1 sits: after_sr runs it on the upscaled picture before the HUD is composed (the HUD is laid back over its result, untouched by the network); before_fg runs it just before Frame Generation, with the HUD in the picture so the network renders the HUD too. Once a layer includes the HUD, later layers keep it. Same as include_hud in dlss5.ini.",
        target: Target::DlssNrPlace,
        choices: &[c("after_sr", 0.0), c("before_fg", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_style",
        page: Page::Picture,
        label: "Layer 1 style",
        about: "Pass 1 appearance model: standard, natural, or cinematic.",
        target: Target::DlssNrStyle,
        choices: &[c("standard", 0.0), c("natural", 1.0), c("cinematic", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_intensity",
        page: Page::Picture,
        label: "Layer 1 intensity",
        about: "Pass 1 neural rendering strength (0.0 to 2.0).",
        target: Target::DlssNrIntensity,
        choices: &[
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
            c("1.5", 1.5),
            c("2.0", 2.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_local_tone",
        page: Page::Picture,
        label: "Layer 1 local tone",
        about: "Pass 1 local tone mapping (default 0.0 keeps the title's grade).",
        target: Target::DlssNrLocalTone,
        choices: &[
            c("0.0", 0.0),
            c("0.3", 0.3),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_local_structure",
        page: Page::Picture,
        label: "Layer 1 local structure",
        about: "Pass 1 high-frequency surface detail (default 0.8).",
        target: Target::DlssNrLocalStructure,
        choices: &[
            c("0.0", 0.0),
            c("0.4", 0.4),
            c("0.6", 0.6),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_auto_mask",
        page: Page::Picture,
        label: "Layer 1 character mask",
        about: "Pass 1 character/skin auto-mask to limit face over-sharpening.",
        target: Target::DlssNrAutoMask,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_skin_structure",
        page: Page::Picture,
        label: "Layer 1 skin structure",
        about: "Pass 1 skin detail when character mask is on (follow = match local structure).",
        target: Target::DlssNrSkinStructure,
        choices: &[
            c("follow", -1.0),
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_place",
        page: Page::Picture,
        label: "Layer 2 placement",
        about: "Where pass 2 sits (shown when passes ≥ 2x): after_sr before the HUD is composed, before_fg with the HUD in the picture. If an earlier layer already includes the HUD, this layer does too.",
        target: Target::DlssNrPassPlace(1),
        choices: &[c("after_sr", 0.0), c("before_fg", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_style",
        page: Page::Picture,
        label: "Layer 2 style",
        about: "Pass 2 appearance (shown when DLSS 5 passes ≥ 2x).",
        target: Target::DlssNrPassStyle(1),
        choices: &[c("standard", 0.0), c("natural", 1.0), c("cinematic", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_intensity",
        page: Page::Picture,
        label: "Layer 2 intensity",
        about: "Pass 2 strength (shown when passes ≥ 2x).",
        target: Target::DlssNrPassIntensity(1),
        choices: &[
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
            c("1.5", 1.5),
            c("2.0", 2.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_local_tone",
        page: Page::Picture,
        label: "Layer 2 local tone",
        about: "Pass 2 local tone (shown when passes ≥ 2x).",
        target: Target::DlssNrPassLocalTone(1),
        choices: &[
            c("0.0", 0.0),
            c("0.3", 0.3),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_local_structure",
        page: Page::Picture,
        label: "Layer 2 local structure",
        about: "Pass 2 structure detail (shown when passes ≥ 2x).",
        target: Target::DlssNrPassLocalStructure(1),
        choices: &[
            c("0.0", 0.0),
            c("0.4", 0.4),
            c("0.6", 0.6),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_auto_mask",
        page: Page::Picture,
        label: "Layer 2 character mask",
        about: "Pass 2 auto-mask (shown when passes ≥ 2x).",
        target: Target::DlssNrPassAutoMask(1),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l2_skin_structure",
        page: Page::Picture,
        label: "Layer 2 skin structure",
        about: "Pass 2 skin detail (shown when passes ≥ 2x).",
        target: Target::DlssNrPassSkinStructure(1),
        choices: &[
            c("follow", -1.0),
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_place",
        page: Page::Picture,
        label: "Layer 3 placement",
        about: "Where pass 3 sits (shown when passes = 3x): after_sr before the HUD is composed, before_fg with the HUD in the picture. If an earlier layer already includes the HUD, this layer does too.",
        target: Target::DlssNrPassPlace(2),
        choices: &[c("after_sr", 0.0), c("before_fg", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_style",
        page: Page::Picture,
        label: "Layer 3 style",
        about: "Pass 3 appearance (shown when DLSS 5 passes = 3x).",
        target: Target::DlssNrPassStyle(2),
        choices: &[c("standard", 0.0), c("natural", 1.0), c("cinematic", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_intensity",
        page: Page::Picture,
        label: "Layer 3 intensity",
        about: "Pass 3 strength (shown when passes = 3x).",
        target: Target::DlssNrPassIntensity(2),
        choices: &[
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
            c("1.5", 1.5),
            c("2.0", 2.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_local_tone",
        page: Page::Picture,
        label: "Layer 3 local tone",
        about: "Pass 3 local tone (shown when passes = 3x).",
        target: Target::DlssNrPassLocalTone(2),
        choices: &[
            c("0.0", 0.0),
            c("0.3", 0.3),
            c("0.5", 0.5),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_local_structure",
        page: Page::Picture,
        label: "Layer 3 local structure",
        about: "Pass 3 structure detail (shown when passes = 3x).",
        target: Target::DlssNrPassLocalStructure(2),
        choices: &[
            c("0.0", 0.0),
            c("0.4", 0.4),
            c("0.6", 0.6),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_auto_mask",
        page: Page::Picture,
        label: "Layer 3 character mask",
        about: "Pass 3 auto-mask (shown when passes = 3x).",
        target: Target::DlssNrPassAutoMask(2),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_l3_skin_structure",
        page: Page::Picture,
        label: "Layer 3 skin structure",
        about: "Pass 3 skin detail (shown when passes = 3x).",
        target: Target::DlssNrPassSkinStructure(2),
        choices: &[
            c("follow", -1.0),
            c("0.0", 0.0),
            c("0.5", 0.5),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_mask_blend",
        page: Page::Picture,
        label: "DLSS 5 mask blend",
        about: "How the auto mask blends across passes: min, none, mean, or max.",
        target: Target::DlssNrMaskBlend,
        choices: &[c("min", 2.0), c("none", 0.0), c("mean", 1.0), c("max", 3.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_layer",
        page: Page::Picture,
        label: "DLSS 5 edit layer",
        about: "Legacy: which layer the old shared knobs edited. Prefer per-layer rows when passes > 1x.",
        target: Target::DlssNrLayer,
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_blend",
        page: Page::Picture,
        label: "DLSS 5 resolve blend",
        about: "Compose NR output: direct, mix, or ratio.",
        target: Target::DlssNrBlend,
        choices: &[c("direct", 0.0), c("mix", 1.0), c("ratio", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_mix",
        page: Page::Picture,
        label: "DLSS 5 mix amount",
        about: "How much of the NR picture mix/ratio keep (default 0.6).",
        target: Target::DlssNrMix,
        choices: &[
            c("0.0", 0.0),
            c("0.4", 0.4),
            c("0.6", 0.6),
            c("0.8", 0.8),
            c("1.0", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_depth",
        page: Page::Picture,
        label: "DLSS 5 depth guide",
        about: "Depth buffer mode for NR guides.",
        target: Target::DlssNrDepth,
        choices: &[
            c("engine", 0.0),
            c("inverted", 1.0),
            c("normal", 2.0),
            c("off", 3.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_mvec",
        page: Page::Picture,
        label: "DLSS 5 motion vectors",
        about: "Motion-vector mode for NR guides.",
        target: Target::DlssNrMvec,
        choices: &[
            c("engine", 0.0),
            c("invert", 1.0),
            c("invert_x", 2.0),
            c("invert_y", 3.0),
            c("zero", 4.0),
            c("off", 5.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "dlss_nr_split",
        page: Page::Picture,
        label: "DLSS 5 split compare",
        about: "Side-by-side A/B (Ctrl+F11 toggles 50%).",
        target: Target::DlssNrSplit,
        choices: &[c("off", 0.0), c("25%", 0.25), c("50%", 0.5), c("75%", 0.75)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "first_person",
        page: Page::Picture,
        label: "First-person view",
        about: "The view from the character's eyes, on foot and driving (the title has it, no control of its reaches it). F7 switches it too. Game build 1.0.2.1 only.",
        target: Target::FirstPerson,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FIRST_PERSON"),
    },
    fov(
        "fov_third_on_foot",
        "FOV: third person, on foot",
        "Width of the view behind the character on foot, in horizontal degrees at 16:9. Default is the title's own. Game build 1.0.2.1 only. The number is exact for the title's normal view; where its camera is wider or tighter, so is yours.",
        FovView::ThirdOnFoot,
    ),
    fov(
        "fov_third_vehicle",
        "FOV: third person, vehicle",
        "Width of the view behind a vehicle you are in, in horizontal degrees at 16:9. Default is the title's own. Game build 1.0.2.1 only. The number is exact for the title's normal view; where its camera is wider or tighter, so is yours.",
        FovView::ThirdVehicle,
    ),
    fov(
        "fov_first_on_foot",
        "FOV: first person, on foot",
        "Width of the first-person view on foot, in horizontal degrees at 16:9. Default is the title's own. Game build 1.0.2.1 only. The number is exact for the title's normal view; where its camera is wider or tighter, so is yours.",
        FovView::FirstOnFoot,
    ),
    fov(
        "fov_first_vehicle",
        "FOV: first person, vehicle",
        "Width of the first-person view in a vehicle, in horizontal degrees at 16:9. Default is the title's own. Game build 1.0.2.1 only. The number is exact for the title's normal view; where its camera is wider or tighter, so is yours.",
        FovView::FirstVehicle,
    ),
    Setting {
        key: "vignette",
        page: Page::Picture,
        label: "Vignette",
        about: "The darkened corners and edges of the picture, also when aiming or moving fast. Off removes them. Game build 1.0.2.1 only.",
        target: Target::Vignette,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "film_grain",
        page: Page::Picture,
        label: "Film grain",
        about: "Experimental: the noise the title lays over the picture. Off removes it. Not yet confirmed in game. Game build 1.0.2.1 only.",
        target: Target::FilmGrain,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "lens_flares",
        page: Page::Picture,
        label: "Lens flares",
        about: "Experimental: the flares bright lights and the sun leave on the lens. Off removes them. Not yet confirmed in game. Game build 1.0.2.1 only.",
        target: Target::LensFlares,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "weather_fix",
        page: Page::Picture,
        label: "Weather progression fix",
        about: "Experimental: repairs weather transitions and seasonal progression, while respecting missions and scripted holds. Enabled by default on game build 1.0.2.1. Takes effect on next start.",
        target: Target::StartupEnv {
            env: "LARP_WEATHER_FIX",
            default_on: true,
        },
        choices: SWITCH,
        when: When::Start("weather hooks are installed before the title starts"),
        env: Some("LARP_WEATHER_FIX"),
    },
    Setting {
        key: "skip_intro",
        page: Page::Picture,
        label: "Skip intro movie",
        about: "Skip the opening movie on startup. Later videos and menu backgrounds still play. Off by default; takes effect on next start.",
        target: Target::SkipIntro,
        choices: SWITCH,
        when: When::Start("intro movies are selected before the title starts"),
        env: Some("LARP_SKIP_INTRO"),
    },
    Setting {
        key: "scaling_mode",
        page: Page::Picture,
        label: "Render scale (title's)",
        about: "The title's own render size as a part of the output size; while DLSS or FSR upscales its size is used instead.",
        // advancedGraphics.scalingMode: frame_render_ratio_by_mode_q.
        target: field(0x594, Kind::I32),
        choices: &[
            c("1/1", 0.0),
            c("1/2", 1.0),
            c("2/3", 2.0),
            c("3/4", 3.0),
            c("4/5", 4.0),
            c("5/6", 5.0),
            c("7/8", 6.0),
            c("9/10", 7.0),
            c("11/12", 8.0),
            c("14/15", 9.0),
            c("29/30", 10.0),
        ],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "taa",
        page: Page::Picture,
        label: "Temporal anti-aliasing",
        about: "The title's temporal anti-aliasing: 0 turns it off, above 0 on. Under DLSS, FSR and DittoSR the title already runs its FidelityFX path instead of its own TAA2 pass, so leave it at default (the title's own value).",
        // graphics.taa: frame_settings_apply_sharpen_taa_fsr (> 0, == 1).
        target: field(0x4CC, Kind::I32),
        choices: &[c("0", 0.0), c("1", 1.0), c("2", 2.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur",
        page: Page::Picture,
        label: "Motion blur",
        about: "The title's motion blur.",
        // advancedGraphics.motionBlur: frame_settings_apply_motion_blur.
        target: field(0x56C, Kind::Bool),
        choices: SWITCH,
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur_limit",
        page: Page::Picture,
        label: "Motion blur limit",
        about: "Longest blur, the limit of the motion blur's length (the title's default is 16).",
        // advancedGraphics.motionBlurLimit: read every frame by
        // frame_settings_apply_motion_blur.
        target: field(0x570, Kind::F32),
        choices: &[
            c("4", 4.0),
            c("8", 8.0),
            c("12", 12.0),
            c("16", 16.0),
            c("24", 24.0),
            c("32", 32.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "motion_blur_scale",
        page: Page::Picture,
        label: "Motion blur scale",
        about: "Strength of the motion blur, a factor on its length (the title's default is 1).",
        target: field(0x574, Kind::F32),
        choices: &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "gamma",
        page: Page::Picture,
        label: "Gamma",
        about: "The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).",
        // graphics.gamma: frame_render_settings_init_q at the renderer's
        // start, and frame_settings_listener_gamma_q, a listener of the
        // settings manager's, at every apply that changes it.
        target: field(0x490, Kind::U32),
        choices: &[
            c("0", 0.0),
            c("1", 1.0),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
            c("5", 5.0),
            c("6", 6.0),
            c("7", 7.0),
            c("8", 8.0),
            c("9", 9.0),
            c("10", 10.0),
            c("11", 11.0),
            c("12", 12.0),
            c("13", 13.0),
            c("14", 14.0),
            c("15", 15.0),
            c("16", 16.0),
            c("17", 17.0),
            c("18", 18.0),
            c("19", 19.0),
            c("20", 20.0),
            c("21", 21.0),
            c("22", 22.0),
            c("23", 23.0),
            c("24", 24.0),
            c("25", 25.0),
            c("26", 26.0),
            c("27", 27.0),
            c("28", 28.0),
            c("29", 29.0),
            c("30", 30.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "sync_interval",
        page: Page::Picture,
        label: "Vertical sync",
        about: "Off presents without waiting for vertical refresh. Values 1 to 4 wait that many refresh intervals. With an unlimited frame-rate cap, enabling vertical sync limits presentation to the refresh rate divided by this value.",
        // video.vSync: frame_settings_target_fps.
        target: field(0x664, Kind::U32),
        choices: &[
            c("off", 0.0),
            c("1", 1.0),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
        ],
        when: When::Reset,
        env: None,
    },
    untested(
        "desired_fps",
        "Desired frame rate",
        "A frame rate the title keeps beside the cap; no reader of it was found.",
        0x49c,
        Kind::U32,
        &[c("30", 30.0), c("40", 40.0), c("60", 60.0)],
        When::Now,
    ),
    untested(
        "directional_shadow_quality",
        "Sun shadow quality",
        "Quality of the sun's shadows.",
        0x4a0,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "global_illumination_quality",
        "Global illumination quality",
        "Quality of the global illumination.",
        0x4a8,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "graphics_quality_preset",
        "Graphics quality preset",
        "The title's graphics preset number; no reader of it was found.",
        0x4ac,
        Kind::F32,
        &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)],
        When::Now,
    ),
    untested(
        "lighting_quality",
        "Lighting quality",
        "Quality of the lighting.",
        0x4b4,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "local_shadow_quality",
        "Local shadow quality",
        "Quality of the shadows of local lights.",
        0x4b8,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "mirror_quality",
        "Mirror quality",
        "Quality of mirror reflections.",
        0x4bc,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "particle_quality",
        "Particle quality",
        "Quality of particles.",
        0x4c0,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "reflection_quality",
        "Reflection quality",
        "Quality of reflections.",
        0x4c4,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "subsurface_scatter_quality",
        "Subsurface scattering",
        "Quality of subsurface scattering (skin and the like).",
        0x4c8,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "tessellation",
        "Tessellation",
        "Tessellation level.",
        0x4d0,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "texture_quality",
        "Texture quality",
        "Texture quality; no reader of it was found.",
        0x4d4,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "volumetrics_quality",
        "Volumetrics quality",
        "Quality of volumetric effects (fog, light shafts).",
        0x4d8,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "water_quality",
        "Water quality",
        "Quality of water.",
        0x4dc,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    Setting {
        key: "async_compute_enabled",
        page: Page::Performance,
        label: "Asynchronous compute",
        about: "Uses a separate compute queue, independently of recording thread count. Requires restarting the game.",
        target: field(0x4f0, Kind::Bool),
        choices: SWITCH,
        when: When::Start("the graphics and compute contexts are created at startup"),
        env: None,
    },
    Setting {
        key: "recording_workers",
        page: Page::Performance,
        label: "CPU recording threads",
        about: "Number of CPU threads that record graphics work. Auto uses the maximum supported by this build (up to 8). Asynchronous compute requires 5. Takes effect after restarting the game.",
        target: Target::RecordingWorkers,
        choices: &[c("5", 5.0), c("6", 6.0), c("7", 7.0), c("8", 8.0)],
        when: When::Start("recording worker pools are created at startup"),
        env: None,
    },
    Setting {
        key: "record_priority",
        page: Page::Performance,
        label: "Recording thread priority",
        about: "Raises recording workers to THREAD_PRIORITY_HIGHEST and never lowers them. Restart required. Measured about 3 ms faster on an 8-core host; may slightly increase job-thread waits or latency in other processes.",
        target: Target::StartupEnv {
            env: "LARP_OPT_RECORD_PRIORITY",
            default_on: true,
        },
        choices: SWITCH,
        when: When::Start("recording thread priority is selected at startup"),
        env: Some("LARP_OPT_RECORD_PRIORITY"),
    },
    Setting {
        key: "keep_graphics_pipelines",
        page: Page::Performance,
        label: "Keep graphics pipelines",
        about: "Keeps warmed graphics pipelines resident so gameplay does not reload them on first use. Disabled by default because it can increase startup time and system commit. Enable only if memory headroom allows; residency is limited when commit headroom is low. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_KEEP_GRAPHICS_PIPELINES",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("graphics pipeline residency is selected at startup"),
        env: Some("LARP_KEEP_GRAPHICS_PIPELINES"),
    },
    Setting {
        key: "copy_memo",
        page: Page::Performance,
        label: "Copy lookup memo",
        about: "Memoizes per-list shadow lookups during bind (picture-safe). Default on; ~1 ms in our A/B under the >1 ms gate. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_COPY_MEMO",
            default_on: true,
        },
        choices: SWITCH,
        when: When::Start("copy lookup memo is selected at startup"),
        env: Some("LARP_OPT_COPY_MEMO"),
    },
    Setting {
        key: "table_snapshot_reuse",
        page: Page::Performance,
        label: "Table snapshot reuse",
        about: "Experimental / NO_WIN in our A/B: reuses descriptor-table snapshots within a stand call. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_TABLE_SNAPSHOT_REUSE",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_TABLE_SNAPSHOT_REUSE"),
    },
    Setting {
        key: "exact_prior_carry",
        page: Page::Performance,
        label: "Exact prior carry",
        about: "Experimental / NO_WIN in our A/B: carries matching transient descriptor state. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_EXACT_PRIOR_CARRY",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_EXACT_PRIOR_CARRY"),
    },
    Setting {
        key: "stable_desc",
        page: Page::Performance,
        label: "Stable descriptor reuse",
        about: "Experimental / NO_WIN in our A/B: reuses stable descriptor translations within a host-list part. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_STABLE_DESC",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_STABLE_DESC"),
    },
    Setting {
        key: "prepare_io",
        page: Page::Performance,
        label: "Prepared I/O reuse",
        about: "Experimental / NO_WIN in our A/B: skips repeated prepared vertex/index-buffer bookkeeping. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_PREPARE_IO",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_PREPARE_IO"),
    },
    Setting {
        key: "feed_spin",
        page: Page::Performance,
        label: "Feed lock spin",
        about: "Experimental / NO_WIN in our A/B: briefly spins on the graphics feed lock before blocking. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_FEED_SPIN",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_FEED_SPIN"),
    },
    Setting {
        key: "cbv_reuse",
        page: Page::Performance,
        label: "CBV slot reuse",
        about: "Experimental / NO_WIN in our A/B: reuses dynamic slots for matching table constant views. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_CBV_REUSE",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_CBV_REUSE"),
    },
    Setting {
        key: "steady_uav",
        page: Page::Performance,
        label: "Steady UAV writes",
        about: "Experimental / NO_WIN in our A/B: avoids repeated UAV declaration work within a list refresh. Restart required.",
        target: Target::StartupEnv {
            env: "LARP_OPT_STEADY_UAV",
            default_on: false,
        },
        choices: SWITCH,
        when: When::Start("the experimental optimization is selected at startup"),
        env: Some("LARP_OPT_STEADY_UAV"),
    },
    untested(
        "alpha_transmission",
        "Light through thin surfaces",
        "Quality of light through thin surfaces (leaves, cloth).",
        0x4f4,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "bvh_quality",
        "Ray-tracing structure quality",
        "Quality of the ray-tracing structures.",
        0x4f8,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "damage_models_enabled",
        "Damage models",
        "Damage models of vehicles and objects.",
        0x4fc,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "decal_quality",
        "Decal quality",
        "Quality of decals.",
        0x500,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "decoration_texture_shift",
        "Decoration texture shift",
        "Resolution of decoration textures, as a power-of-two shift down.",
        0x504,
        Kind::I32,
        &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)],
        When::Reset,
    ),
    untested(
        "deepsurface_quality",
        "Deep surface quality",
        "Quality of deep surfaces (snow, mud, sand that deforms).",
        0x508,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "directional_screen_space_shadow_quality",
        "Sun screen-space shadows",
        "Quality of the sun's screen-space shadows.",
        0x50c,
        Kind::F32,
        &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)],
        When::Now,
    ),
    untested(
        "fur_display_quality",
        "Fur display quality",
        "Quality of fur.",
        0x514,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "grass_lod",
        "Grass detail distance",
        "Distance scale of grass detail.",
        0x518,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "hair_gpu_memory_budget",
        "Hair memory budget",
        "Memory budget of hair on the card.",
        0x51c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "hair_simulation_quality",
        "Hair simulation quality",
        "Quality of the hair simulation.",
        0x520,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "object_detail_distance",
        "Object detail distance",
        "Distance scale of object detail.",
        0x524,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_all",
        "Texture distance, all",
        "Texture detail distance scale, all textures.",
        0x528,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_high_mat",
        "Texture distance, high mat.",
        "Texture detail distance scale, high-detail materials.",
        0x52c,
        Kind::F32,
        &[
            c("0.0625", 0.0625),
            c("0.125", 0.125),
            c("0.1875", 0.1875),
            c("0.25", 0.25),
            c("0.375", 0.375),
            c("0.5", 0.5),
            c("1", 1.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_medium_mat",
        "Texture distance, medium mat.",
        "Texture detail distance scale, medium-detail materials.",
        0x530,
        Kind::F32,
        &[
            c("0.125", 0.125),
            c("0.25", 0.25),
            c("0.375", 0.375),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("2", 2.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_low_mat",
        "Texture distance, low mat.",
        "Texture detail distance scale, low-detail materials.",
        0x534,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_buildings",
        "Texture distance, buildings",
        "Texture detail distance scale, buildings.",
        0x538,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_objects",
        "Texture distance, objects",
        "Texture detail distance scale, objects.",
        0x53c,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_hd_models",
        "Texture distance, HD models",
        "Texture detail distance scale, high-detail models.",
        0x540,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_lone_hd",
        "Texture distance, lone HD",
        "Texture detail distance scale, high-detail models without a parent.",
        0x544,
        Kind::F32,
        &[
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_distant",
        "Texture distance, distant",
        "Texture detail distance scale, distant models.",
        0x548,
        Kind::F32,
        &[
            c("0.5", 0.5),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
            c("8", 8.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_far_1",
        "Texture distance, far 1",
        "Texture detail distance scale, far models, level 1.",
        0x54c,
        Kind::F32,
        &[
            c("1", 1.0),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
            c("6", 6.0),
            c("8", 8.0),
            c("16", 16.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_far_2",
        "Texture distance, far 2",
        "Texture detail distance scale, far models, level 2.",
        0x550,
        Kind::F32,
        &[
            c("2", 2.0),
            c("4", 4.0),
            c("6", 6.0),
            c("8", 8.0),
            c("12", 12.0),
            c("16", 16.0),
            c("32", 32.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_far_3",
        "Texture distance, far 3",
        "Texture detail distance scale, far models, level 3.",
        0x554,
        Kind::F32,
        &[
            c("4", 4.0),
            c("8", 8.0),
            c("12", 12.0),
            c("16", 16.0),
            c("24", 24.0),
            c("32", 32.0),
            c("64", 64.0),
        ],
        When::Now,
    ),
    untested(
        "texture_distance_far_4",
        "Texture distance, far 4",
        "Texture detail distance scale, far models, level 4.",
        0x558,
        Kind::F32,
        &[
            c("8", 8.0),
            c("16", 16.0),
            c("24", 24.0),
            c("32", 32.0),
            c("48", 48.0),
            c("64", 64.0),
            c("128", 128.0),
        ],
        When::Now,
    ),
    untested(
        "small_cull_threshold",
        "Small object cull size",
        "Size under which small objects are not drawn.",
        0x55c,
        Kind::F32,
        &[
            c("0", 0.0),
            c("0.5", 0.5),
            c("1", 1.0),
            c("2", 2.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "texture_upgrades_a_frame",
        "Texture upgrades a frame",
        "Texture detail upgrades the streamer makes a frame at most.",
        0x560,
        Kind::I32,
        &[
            c("1", 1.0),
            c("2", 2.0),
            c("5", 5.0),
            c("10", 10.0),
            c("20", 20.0),
            c("40", 40.0),
        ],
        When::Now,
    ),
    untested(
        "texture_streaming_quality",
        "Texture streaming quality",
        "Quality of texture streaming.",
        0x564,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "lens_flares_screen_res_div_exponent",
        "Lens flare resolution shift",
        "Resolution of lens flares, as a power-of-two division of the screen.",
        0x568,
        Kind::I32,
        &[
            c("0", 0.0),
            c("1", 1.0),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
        ],
        When::Now,
    ),
    untested(
        "people_texture_limit",
        "People texture limit",
        "Highest texture quality of people.",
        0x57c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "people_props_texture_limit",
        "People props texture limit",
        "Highest texture quality of people's props.",
        0x580,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "pom_quality",
        "Parallax occlusion quality",
        "Quality of parallax occlusion mapping.",
        0x584,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "rt_directional_shadows",
        "Ray-traced sun shadows",
        "Ray-traced shadows of the sun.",
        0x588,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "rt_local_shadows",
        "Ray-traced local shadows",
        "Ray-traced shadows of local lights.",
        0x58c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "rt_lod_light_shadows",
        "Ray-traced distant lights",
        "Ray-traced shadows of distant lights.",
        0x590,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "rt_dynamic_shadows",
        "Ray-traced moving shadows",
        "Ray-traced shadows of moving objects.",
        0x591,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "shadow_alpha_shadow_quality",
        "See-through shadow quality",
        "Quality of shadows of see-through surfaces.",
        0x59c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "shadow_alpha_tinted_shadows",
        "Tinted see-through shadows",
        "Tinted shadows of see-through surfaces.",
        0x5a0,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "shadow_grass_shadows",
        "Grass shadows",
        "Quality of grass shadows.",
        0x5a4,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "shadow_long_shadows",
        "Long shadows",
        "Long shadows.",
        0x5a8,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "shadow_particle_shadows",
        "Particle shadows",
        "Shadows of particles.",
        0x5a9,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "shadow_soft_shadows",
        "Soft shadows",
        "Soft shadows.",
        0x5ac,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "sharpen_intensity",
        "Sharpening strength (adv.)",
        "A second sharpening strength, of the advanced part; no reader of it was found.",
        0x5b4,
        Kind::F32,
        &[
            c("0", 0.0),
            c("0.25", 0.25),
            c("0.5", 0.5),
            c("0.75", 0.75),
            c("1", 1.0),
            c("1.25", 1.25),
            c("1.5", 1.5),
            c("2", 2.0),
        ],
        When::Now,
    ),
    untested(
        "ssro_sample_count",
        "Screen-space samples",
        "Samples of the screen-space reflection and occlusion.",
        0x5b8,
        Kind::I32,
        &[c("1", 1.0), c("2", 2.0), c("4", 4.0), c("8", 8.0)],
        When::Now,
    ),
    untested(
        "transfer_queues_enabled",
        "Transfer queues",
        "Lets the title use its transfer queues.",
        0x5c4,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "tree_quality",
        "Tree quality",
        "Quality of trees.",
        0x5c8,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "tree_tessellation_enabled",
        "Tree tessellation",
        "Tessellation of trees.",
        0x5cc,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "imposter_quality",
        "Imposter quality",
        "Quality of imposters (flat stand-ins for distant objects).",
        0x5d0,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "vehicle_lod_bias",
        "Vehicle detail bias",
        "Detail bias of vehicles.",
        0x5d4,
        Kind::F32,
        &[
            c("-1", -1.0),
            c("-0.5", -0.5),
            c("0", 0.0),
            c("0.5", 0.5),
            c("1", 1.0),
        ],
        When::Now,
    ),
    untested(
        "vehicle_texture_limit",
        "Vehicle texture limit",
        "Highest texture quality of vehicles.",
        0x5d8,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "vehicle_hd_count",
        "High-detail vehicles",
        "Vehicles in high detail at once.",
        0x5dc,
        Kind::I32,
        &[
            c("0", 0.0),
            c("1", 1.0),
            c("2", 2.0),
            c("3", 3.0),
            c("4", 4.0),
            c("6", 6.0),
            c("8", 8.0),
        ],
        When::Now,
    ),
    untested(
        "volumetrics_lighting_quality",
        "Volumetric lighting quality",
        "Quality of the lighting of volumetric effects.",
        0x5e0,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "volumetrics_raymarch_resolution_unclamped",
        "Volumetric full resolution",
        "Ray marching of volumetric effects at an unclamped resolution.",
        0x5e8,
        Kind::Bool,
        SWITCH,
        When::Reset,
    ),
    untested(
        "water_lighting_quality",
        "Water lighting quality",
        "Quality of the lighting of water.",
        0x5ec,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "water_reflection_res_x",
        "Water reflection width",
        "Width of the water reflection.",
        0x5f0,
        Kind::I32,
        &[
            c("256", 256.0),
            c("512", 512.0),
            c("1024", 1024.0),
            c("2048", 2048.0),
        ],
        When::Now,
    ),
    untested(
        "water_reflection_res_y",
        "Water reflection height",
        "Height of the water reflection.",
        0x5f4,
        Kind::I32,
        &[
            c("128", 128.0),
            c("256", 256.0),
            c("512", 512.0),
            c("1024", 1024.0),
        ],
        When::Now,
    ),
    untested(
        "water_reflection_ssr",
        "Water screen-space reflection",
        "Screen-space reflections on water.",
        0x5f8,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "water_simulation_quality",
        "Water simulation quality",
        "Quality of the water simulation.",
        0x604,
        Kind::I32,
        QUALITY,
        When::Reset,
    ),
    untested(
        "water_surface_wave_sim_quality",
        "Water wave simulation",
        "Quality of the water surface wave simulation.",
        0x608,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "water_tessellation_quality",
        "Water tessellation",
        "Tessellation of water.",
        0x60c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "weapon_texture_limit",
        "Weapon texture limit",
        "Highest texture quality of weapons.",
        0x610,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "world_height_shadow_quality",
        "Height-map shadow quality",
        "Quality of the world height-map shadows.",
        0x614,
        Kind::F32,
        &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)],
        When::Now,
    ),
    untested(
        "map_msaa",
        "Map multisampling",
        "Multisampling of the map.",
        0x618,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "vrs_enabled",
        "Variable-rate shading",
        "Variable-rate shading.",
        0x619,
        Kind::Bool,
        SWITCH,
        When::Now,
    ),
    untested(
        "timecycle_quality",
        "Time-of-day quality",
        "Quality of the time-of-day effects.",
        0x61c,
        Kind::I32,
        QUALITY,
        When::Now,
    ),
    untested(
        "texture_level_bias",
        "Texture level bias",
        "Texture level bias added by hand (below 0 sharper, above 0 blurrier).",
        0x620,
        Kind::F32,
        &[
            c("-2", -2.0),
            c("-1", -1.0),
            c("-0.5", -0.5),
            c("0", 0.0),
            c("0.5", 0.5),
            c("1", 1.0),
        ],
        When::Now,
    ),
];

#[cfg(test)]
mod renamed_tests {
    use super::{RENAMED_KEYS, SETTINGS, renamed_key};

    #[test]
    fn a_renamed_key_leads_to_an_option_and_its_old_key_is_no_option() {
        for &(old, new) in RENAMED_KEYS {
            assert!(SETTINGS.iter().any(|s| s.key == new), "{new} is no option");
            assert!(
                SETTINGS.iter().all(|s| s.key != old),
                "{old} is still an option"
            );
            assert_eq!(renamed_key(old), Some(new));
        }
        assert_eq!(renamed_key("texture_distance_all"), None);
    }

    #[test]
    fn a_texture_distance_key_spells_its_label() {
        // "Texture distance, high mat." is texture_distance_high_mat.
        for s in SETTINGS
            .iter()
            .filter(|s| s.label.starts_with("Texture distance, "))
        {
            let tail: String = s.label["Texture distance, ".len()..]
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '_'
                    }
                })
                .collect();
            let tail = tail.trim_matches('_');
            assert_eq!(s.key, format!("texture_distance_{tail}"), "{}", s.label);
        }
    }
}

#[cfg(test)]
mod locale_tests {
    use super::SETTINGS;

    #[test]
    fn every_option_has_label_and_about_messages_in_the_catalogues() {
        for s in SETTINGS {
            for suffix in ["label", "about"] {
                let key = format!("setting.{}.{suffix}", s.key);
                assert!(
                    larp_core::i18n::lookup(&key).is_some(),
                    "{key} is missing from the English catalogue"
                );
            }
        }
    }
}

#[cfg(test)]
mod pipeline_residency_setting_tests {
    use super::{Page, SETTINGS, Target};

    #[test]
    fn graphics_pipeline_residency_is_off_by_default_on_the_performance_page() {
        let setting = SETTINGS
            .iter()
            .find(|setting| setting.key == "keep_graphics_pipelines")
            .expect("F10 graphics pipeline residency setting");
        assert_eq!(setting.page, Page::Performance);
        assert!(matches!(
            setting.target,
            Target::StartupEnv {
                env: "LARP_KEEP_GRAPHICS_PIPELINES",
                default_on: false,
            }
        ));
    }
}
