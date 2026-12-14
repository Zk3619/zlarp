//! The layer's settings for the title (`larp_game::settings`): the
//! settings file beside the saves, the values it gives put into the
//! title's settings blocks at the title's own points, and the menu over
//! the game that changes them (F10, [`input`]).
//!
//! How a value reaches the title: at the entry of every
//! `frame_settings_mgr_apply` ([`applying`]), the block the title is about
//! to make current gets every value of ours, so the boot apply has them
//! before anything reads them. What this run puts in is fixed at the start
//! for an option that takes effect at the next start. An option that takes
//! effect while the title runs is changed the way the title's menu pages
//! change a setting: at the entry of the condition of the settings
//! manager's update ([`asking`]), which the title asks every frame, a copy
//! of the current block with the new value goes to the manager's set. The set keeps it as
//! pending, which the update then commits through the apply, or, for a
//! field of the title's restart list, as restart-pending with a frame
//! reset asked for, which the render thread commits at its next frame
//! boundary before it makes the renderer's resources again
//! (`larp_game::settings::When::Reset`). Output resolution has a separate
//! queue: the render thread requests its reset and commits the dimensions
//! through [`output_resetting`] while the title's jobs are stopped.

mod extra;
mod file;
mod look;
mod menu;
mod preset;
pub mod recommend;
mod share;
mod transaction;
static FRESH: AtomicBool = AtomicBool::new(false);

/// F10 keys added after existing installs first wrote their settings file.
/// [`load`] only writes a completely missing file, so these are filled in on
/// every start without touching a value the user already saved.
const ADDED_DEFAULT_KEYS: &[&str] = &[
    "game_subtitles",
    "game_subtitle_language",
    "game_subtitle_bilingual",
    "game_subtitle_background",
    "game_subtitle_backdrop",
    "game_subtitle_speaker_passerby",
    "game_subtitle_speaker_police",
    "game_subtitle_speaker_swat",
    "game_subtitle_speaker_air",
    "game_subtitle_speaker_radio",
    "game_subtitle_speaker_music",
    "game_subtitle_top_zone",
    "game_subtitle_top_filter",
    "game_subtitle_top_margin",
    "game_subtitle_bottom_margin",
    "game_subtitle_top_height",
    "game_subtitle_bottom_height",
    "game_subtitle_lyrics_side",
    "game_subtitle_lyrics_style",
    "game_subtitle_lyrics_align",
    "game_subtitle_lyrics_fixed",
    "game_subtitle_karaoke",
];

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use larp_game::hooks::SettingsManager;
use larp_game::settings::{
    BLOCK_SIZE, Kind, SETTINGS, Setting, SubtitleLayoutField, Target, When, size, size_of,
};

pub use menu::{
    BACK, CONFIRM, DOWN, FIRST_PERSON, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, TOGGLE,
    UP, from_pad, input_with_state, is_open,
};
#[cfg(test)]
pub(crate) use menu::{SWALLOW_MAX, Swallow};

/// An option's value: one of its choices, or `None`, the title's own (the
/// layer's, for one of the layer's options).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selection {
    Preset(usize),
    Resolution(u32, u32),
    Nits(u64),
}
impl Selection {
    fn value(self, setting: &Setting) -> f64 {
        match self {
            Self::Preset(i) => setting.choices[i].value,
            Self::Resolution(w, h) => size(w, h),
            Self::Nits(bits) => f64::from_bits(bits),
        }
    }
    fn text(self, setting: &Setting) -> String {
        match self {
            Self::Preset(i) => setting.choices[i].text.to_owned(),
            Self::Resolution(w, h) => format!("{w}x{h}"),
            Self::Nits(bits) => f64::from_bits(bits).to_string(),
        }
    }
}
type Pick = Option<Selection>;

struct Opt {
    def: &'static Setting,
    /// The file's value.
    wanted: Pick,
    /// What this run puts into the title: the file's value at the start for
    /// an option that takes effect at the next start, the last one given to
    /// the title for one that takes effect at once.
    running: Pick,
    /// A pending choice, consumed by the manager update or, for output
    /// resolution, by the stopped render-frame reset.
    queued: Option<Pick>,
    /// The title's own value as its blocks carry it where ours is not in
    /// them (read at its first apply for every option).
    title: Option<f64>,
    /// The environment's value, when a variable fixes the option: its text
    /// and the number.
    env: Option<(String, f64)>,
}

impl Opt {
    /// The number this run writes, if any.
    fn written(&self) -> Option<f64> {
        self.env
            .as_ref()
            .map(|e| e.1)
            .or_else(|| self.running.map(|i| i.value(self.def)))
    }

    /// When a change takes effect in this run. One of the layer's own
    /// options does not go through the title's settings manager.
    fn when(&self, live: bool) -> When {
        self.when_value(live, self.wanted)
    }

    fn when_value(&self, live: bool, candidate: Pick) -> When {
        if self.def.target == Target::FrameGenerator {
            let is_xefg = |pick: Pick| {
                pick.is_some_and(|choice| {
                    matches!(choice, Selection::Preset(i) if self.def.choices[i].text == "xefg")
                })
            };
            if is_xefg(candidate) != is_xefg(self.running) {
                return When::Start("switching to or from XeFG changes the swap chain");
            }
        }
        match self.def.when {
            _ if matches!(self.def.target, Target::OutputSize { .. }) => {
                let desired = self
                    .wanted
                    .map(|i| i.value(self.def))
                    .or(self.title)
                    .map(size_of);
                if LIVE_OUTPUT.load(Ordering::Acquire)
                    && live
                    && desired.is_some_and(live_output_size)
                {
                    When::Reset
                } else {
                    When::Start("the live resolution hooks or requested dimensions are unavailable")
                }
            }
            _ if matches!(self.def.target, Target::HudPlacement | Target::HudScale)
                && larp_gpu::hud_layout::virtual_hud() =>
            {
                if larp_gpu::hud_layout::live() {
                    When::Reset
                } else {
                    When::Start("the experimental HUD frame reset is unavailable")
                }
            }
            When::Now | When::Reset if !live && self.def.target.in_block() => {
                When::Start("no hook of the condition of the settings manager's update")
            }
            When::Reset
                if matches!(
                    self.def.target,
                    Target::Upscaler | Target::UpscalerScale | Target::DlssRr
                ) && !larp_gpu::dlss::live() =>
            {
                When::Start("neither DLSS nor FSR is there, or no hook of the title's frame reset")
            }
            w => w,
        }
    }

    fn text(&self, pick: Pick) -> String {
        match pick {
            Some(i) => i.text(self.def),
            None if let Some(ours) = self.def.target.layer_default() => format!("default ({ours})"),
            None => match self.title {
                Some(v) => format!("title ({})", self.number(v)),
                None => "title".to_owned(),
            },
        }
    }

    /// Display text for the F10 overlay menu (localised, unlike [`Self::text`]).
    fn display_text(&self, pick: Pick) -> String {
        match pick {
            Some(i) => display_choice(self.def.target, &i.text(self.def)),
            None if matches!(self.def.key, "frame_rate" | "sync_interval") => {
                let value = if self.def.key == "frame_rate" {
                    "menu.choice.unlimited"
                } else {
                    "menu.choice.off"
                };
                format!(
                    "{} ({})",
                    larp_core::i18n::text("menu.value.default"),
                    larp_core::i18n::text(value)
                )
            }
            None if let Some(ours) = self.def.target.layer_default() => {
                let default_word = larp_core::i18n::text("menu.value.default");
                let ours_label = match self.def.target {
                    Target::Upscaler | Target::FrameGenerator => {
                        larp_core::i18n::text("menu.default.dlss_or_fsr").to_owned()
                    }
                    _ => display_choice(self.def.target, ours),
                };
                format!("{default_word} ({ours_label})")
            }
            None => {
                let title_word = larp_core::i18n::text("menu.value.title");
                match self.title {
                    Some(v) => format!(
                        "{title_word} ({})",
                        display_choice(self.def.target, &self.number(v))
                    ),
                    None => title_word.to_owned(),
                }
            }
        }
    }

    /// A number as its choice's text if one has it.
    fn number(&self, v: f64) -> String {
        if let Some(c) = self.def.choices.iter().find(|c| (c.value - v).abs() < 1e-4) {
            return c.text.to_owned();
        }
        if let Target::OutputSize { .. } = self.def.target {
            let (w, h) = size_of(v);
            return format!("{w}x{h}");
        }
        let t = format!("{v:.3}");
        t.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

struct State {
    path: PathBuf,
    file: file::File,
    opts: Vec<Opt>,
    menu: menu::Menu,
    /// The title's settings manager as the hooks found it, and whether its
    /// update is hooked (changes at once).
    manager: Option<&'static SettingsManager>,
    live: bool,
    /// The title's first apply was seen.
    applied: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// Startup variables populated from settings.ini, rather than supplied by
/// the process environment. They must not make their own F10 rows read-only.
static STARTUP_FILE_ENVS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

#[cfg(test)]
fn test_state_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
/// A change waits for the manager's update: the one thing the update's
/// hook reads while none does.
static QUEUED: AtomicBool = AtomicBool::new(false);
// Resolution changes bypass the update-thread manager set: its reset byte
// must be raised only by the render thread at the beginning of a frame.
static OUTPUT_QUEUED: AtomicBool = AtomicBool::new(false);
static LIVE_OUTPUT: AtomicBool = AtomicBool::new(false);
static OUTPUT_MANAGER: AtomicUsize = AtomicUsize::new(0);

pub fn live_output_size(size: (u32, u32)) -> bool {
    (320..=16384).contains(&size.0) && (200..=16384).contains(&size.1)
}

/// Enable only after the frame-begin, reset and back-buffer hooks exist.
pub fn enable_live_output() {
    LIVE_OUTPUT.store(true, Ordering::Release);
}

/// Remember the manager after its original apply has made the block current.
pub fn output_manager_applied(manager: usize) {
    OUTPUT_MANAGER.store(manager, Ordering::Release);
}

pub fn output_pending() -> bool {
    OUTPUT_QUEUED.load(Ordering::Acquire) && OUTPUT_MANAGER.load(Ordering::Acquire) != 0
}

/// Commit only at the stopped frame boundary, before the title recomputes
/// render dimensions and recreates its pools and back buffers.
///
/// # Safety
/// The title's update/render jobs have finished and no other thread accesses
/// the manager's current settings block until the reset callbacks complete.
/// `video` is the active title video block (at least 0x20C writable bytes).
pub unsafe fn output_resetting(video: *mut u8) -> Option<(u32, u32)> {
    let mut guard = state();
    let s = guard.as_mut()?;
    let layout = s.manager?;
    let manager = OUTPUT_MANAGER.load(Ordering::Acquire);
    if !s.applied || manager == 0 || !LIVE_OUTPUT.load(Ordering::Acquire) {
        return None;
    }
    let opt = s
        .opts
        .iter_mut()
        .find(|o| matches!(o.def.target, Target::OutputSize { .. }))?;
    // SAFETY: manager identity from the apply hook; table offsets for this build.
    let block = (manager + layout.current_at) as *mut u8;
    let changed = unsafe { commit_output(opt, block) };
    OUTPUT_QUEUED.store(false, Ordering::Release);
    let output = changed?;
    // SAFETY: same stopped, writable current block.
    unsafe {
        ui_layout(block, false);
        sync_output_video(block, video);
    }
    Some(output)
}

// Copy only the output/UI fields; preserve all unrelated active video state.
unsafe fn sync_output_video(block: *const u8, video: *mut u8) {
    unsafe {
        video.add(0x1e8).write(block.add(0x638).read());
        for offset in [0x63c, 0x640, 0x654, 0x658] {
            let value = (block.add(offset) as *const u32).read_unaligned();
            (video.add(offset - 0x450) as *mut u32).write_unaligned(value);
        }
    }
}

unsafe fn commit_output(opt: &mut Opt, block: *mut u8) -> Option<(u32, u32)> {
    let pick = opt.queued.take()?;
    let value = opt
        .env
        .as_ref()
        .map(|e| e.1)
        .or_else(|| pick.map(|i| i.value(opt.def)))
        .or(opt.title)?;
    let output = size_of(value);
    if !live_output_size(output) {
        return None;
    }
    opt.running = pick;
    // SAFETY: the caller supplies a writable, stopped settings block.
    unsafe {
        if get(block, opt.def.target) == Some(value) {
            return None;
        }
        put(block, opt.def.target, value);
    }
    Some(output)
}
/// Import a valid externally edited custom output on opening F10.
fn reload_resolution(s: &mut State) {
    let Ok(text) = read_text(&s.path) else { return };
    let file = file::File::parse(&text);
    let Some(o) = s
        .opts
        .iter()
        .position(|o| matches!(o.def.target, Target::OutputSize { .. }))
    else {
        return;
    };
    if s.opts[o].env.is_some() || file.get(s.opts[o].def.key) == s.file.get(s.opts[o].def.key) {
        return;
    }
    let Some(pick) = file
        .get(s.opts[o].def.key)
        .and_then(|v| parse(s.opts[o].def, v))
    else {
        tracing::warn!("resolution: ignoring invalid externally edited dimensions");
        return;
    };
    s.file = file;
    menu::apply_change(s, o, pick);
}

/// The title's settings manager update's condition was hooked: a change
/// made while the title runs takes effect at once, and [`asking`] runs
/// every frame (the LOD scale's hold rides on it).
static LIVE: AtomicBool = AtomicBool::new(false);
/// The world LOD scale the `lod_scale` option asked for, as f32 bits (`0` =
/// nothing asked): the title's LOD start-up stores 1.0 over it and a
/// subsystem init 0.0, and its per-frame consumer divides by it, so
/// [`lod_scale_once`] puts the asked value back.
static LOD_WANT: AtomicU32 = AtomicU32::new(0);
/// Where the title keeps that scale in the image (the table's global; `0`
/// until `apps/larp` `hooks.rs` `lod_scale` installed it).
static LOD_SCALE_AT: AtomicUsize = AtomicUsize::new(0);
/// Corrections said so far, to the log's sixteen lines a run.
static LOD_SAID: AtomicU8 = AtomicU8::new(0);
/// Whether the F10 settings menu overlay is currently open (lock-free read).
static MENU_OPEN: AtomicBool = AtomicBool::new(false);

pub(super) fn menu_open() -> bool {
    MENU_OPEN.load(Ordering::Relaxed)
}

fn effective_block_value(key: &str, explicit: Option<f64>) -> Option<f64> {
    explicit.or_else(|| match key {
        "frame_rate" | "sync_interval" => Some(0.0),
        "async_compute_enabled" => {
            Some(u8::from(larp_game::settings::ASYNC_COMPUTE_DEFAULT) as f64)
        }
        _ => None,
    })
}

pub(super) fn set_menu_open(open: bool) {
    MENU_OPEN.store(open, Ordering::Relaxed);
    if !open {
        larp_trainer::panel_mouse::clear(larp_trainer::panel_mouse::Panel::Settings);
    }
}

/// Route the F10 panel's mouse actions into its input path. Called by the
/// host's window-message handler when a Settings hit layout is published.
pub fn feed_panel_mouse(actions: &[larp_trainer::panel_mouse::Action]) {
    menu::feed_mouse(actions);
}

/// Refresh the F10 panel's hit boxes from the geometry the GPU overlay last
/// painted, before a pointer message is hit-tested.
pub fn refresh_panel_mouse() {
    let guard = state();
    if let Some(s) = guard.as_ref() {
        menu::refresh_mouse(s);
    }
}

#[cfg(test)]
pub(crate) fn set_menu_open_for_test(open: bool) {
    set_menu_open(open);
}

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn output_size_alias(text: &str) -> &str {
    let t = text.trim();
    if t.eq_ignore_ascii_case("4k") || t.eq_ignore_ascii_case("2160p") {
        "3840x2160"
    } else if t.eq_ignore_ascii_case("1440p") {
        "2560x1440"
    } else if t.eq_ignore_ascii_case("1080p") {
        "1920x1080"
    } else if t.eq_ignore_ascii_case("936p") {
        "1664x936"
    } else if t.eq_ignore_ascii_case("720p") {
        "1280x720"
    } else {
        t
    }
}

/// The choice of `s` whose text is `value` (any case) or whose number it
/// is; `Some(None)` for `default`, `None` if it is neither.
fn parse(s: &Setting, value: &str) -> Option<Pick> {
    if value.eq_ignore_ascii_case("default") {
        return Some(None);
    }
    let lookup = if matches!(s.target, Target::OutputSize { .. }) {
        output_size_alias(value)
    } else {
        value
    };
    if let Some(i) = s
        .choices
        .iter()
        .position(|c| c.text.eq_ignore_ascii_case(lookup))
    {
        return Some(Some(Selection::Preset(i)));
    }
    if matches!(s.target, Target::OutputSize { .. }) {
        let normalized = lookup.replace(['X', '×'], "x");
        let (w, h) = normalized.split_once('x')?;
        let (w, h) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
        return live_output_size((w, h)).then_some(Some(Selection::Resolution(w, h)));
    }
    if matches!(s.target, Target::HdrPaperWhite | Target::HdrPeakNits) {
        return hdr_nits(s.target, value).map(|v| Some(Selection::Nits(v.to_bits())));
    }
    let n = value.parse::<f64>().ok()?;
    s.choices
        .iter()
        .position(|c| (c.value - n).abs() < 1e-4)
        .map(|i| Some(Selection::Preset(i)))
}

/// The environment's value for `s`, if a variable fixes it.
// Parse independently of process environment so tests cannot race other threads.
fn parse_upscaler_scale(s: &Setting, text: &str) -> Option<f64> {
    let text = text.trim();
    s.choices
        .iter()
        .find(|c| c.text.eq_ignore_ascii_case(text))
        .map(|c| c.value)
        .or_else(|| {
            text.parse::<f64>()
                .ok()
                .filter(|v| (0.33..=1.0).contains(v))
        })
}

/// Describe the accepted forms in an environment-variable warning. Keep the
/// wording tied to the parser above so invalid values are actionable.
fn env_values(s: &Setting) -> String {
    let choices = || {
        s.choices
            .iter()
            .map(|choice| choice.text)
            .collect::<Vec<_>>()
            .join(", ")
    };
    match s.target {
        Target::HdrOutput
        | Target::Vignette
        | Target::FilmGrain
        | Target::LensFlares
        | Target::StartupEnv { .. }
        | Target::NvapiCvv
        | Target::DlssRr
        | Target::DlssNr
        | Target::DlssNrAutoMask
        | Target::DlssNrPassAutoMask(_) => "on, off, 1, 0, true, false, yes, no".to_owned(),
        Target::UpscalerScale => format!("{}, or a number from 0.33 to 1", choices()),
        Target::SkipIntro
        | Target::WindowTopmost
        | Target::BlockIme
        | Target::FirstPerson
        | Target::SubtitleBilingual
        | Target::SubtitleBackground => {
            format!("{}, or 0 or 1", choices())
        }
        Target::SubtitleBackdrop => "a number from 0 to 1 or a percentage".to_owned(),
        Target::SubtitleLayout(field) => match field {
            SubtitleLayoutField::TopMargin
            | SubtitleLayoutField::BottomMargin
            | SubtitleLayoutField::TopHeight
            | SubtitleLayoutField::BottomHeight => {
                format!("{}, a number from 0 to 1 or a percentage", choices())
            }
            _ => format!("{}, or 0 to {}", choices(), s.choices.len().saturating_sub(1)),
        },
        Target::Field { .. } => {
            if s.key == "frame_rate" {
                "0, uncap, unlimited, or a whole number from 1 to 1000".to_owned()
            } else {
                format!("{}, or a whole number from 0 to 1000", choices())
            }
        }
        Target::Upscaler => format!("{}, or 0 to 3", choices()),
        Target::FrameGenerator => format!("{}, or 0 to 7", choices()),
        Target::Sharpening => "off, or a number from 0 to 1".to_owned(),
        Target::Exposure => "off, or a number from -2 to 2".to_owned(),
        Target::HdrPaperWhite => "a finite number from 80 to 500".to_owned(),
        Target::HdrPeakNits => "a finite number from 200 to 10000".to_owned(),
        Target::Fov(_) | Target::HudPlacement | Target::HudScale | Target::Reflex => choices(),
        Target::FrameGeneration => format!("{}, or 0 to 6, dynamic, or auto", choices()),
        Target::OutputSize { .. } => format!("{}, 4k, 2160p, 1440p, 1080p, 936p, 720p", choices()),
        Target::TextureDetail => format!("{}, or 0 to 2", choices()),
        Target::DlssNrPreset
        | Target::DlssModel(_)
        | Target::DlssNrStyle
        | Target::DlssNrPassStyle(_)
        | Target::DlssNrMaskBlend
        | Target::DlssNrLayer
        | Target::DlssNrPasses
        | Target::DlssNrBlend
        | Target::DlssNrDepth
        | Target::DlssNrMvec
        | Target::DlssNrPlace
        | Target::DlssNrPassPlace(_)
        | Target::RecordingWorkers => choices(),
        Target::DlssNrIntensity
        | Target::DlssNrLocalTone
        | Target::DlssNrLocalStructure
        | Target::DlssNrPassIntensity(_)
        | Target::DlssNrPassLocalTone(_)
        | Target::DlssNrPassLocalStructure(_) => "a number from 0 to 2 or a percentage".to_owned(),
        Target::DlssNrMix => "a number from 0 to 1 or a percentage".to_owned(),
        Target::DlssNrSplit => "off, or a number from 0 to 1 or a percentage".to_owned(),
        Target::DlssNrSkinStructure | Target::DlssNrPassSkinStructure(_) => {
            "follow, auto, or a number from 0 to 1".to_owned()
        }
        Target::Language => format!("auto, system, {}", choices()),
        Target::SubtitleLanguage => choices(),
        Target::DrawScale | Target::CrowdDensity | Target::TrafficDensity => {
            format!("{}, or a percentage / number in range", choices())
        }
    }
}

/// Whether `text` is the old combined `dlss-rr` upscaler choice (its text or
/// its number, 4): DLSS with Ray Reconstruction, now `upscaler = dlss` plus
/// `dlss_rr = on`.
fn is_legacy_dlss_rr(text: &str) -> bool {
    let t = text.trim();
    t == "4"
        || t.eq_ignore_ascii_case("dlss-rr")
        || t.eq_ignore_ascii_case("dlss_rr")
        || t.eq_ignore_ascii_case("dlss rr")
}

fn parse_scale_env(text: &str, min: f64, max: f64) -> Option<f64> {    let t = text.trim();
    let v = if let Some(pct) = t.strip_suffix('%') {
        pct.trim().parse::<f64>().ok()? / 100.0
    } else {
        t.parse::<f64>().ok()?
    };
    (v.is_finite() && (min..=max).contains(&v)).then_some(v)
}

// Match each consumer's existing contract; weather also accepts false/no.
fn hdr_nits(target: Target, text: &str) -> Option<f64> {
    let (min, max) = match target {
        Target::HdrPaperWhite => (80.0, 500.0),
        Target::HdrPeakNits => (200.0, 10_000.0),
        _ => return None,
    };
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(min, max))
}

fn startup_env_on(key: &str, default_on: bool, text: &str) -> bool {
    let text = text.trim();
    if default_on {
        text != "0"
            && !text.eq_ignore_ascii_case("off")
            && (key != "weather_fix"
                || (!text.eq_ignore_ascii_case("false") && !text.eq_ignore_ascii_case("no")))
    } else {
        text == "1"
            || ["on", "true", "yes"]
                .iter()
                .any(|v| text.eq_ignore_ascii_case(v))
    }
}

fn env(s: &Setting, rejected: &mut Vec<String>) -> Option<(String, f64)> {
    let var = s.env?;
    if matches!(s.target, Target::StartupEnv { .. })
        && STARTUP_FILE_ENVS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&var)
    {
        return None;
    }
    env_with(s, var, &|name| std::env::var(name).ok(), rejected)
}

/// [`env`] with variable text from `lookup` so tests can inject values.
fn env_with(
    s: &Setting,
    var: &str,
    lookup: &dyn Fn(&str) -> Option<String>,
    rejected: &mut Vec<String>,
) -> Option<(String, f64)> {
    let text = if matches!(s.target, Target::OutputSize { .. }) {
        // First variable that is set and parseable; blank/invalid higher
        // ones fall through so a valid `LARP_RESOLUTION` still counts.
        for name in ["LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE", var] {
            let Some(raw) = lookup(name) else {
                continue;
            };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(value) = parse(s, trimmed).flatten().map(|pick| pick.value(s)) {
                return Some((trimmed.to_owned(), value));
            }
            rejected.push(format!("{name}={trimmed:?} (accepted: {})", env_values(s)));
        }
        return None;
    } else {
        lookup(var)?
    };
    let value = match s.target {
        Target::StartupEnv { default_on, .. } => Some(f64::from(u8::from(startup_env_on(
            s.key, default_on, &text,
        )))),
        Target::UpscalerScale => parse_upscaler_scale(s, &text),
        Target::SkipIntro
        | Target::WindowTopmost
        | Target::BlockIme
        | Target::SubtitleBilingual
        | Target::SubtitleBackground => match text.trim() {
            "0" => Some(0.0),
            "1" => Some(1.0),
            _ => None,
        },
        Target::SubtitleBackdrop => parse_scale_env(&text, 0.0, 1.0),
        Target::SubtitleLayout(field) => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value)
            .or_else(|| match field {
                SubtitleLayoutField::TopMargin
                | SubtitleLayoutField::BottomMargin
                | SubtitleLayoutField::TopHeight
                | SubtitleLayoutField::BottomHeight => parse_scale_env(&text, 0.0, 1.0),
                _ => text
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|v| (*v as usize) < s.choices.len())
                    .map(f64::from),
            }),
        // frame_rate: 0/uncap/unlimited → title "no limit"; same parser as the
        // frame clock (`larp_core::pacing`). Other fields keep 1..=1000.
        Target::Field { .. } if s.key == "frame_rate" => {
            larp_core::pacing::parse_rate(text.trim()).map(|rate| f64::from(rate.title()))
        }
        Target::Field { .. } => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value)
            .or_else(|| {
                text.trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|r| *r <= 1000)
                    .map(f64::from)
            }),
        // One of the option's own values, by its text, or its number; off
        // (`off` or `0`) also leaves the title's upscaler unhooked
        // (`larp_gpu::dlss::wanted`).
        Target::Upscaler | Target::FrameGenerator => match text.trim() {
            "0" if s.target == Target::Upscaler => Some(0.0),
            "1" => Some(1.0),
            "2" => Some(2.0),
            "3" => Some(3.0),
            // `dlss-rr` / 4 was the old combined choice: DLSS with Ray
            // Reconstruction, which [`open`] turns into `dlss_rr = on` too.
            t if s.target == Target::Upscaler && is_legacy_dlss_rr(t) => Some(1.0),
            "4" if s.target == Target::FrameGenerator => Some(4.0),
            "5" if s.target == Target::FrameGenerator => Some(5.0),
            "6" if s.target == Target::FrameGenerator => Some(6.0),
            "7" if s.target == Target::FrameGenerator => Some(7.0),
            t if s.target == Target::FrameGenerator && t.eq_ignore_ascii_case("xess") => Some(6.0),
            t => s
                .choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(t))
                .map(|c| c.value),
        },
        // A strength from 0 to 1, or off.
        Target::Sharpening => match text.trim() {
            t if t.eq_ignore_ascii_case("off") => Some(0.0),
            t => t.parse::<f64>().ok().filter(|v| (0.0..=1.0).contains(v)),
        },
        Target::HdrPaperWhite | Target::HdrPeakNits => hdr_nits(s.target, &text),
        Target::Exposure => match text.trim() {
            t if t.eq_ignore_ascii_case("off") => Some(0.0),
            t => t.parse::<f64>().ok().filter(|v| (-2.0..=2.0).contains(v)),
        },
        // One of the option's own values, by its text.
        Target::Fov(_) | Target::HudPlacement | Target::HudScale | Target::Reflex => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value),
        // The same, or the variable's numbers: 0 none, 1 or 2 one picture
        // to each frame, 3 two, 4 three, 5 four, 6 five.
        Target::FrameGeneration => match text.trim() {
            "0" => Some(0.0),
            "1" | "2" => Some(1.0),
            "3" => Some(2.0),
            "4" => Some(3.0),
            "5" => Some(4.0),
            "6" => Some(5.0),
            t if t.eq_ignore_ascii_case("dynamic") || t.eq_ignore_ascii_case("auto") => Some(-1.0),
            t => s
                .choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(t))
                .map(|c| c.value),
        },
        // One of the title's sizes, by its text (`2560x1440`) or shorthand (`1440p`).
        Target::OutputSize { .. } => parse(s, &text).flatten().map(|pick| pick.value(s)),
        // The levels down, 0 to 2 (0 or 1 for a switch), or one of the
        // option's own values.
        Target::TextureDetail | Target::FirstPerson => match text.trim() {
            "0" => Some(0.0),
            "1" => Some(1.0),
            "2" if s.target == Target::TextureDetail => Some(2.0),
            t => s
                .choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(t))
                .map(|c| c.value),
        },
        Target::HdrOutput
        | Target::Vignette
        | Target::FilmGrain
        | Target::LensFlares
        | Target::NvapiCvv
        | Target::DlssRr
        | Target::DlssNr
        | Target::DlssNrAutoMask
        | Target::DlssNrPassAutoMask(_) => match text.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "no" => Some(0.0),
            "1" | "on" | "true" | "yes" => Some(1.0),
            _ => None,
        },
        Target::DlssNrPlace | Target::DlssNrPassPlace(_) => {
            match text.trim().to_ascii_lowercase().as_str() {
                "0" | "after_sr" | "after-sr" | "after sr" | "after" => Some(0.0),
                "1" | "before_fg" | "before-fg" | "before fg" | "before" => Some(1.0),
                _ => None,
            }
        }
        Target::DlssNrPreset => {
            larp_gpu::dlssnr::config::Preset::parse(&text).map(|p| p as u32 as f64)
        }
        // A model DLSS uses, by the text of its row (`auto`, `J`, `d` …): the
        // same text the layer's own menu keeps in the file, so either UI reads
        // what the other wrote.
        Target::DlssModel(_) => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value),
        Target::DlssNrStyle | Target::DlssNrPassStyle(_) => {
            larp_gpu::dlssnr::config::Style::parse(&text).map(|s| s as u32 as f64)
        }
        Target::DlssNrIntensity
        | Target::DlssNrLocalTone
        | Target::DlssNrLocalStructure
        | Target::DlssNrPassIntensity(_)
        | Target::DlssNrPassLocalTone(_)
        | Target::DlssNrPassLocalStructure(_) => {
            let trimmed = text.trim();
            if let Some(pct) = trimmed.strip_suffix('%') {
                pct.trim()
                    .parse::<f64>()
                    .ok()
                    .map(|v| (v / 100.0).clamp(0.0, 2.0))
            } else {
                trimmed.parse::<f64>().ok().map(|v| v.clamp(0.0, 2.0))
            }
        }
        Target::DlssNrMix => {
            let trimmed = text.trim();
            if let Some(pct) = trimmed.strip_suffix('%') {
                pct.trim()
                    .parse::<f64>()
                    .ok()
                    .map(|v| (v / 100.0).clamp(0.0, 1.0))
            } else {
                trimmed.parse::<f64>().ok().map(|v| v.clamp(0.0, 1.0))
            }
        }
        Target::DlssNrSplit => {
            let trimmed = text.trim();
            if trimmed.eq_ignore_ascii_case("off") {
                Some(0.0)
            } else if let Some(pct) = trimmed.strip_suffix('%') {
                pct.trim()
                    .parse::<f64>()
                    .ok()
                    .map(|v| (v / 100.0).clamp(0.0, 1.0))
            } else {
                trimmed.parse::<f64>().ok().map(|v| v.clamp(0.0, 1.0))
            }
        }
        Target::DlssNrSkinStructure | Target::DlssNrPassSkinStructure(_) => {
            let trimmed = text.trim();
            if trimmed.eq_ignore_ascii_case("follow") || trimmed.eq_ignore_ascii_case("auto") {
                Some(-1.0)
            } else {
                trimmed
                    .parse::<f64>()
                    .ok()
                    .map(|v| if v < 0.0 { -1.0 } else { v.clamp(0.0, 1.0) })
            }
        }
        Target::DlssNrMaskBlend => {
            larp_gpu::dlssnr::config::MaskBlend::parse(&text).map(|m| m as u32 as f64)
        }
        Target::DlssNrLayer => text
            .trim()
            .trim_start_matches(['L', 'l'])
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=3).contains(n))
            .map(f64::from),
        Target::DlssNrPasses => text
            .trim()
            .trim_end_matches('x')
            .parse::<u32>()
            .ok()
            .map(|n| n.clamp(1, 3) as f64),
        Target::DlssNrBlend => {
            larp_gpu::dlssnr::config::BlendMode::parse(&text).map(|m| m as u32 as f64)
        }
        Target::DlssNrDepth => {
            larp_gpu::dlssnr::config::DepthMode::parse(&text).map(|m| m as u32 as f64)
        }
        Target::DlssNrMvec => {
            larp_gpu::dlssnr::config::MvecMode::parse(&text).map(|m| m as u32 as f64)
        }
        Target::Language => {
            let trimmed = text.trim();
            if trimmed.eq_ignore_ascii_case("auto") || trimmed.eq_ignore_ascii_case("system") {
                Some(-1.0)
            } else {
                larp_core::i18n::language_tag(trimmed)
                    .and_then(|tag| s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(tag)))
                    .map(|c| c.value)
            }
        }
        Target::SubtitleLanguage => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value),
        Target::RecordingWorkers => s
            .choices
            .iter()
            .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
            .map(|c| c.value),
        Target::DrawScale => parse_scale_env(&text, 0.20, 1.50).or_else(|| {
            s.choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
                .map(|c| c.value)
        }),
        Target::CrowdDensity | Target::TrafficDensity => {
            parse_scale_env(&text, 0.0, 1.50).or_else(|| {
                s.choices
                    .iter()
                    .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
                    .map(|c| c.value)
            })
        }
    };
    match value {
        Some(v) => Some((text.trim().to_owned(), v)),
        // An explicitly blank variable is equivalent to an unset variable.
        None if text.trim().is_empty() => None,
        None => {
            rejected.push(format!(
                "{var}={:?} (accepted: {})",
                text.trim(),
                env_values(s)
            ));
            None
        }
    }
}

/// One startup warning for invalid environment overrides, when any were rejected.
fn invalid_environment_warning(rejected: &[String]) -> Option<String> {
    (!rejected.is_empty()).then(|| {
        format!(
            "settings: ignored {} invalid environment overrides: {}. See the startup settings summary for the values used.",
            rejected.len(),
            rejected.join("; ")
        )
    })
}

/// Gives the layer the value of one of its own options that takes effect
/// while the title runs (`None`: its default); nothing for the others.
fn ours(target: Target, value: Option<f64>) {
    use larp_gpu::reflex::{self, Mode};
    let nr = larp_gpu::dlssnr::config::Config::default();
    match target {
        Target::Reflex => reflex::set(match value {
            Some(0.0) => Mode::Off,
            Some(2.0) => Mode::Boost,
            _ => Mode::On,
        }),
        Target::FrameGeneration => match value {
            Some(v) if v < 0.0 => {
                let fps = std::env::var("LARP_DYNAMIC_MFG_FPS")
                    .ok()
                    .and_then(|t| t.trim().parse::<f32>().ok())
                    .filter(|n| n.is_finite() && *n >= 0.0)
                    .unwrap_or(0.0);
                larp_gpu::dlssfg::ask_dynamic(fps);
            }
            other => {
                larp_gpu::dlssfg::ask(other.unwrap_or(0.0) as u32);
            }
        },
        Target::Upscaler => larp_gpu::dlss::ask_upscaler(value.map(|v| v as u32)),
        Target::DlssRr => {
            larp_gpu::dlss::ask_ray_reconstruction(value.is_some_and(|v| v >= 0.5))
        }
        Target::UpscalerScale => larp_gpu::dlss::ask_scale(value.unwrap_or(0.5)),
        Target::Sharpening => larp_gpu::sharpen::ask(value.unwrap_or(0.0)),
        Target::Exposure => larp_gpu::planes::ask_exposure(value.unwrap_or(0.0)),
        Target::HdrOutput => larp_gpu::hdr::ask_hdr(value.map(|v| v >= 0.5)),
        Target::HdrPaperWhite => larp_gpu::hdr::ask_paper_white(value.map(|v| v as f32)),
        Target::HdrPeakNits => larp_gpu::hdr::ask_max_nits(value.map(|v| v as f32)),
        Target::HudPlacement => larp_gpu::hud_layout::ask_placement(value.unwrap_or(0.0)),
        Target::HudScale => larp_gpu::hud_layout::ask_scale(value.unwrap_or(1.0)),
        Target::FrameGenerator => larp_gpu::dlssfg::ask_generator(value.map(|v| v as u32)),
        Target::TextureDetail => larp_gpu::cardmem::ask_texture_drop(value.unwrap_or(0.0) as u32),
        Target::NvapiCvv => larp_gpu::nvapi::ask(value.is_some_and(|v| v >= 0.5)),
        Target::FirstPerson => crate::firstperson::set(value == Some(1.0)),
        Target::Fov(view) => crate::fov::set(view, value.map(|v| v as f32)),
        Target::Vignette => {
            crate::screenfx::set(crate::screenfx::Effect::Vignette, value == Some(0.0))
        }
        Target::FilmGrain => {
            crate::screenfx::set(crate::screenfx::Effect::FilmGrain, value == Some(0.0))
        }
        Target::LensFlares => {
            crate::screenfx::set(crate::screenfx::Effect::LensFlares, value == Some(0.0))
        }
        Target::DlssNr => larp_gpu::dlssnr::ask_enabled(value.is_some_and(|v| v >= 0.5)),
        // NGX and Streamline fix a feature's model when they initialise: the
        // choice is kept for the next start (`When::Start`), and nothing is
        // asked of a running runtime here.
        Target::DlssModel(_) => {}
        Target::DlssNrPreset => {
            larp_gpu::dlssnr::ask_preset(value.map_or(nr.preset as u32, |v| v as u32))
        }
        Target::DlssNrLayer => {
            larp_gpu::dlssnr::ask_edit_layer(value.map_or(nr.edit_layer + 1, |v| v as u32))
        }
        Target::DlssNrStyle => {
            larp_gpu::dlssnr::ask_style_on(0, value.map_or(nr.layers[0].style as u32, |v| v as u32))
        }
        Target::DlssNrIntensity => larp_gpu::dlssnr::ask_intensity_on(
            0,
            value.unwrap_or(f64::from(nr.layers[0].intensity)),
        ),
        Target::DlssNrLocalTone => larp_gpu::dlssnr::ask_local_tone_on(
            0,
            value.unwrap_or(f64::from(nr.layers[0].local_tone)),
        ),
        Target::DlssNrLocalStructure => larp_gpu::dlssnr::ask_local_structure_on(
            0,
            value.unwrap_or(f64::from(nr.layers[0].local_structure)),
        ),
        Target::DlssNrAutoMask => larp_gpu::dlssnr::ask_auto_mask_on(
            0,
            value.map_or(nr.layers[0].auto_mask, |v| v >= 0.5),
        ),
        Target::DlssNrSkinStructure => larp_gpu::dlssnr::ask_skin_structure_on(
            0,
            value.unwrap_or(f64::from(nr.layers[0].skin_structure)),
        ),
        Target::DlssNrPassStyle(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_style_on(
                u32::from(layer),
                value.map_or(nr.layers[i].style as u32, |v| v as u32),
            )
        }
        Target::DlssNrPassIntensity(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_intensity_on(
                u32::from(layer),
                value.unwrap_or(f64::from(nr.layers[i].intensity)),
            )
        }
        Target::DlssNrPassLocalTone(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_local_tone_on(
                u32::from(layer),
                value.unwrap_or(f64::from(nr.layers[i].local_tone)),
            )
        }
        Target::DlssNrPassLocalStructure(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_local_structure_on(
                u32::from(layer),
                value.unwrap_or(f64::from(nr.layers[i].local_structure)),
            )
        }
        Target::DlssNrPassAutoMask(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_auto_mask_on(
                u32::from(layer),
                value.map_or(nr.layers[i].auto_mask, |v| v >= 0.5),
            )
        }
        Target::DlssNrPassSkinStructure(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_skin_structure_on(
                u32::from(layer),
                value.unwrap_or(f64::from(nr.layers[i].skin_structure)),
            )
        }
        Target::DlssNrMaskBlend => {
            larp_gpu::dlssnr::ask_mask_blend(value.map_or(nr.mask_blend as u32, |v| v as u32))
        }
        Target::DlssNrPasses => larp_gpu::dlssnr::ask_passes(value.map_or(nr.passes, |v| v as u32)),
        Target::DlssNrBlend => {
            larp_gpu::dlssnr::ask_blend_mode(value.map_or(nr.blend_mode as u32, |v| v as u32))
        }
        Target::DlssNrMix => {
            larp_gpu::dlssnr::ask_mix_amount(value.unwrap_or(f64::from(nr.mix_amount)))
        }
        Target::DlssNrDepth => {
            larp_gpu::dlssnr::ask_depth_mode(value.map_or(nr.depth_mode as u32, |v| v as u32))
        }
        Target::DlssNrMvec => {
            larp_gpu::dlssnr::ask_mvec_mode(value.map_or(nr.mvec_mode as u32, |v| v as u32))
        }
        Target::DlssNrSplit => {
            larp_gpu::dlssnr::ask_compare_split(value.unwrap_or(f64::from(nr.compare_split)))
        }
        Target::DlssNrPlace => larp_gpu::dlssnr::ask_include_hud_on(
            0,
            value.map_or(nr.layers[0].include_hud, |v| v >= 0.5),
        ),
        Target::DlssNrPassPlace(layer) => {
            let i = usize::from(layer).min(2);
            larp_gpu::dlssnr::ask_include_hud_on(
                u32::from(layer),
                value.map_or(nr.layers[i].include_hud, |v| v >= 0.5),
            )
        }
        Target::WindowTopmost => larp_gpu::set_window_topmost(value == Some(1.0)),
        Target::BlockIme => crate::modules::lifecycle::set_block_ime(value != Some(0.0)),
        // Applied before imports are bound; F10 changes are for the next run.
        Target::SkipIntro => {}
        Target::Language => {
            let tag = match value {
                Some(v) if v >= 0.0 => LANG_TAGS.get(v as usize).copied(),
                _ => None,
            };
            larp_core::i18n::set_language(tag);
        }
        // Used by run startup when native worker pools are created.
        // Subtitle language is read in run.rs before the capture thread starts.
        Target::RecordingWorkers | Target::StartupEnv { .. } | Target::SubtitleLanguage => {}
        // Live: the overlay repaints the line that is up.
        Target::SubtitleBilingual => larp_gpu::overlay::set_game_subtitle_bilingual(value == Some(1.0)),
        Target::SubtitleBackground => larp_gpu::overlay::set_game_subtitle_background(value != Some(0.0)),
        Target::SubtitleBackdrop => larp_gpu::overlay::set_game_subtitle_background_opacity(
            value.unwrap_or(0.85) as f32,
        ),
        Target::SubtitleLayout(field) => apply_subtitle_layout_choice(field, value),
        Target::CrowdDensity => crate::population::set_crowd(value.map(|v| v as f32)),
        Target::TrafficDensity => crate::population::set_traffic(value.map(|v| v as f32)),
        Target::Field { .. } | Target::OutputSize { .. } | Target::DrawScale => {}
    }
}

/// Applies one F10 subtitle-layout choice. Every one is live: the overlay
/// repaints whatever band is showing.
fn apply_subtitle_layout_choice(field: SubtitleLayoutField, value: Option<f64>) {
    use larp_gpu::overlay::{
        GameSubtitleLook, LyricsStyle, SubtitleZone, TextAlign, clear_game_subtitle_zone,
        game_subtitle_look, set_game_subtitle_geometry, set_game_subtitle_look,
        set_game_subtitle_speaker, set_game_subtitle_top_police_only, set_game_subtitle_top_zone,
    };

    let on = value != Some(0.0);
    match field {
        SubtitleLayoutField::SpeakerPasserby => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_PASSERBY, on)
        }
        SubtitleLayoutField::SpeakerPolice => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_POLICE, on)
        }
        SubtitleLayoutField::SpeakerSwat => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_SWAT, on)
        }
        SubtitleLayoutField::SpeakerAir => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_AIR, on)
        }
        SubtitleLayoutField::SpeakerRadio => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_RADIO, on)
        }
        SubtitleLayoutField::SpeakerMusic => {
            set_game_subtitle_speaker(larp_gpu::overlay::SPEAKER_MUSIC, on)
        }
        SubtitleLayoutField::TopZone => set_game_subtitle_top_zone(on),
        SubtitleLayoutField::TopFilter => set_game_subtitle_top_police_only(value != Some(1.0)),
        SubtitleLayoutField::TopMargin => {
            let look = game_subtitle_look();
            set_game_subtitle_geometry(
                value.unwrap_or(0.04) as f32,
                look.bottom_margin,
                look.top_height,
                look.bottom_height,
            );
        }
        SubtitleLayoutField::BottomMargin => {
            let look = game_subtitle_look();
            set_game_subtitle_geometry(
                look.top_margin,
                value.unwrap_or(0.04) as f32,
                look.top_height,
                look.bottom_height,
            );
        }
        SubtitleLayoutField::TopHeight => {
            let look = game_subtitle_look();
            set_game_subtitle_geometry(
                look.top_margin,
                look.bottom_margin,
                value.unwrap_or(0.18) as f32,
                look.bottom_height,
            );
        }
        SubtitleLayoutField::BottomHeight => {
            let look = game_subtitle_look();
            set_game_subtitle_geometry(
                look.top_margin,
                look.bottom_margin,
                look.top_height,
                value.unwrap_or(0.18) as f32,
            );
        }
        SubtitleLayoutField::LyricsSide => {
            let side = match value {
                Some(1.0) => Some(SubtitleZone::LyricsLeft),
                Some(2.0) => Some(SubtitleZone::LyricsRight),
                _ => None,
            };
            if side.is_none() {
                clear_game_subtitle_zone(SubtitleZone::LyricsLeft);
                clear_game_subtitle_zone(SubtitleZone::LyricsRight);
            }
            set_game_subtitle_look(GameSubtitleLook {
                lyrics_side: side,
                ..game_subtitle_look()
            });
        }
        SubtitleLayoutField::LyricsStyle => {
            let style = match value {
                Some(1.0) => LyricsStyle::DuoSplit,
                Some(2.0) => LyricsStyle::DuoCenter,
                Some(3.0) => LyricsStyle::Single,
                _ => LyricsStyle::Scroll,
            };
            set_game_subtitle_look(GameSubtitleLook {
                lyrics_style: style,
                ..game_subtitle_look()
            });
        }
        SubtitleLayoutField::LyricsAlign => {
            let align = match value {
                Some(0.0) => TextAlign::Left,
                Some(2.0) => TextAlign::Right,
                _ => TextAlign::Center,
            };
            set_game_subtitle_look(GameSubtitleLook {
                lyrics_align: align,
                ..game_subtitle_look()
            });
        }
        SubtitleLayoutField::LyricsFixedZone => {
            let zone = if value == Some(0.0) {
                SubtitleZone::Top
            } else {
                SubtitleZone::Bottom
            };
            set_game_subtitle_look(GameSubtitleLook {
                lyrics_fixed: zone,
                ..game_subtitle_look()
            });
        }
        SubtitleLayoutField::Karaoke => set_game_subtitle_look(GameSubtitleLook {
            karaoke: on,
            ..game_subtitle_look()
        }),
    }
}

const LANG_TAGS: [&str; 11] = [
    "en", "de", "fr", "pl", "tr", "zh-CN", "zh-TW", "es", "pt-BR", "ru", "it",
];

fn display_choice(target: Target, text: &str) -> String {
    if (target == Target::Language || target == Target::SubtitleLanguage) && text != "auto" {
        if let Some(name) = larp_core::i18n::language_name(text) {
            return name.to_owned();
        }
    }
    let key = match text {
        "off" => Some("menu.choice.off"),
        "unlimited" => Some("menu.choice.unlimited"),
        "on" => Some("menu.choice.on"),
        "the display's own" => Some("menu.choice.display_own"),
        "low" => Some("menu.choice.low"),
        "medium" => Some("menu.choice.medium"),
        "high" => Some("menu.choice.high"),
        "ultra" => Some("menu.choice.ultra"),
        "native" => Some("menu.choice.native"),
        "ultra quality" => Some("menu.choice.ultra_quality"),
        "quality" => Some("menu.choice.quality"),
        "balanced" => Some("menu.choice.balanced"),
        "performance" => Some("menu.choice.performance"),
        "ultra performance" => Some("menu.choice.ultra_performance"),
        "boost" => Some("menu.choice.boost"),
        "full" => Some("menu.choice.full"),
        "1 level down" => Some("menu.choice.1_level_down"),
        "2 levels down" => Some("menu.choice.2_levels_down"),
        "auto" => Some("menu.choice.auto"),
        "dynamic" => Some("menu.choice.dynamic"),
        "centered" => Some("menu.choice.centered"),
        "screen edges" => Some("menu.choice.screen_edges"),
        "after_sr" => Some("menu.choice.after_sr"),
        "before_fg" => Some("menu.choice.before_fg"),
        // Subtitle options: their values were showing raw file text.
        "police" => Some("menu.choice.police"),
        "all" => Some("menu.choice.all"),
        "left" => Some("menu.choice.left"),
        "right" => Some("menu.choice.right"),
        "center" => Some("menu.choice.center"),
        "top" => Some("menu.choice.top"),
        "bottom" => Some("menu.choice.bottom"),
        "scroll" => Some("menu.choice.scroll"),
        "split duo" => Some("menu.choice.split_duo"),
        "centred duo" => Some("menu.choice.centred_duo"),
        "single" => Some("menu.choice.single"),
        "original" => Some("menu.choice.original"),
        _ => None,
    };
    key.map_or_else(|| text.to_owned(), |k| larp_core::i18n::text(k).to_owned())
}

/// How one of the layer's own options stands, where it can say: a line
/// for the menu, empty with nothing to say.
fn ours_status(target: Target) -> String {
    match target {
        Target::Reflex => larp_gpu::reflex::status(),
        Target::FrameGeneration => larp_gpu::dlssfg::status(),
        Target::Upscaler | Target::UpscalerScale | Target::DlssRr => {
            let mut said = larp_gpu::dlss::status();
            for extra in [larp_gpu::dlssrr::status(), larp_gpu::dlssnr::status()] {
                if extra.is_empty() {
                    continue;
                }
                if !said.is_empty() {
                    said.push(' ');
                }
                said.push_str(&extra);
            }
            said
        }
        Target::Sharpening => larp_gpu::sharpen::status(),
        Target::Exposure => larp_gpu::planes::exposure_status(),
        Target::HudPlacement | Target::HudScale => String::new(),
        // The model in use is already named by the upscaler's own line
        // (`dlss::status`), and frame generation's by `dlssfg::status`; a
        // model row has nothing of its own to add until the next start.
        Target::DlssModel(_) => String::new(),
        Target::FrameGenerator => larp_gpu::dlssfg::status(),
        Target::TextureDetail => larp_gpu::cardmem::texture_drop_status(),
        Target::NvapiCvv => larp_gpu::nvapi::status(),
        Target::DlssNr
        | Target::DlssNrPreset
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
        | Target::DlssNrPassPlace(_) => larp_gpu::dlssnr::status(),
        Target::CrowdDensity => crate::population::crowd_status(),
        Target::TrafficDensity => crate::population::traffic_status(),
        Target::Language
        | Target::SubtitleLanguage
        | Target::SubtitleBilingual
        | Target::SubtitleBackground
        | Target::SubtitleBackdrop
        | Target::SubtitleLayout(_)
        | Target::RecordingWorkers
        | Target::StartupEnv { .. }
        | Target::FirstPerson
        | Target::HdrOutput
        | Target::HdrPaperWhite
        | Target::HdrPeakNits
        | Target::Fov(_)
        | Target::Vignette
        | Target::FilmGrain
        | Target::LensFlares
        | Target::SkipIntro
        | Target::WindowTopmost
        | Target::BlockIme
        | Target::DrawScale
        | Target::Field { .. }
        | Target::OutputSize { .. } => String::new(),
    }
}

pub use extra::{set_by_menu, shader_heap_is};

/// Read the saved intro choice before the title's Bink imports are bound.
/// Environment overrides are resolved by the Bink wrapper at binding time.
pub fn skip_intro_at_start(settings: &Path) -> bool {
    let Some(def) = SETTINGS.iter().find(|s| s.target == Target::SkipIntro) else {
        return false;
    };
    let Ok(text) = read_text(settings) else {
        return false;
    };
    file::File::parse(&text)
        .entries()
        .filter(|entry| entry.key == def.key)
        .filter_map(|entry| parse(def, entry.value))
        .last()
        .flatten()
        .is_some_and(|pick| pick.value(def) == 1.0)
}

/// Resolve the same saved choice as the F10 menu before native queue creation.
/// Invalid entries are ignored; a later `default` resets an earlier override.
pub fn async_compute_at_start(settings: &Path) -> bool {
    let default = larp_game::settings::ASYNC_COMPUTE_DEFAULT;
    let Some(def) = SETTINGS.iter().find(|s| s.key == "async_compute_enabled") else {
        return default;
    };
    let Ok(text) = read_text(settings) else {
        return default;
    };
    file::File::parse(&text)
        .entries()
        .filter(|entry| entry.key == def.key)
        .filter_map(|entry| parse(def, entry.value))
        .last()
        .flatten()
        .map_or(default, |pick| pick.value(def) == 1.0)
}

/// The saved F10 recording-worker choice. `None` selects the maximum this
/// title build supports; async-compute compatibility is resolved by startup.
pub fn recording_workers_at_start(settings: &Path) -> Option<usize> {
    let Some(def) = SETTINGS
        .iter()
        .find(|s| s.target == Target::RecordingWorkers)
    else {
        return None;
    };
    let Ok(text) = read_text(settings) else {
        return None;
    };
    file::File::parse(&text)
        .entries()
        .filter(|entry| entry.key == def.key)
        .filter_map(|entry| parse(def, entry.value))
        .last()
        .flatten()
        .map(|pick| pick.value(def) as usize)
}

/// Seeds the live subtitle look from the saved F10 choices, with each key's
/// `LARP_SUBTITLE_*` environment value taking precedence. Called once before
/// the title starts so the first cue already uses the saved layout.
pub fn apply_subtitle_layout(settings: &Path) {
    let text = read_text(settings).unwrap_or_default();
    let file = file::File::parse(&text);
    let mut rejected = Vec::new();
    for def in SETTINGS {
        if !matches!(def.target, Target::SubtitleLayout(_)) {
            continue;
        }
        let value = env(def, &mut rejected)
            .map(|(_, value)| value)
            .or_else(|| {
                file.entries()
                    .filter(|entry| entry.key == def.key)
                    .filter_map(|entry| parse(def, entry.value).flatten())
                    .last()
                    .map(|choice| choice.value(def))
            })
            .or_else(|| {
                def.target
                    .layer_default()
                    .and_then(|text| parse(def, text).flatten())
                    .map(|choice| choice.value(def))
            });
        ours(def.target, value);
    }
}

/// Apply startup-only F10 choices through the environment consumed by the
/// optimization flags. A process environment value always wins. `default`
/// leaves the variable unset so the flag's own default remains authoritative.
pub fn apply_startup_env(settings: &Path) {
    let Ok(text) = read_text(settings) else {
        return;
    };
    let file = file::File::parse(&text);
    for def in SETTINGS {
        let Target::StartupEnv { env, .. } = def.target else {
            continue;
        };
        if std::env::var_os(env).is_some() {
            continue;
        }
        let choice = file
            .entries()
            .filter(|entry| entry.key == def.key)
            .filter_map(|entry| parse(def, entry.value))
            .last();
        let Some(Some(choice)) = choice else { continue };
        let value = if choice.value(def) == 0.0 { "0" } else { "1" };
        // SAFETY: run calls this before the title or layer starts worker threads.
        unsafe { std::env::set_var(env, value) };
        STARTUP_FILE_ENVS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(env);
    }
}

/// The menu's own file beside the settings file (`menu::menu_file`).
fn menu_path(settings: &Path) -> PathBuf {
    settings.with_file_name("menu_style.ini")
}

/// A settings file's text, decoded as `controls.ini` is
/// (`mouse::decode_controls`): UTF-16 by its byte order mark, else UTF-8
/// with any byte that is not (a code page's accented letter in a comment)
/// replaced, and without a leading byte order mark. Read as strict UTF-8,
/// such a file was refused whole: none of its values was used, and the
/// menu's next change wrote it anew from what it had, nothing.
fn read_text(path: &Path) -> std::io::Result<String> {
    let text = crate::modules::gameinput::mouse::decode_controls(&std::fs::read(path)?);
    Ok(match text.strip_prefix('\u{FEFF}') {
        Some(rest) => rest.to_owned(),
        None => text,
    })
}

// Writes and import transactions reject malformed text: lossy read support
// must never silently replace comments or destination bytes during saving.
fn decode_text_strict(bytes: &[u8]) -> std::io::Result<String> {
    let invalid = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "settings text is not valid UTF-8 or UTF-16",
        )
    };
    let decoded = if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        if (bytes.len() - 2) % 2 != 0 {
            return Err(invalid());
        }
        let little = bytes[0] == 0xff;
        let units: Vec<_> = bytes[2..]
            .chunks_exact(2)
            .map(|c| {
                if little {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16(&units).map_err(|_| invalid())?
    } else {
        std::str::from_utf8(bytes)
            .map_err(|_| invalid())?
            .to_owned()
    };
    Ok(decoded
        .strip_prefix('\u{feff}')
        .unwrap_or(&decoded)
        .to_owned())
}

fn read_text_strict(path: &Path) -> std::io::Result<String> {
    decode_text_strict(&std::fs::read(path)?)
}

/// The menu's own file as key and value.
fn menu_values(settings: &Path) -> std::collections::BTreeMap<String, String> {
    let text = read_text(&menu_path(settings)).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            Some((k.trim().to_owned(), v.trim().to_owned()))
        })
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .collect()
}

/// A value of the menu's own file beside `settings`.
pub fn menu_value(settings: &Path, key: &str) -> Option<String> {
    menu_values(settings).remove(key)
}

/// The settings file's keys that are the layer's own and no option of the
/// menu: `larp run` reads them before the title starts ([`layer_value`]).
pub const LAYER_KEYS: &[&str] = &["pipeline_cache_dir"];

/// The value of one of the layer's own keys ([`LAYER_KEYS`]) in the
/// settings file at `settings`, as written (its last line); none without
/// the file or the key.
pub fn layer_value(settings: &Path, key: &str) -> Option<String> {
    let text = read_text(settings).ok()?;
    // A value with a replaced byte (a folder named in a code page) names
    // no folder that is there: as if the key were not written.
    let value = layer_value_in(&text, key)?;
    if value.contains('\u{FFFD}') {
        tracing::warn!(
            "settings: {} `{key}` has a byte that is not text in UTF-8 or UTF-16, so it is not used",
            settings.display()
        );
        return None;
    }
    Some(value)
}

fn layer_value_in(text: &str, key: &str) -> Option<String> {
    let file = file::File::parse(text);
    let mut value = None;
    for e in file.entries() {
        if e.key == key {
            value = Some(e.value.to_owned());
        }
    }
    value
}

#[cfg(test)]
mod layer_tests {
    use super::{LAYER_KEYS, SETTINGS, file, layer_value, layer_value_in, menu_value};

    #[test]
    fn a_layer_key_is_read_as_written_whatever_its_section() {
        let text = "[picture]\nresolution = default\n\n[layer]\npipeline_cache_dir = D:\\larp cache\\pipelines ; mine\n";
        assert_eq!(
            layer_value_in(text, "pipeline_cache_dir").as_deref(),
            Some(r"D:\larp cache\pipelines")
        );
    }

    #[test]
    fn the_last_line_of_a_layer_key_counts_and_a_missing_key_is_none() {
        let text = "pipeline_cache_dir = D:\\a\npipeline_cache_dir = default\n";
        assert_eq!(
            layer_value_in(text, "pipeline_cache_dir").as_deref(),
            Some("default")
        );
        assert_eq!(layer_value_in("[picture]\n", "pipeline_cache_dir"), None);
    }

    /// A settings file saved as UTF-16 (PowerShell 5's `>` and `Out-File`,
    /// Notepad's "Unicode") or with one code-page byte (an accented comment
    /// saved as ANSI) is read, as `controls.ini` is; a value with a byte
    /// that is not UTF-8 is taken as not written.
    #[test]
    fn a_settings_file_that_is_not_utf8_is_read() {
        let dir = std::env::temp_dir().join(format!("larp-settings-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let settings = dir.join("settings.ini");
        let utf16 = |text: &str| {
            let mut bytes = vec![0xFF, 0xFE];
            bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
            bytes
        };

        let text = "keep_graphics_pipelines = 0\r\npipeline_cache_dir = D:\\cache\r\n";
        std::fs::write(&settings, utf16(text)).unwrap();
        let from_utf16 = (
            layer_value(&settings, "keep_graphics_pipelines"),
            layer_value(&settings, "pipeline_cache_dir"),
        );

        std::fs::write(
            &settings,
            b"; r\xE9glages\npipeline_cache_dir = D:\\cache\n",
        )
        .unwrap();
        let beside_a_code_page_comment = layer_value(&settings, "pipeline_cache_dir");

        std::fs::write(&settings, b"pipeline_cache_dir = D:\\cach\xE9\n").unwrap();
        let a_code_page_path = layer_value(&settings, "pipeline_cache_dir");

        std::fs::write(dir.join("menu_style.ini"), utf16("console = series-s\n")).unwrap();
        let menu = menu_value(&settings, "console");

        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            from_utf16,
            (Some("0".to_owned()), Some(r"D:\cache".to_owned()))
        );
        assert_eq!(beside_a_code_page_comment.as_deref(), Some(r"D:\cache"));
        assert_eq!(a_code_page_path, None);
        assert_eq!(menu.as_deref(), Some("series-s"));
    }

    #[test]
    fn layer_keys_are_no_menu_options_and_the_default_file_has_each() {
        let text = file::default_text();
        for key in LAYER_KEYS {
            assert!(
                SETTINGS.iter().all(|s| s.key != *key),
                "{key} is also an option"
            );
            assert_eq!(
                layer_value_in(&text, key).as_deref(),
                Some("default"),
                "{key}"
            );
        }
    }
}

/// The console chosen in the settings menu for the next start: true for
/// Series S, false for Series X, none if not chosen.
pub fn chosen_console(settings: &Path) -> Option<bool> {
    match menu_value(settings, "console")?.as_str() {
        "series-s" => Some(true),
        "series-x" => Some(false),
        _ => None,
    }
}

static CONSOLE_FROM_COMMAND_LINE: AtomicBool = AtomicBool::new(false);

/// Whether the command line chose the console (the menu's choice is then
/// not used).
pub fn console_from_command_line(given: bool) {
    CONSOLE_FROM_COMMAND_LINE.store(given, Ordering::Relaxed);
}

/// Writes the file's text, through a new file put in its place.
fn save(path: &Path, text: &str) -> std::io::Result<()> {
    save_checked(path, text, None)
}

/// Compare again after staging, so an external edit while preparing a
/// transaction is not replaced. Arbitrary editors must still coordinate the
/// final rename; a filesystem rename has no cross-process compare-and-swap.
fn save_checked(path: &Path, text: &str, expected: Option<&str>) -> std::io::Result<()> {
    let new = path.with_extension("ini.new");
    {
        use std::io::Write;
        let mut file = std::fs::File::create(&new)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    if let Some(expected) = expected {
        let current = read_text_strict(path);
        match current {
            Ok(current) if current == expected => {}
            other => {
                let _ = std::fs::remove_file(&new);
                return Err(other.err().unwrap_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::WouldBlock,
                        "settings changed externally; retry after reviewing the file",
                    )
                }));
            }
        }
    }
    std::fs::rename(&new, path)
}

/// Add settings introduced by a newer build to an existing file. Returns the
/// text to use this run even when writing the file fails: the menu and the
/// startup readers still see the new keys' defaults.
fn fill_added_defaults(path: &Path, text: String) -> String {
    let mut file = file::File::parse(&text);
    let mut added = Vec::new();
    for key in ADDED_DEFAULT_KEYS {
        if file.get(key).is_some() {
            continue;
        }
        let Some(def) = SETTINGS.iter().find(|s| s.key == *key) else {
            tracing::warn!("settings: no definition for added key `{key}`");
            continue;
        };
        let value = def.target.layer_default().unwrap_or("default");
        // Write the same label/Values comments a fresh file has: the F10
        // menu and the SixM launcher use them to pick a switch, a list or a
        // number box. Without them every added key becomes a bare text box.
        file.set_with_comments(key, value, def.page, &file::setting_comments(def));
        added.push(format!("{key}={value}"));
    }
    if added.is_empty() {
        return text;
    }
    let next = file.text();
    match save(path, &next) {
        Ok(()) => println!(
            "settings       {} supplemented missing F10 defaults: {}",
            path.display(),
            added.join(", ")
        ),
        Err(e) => tracing::warn!(
            "settings: {} not supplemented ({e}); using defaults for this run",
            path.display()
        ),
    }
    next
}

/// Call before the startup readers (`apply_startup_env`, subtitle language)
/// so a file written by an older build gains the new F10 keys this run.
pub fn ensure_startup_defaults(path: &Path) {
    match read_text(path) {
        Ok(text) => {
            let _ = fill_added_defaults(path, text);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::warn!(
            "settings: {} not read for default supplementation ({e})",
            path.display()
        ),
    }
}

/// Reads the settings file at `path`, writing it with its defaults first
/// if there is none, and says in the log what it changes. Call before the
/// title runs.
/// Returns the explicitly requested output resolution `(width, height)` from
/// `LARP_RESOLUTION` or `settings.ini`, or `None` when left at default.
pub fn requested_resolution() -> Option<(u32, u32)> {
    let guard = state();
    let s = guard.as_ref()?;
    for o in &s.opts {
        if matches!(o.def.target, Target::OutputSize { .. }) {
            let val = o
                .env
                .as_ref()
                .map(|(_, v)| *v)
                .or_else(|| o.running.map(|i| i.value(o.def)));
            if let Some(v) = val {
                return Some(size_of(v));
            }
        }
    }
    None
}

pub fn load(path: PathBuf) {
    #[cfg(windows)]
    larp_gpu::on_presenter_message(Some(
        crate::modules::gameinput::mouse::handle_window_message,
    ));
    if let Err(e) = share::recover(&path) {
        panic!(
            "Settings import recovery failed; resolve the retained .zlarp-settings-import journal before starting: {e}"
        );
    }
    recommend::recover(&path)
        .unwrap_or_else(|e| panic!("Settings recommendation recovery failed: {e}"));
    let text = match read_text(&path) {
        Ok(text) => fill_added_defaults(&path, text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            FRESH.store(true, Ordering::Relaxed);
            let text = file::default_text();
            match save(&path, &text) {
                Ok(()) => println!(
                    "settings       {} written with its defaults",
                    path.display()
                ),
                Err(e) => tracing::warn!(
                    "settings: {} not written ({e}), the defaults are used",
                    path.display()
                ),
            }
            text
        }
        Err(e) => {
            tracing::warn!(
                "settings: {} not read ({e}), the defaults are used",
                path.display()
            );
            String::new()
        }
    };
    // Read lossily: a menu change saves the file as UTF-8, and such a byte
    // stays U+FFFD from then on, so say where it is while it can be fixed.
    for (i, line) in text.lines().enumerate() {
        if line.contains('\u{FFFD}') {
            tracing::warn!(
                "settings: {} line {}: a byte that is not text in UTF-8 or UTF-16, read as U+FFFD (a change in the menu saves it that way)",
                path.display(),
                i + 1
            );
        }
    }
    let file = file::File::parse(&text);
    let mut rejected = Vec::new();
    let mut opts: Vec<Opt> = SETTINGS
        .iter()
        .map(|def| Opt {
            def,
            wanted: None,
            running: None,
            queued: None,
            title: None,
            env: env(def, &mut rejected),
        })
        .collect();
    // `upscaler = dlss-rr` (or `LARP_UPSCALER=dlss-rr`) was the old combined
    // choice: DLSS with Ray Reconstruction, now `upscaler = dlss` plus
    // `dlss_rr = on` unless the file names `dlss_rr` itself.
    let legacy_rr_file = file
        .entries()
        .filter(|e| e.key == "upscaler")
        .last()
        .is_some_and(|e| is_legacy_dlss_rr(e.value));
    let legacy_rr_env = std::env::var("LARP_UPSCALER")
        .ok()
        .is_some_and(|v| is_legacy_dlss_rr(&v))
        && std::env::var_os("LARP_DLSS_RR").is_none();
    if legacy_rr_env
        && let Some(o) = opts.iter_mut().find(|o| o.def.key == "dlss_rr")
    {
        o.env = Some(("on".to_owned(), 1.0));
    }
    if let Some(warning) = invalid_environment_warning(&rejected) {
        tracing::warn!("{}", warning);
    }
    for line in file.strays() {
        tracing::warn!(
            "settings: {} line {line}: not a `key = value` line, ignored",
            path.display()
        );
    }
    for e in file.entries() {
        // Read by `larp run` before the title starts.
        if LAYER_KEYS.contains(&e.key) || preset::metadata(e.key) {
            continue;
        }
        let Some(o) = opts.iter_mut().find(|o| o.def.key == e.key) else {
            tracing::warn!(
                "settings: {} line {}: unknown key `{}`, ignored",
                path.display(),
                e.line,
                e.key
            );
            continue;
        };
        let value = if o.def.key == "upscaler" && is_legacy_dlss_rr(e.value) {
            "dlss"
        } else {
            e.value
        };
        match parse(o.def, value) {
            Some(pick) => o.wanted = pick,
            None => tracing::warn!(
                "settings: {} line {}: `{}` is not a value of {} ({}), ignored",
                path.display(),
                e.line,
                e.value,
                e.key,
                file::values(o.def)
            ),
        }
    }
    if legacy_rr_file
        && let Some(o) = opts.iter_mut().find(|o| o.def.key == "dlss_rr")
        && o.wanted.is_none()
    {
        o.wanted = parse(o.def, "on").unwrap_or(None);
    }
    for o in &mut opts {
        o.running = o.wanted;
        if o.def.target != Target::Language || o.written().is_some() {
            ours(o.def.target, o.written());
        }
    }
    let set: Vec<String> = opts
        .iter()
        .filter(|o| o.wanted.is_some())
        .map(|o| format!("{}={}", o.def.key, o.text(o.wanted)))
        .collect();
    let fixed: Vec<String> = opts
        .iter()
        .filter_map(|o| {
            o.env
                .as_ref()
                .map(|(t, _)| format!("{}={t} ({})", o.def.key, o.def.env.unwrap_or_default()))
        })
        .collect();
    println!(
        "settings       {}: {}{}",
        path.display(),
        if set.is_empty() {
            "every option at default (the title's own values)".to_owned()
        } else {
            format!(
                "{} of {} options set: {}",
                set.len(),
                opts.len(),
                set.join(", ")
            )
        },
        if fixed.is_empty() {
            String::new()
        } else {
            format!("; fixed by the environment: {}", fixed.join(", "))
        }
    );
    for o in opts
        .iter()
        .filter(|o| matches!(o.def.target, Target::OutputSize { .. }))
    {
        if let Some(value) = o.written() {
            let (width, height) = size_of(value);
            larp_gpu::set_present_size(width, height);
        }
        let given = match (&o.env, o.running) {
            (Some((_, v)), _) => format!("{} from {}", o.number(*v), o.def.env.unwrap_or_default()),
            (None, Some(i)) => format!("{} from {}", i.text(o.def), path.display()),
            (None, None) => "the title's own, its saved setting".to_owned(),
        };
        println!("resolution     the title's output size this run: {given}");
    }
    larp_gpu::dlssnr::set_settings_path(&path);
    *state() = Some(State {
        path,
        file,
        opts,
        menu: menu::Menu::default(),
        manager: None,
        live: false,
        applied: false,
    });
}

/// The title's settings manager is hooked: its apply always, its update's
/// condition if `live` (else every change waits for the next start).
pub fn hooked(manager: &'static SettingsManager, live: bool) {
    LIVE.store(live, Ordering::Relaxed);
    if let Some(s) = state().as_mut() {
        s.manager = Some(manager);
        s.live = live;
    }
    #[cfg(feature = "diagnostics")]
    if live {
        let _ = count::TABLE.set(manager);
        larp_gpu::on_report(count::report);
    }
}

/// Whether the title's update's condition is hooked: a change made while
/// the title runs takes effect at once, and [`asking`] (with the LOD
/// scale's hold in it) runs every frame.
pub fn live() -> bool {
    LIVE.load(Ordering::Relaxed)
}

/// Where the title keeps its world LOD scale, in the image
/// (`larp_game::hooks::LodScale`).
/// # Safety
/// `at` must be a mapped, aligned f32 global, valid for every title callback.
pub unsafe fn lod_scale_at(at: usize) {
    LOD_SCALE_AT.store(at, Ordering::Relaxed);
}

/// The value the `lod_scale` option asks this run for, `None` for the
/// title's own: as much of it as the hold needs (`0` = nothing asked).
fn lod_want(want: Option<f64>) {
    LOD_WANT.store(want.map_or(0, |v| (v as f32).to_bits()), Ordering::Relaxed);
}

/// One look at the title's world LOD scale and its correction: the value
/// found before the write, when it wrote. Nothing is touched while nothing
/// is asked for, and an equal value is not written again.
fn lod_hold(want: u32, at: usize) -> Option<u32> {
    if want == 0 || at == 0 {
        return None;
    }
    // SAFETY: the global the table names, in the image at `at` (the caller
    // stored the table's RVA plus the base, before the title ran): a f32,
    // read and written here as the u32 the title's own store makes it.
    let was = unsafe { (at as *const u32).read_volatile() };
    if was == want {
        return None;
    }
    // SAFETY: as above; the same width and alignment the title stores it
    // with.
    unsafe { (at as *mut u32).write_volatile(want) };
    Some(was)
}

/// Whether a correction may be said: sixteen lines a run, then silence.
fn lod_say(said: &AtomicU8) -> bool {
    let n = said.load(Ordering::Relaxed);
    if n >= 16 {
        return false;
    }
    said.store(n + 1, Ordering::Relaxed);
    true
}

/// One hold of the title's world LOD scale: what the `lod_scale` option
/// asked for is put back whenever the title has replaced it (its LOD
/// start-up stores 1.0 at +0x1df504d, a subsystem init 0.0 at +0x5c7c855,
/// and the per-frame consumer divides by it, so 0.0 is worse than 1.0).
///
/// Called at the entry of the settings manager update's condition, which
/// the title asks every frame in the world, so the correction lands before
/// the next frame. No background thread accesses the mapped image.
pub fn lod_scale_once() {
    let want = LOD_WANT.load(Ordering::Relaxed);
    let Some(was) = lod_hold(want, LOD_SCALE_AT.load(Ordering::Relaxed)) else {
        return;
    };
    if lod_say(&LOD_SAID) {
        tracing::info!(
            "settings: object detail distance put back to {} (the title's LOD start-up stored {})",
            f32::from_bits(want),
            f32::from_bits(was)
        );
    }
}

/// Diagnostics: what the hooks of the manager's update and of its condition
/// saw since the last report, so a run's log says whether a change made in
/// the menu was given, held by a flag of the manager ([`asking`] gives
/// nothing while either is set), and committed by an update.
#[cfg(feature = "diagnostics")]
mod count {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    use larp_game::hooks::SettingsManager;

    /// The manager's offsets, read at every entry without the state's lock.
    pub(super) static TABLE: OnceLock<&'static SettingsManager> = OnceLock::new();
    /// Updates entered, and times the update's condition was asked.
    static CALLS: AtomicU64 = AtomicU64::new(0);
    static ASKED: AtomicU64 = AtomicU64::new(0);
    /// Of them, with the pending flag set and with the restart flag set at
    /// entry, whether or not a change of ours waited.
    static PENDING: AtomicU64 = AtomicU64::new(0);
    static RESTART: AtomicU64 = AtomicU64::new(0);
    /// Of them, with a change of ours waiting, and of those held by a flag.
    static WAITING: AtomicU64 = AtomicU64::new(0);
    static HELD: AtomicU64 = AtomicU64::new(0);
    /// Sets of ours given, and of those the title took as no change.
    static GIVEN: AtomicU64 = AtomicU64::new(0);
    static UNCHANGED: AtomicU64 = AtomicU64::new(0);

    /// At the update's entry.
    ///
    /// # Safety
    /// As [`super::updating`].
    pub(super) unsafe fn entered(manager: usize) {
        CALLS.fetch_add(1, Relaxed);
        let Some(m) = TABLE.get() else { return };
        // SAFETY: the manager's flag bytes (the caller; offsets of the table).
        let (pending, restart) = unsafe {
            (
                ((manager + m.pending_flag_at) as *const u8).read() != 0,
                ((manager + m.restart_flag_at) as *const u8).read() != 0,
            )
        };
        PENDING.fetch_add(u64::from(pending), Relaxed);
        RESTART.fetch_add(u64::from(restart), Relaxed);
    }

    pub(super) fn asked() {
        ASKED.fetch_add(1, Relaxed);
    }

    pub(super) fn waiting() {
        WAITING.fetch_add(1, Relaxed);
    }

    pub(super) fn held() {
        HELD.fetch_add(1, Relaxed);
    }

    pub(super) fn given(changed: bool) {
        GIVEN.fetch_add(1, Relaxed);
        UNCHANGED.fetch_add(u64::from(!changed), Relaxed);
    }

    /// The report's line: when the update ran or a change of ours waits.
    pub(super) fn report() {
        let take = |c: &AtomicU64| c.swap(0, Relaxed);
        let (calls, asked) = (take(&CALLS), take(&ASKED));
        let (pending, restart) = (take(&PENDING), take(&RESTART));
        let (waiting, held) = (take(&WAITING), take(&HELD));
        let (given, unchanged) = (take(&GIVEN), take(&UNCHANGED));
        let queued = super::QUEUED.load(Relaxed);
        if calls == 0 && given == 0 && !queued {
            return;
        }
        tracing::debug!(
            "settings manager's update since the last report: {calls} calls, at entry the pending flag set in \
             {pending} and the restart flag in {restart}; its condition asked {asked} times, {waiting} with a \
             change of ours waiting, {held} of them held by a flag; {given} sets given ({unchanged} taken as no \
             change); a change of ours waiting now: {}",
            if queued { "yes" } else { "no" }
        );
    }
}

/// Reads a field of a settings block.
///
/// # Safety
/// `block` must be a settings block of [`BLOCK_SIZE`] bytes.
unsafe fn read(block: *const u8, at: usize, kind: Kind) -> f64 {
    // SAFETY: inside the block, by the caller and the table.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => f64::from(p.read()),
            Kind::U32 => f64::from(p.cast::<u32>().read_unaligned()),
            Kind::I32 => f64::from(p.cast::<i32>().read_unaligned()),
            Kind::F32 => f64::from(p.cast::<f32>().read_unaligned()),
        }
    }
}

/// Writes a field of a settings block.
///
/// # Safety
/// As [`read`], and the block writable.
unsafe fn write(block: *mut u8, at: usize, kind: Kind, v: f64) {
    // SAFETY: inside the block, by the caller and the table.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => p.write(u8::from(v != 0.0)),
            Kind::U32 => p.cast::<u32>().write_unaligned(v as u32),
            Kind::I32 => p.cast::<i32>().write_unaligned(v as i32),
            Kind::F32 => p.cast::<f32>().write_unaligned(v as f32),
        }
    }
}

/// The value an option has in a settings block; `None` for one of the
/// layer's own options.
///
/// # Safety
/// As [`read`].
unsafe fn get(block: *const u8, target: Target) -> Option<f64> {
    // SAFETY: the caller's block; the offsets lie inside it (the table).
    unsafe {
        match target {
            Target::Field { at, kind } => Some(read(block, at, kind)),
            Target::OutputSize {
                width_at,
                height_at,
            } => Some(size(
                read(block, width_at, Kind::U32) as u32,
                read(block, height_at, Kind::U32) as u32,
            )),
            Target::StartupEnv { .. }
            | Target::UpscalerScale
            | Target::Reflex
            | Target::Upscaler
            | Target::DlssRr
            | Target::Sharpening
            | Target::HudPlacement
            | Target::HudScale
            | Target::Exposure
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::NvapiCvv
            | Target::FirstPerson
            | Target::HdrOutput
            | Target::HdrPaperWhite
            | Target::HdrPeakNits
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
            | Target::DrawScale
            | Target::CrowdDensity
            | Target::TrafficDensity => None,
        }
    }
}

/// Puts an option's value into a settings block; nothing for one of the
/// layer's own options.
///
/// # Safety
/// As [`write`].
unsafe fn put(block: *mut u8, target: Target, v: f64) {
    // SAFETY: the caller's block; the offsets lie inside it (the table).
    unsafe {
        match target {
            Target::Field { at, kind } => write(block, at, kind, v),
            Target::OutputSize {
                width_at,
                height_at,
            } => {
                let (w, h) = size_of(v);
                write(block, width_at, Kind::U32, f64::from(w));
                write(block, height_at, Kind::U32, f64::from(h));
            }
            Target::StartupEnv { .. }
            | Target::UpscalerScale
            | Target::Reflex
            | Target::Upscaler
            | Target::DlssRr
            | Target::Sharpening
            | Target::HudPlacement
            | Target::HudScale
            | Target::Exposure
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::NvapiCvv
            | Target::FirstPerson
            | Target::HdrOutput
            | Target::HdrPaperWhite
            | Target::HdrPeakNits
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
            | Target::Language
            | Target::SubtitleLanguage
            | Target::SubtitleBilingual
            | Target::SubtitleBackground
            | Target::SubtitleBackdrop
            | Target::SubtitleLayout(_)
            | Target::SkipIntro
            | Target::WindowTopmost
            | Target::BlockIme
            | Target::RecordingWorkers
            | Target::DrawScale
            | Target::CrowdDensity
            | Target::TrafficDensity => {}
        }
    }
}

fn is_draw_scale_controlled(key: &str) -> bool {
    // zlarp renamed `lod_scale` -> `object_detail_distance` in the settings table.
    matches!(
        key,
        "lod_scale" | "object_detail_distance" | "grass_lod" | "small_cull_threshold"
    )
}

fn draw_scale_value(opts: &[Opt]) -> Option<f64> {
    opts.iter()
        .find(|o| o.def.target == Target::DrawScale)
        .and_then(Opt::written)
}

/// Scales un-overridden draw-distance fields (`object_detail_distance` /
/// `lod_scale`, `grass_lod`, and inverse `small_cull_threshold` for `< 1.0`)
/// from their captured base `o.title`, or restores `o.title` when `scale` is `None`.
///
/// # Safety
/// `block` must be a writable settings block of [`BLOCK_SIZE`] bytes.
unsafe fn apply_draw_scale(block: *mut u8, opts: &[Opt], scale: Option<f64>) {
    for o in opts {
        if !is_draw_scale_controlled(o.def.key) || o.written().is_some() {
            continue;
        }
        let Some(base) = o.title else {
            continue;
        };
        let val = match scale {
            None => base,
            Some(s) => match o.def.key {
                "lod_scale" | "object_detail_distance" => {
                    if base > 0.0 {
                        (base * s).clamp(0.15, 4.0)
                    } else {
                        base
                    }
                }
                "grass_lod" => {
                    if base > 0.0 {
                        (base * s).clamp(0.10, 4.0)
                    } else {
                        base
                    }
                }
                "small_cull_threshold" => {
                    if s < 1.0 {
                        if base > 0.0 {
                            (base / s).min(4.0)
                        } else {
                            ((1.0 - s) * 2.5).clamp(0.0, 4.0)
                        }
                    } else {
                        base
                    }
                }
                _ => base,
            },
        };
        // SAFETY: `o.def.target` is a valid `Target::Field` within `BLOCK_SIZE` bytes of `block`.
        unsafe { put(block, o.def.target, val) };
    }
}

/// At the entry of `frame_settings_mgr_apply(manager, block, flag)`: our
/// values into `block`, which the title is about to make current; the
/// title's own values read from it first where ours are not in it.
///
/// # Safety
/// `block` must be the title's settings block, [`BLOCK_SIZE`] bytes,
/// writable, and not read by another thread meanwhile.
pub unsafe fn applying(block: *mut u8) {
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let first = !s.applied;
    s.applied = true;
    let draw_scale = draw_scale_value(&s.opts);
    let mut ours = Vec::new();
    for o in &mut s.opts {
        if o.def.key == "object_detail_distance" {
            lod_want(o.written());
        }
        // SAFETY: the caller's block.
        let Some(was) = (unsafe { get(block, o.def.target) }) else {
            continue;
        };
        // Preserve the original console default when returning from an override.
        // A later copied block already contains our previous resolution.
        let written = o.written().or_else(|| {
            if !first && matches!(o.def.target, Target::OutputSize { .. }) {
                o.title
            } else {
                None
            }
        });
        let effective = effective_block_value(o.def.key, written)
            .or_else(|| (!first && o.def.key == "taa").then_some(o.title).flatten());
        if o.def.key == "sync_interval" {
            larp_gpu::set_sync_interval(effective.unwrap_or(was) as u32);
        }
        if o.def.key == "frame_rate" {
            // Drive larp's frame clock from F10 / settings.ini (unlimited = uncut).
            larp_core::pacing::set_settings_rate(effective.unwrap_or(was));
        }
        match effective {
            None if first => o.title = Some(was),
            None if o.def.key == "taa" => {}
            None if draw_scale.is_some()
                && is_draw_scale_controlled(o.def.key)
                && o.title.is_some() => {}
            None => o.title = Some(was),
            Some(v) => {
                if first {
                    o.title = Some(was);
                }
                // SAFETY: as above, and writable (the caller).
                unsafe { put(block, o.def.target, v) };
                if first {
                    ours.push(format!(
                        "{} {} (the title's {})",
                        o.def.key,
                        o.number(v),
                        o.number(was)
                    ));
                }
                if o.def.env == Some("LARP_FRAME_RATE") && o.env.is_some() && was != v {
                    println!(
                        "frame rate     the title's settings held a cap of {was} frames a second: made {v} (LARP_FRAME_RATE)"
                    );
                }
            }
        }
    }
    if let Some(scale) = draw_scale {
        // SAFETY: `block` is writable (`BLOCK_SIZE` bytes) per caller contract.
        unsafe { apply_draw_scale(block, &s.opts, Some(scale)) };
        if first {
            ours.push(format!("draw_scale {}%", (scale * 100.0).round() as u32));
        }
    }
    // SAFETY: the caller provides the writable title settings block.
    unsafe { ui_layout(block, first) };
    if first {
        println!(
            "settings       the title's first settings apply: {}",
            if ours.is_empty() {
                "nothing of ours in it".to_owned()
            } else {
                format!("ours put in: {}", ours.join(", "))
            }
        );
    }
}

/// The committed output size; updated only at startup or a renderer reset.
/// `(0, 0)` before the first apply.
static RUN_OUTPUT: std::sync::Mutex<(u32, u32)> = std::sync::Mutex::new((0, 0));

/// Called when a committed output size changes, before target allocation.
static ON_OUTPUT: std::sync::OnceLock<Box<dyn Fn(u32, u32) + Send + Sync>> =
    std::sync::OnceLock::new();

/// `f` receives the initial size and later committed sizes at the frame
/// reset, before the title allocates its UI pool and back buffers.
/// The callback must not acquire the settings state lock.
pub fn on_output(f: impl Fn(u32, u32) + Send + Sync + 'static) {
    let _ = ON_OUTPUT.set(Box::new(f));
}

/// Retail b99f876b: the UI plane (the video settings' `uiOverlay` +0x638 and
/// `uiResolution` +0x63C, +0x640). With it on, the title makes a second set
/// of back buffers at that size, draws its interface into it and hands both
/// planes over (`larp_gpu` planes stretches each over the window). With an
/// output other than 4K it is on at 4K (or the community virtual HUD size),
/// as the back-buffer budget sized for
/// that output expects (`apps/larp` hooks' `backbuffer_budget`); at 4K it is
/// off, as the stock budget expects. Live resolution changes recompute the
/// layout before forcing the title's back-buffer recreation path.
///
/// # Safety
/// `block` must be the title's settings block, writable.
unsafe fn ui_layout(block: *mut u8, first: bool) {
    let Some((width_at, height_at)) = SETTINGS.iter().find_map(|d| match d.target {
        Target::OutputSize {
            width_at,
            height_at,
        } => Some((width_at, height_at)),
        _ => None,
    }) else {
        return;
    };
    let mut run = RUN_OUTPUT.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: inside the block (the table), by the caller.
    unsafe {
        let output = (
            read(block, width_at, Kind::U32) as u32,
            read(block, height_at, Kind::U32) as u32,
        );
        if first || *run != output {
            *run = output;
            if LIVE_OUTPUT.load(Ordering::Acquire) {
                larp_gpu::set_present_size(output.0, output.1);
            }
            println!(
                "ui layout      output {}x{}; the title's UI plane as it came: on {}, {}x{}",
                run.0,
                run.1,
                read(block, 0x638, Kind::Bool),
                read(block, 0x63C, Kind::U32),
                read(block, 0x640, Kind::U32)
            );
            if let Some(f) = ON_OUTPUT.get() {
                f(run.0, run.1);
            }
        }
        match *run {
            (0, _) | (_, 0) => {}
            (3840, 2160) => write(block, 0x638, Kind::Bool, 0.0),
            _ => {
                write(block, 0x638, Kind::Bool, 1.0);
                let active = if std::env::var("LARP_EXPERIMENTAL_VIRTUAL_HUD").as_deref() == Ok("1")
                {
                    larp_gpu::hud_layout::active_virtual_size()
                } else {
                    None
                };
                let legacy = legacy_ui_size(active);
                write(block, 0x63C, Kind::U32, f64::from(legacy.0));
                write(block, 0x640, Kind::U32, f64::from(legacy.1));
            }
        }
    }
}

/// At the entry of `frame_settings_mgr_update(manager)`, in a diagnostics
/// build: counted.
///
/// # Safety
/// `manager` must be the title's settings manager.
#[cfg(feature = "diagnostics")]
pub unsafe fn updating(manager: usize) {
    // SAFETY: the caller's.
    unsafe { count::entered(manager) };
}

/// At the entry of `frame_settings_mgr_needs_update(manager)`: a change
/// waiting to take effect in this run goes to the manager's set in a copy
/// of its current block, unless the manager holds a pending or a
/// restart-pending block of its own (then at a later frame).
///
/// The place is the title's: the manager's update is a node of a job
/// graph the title begins every frame, and this function is the node's
/// condition. With the settings file idle and nothing pending it answers
/// no and the update is not entered, which is every frame of the world;
/// the update itself is no place to hand a change over. The condition is
/// asked every frame, after the frame before's run of the graph was waited
/// for and before this one's update can be queued, so the set races with
/// no update, and its answer then has the pending flag the set raised:
/// the update commits the change in the same frame. A change of the
/// restart list needs no update (`larp_game::settings::When::Reset`).
///
/// The frame's ask is also where the world LOD scale is held
/// ([`lod_scale_once`]): before any return, so a frame that hands nothing
/// over still corrects the scale the title's LOD start-up or its
/// subsystem init has replaced.
///
/// # Safety
/// `manager` must be the title's settings manager, at the entry of its
/// update's condition.
pub unsafe fn asking(manager: usize) {
    lod_scale_once();
    #[cfg(feature = "diagnostics")]
    count::asked();
    if !QUEUED.load(Ordering::Acquire) {
        return;
    }
    #[cfg(feature = "diagnostics")]
    count::waiting();
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let Some(m) = s.manager else { return };
    // SAFETY: the manager's flag bytes (the caller; offsets of the table).
    let busy = unsafe {
        ((manager + m.pending_flag_at) as *const u8).read() != 0
            || ((manager + m.restart_flag_at) as *const u8).read() != 0
    };
    if busy {
        #[cfg(feature = "diagnostics")]
        count::held();
        return;
    }
    // Aligned as the title's own blocks; a copy the title only reads.
    let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
    let block = copy.as_mut_ptr().cast::<u8>();
    // SAFETY: the manager's current block, BLOCK_SIZE bytes; written only
    // on this thread (by the apply).
    unsafe {
        std::ptr::copy_nonoverlapping((manager + m.current_at) as *const u8, block, BLOCK_SIZE)
    };
    let mut given = Vec::new();
    let mut recalc_draw_scale = false;
    for o in &mut s.opts {
        // A simultaneous ordinary settings transaction must not consume
        // the resolution reserved for the stopped render-frame boundary.
        if matches!(o.def.target, Target::OutputSize { .. }) {
            continue;
        }
        let Some(pick) = o.queued.take() else {
            continue;
        };
        o.running = pick;
        if o.def.target == Target::DrawScale {
            recalc_draw_scale = true;
            given.push(format!("draw_scale={}", o.text(pick)));
        } else if o.def.target.in_block()
            && let Some(v) =
                effective_block_value(o.def.key, pick.map(|i| i.value(o.def))).or(o.title)
        {
            // SAFETY: our copy, BLOCK_SIZE bytes.
            unsafe { put(block, o.def.target, v) };
            given.push(format!("{}={}", o.def.key, o.number(v)));
            if is_draw_scale_controlled(o.def.key) && pick.is_none() {
                recalc_draw_scale = true;
            }
        }
    }
    if recalc_draw_scale {
        let scale = draw_scale_value(&s.opts);
        // SAFETY: our copy, BLOCK_SIZE bytes.
        unsafe { apply_draw_scale(block, &s.opts, scale) };
    }
    QUEUED.store(false, Ordering::Release);
    drop(guard);
    if given.is_empty() {
        return;
    }
    // SAFETY: the manager's vtable and its set slot (the table); the set
    // reads the copy (frame_settings_copy into its pending block) and does
    // not keep it.
    let changed = unsafe {
        let vtable = *(manager as *const usize);
        let set: extern "system" fn(usize, usize) -> u8 =
            std::mem::transmute(*((vtable + m.set_slot) as *const usize));
        set(manager, block as usize)
    };
    #[cfg(feature = "diagnostics")]
    count::given(changed & 1 != 0);
    println!(
        "settings       given at once to the title's settings manager ({}): {}{}",
        thread(),
        given.join(", "),
        if changed & 1 != 0 {
            ""
        } else {
            "; it took no change"
        }
    );
    drop(copy);
}

/// Resolves the legacy UI surface size (`+0x63C/+0x640`) for sub-4K outputs.
/// Only uses a virtual HUD layout when `ultrawide_output` actually installed one;
/// standard sub-4K Series X/S outputs (`2560x1440`, `1920x1080`, `1664x936`, `1280x720`)
/// use `(3840, 2160)` to match the patched UI memory pool.
fn legacy_ui_size(active_virtual: Option<(u32, u32)>) -> (u32, u32) {
    active_virtual.unwrap_or((3840, 2160))
}

/// The calling thread, for the log.
fn thread() -> String {
    // SAFETY: a plain query.
    let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    format!("thread {id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dlss_model_rows_keep_the_text_the_layer_reads_at_start() {
        // The page's rows and the layer's own menu share one key each, and
        // `larp run` reads the text back (`dlss_preset_from_menu` and the
        // others accept these spellings), so what the page writes has to be
        // exactly what those parsers expect.
        for (key, text) in [
            ("dlss_preset", "M"),
            ("dlss_preset", "auto"),
            ("dlss_rr_preset", "E"),
            ("dlss_rr_preset", "auto"),
            ("fg_preset", "B"),
            ("fg_preset", "auto"),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            let picked = parse(def, text).unwrap().expect("a choice");
            assert_eq!(
                picked.text(def),
                text,
                "{key} must round-trip {text:?} as written"
            );
            assert!(
                matches!(def.when, larp_game::settings::When::Start(_)),
                "{key} is fixed when the runtime initialises"
            );
            assert!(matches!(def.target, Target::DlssModel(_)), "{key}");
        }
        // Nothing is asked of a running runtime: the value is for the next start.
        ours(
            SETTINGS
                .iter()
                .find(|s| s.key == "dlss_preset")
                .unwrap()
                .target,
            Some(4.0),
        );
    }

    #[test]
    fn weather_startup_switch_matches_hook_disable_values() {
        let def = SETTINGS.iter().find(|s| s.key == "weather_fix").unwrap();
        assert!(matches!(
            def.target,
            Target::StartupEnv {
                env: "LARP_WEATHER_FIX",
                default_on: true
            }
        ));
        assert!(matches!(def.when, larp_game::settings::When::Start(_)));
        assert_eq!(parse(def, "off").unwrap().unwrap().value(def), 0.0);
        assert_eq!(parse(def, "on").unwrap().unwrap().value(def), 1.0);
        assert_eq!(parse(def, "default"), Some(None));
        for value in ["0", " OFF ", "False", "no"] {
            assert!(!startup_env_on(def.key, true, value), "{value}");
        }
        for value in ["1", "on", "true", "yes", ""] {
            assert!(startup_env_on(def.key, true, value), "{value}");
        }
        // Existing performance flags retain their original 0/off-only contract.
        assert!(startup_env_on("other", true, "false"));
    }

    #[test]
    fn weather_menu_saves_without_changing_running_hooks_or_user_backup() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-weather-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        let initial = "[picture]\nweather_fix = on\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let backup = dir.join("settings.ini.bak");
        std::fs::write(&backup, "user's own backup").unwrap();
        let def = SETTINGS.iter().find(|s| s.key == "weather_fix").unwrap();
        let running = parse(def, "on").unwrap();
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![Opt {
                def,
                wanted: running,
                running,
                queued: None,
                title: None,
                env: None,
            }],
            menu: menu::Menu::default(),
            manager: None,
            live: true,
            applied: true,
        };
        for choice in ["off", "default", "on"] {
            let pick = parse(def, choice).unwrap();
            menu::change(&mut s, 0, pick);
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(file::File::parse(&text).get(def.key), Some(choice));
            assert_eq!(s.opts[0].wanted, pick);
            assert_eq!(
                s.opts[0].running, running,
                "installed hooks change only on restart"
            );
            assert_eq!(s.opts[0].queued, None);
            assert!(text.contains("; keep user comments"));
            assert_eq!(
                std::fs::read_to_string(&backup).unwrap(),
                "user's own backup"
            );
        }
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(&backup).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn startup_supplements_only_missing_added_f10_keys() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-added-defaults-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        let initial = "[picture]\nupscaler = fsr ; keep this comment\nlanguage = it\n; keep this too\n";
        std::fs::write(&path, initial).unwrap();

        ensure_startup_defaults(&path);
        let text = std::fs::read_to_string(&path).unwrap();
        let file = file::File::parse(&text);
        assert_eq!(file.get("game_subtitles"), Some("on"));
        assert_eq!(file.get("game_subtitle_language"), Some("auto"));
        assert_eq!(file.get("game_subtitle_bilingual"), Some("off"));
        assert_eq!(file.get("game_subtitle_background"), Some("on"));
        assert_eq!(file.get("game_subtitle_backdrop"), Some("85%"));
        assert_eq!(file.get("upscaler"), Some("fsr"));
        assert_eq!(file.get("language"), Some("it"));
        assert!(text.contains("; keep this comment"));
        assert!(text.contains("; keep this too"));
        // Added keys must carry the same metadata comments a fresh file has;
        // the launcher uses `Values:` to build a switch/list, not a text box.
        let subtitle_block = text
            .split("[subtitle]")
            .nth(1)
            .unwrap_or_default()
            .split("game_subtitles = on")
            .next()
            .unwrap_or_default();
        assert!(subtitle_block.contains("Game subtitles."));
        assert!(subtitle_block.contains("Values: default, off, on."));
        let language_block = text
            .split("game_subtitle_language = auto")
            .next()
            .unwrap_or_default();
        assert!(language_block.contains("Subtitle language."));
        assert!(language_block.contains("Values: default, auto,"));

        // A second start, or a user choice made in F10, must not be changed.
        let user = text
            .replace("game_subtitles = on", "game_subtitles = off")
            .replace("game_subtitle_language = auto", "game_subtitle_language = zh-Hant");
        std::fs::write(&path, &user).unwrap();
        ensure_startup_defaults(&path);
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(after, user);
        let file = file::File::parse(&after);
        assert_eq!(file.get("game_subtitles"), Some("off"));
        assert_eq!(file.get("game_subtitle_language"), Some("zh-Hant"));

        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn switching_to_or_from_xefg_requires_a_restart() {
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::FrameGenerator)
            .unwrap();
        let fsr = def
            .choices
            .iter()
            .position(|choice| choice.text == "fsr")
            .map(Selection::Preset);
        let xefg = def
            .choices
            .iter()
            .position(|choice| choice.text == "xefg")
            .map(Selection::Preset);
        assert!(fsr.is_some() && xefg.is_some());
        let mut opt = Opt {
            def,
            wanted: xefg,
            running: fsr,
            queued: None,
            title: None,
            env: None,
        };
        assert!(matches!(opt.when(true), When::Start(_)));
        assert_eq!(opt.when_value(true, fsr), When::Now);
        opt.running = xefg;
        assert_eq!(opt.when(true), When::Now);
        assert!(matches!(opt.when_value(true, fsr), When::Start(_)));
        assert!(matches!(opt.when_value(true, None), When::Start(_)));
    }

    fn resolution_opt() -> Opt {
        Opt {
            def: SETTINGS
                .iter()
                .find(|s| matches!(s.target, Target::OutputSize { .. }))
                .unwrap(),
            wanted: None,
            running: None,
            queued: None,
            title: Some(size(3840, 2160)),
            env: None,
        }
    }

    #[test]
    fn resolution_commits_latest_pick_only_at_reset_and_can_return_to_console_default() {
        let mut opt = resolution_opt();
        let mut storage = vec![0u128; BLOCK_SIZE.div_ceil(16)];
        let block = storage.as_mut_ptr().cast::<u8>();
        unsafe { put(block, opt.def.target, opt.title.unwrap()) };
        let hd = parse(opt.def, "1080p").unwrap();
        let qhd = parse(opt.def, "1440p").unwrap();
        opt.queued = Some(hd);
        opt.queued = Some(qhd);
        assert_eq!(opt.running, None);
        assert_eq!(
            unsafe { get(block, opt.def.target) },
            Some(size(3840, 2160))
        );
        assert_eq!(
            unsafe { commit_output(&mut opt, block) },
            Some((2560, 1440))
        );
        assert_eq!(opt.running, qhd);
        assert_eq!(unsafe { commit_output(&mut opt, block) }, None);
        opt.queued = Some(None);
        assert_eq!(
            unsafe { commit_output(&mut opt, block) },
            Some((3840, 2160))
        );
        assert_eq!(opt.running, None);
        assert_eq!(opt.title, Some(size(3840, 2160)));
    }

    #[test]
    fn resolution_reset_synchronizes_active_video_without_changing_other_fields() {
        let mut block = vec![0u8; BLOCK_SIZE];
        let mut video = vec![0xa5u8; 0x20c];
        block[0x638] = 1;
        for (at, value) in [
            (0x63c, 3840u32),
            (0x640, 2160),
            (0x654, 2560),
            (0x658, 1440),
        ] {
            block[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        unsafe { sync_output_video(block.as_ptr(), video.as_mut_ptr()) };
        for (i, &byte) in video.iter().enumerate() {
            let offset = i + 0x450;
            if offset == 0x638
                || (0x63c..0x644).contains(&offset)
                || (0x654..0x65c).contains(&offset)
            {
                assert_eq!(byte, block[offset]);
            } else {
                assert_eq!(byte, 0xa5);
            }
        }
    }

    #[test]
    fn resolution_reset_accepts_custom_sizes_and_respects_environment_override() {
        let mut opt = resolution_opt();
        let mut storage = vec![0u128; BLOCK_SIZE.div_ceil(16)];
        let block = storage.as_mut_ptr().cast::<u8>();
        unsafe { put(block, opt.def.target, opt.title.unwrap()) };
        opt.queued = Some(parse(opt.def, "3440x1440").unwrap());
        assert_eq!(
            unsafe { commit_output(&mut opt, block) },
            Some((3440, 1440))
        );
        assert_eq!(
            unsafe { get(block, opt.def.target) },
            Some(size(3440, 1440))
        );
        opt.env = Some(("1080p".into(), size(1920, 1080)));
        opt.queued = Some(parse(opt.def, "1440p").unwrap());
        assert_eq!(
            unsafe { commit_output(&mut opt, block) },
            Some((1920, 1080))
        );
        for output in [(0, 0), (319, 200), (320, 199), (16385, 2160)] {
            assert!(!live_output_size(output));
        }
    }

    #[test]
    fn reopening_menu_imports_custom_file_resolution_without_rewriting_or_accepting_invalid_values()
    {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-resolution-reload-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        let initial = "[picture]\nresolution = 1080p\n; keep user comments\n";
        let mut opt = resolution_opt();
        opt.wanted = parse(opt.def, "1080p").unwrap();
        opt.running = opt.wanted;
        let running = opt.running;
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![opt],
            menu: menu::Menu::default(),
            manager: None,
            live: false,
            applied: true,
        };
        let custom = initial.replace("1080p", "2560x1600");
        std::fs::write(&path, &custom).unwrap();
        reload_resolution(&mut s);
        assert_eq!(s.opts[0].wanted, Some(Selection::Resolution(2560, 1600)));
        assert_eq!(s.opts[0].running, running); // Reading alone never changes native resources.
        assert_eq!(std::fs::read_to_string(&path).unwrap(), custom);
        std::fs::write(&path, custom.replace("2560x1600", "0x1600")).unwrap();
        reload_resolution(&mut s);
        assert_eq!(s.opts[0].wanted, Some(Selection::Resolution(2560, 1600)));
        s.opts[0].env = Some(("1080p".into(), size(1920, 1080)));
        std::fs::write(&path, custom.replace("2560x1600", "3440x1440")).unwrap();
        reload_resolution(&mut s);
        assert_eq!(s.opts[0].wanted, Some(Selection::Resolution(2560, 1600)));
        s.opts[0].env = None;
        std::fs::write(&path, custom.replace("2560x1600", "default")).unwrap();
        reload_resolution(&mut s);
        assert_eq!(s.opts[0].wanted, None);
        assert_eq!(s.opts[0].running, running);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn intro_menu_choice_is_saved_for_next_start_only() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-intro-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        assert!(!skip_intro_at_start(&path));
        let initial = "[picture]\nskip_intro = default\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::SkipIntro)
            .unwrap();
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                env: None,
            }],
            menu: menu::Menu::default(),
            manager: None,
            live: false,
            applied: true,
        };
        for choice in ["on", "off", "on", "default"] {
            menu::change(&mut s, 0, parse(def, choice).unwrap());
            assert_eq!(skip_intro_at_start(&path), choice == "on");
            assert_eq!(s.opts[0].running, None);
            assert_eq!(s.opts[0].queued, None);
            assert!(
                std::fs::read_to_string(&path)
                    .unwrap()
                    .contains("; keep user comments")
            );
        }
        for (text, expected) in [
            ("skip_intro=1", true),
            ("skip_intro=0", false),
            ("skip_intro=ON\nskip_intro=invalid", true),
            ("skip_intro=on\nskip_intro=off", false),
        ] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(skip_intro_at_start(&path), expected);
        }
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn async_compute_menu_choice_is_saved_for_next_start_only() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-async-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        let initial = "[untested]\nasync_compute_enabled = off\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let def = SETTINGS
            .iter()
            .find(|s| s.key == "async_compute_enabled")
            .unwrap();
        let running = parse(def, "off").unwrap();
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![Opt {
                def,
                wanted: running,
                running,
                queued: None,
                title: None,
                env: None,
            }],
            menu: menu::Menu::default(),
            manager: None,
            live: true,
            applied: true,
        };
        menu::change(&mut s, 0, parse(def, "on").unwrap());
        assert!(async_compute_at_start(&path));
        assert_eq!(
            s.opts[0].running, running,
            "queue topology must stay fixed until restart"
        );
        assert_eq!(
            s.opts[0].queued, None,
            "must not enqueue a live settings-block change"
        );
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("; keep user comments")
        );
        for (text, expected) in [
            ("async_compute_enabled=1", true),
            ("async_compute_enabled=0", false),
            (
                "async_compute_enabled=ON\nasync_compute_enabled=invalid",
                true,
            ),
            ("async_compute_enabled=on\nasync_compute_enabled=off", false),
            (
                "async_compute_enabled=on\nasync_compute_enabled=default",
                larp_game::settings::ASYNC_COMPUTE_DEFAULT,
            ),
        ] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(async_compute_at_start(&path), expected);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn recording_worker_choice_defaults_to_auto_and_is_saved_for_next_start() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-workers-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.ini");
        assert_eq!(recording_workers_at_start(&path), None);
        let initial = "[untested]\nrecording_workers = default\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::RecordingWorkers)
            .unwrap();
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                env: None,
            }],
            menu: menu::Menu::default(),
            manager: None,
            live: false,
            applied: true,
        };
        menu::change(&mut s, 0, parse(def, "6").unwrap());
        assert_eq!(recording_workers_at_start(&path), Some(6));
        assert_eq!(
            s.opts[0].running, None,
            "worker pools are fixed until restart"
        );
        menu::change(&mut s, 0, parse(def, "default").unwrap());
        assert_eq!(recording_workers_at_start(&path), None);
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("; keep user comments")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn default_display_timing_is_uncapped_and_explicit_limits_win() {
        for key in ["frame_rate", "sync_interval"] {
            assert_eq!(effective_block_value(key, None), Some(0.0));
            assert_eq!(effective_block_value(key, None).or(Some(30.0)), Some(0.0));
            assert_eq!(effective_block_value(key, Some(2.0)), Some(2.0));
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            let choice = parse(def, "0").flatten().expect("off/unlimited choice");
            assert_eq!(choice.value(def), 0.0);
        }
    }

    fn scale_from_env(value: &str) -> Option<(String, f64)> {
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::UpscalerScale)
            .unwrap();
        parse_upscaler_scale(def, value).map(|v| (value.trim().to_owned(), v))
    }

    #[test]
    fn upscaler_scale_env_takes_the_choice_names() {
        assert_eq!(
            scale_from_env("quality"),
            Some(("quality".to_owned(), 2.0 / 3.0))
        );
        assert_eq!(
            scale_from_env(" Ultra Performance "),
            Some(("Ultra Performance".to_owned(), 1.0 / 3.0))
        );
        assert_eq!(scale_from_env("NATIVE"), Some(("NATIVE".to_owned(), 1.0)));
        // A number still works, in range only.
        assert_eq!(scale_from_env("0.75"), Some(("0.75".to_owned(), 0.75)));
        assert_eq!(scale_from_env("0.2"), None);
        assert_eq!(scale_from_env("junk"), None);
        assert_eq!(scale_from_env("NaN"), None);
        assert_eq!(scale_from_env("inf"), None);
    }

    #[test]
    fn environment_warnings_describe_accepted_values() {
        let upscaler = SETTINGS
            .iter()
            .find(|s| s.target == Target::Upscaler)
            .unwrap();
        let warning = env_values(upscaler);
        assert!(warning.contains("or 0 to 3"));
        assert!(warning.contains(upscaler.choices[0].text));

        let frame_rate = SETTINGS.iter().find(|s| s.key == "frame_rate").unwrap();
        assert!(env_values(frame_rate).contains("uncap"));
    }

    #[test]
    fn invalid_environment_overrides_are_summarized_and_keep_resolution_fallback() {
        let def = SETTINGS
            .iter()
            .find(|s| matches!(s.target, Target::OutputSize { .. }))
            .unwrap();
        let setting = Setting {
            env: Some("LARP_RESOLUTION"),
            ..*def
        };
        let lookup = |name: &str| {
            Some(
                match name {
                    "LARP_NATIVE_OUTPUT" => "invalid-native-output",
                    "LARP_NATIVE_SIZE" => "invalid-native-size",
                    "LARP_RESOLUTION" => "720p",
                    _ => return None,
                }
                .to_owned(),
            )
        };
        let mut rejected = Vec::new();
        let resolved = env_with(&setting, "LARP_RESOLUTION", &lookup, &mut rejected);
        assert_eq!(
            resolved.as_ref().map(|(text, _)| text.as_str()),
            Some("720p")
        );
        assert_eq!(rejected.len(), 2);
        assert!(rejected[0].contains("LARP_NATIVE_OUTPUT"));
        assert!(rejected[1].contains("LARP_NATIVE_SIZE"));
        assert!(rejected.iter().all(|entry| entry.contains("accepted:")));
        assert!(invalid_environment_warning(&[]).is_none());
        let warning = invalid_environment_warning(&rejected).unwrap();
        assert!(warning.contains("ignored 2 invalid environment overrides"));
        assert!(rejected.iter().all(|entry| warning.contains(entry)));
    }

    #[test]
    fn blank_environment_value_is_treated_as_unset() {
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::Upscaler)
            .unwrap();
        let var: &'static str =
            Box::leak(format!("LARP_TEST_ENV_{}", def.key.to_ascii_uppercase()).into_boxed_str());
        let isolated = Setting {
            env: Some(var),
            ..*def
        };

        // SAFETY: this test owns its unique variable name and removes it before returning.
        unsafe { std::env::set_var(var, " ") };
        let got = env(&isolated, &mut Vec::new());
        // SAFETY: see above.
        unsafe { std::env::remove_var(var) };

        assert_eq!(got, None);
    }

    fn resolution_from_env(lookup: &[(&str, Option<&str>)]) -> Option<(String, f64)> {
        let def = SETTINGS
            .iter()
            .find(|s| matches!(s.target, Target::OutputSize { .. }))
            .expect("resolution setting exists");
        let s = Setting {
            env: Some("LARP_RESOLUTION"),
            ..*def
        };
        env_with(
            &s,
            "LARP_RESOLUTION",
            &|name| {
                lookup
                    .iter()
                    .find(|(n, _)| *n == name)
                    .and_then(|(_, v)| v.map(str::to_owned))
            },
            &mut Vec::new(),
        )
    }

    #[test]
    fn output_size_env_keeps_its_precedence_for_valid_values() {
        let at = |text: &str| {
            resolution_from_env(&[("LARP_NATIVE_OUTPUT", Some(text))])
                .expect("LARP_NATIVE_OUTPUT is used")
                .1
        };
        assert_eq!(
            resolution_from_env(&[
                ("LARP_NATIVE_OUTPUT", Some("1280x720")),
                ("LARP_NATIVE_SIZE", Some("2560x1440")),
                ("LARP_RESOLUTION", Some("1080p")),
            ]),
            Some(("1280x720".to_owned(), at("1280x720")))
        );
        assert_eq!(
            resolution_from_env(&[
                ("LARP_NATIVE_SIZE", Some("2560x1440")),
                ("LARP_RESOLUTION", Some("1080p")),
            ]),
            Some(("2560x1440".to_owned(), at("2560x1440")))
        );
        assert_eq!(
            resolution_from_env(&[("LARP_RESOLUTION", Some("1080p"))]),
            Some(("1080p".to_owned(), at("1080p")))
        );
    }

    #[test]
    fn output_size_env_falls_past_an_invalid_value() {
        for blank in ["", "   "] {
            assert_eq!(
                resolution_from_env(&[
                    ("LARP_NATIVE_OUTPUT", Some(blank)),
                    ("LARP_RESOLUTION", Some("1080p")),
                ]),
                resolution_from_env(&[("LARP_RESOLUTION", Some("1080p"))])
            );
        }
        assert_eq!(
            resolution_from_env(&[
                ("LARP_NATIVE_OUTPUT", Some("not-a-size")),
                ("LARP_RESOLUTION", Some("1440p")),
            ]),
            resolution_from_env(&[("LARP_RESOLUTION", Some("1440p"))])
        );
        assert_eq!(
            resolution_from_env(&[("LARP_RESOLUTION", Some("  1080p  "))]).map(|(t, _)| t),
            Some("1080p".to_owned())
        );
    }

    #[test]
    fn output_size_parses_exact_and_shorthand_presets() {
        let res = SETTINGS
            .iter()
            .find(|s| matches!(s.target, Target::OutputSize { .. }))
            .expect("resolution setting exists");
        let parsed_dims = |raw: &str| {
            parse(res, raw)
                .flatten()
                .map(|pick| size_of(pick.value(res)))
        };
        assert_eq!(parsed_dims("2560x1440"), Some((2560, 1440)));
        assert_eq!(parsed_dims("1440p"), Some((2560, 1440)));
        assert_eq!(parsed_dims("1080P"), Some((1920, 1080)));
        assert_eq!(parsed_dims("936p"), Some((1664, 936)));
        assert_eq!(parsed_dims("720p"), Some((1280, 720)));
        assert_eq!(parsed_dims("4k"), Some((3840, 2160)));
        assert_eq!(parsed_dims("2160p"), Some((3840, 2160)));
        assert_eq!(parse(res, "default"), Some(None));
        for (text, expected) in [
            ("800x600", (800, 600)),
            ("2560X1600", (2560, 1600)),
            (" 3440 × 1440 ", (3440, 1440)),
            ("5120x1440", (5120, 1440)),
        ] {
            assert_eq!(parsed_dims(text), Some(expected));
        }
        for invalid in [
            "0x1080",
            "319x200",
            "320x199",
            "16385x2160",
            "NaNx600",
            "1920x1080x2",
        ] {
            assert_eq!(parse(res, invalid), None, "{invalid}");
        }
    }

    #[test]
    fn legacy_ui_size_only_uses_active_virtual_hud() {
        assert_eq!(legacy_ui_size(None), (3840, 2160));
        assert_eq!(legacy_ui_size(Some((5160, 2160))), (5160, 2160));
    }

    /// The hold writes only when the title's value differs from what was
    /// asked for: a correction says its line once, an equal value and a run
    /// with nothing asked for are silent, and the log stops at sixteen.
    #[test]
    fn the_lod_hold_corrects_only_a_differing_value_and_says_it_sixteen_times() {
        let mut cell = 1.0f32.to_bits();
        let at = std::ptr::addr_of_mut!(cell) as usize;
        let read = || unsafe { (at as *const u32).read_volatile() };
        // The title's LOD start-up stored 1.0: the asked 2.0 goes back, once.
        assert_eq!(lod_hold(2.0f32.to_bits(), at), Some(1.0f32.to_bits()));
        assert_eq!(f32::from_bits(read()), 2.0);
        // Already the asked value: nothing written, nothing said.
        assert_eq!(lod_hold(2.0f32.to_bits(), at), None);
        // Nothing asked for: the title's own value stays as it is.
        assert_eq!(lod_hold(0, at), None);
        assert_eq!(f32::from_bits(read()), 2.0);
        // No global installed yet: nothing.
        assert_eq!(lod_hold(2.0f32.to_bits(), 0), None);
        let said = std::sync::atomic::AtomicU8::new(0);
        for i in 0..16 {
            assert!(lod_say(&said), "line {i}");
        }
        assert_eq!(said.load(Ordering::Relaxed), 16);
        assert!(!lod_say(&said), "sixteen lines a run");
        assert_eq!(said.load(Ordering::Relaxed), 16);
    }

    /// The title's first [`applying`] of a block holding its own `taa`:
    /// with `taa` at default the block keeps the title's value (nothing of
    /// ours goes in); an explicit 0, 1 or 2 is written over it. Either way
    /// the title's value is read first. Tests that install [`super::STATE`]
    /// share a serialization lock.
    #[test]
    fn taa_at_default_leaves_the_titles_value_untouched() {
        let _serial = test_state_lock();
        let taa = SETTINGS
            .iter()
            .find(|s| s.key == "taa")
            .expect("setting exists");
        let values: Vec<f64> = taa.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, [0.0, 1.0, 2.0]);
        // Non-zero title value (`1` or `2` depending on profile).
        const TITLE: f64 = 2.0;
        // With `taa` at `pick`: the block's `taa` after the apply, and the
        // title's value as read.
        let apply = |pick: Pick| {
            *state() = Some(State {
                path: PathBuf::new(),
                file: file::File::parse(""),
                opts: vec![Opt {
                    def: taa,
                    wanted: pick,
                    running: pick,
                    queued: None,
                    title: None,
                    env: None,
                }],
                menu: menu::Menu::default(),
                manager: None,
                live: false,
                applied: false,
            });
            let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
            let block = copy.as_mut_ptr().cast::<u8>();
            // SAFETY: our copy, BLOCK_SIZE bytes, on this thread only.
            let after = unsafe {
                put(block, taa.target, TITLE);
                applying(block);
                get(block, taa.target)
            };
            let title = state().take().and_then(|s| s.opts[0].title);
            (after, title)
        };
        assert_eq!(apply(None), (Some(TITLE), Some(TITLE)));
        for (i, c) in taa.choices.iter().enumerate() {
            assert_eq!(
                apply(Some(Selection::Preset(i))),
                (Some(c.value), Some(TITLE)),
                "taa {}",
                c.text
            );
        }
    }
}

#[cfg(test)]
mod encoding_regressions {
    use super::*;
    pub(in crate::settings) fn utf16(text: &str, little: bool) -> Vec<u8> {
        let mut bytes = if little {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        for unit in text.encode_utf16() {
            bytes.extend(if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        bytes
    }
    #[test]
    fn supported_encodings_round_trip_unicode_and_reject_malformed_input() {
        let text = "; 语言 🎮\nlanguage = it\n";
        for bytes in [
            text.as_bytes().to_vec(),
            [b"\xef\xbb\xbf".as_slice(), text.as_bytes()].concat(),
            utf16(text, true),
            utf16(text, false),
        ] {
            assert_eq!(decode_text_strict(&bytes).unwrap(), text);
        }
        for bytes in [
            &[0xff][..],
            &[0xff, 0xfe, 0][..],
            &[0xfe, 0xff, 0xd8, 0][..],
        ] {
            assert!(decode_text_strict(bytes).is_err());
        }
    }
    #[test]
    fn saving_utf16_checks_decoded_snapshot_and_cleans_rejected_staging() {
        let root = std::env::temp_dir().join(format!("zlarp-encoding-save-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        let before = "; 保留\nlanguage = ru\n";
        let after = "; 保留\nlanguage = it\n";
        for little in [false, true] {
            std::fs::write(&path, utf16(before, little)).unwrap();
            save_checked(&path, after, Some(before)).unwrap();
            assert_eq!(read_text_strict(&path).unwrap(), after);
        }
        assert_eq!(
            save_checked(&path, before, Some(before))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(read_text_strict(&path).unwrap(), after);
        assert!(!path.with_extension("ini.new").exists());
        std::fs::write(&path, [0xff, 0xfe, 0]).unwrap();
        assert!(save_checked(&path, after, Some(before)).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0]);
        assert!(!path.with_extension("ini.new").exists());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn language_runtime_indices_match_every_menu_choice() {
        let def = SETTINGS
            .iter()
            .find(|s| s.target == Target::Language)
            .unwrap();
        assert_eq!(def.choices.len(), LANG_TAGS.len());
        for (i, choice) in def.choices.iter().enumerate() {
            assert_eq!(choice.text, LANG_TAGS[i]);
            assert_eq!(choice.value, i as f64);
        }
    }
    #[test]
    fn menu_and_preset_save_utf16_without_losing_comments_or_backups() {
        let root = std::env::temp_dir().join(format!("zlarp-encoding-menu-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        let before = "; 用户注释\nupscaler_mode = quality\ntexture_detail = default\n";
        std::fs::write(&path, utf16(before, true)).unwrap();
        let mut state = preset::tests::state_for(path.clone(), before);
        let i = state
            .opts
            .iter()
            .position(|o| o.def.key == "upscaler_mode")
            .unwrap();
        let balanced = parse(state.opts[i].def, "balanced").unwrap();
        menu::change(&mut state, i, balanced);
        assert_eq!(state.file.get("upscaler_mode"), Some("balanced"));
        assert!(read_text_strict(&path).unwrap().contains("用户注释"));
        let fresh = state.file.text();
        std::fs::write(&path, utf16(&fresh, false)).unwrap();
        preset::set(&mut state, true);
        assert_eq!(
            state.file.get("performance_backup_upscaler_mode"),
            Some("balanced")
        );
        preset::set(&mut state, false);
        assert_eq!(state.file.get("upscaler_mode"), Some("balanced"));
        assert!(!preset::active(&state.file));
        let wanted = state.opts[i].wanted;
        std::fs::write(&path, [0xff, 0xfe, 0]).unwrap();
        let quality = parse(state.opts[i].def, "quality").unwrap();
        menu::change(&mut state, i, quality);
        preset::set(&mut state, true);
        assert_eq!(state.opts[i].wanted, wanted);
        assert!(!preset::active(&state.file));
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0]);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

#[cfg(test)]
mod hdr_regressions {
    use super::*;
    #[test]
    fn hdr_custom_nits_round_trip_and_reject_nonfinite_values() {
        for (key, value) in [("hdr_paper_white", "203.5"), ("hdr_peak_nits", "1450")] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            let selection = parse(def, value).unwrap().unwrap();
            assert_eq!(selection.text(def), value);
            assert_eq!(parse(def, &selection.text(def)), Some(Some(selection)));
            for invalid in ["NaN", "inf", "-inf", "garbage"] {
                assert!(parse(def, invalid).is_none());
            }
        }
    }
    #[test]
    fn hdr_nits_limits_match_output_and_paper_white_is_live() {
        assert_eq!(hdr_nits(Target::HdrPaperWhite, "1"), Some(80.0));
        assert_eq!(hdr_nits(Target::HdrPaperWhite, "9999"), Some(500.0));
        assert_eq!(hdr_nits(Target::HdrPeakNits, "1"), Some(200.0));
        assert_eq!(hdr_nits(Target::HdrPeakNits, "99999"), Some(10000.0));
        for key in ["hdr", "hdr_paper_white", "hdr_peak_nits"] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            if key == "hdr_paper_white" {
                assert!(matches!(def.when, When::Now));
            } else {
                assert!(matches!(def.when, When::Start(_)));
            }
        }
    }
}
