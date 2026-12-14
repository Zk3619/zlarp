//! Panels of text the layer draws over the frame it presents: the settings
//! menu (`larp_hle::settings`) in the middle, the performance panel
//! ([`perf`]) in the top left corner, and the pipelines' progress
//! (`crate::pipeline`) in the middle of the top, each shown and hidden on
//! its own.
//! Drawn on the host side, at the output size, after the title's frame is
//! copied into the swap chain's buffer.
//!
//! A panel is opaque. It is drawn into pixels on the processor once per
//! change of its content, into an upload buffer of its own, and each
//! present while it shows copies that buffer into the back buffer
//! (`CopyTextureRegion`), on either path a picture reaches the swap chain
//! by (`Host::present`, and frame generation's own presents). With none
//! shown, the present reads one flag and nothing else is done; nothing runs
//! on the recording threads.

mod font;
mod painted;
pub mod panels;
pub mod perf;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

/// The colour of a span of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Heading,
    Text,
    Dim,
    /// A value as it stands.
    Value,
    /// A value fixed elsewhere (by the environment).
    Fixed,
    /// "Takes effect at once".
    Now,
    /// "Takes effect at the next start".
    Later,
    /// A colour of its own (the performance panel's memory pools).
    Rgb([u8; 3]),
}

/// What a row is, which sets its height and its background.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Band {
    Plain,
    /// The panel's title row.
    Title,
    /// The row the cursor is on.
    Selected,
    /// A thin row with a line across.
    Rule,
    /// A bar graph across the row, oldest bar first, the newest against
    /// the right margin: each bar's height (255 the row's) and colour.
    /// Its spans are not drawn.
    Bars(Vec<(u8, Tone)>),
    /// A row of two lines' height whose first span is drawn at twice the
    /// size (each of its characters takes two columns); the other spans
    /// stand on its baseline.
    Head,
    /// A thin bar across the row, `thick` pixels high before scaling, a
    /// pixel below the row's top: a dim track, the parts laid on it from
    /// the left (each's length in 65,535ths of the track, and its colour),
    /// and a light mark across the row's height at `mark` (the same
    /// scale). The row is three pixels higher than the bar. Its spans are
    /// not drawn.
    Meter {
        parts: Vec<(u16, [u8; 3])>,
        mark: Option<u16>,
        thick: u8,
    },
}

/// Text at a column of the panel's grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub column: u16,
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub band: Band,
    pub spans: Vec<Span>,
}

/// A panel: rows of spans on a grid `columns` characters wide (what is
/// past the edge is cut).
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub columns: u16,
    pub rows: Vec<Row>,
}

/// The columns kept clear between a row's left text and a value held
/// against its right edge, by [`Panel::fit`].
const FIT_GAP: u16 = 2;

impl Panel {
    /// Widens the panel to what its rows need, at least `least` columns, and
    /// moves every span held against the right edge (its last column the
    /// edge's) out with it. A row needs a span that ends past the edge, and
    /// a value at the edge [`FIT_GAP`] columns clear of the text before it.
    /// The panels lay their values against a width their English labels fit
    /// in; translated labels run longer ("não nomeada por nenhum pool" is 27
    /// columns of a 30-column panel), and a fixed width drew them under their
    /// values. A head row's first span takes two columns a character.
    pub fn fit(mut self, least: u16) -> Self {
        let edge = self.columns;
        let width = |row: &Row, i: usize| {
            let big = if row.band == Band::Head && i == 0 {
                2
            } else {
                1
            };
            larp_core::i18n::display_width(&row.spans[i].text) as u16 * big
        };
        let mut wanted = edge.max(least);
        for row in &self.rows {
            if matches!(row.band, Band::Bars(_) | Band::Meter { .. } | Band::Rule) {
                continue;
            }
            let mut spans: Vec<(u16, u16)> = (0..row.spans.len())
                .map(|i| (row.spans[i].column, row.spans[i].column + width(row, i)))
                .collect();
            spans.sort_unstable();
            let mut reach = 0u16;
            for (start, end) in spans {
                if end == edge && start > 0 && reach > 0 {
                    // Moved out by what it lacks, it ends that far past the edge.
                    wanted = wanted.max(edge + (reach + FIT_GAP).saturating_sub(start));
                } else {
                    wanted = wanted.max(end);
                }
                reach = reach.max(end);
            }
        }
        let moved = wanted - edge;
        if moved > 0 {
            for row in &mut self.rows {
                for i in 0..row.spans.len() {
                    if row.spans[i].column + width(row, i) == edge && row.spans[i].column > 0 {
                        row.spans[i].column += moved;
                    }
                }
            }
        }
        self.columns = wanted;
        self
    }
}

/// A place a panel is drawn at, each with a panel of its own: the middle
/// of the output (the menu's, [`show`]), its top left corner
/// ([`show_in_corner`]) and the middle of its top ([`show_at_top`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Middle = 0,
    Corner = 1,
    Top = 2,
    /// A full-frame picture under the other panels (nametags, chat, map marks).
    Frame = 3,
    /// Speech text over the bottom of the game image.
    Caption = 4,
    /// Landmark matched game dialogue, kept separate from narration: the
    /// lower subtitle band.
    Subtitle = 5,
    /// The upper subtitle band (police traffic by default).
    SubtitleTop = 6,
    /// A vertically centred lyric list against the left edge.
    LyricsLeft = 7,
    /// A vertically centred lyric list against the right edge.
    LyricsRight = 8,
}

/// Frame first, then captions, so menus and diagnostics stay readable.
const PLACES: [Place; 9] = [
    Place::Frame,
    Place::Caption,
    Place::Subtitle,
    Place::SubtitleTop,
    Place::LyricsLeft,
    Place::LyricsRight,
    Place::Middle,
    Place::Corner,
    Place::Top,
];

/// A place's panel: whether it shows, and the panel with its number (one
/// more at each show, over all places).
struct Slot {
    shown: AtomicBool,
    panel: Mutex<Option<(u64, Content)>>,
}

/// Paints a picture for an output `width` x `height`: its size and its
/// pixels (RGBA in display values, rows top to bottom; the alpha is how
/// solid each pixel is over the frame), or none if it does not fit.
pub type Painter =
    std::sync::Arc<dyn Fn(u32, u32) -> Option<(u32, u32, Vec<[u8; 4]>)> + Send + Sync>;

/// What a place shows: a panel of text, or a picture painted by its owner.
#[derive(Clone)]
enum Content {
    Panel(Panel),
    Painted(Painter),
}

static SLOTS: [Slot; 9] = [const {
    Slot {
        shown: AtomicBool::new(false),
        panel: Mutex::new(None),
    }
}; 9];
/// Whether any panel shows: the one thing the present reads while none does.
static SHOWN: AtomicBool = AtomicBool::new(false);
/// Held while a place's flag and [`SHOWN`] change together, so that one
/// place hiding does not clear [`SHOWN`] while the other is being shown.
static CHANGING: Mutex<()> = Mutex::new(());
static NUMBER: AtomicU64 = AtomicU64::new(0);

fn put(place: Place, panel: Panel) -> u64 {
    put_content(place, Content::Panel(panel))
}

fn put_content(place: Place, panel: Content) -> u64 {
    let slot = &SLOTS[place as usize];
    let number = NUMBER.fetch_add(1, Ordering::Relaxed) + 1;
    *slot.panel.lock().unwrap_or_else(|e| e.into_inner()) = Some((number, panel));
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    slot.shown.store(true, Ordering::Release);
    SHOWN.store(true, Ordering::Release);
    number
}

fn take_away(place: Place) {
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    SLOTS[place as usize].shown.store(false, Ordering::Release);
    SHOWN.store(
        SLOTS.iter().any(|s| s.shown.load(Ordering::Acquire)),
        Ordering::Release,
    );
}

/// Where the classic middle panel's rows landed in the framebuffer. The host
/// uses this to hit-test mouse messages against the drawn F10 panel; it is a
/// snapshot of the last painting, refreshed whenever the panel or the output
/// changes and cleared when the middle panel goes away.
#[derive(Clone, Debug, Default)]
pub struct MiddleGeometry {
    /// Back-buffer size the rectangles are measured in.
    pub frame: (u32, u32),
    /// The panel's `(left, top, right, bottom)` in framebuffer pixels.
    pub rect: (i32, i32, i32, i32),
    /// Each drawn row's `(top, bottom)`, in the panel's row order.
    pub rows: Vec<(i32, i32)>,
}

static MIDDLE_GEOMETRY: Mutex<Option<MiddleGeometry>> = Mutex::new(None);

/// The last painted classic middle panel's geometry, if one is showing.
pub fn middle_geometry() -> Option<MiddleGeometry> {
    MIDDLE_GEOMETRY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

fn set_middle_geometry(geometry: Option<MiddleGeometry>) {
    *MIDDLE_GEOMETRY.lock().unwrap_or_else(|e| e.into_inner()) = geometry;
}

/// Shows `panel` in the middle from the next present on, in place of the
/// one shown there.
pub fn show(panel: Panel) {
    put(Place::Middle, panel);
}

/// Shows in the middle, from the next present on, the picture `painter`
/// paints for the output (called again on each show and output change).
pub fn show_painted(painter: Painter) {
    put_content(Place::Middle, Content::Painted(painter));
    // A painted panel supplies its own hit geometry (the new settings look).
    set_middle_geometry(None);
}

/// Shows a full-frame picture under the menus, blended by each pixel's alpha.
/// The painter is given the back-buffer size and returns that many RGBA pixels,
/// or nothing to leave the previous picture up.
pub fn show_frame(painter: Painter) {
    put_content(Place::Frame, Content::Painted(painter));
}

/// Shows speech text over the lower center of the game image for a
/// text-length-based interval. Expiry is tied to the caption number so an
/// older timer cannot hide a newer utterance.
pub fn show_narration_caption(text: impl Into<String>) {
    let text = text.into();
    if text.trim().is_empty() {
        return;
    }
    let caption = text.clone();
    let painter: Painter =
        std::sync::Arc::new(move |width, height| caption_picture(&caption, width, height));
    let number = put_content(Place::Caption, Content::Painted(painter));
    let duration = caption_duration(text.chars().count());
    std::thread::spawn(move || {
        std::thread::sleep(duration);
        hide_caption_if(number);
    });
}

/// Sets the active localization subtitle independently of game narration.
/// The caller updates this only when the active cue changes.
pub fn set_game_subtitle(text: Option<String>) {
    match text.filter(|text| !text.trim().is_empty()) {
        Some(text) => {
            set_game_subtitle_zone(SubtitleZone::Bottom, vec![SubtitleBlock::plain(text)]);
        }
        None => clear_game_subtitle_zone(SubtitleZone::Bottom),
    }
}

/// Which single line a cue shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleText {
    /// The translation the resource pack was opened with.
    Translation,
    /// The untranslated original.
    Original,
}

/// Where a subtitle band or lyric list is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubtitleZone {
    #[default]
    Bottom,
    Top,
    LyricsLeft,
    LyricsRight,
}

/// Text alignment inside a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// How song lyrics are presented. The list is a side band; the duo and
/// single forms occupy one of the two horizontal subtitle bands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LyricsStyle {
    Scroll,
    DuoSplit,
    DuoCenter,
    Single,
}

/// Veyra's source-label palette. A speaker label takes one of these, so the
/// colour of a "路人A：" or "电台：" prefix is the one the game subtitles
/// already use in Veyra.
pub mod speaker_color {
    pub const PASSERBY: [u8; 3] = [0xF7, 0xE6, 0xA5];
    pub const RADIO: [u8; 3] = [0xF3, 0x8D, 0xBD];
    pub const MUSIC: [u8; 3] = [0xC6, 0xA7, 0xEB];
    pub const DISPATCHER: [u8; 3] = [0xE9, 0xE0, 0xC6];
    pub const OFFICER: [u8; 3] = [0x91, 0xB6, 0xDF];
    pub const SWAT: [u8; 3] = [0xAF, 0xC4, 0x9B];
    pub const AIR: [u8; 3] = [0x7F, 0xC7, 0xD0];
    pub const AIR_UNIT: [u8; 3] = [0x96, 0xCE, 0xDB];
    /// The order a randomly labelled passer-by picks from.
    pub const PASSERBY_PALETTE: [[u8; 3]; 8] = [
        PASSERBY,
        RADIO,
        OFFICER,
        DISPATCHER,
        AIR,
        SWAT,
        AIR_UNIT,
        MUSIC,
    ];
}

/// One bit per speaker category whose label may be drawn.
pub const SPEAKER_PASSERBY: u16 = 1 << 0;
pub const SPEAKER_POLICE: u16 = 1 << 1;
pub const SPEAKER_SWAT: u16 = 1 << 2;
pub const SPEAKER_AIR: u16 = 1 << 3;
pub const SPEAKER_RADIO: u16 = 1 << 4;
pub const SPEAKER_MUSIC: u16 = 1 << 5;
pub const SPEAKER_ALL: u16 = (1 << 6) - 1;

/// How game subtitles are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSubtitleLook {
    /// Which line a cue shows on its own.
    pub single: SubtitleText,
    /// Show the untranslated original below that line too.
    pub bilingual: bool,
    /// A dark plate behind the lines; off draws the text alone.
    pub background: bool,
    /// The plate's opacity, 0 to 1.
    pub background_opacity: f32,
    /// Categories that get a coloured speaker label.
    pub speakers: u16,
    /// Draw the upper subtitle band at all.
    pub top_zone: bool,
    /// The upper band carries police traffic only.
    pub top_police_only: bool,
    /// Band margins, as fractions of screen height (sides: screen width).
    pub top_margin: f32,
    pub bottom_margin: f32,
    /// Band heights, as fractions of screen height.
    pub top_height: f32,
    pub bottom_height: f32,
    /// A side lyric list: its edge, or off.
    pub lyrics_side: Option<SubtitleZone>,
    pub lyrics_style: LyricsStyle,
    pub lyrics_align: TextAlign,
    /// Which horizontal band the duo/single lyric forms use.
    pub lyrics_fixed: SubtitleZone,
    /// Fill the current lyric line as its cue plays.
    pub karaoke: bool,
}

impl Default for GameSubtitleLook {
    fn default() -> Self {
        Self {
            single: SubtitleText::Translation,
            bilingual: false,
            background: true,
            // The plate the subtitles have always used: 220 of 255.
            background_opacity: 220.0 / 255.0,
            speakers: SPEAKER_ALL,
            top_zone: false,
            top_police_only: true,
            top_margin: 0.04,
            bottom_margin: 0.04,
            top_height: 0.18,
            bottom_height: 0.18,
            lyrics_side: None,
            lyrics_style: LyricsStyle::Scroll,
            lyrics_align: TextAlign::Center,
            lyrics_fixed: SubtitleZone::Bottom,
            karaoke: true,
        }
    }
}

static SUBTITLE_LOOK: Mutex<GameSubtitleLook> = Mutex::new(GameSubtitleLook {
    single: SubtitleText::Translation,
    bilingual: false,
    background: true,
    background_opacity: 220.0 / 255.0,
    speakers: SPEAKER_ALL,
    top_zone: false,
    top_police_only: true,
    top_margin: 0.04,
    bottom_margin: 0.04,
    top_height: 0.18,
    bottom_height: 0.18,
    lyrics_side: None,
    lyrics_style: LyricsStyle::Scroll,
    lyrics_align: TextAlign::Center,
    lyrics_fixed: SubtitleZone::Bottom,
    karaoke: true,
});

/// One coloured run of a subtitle line. A speaker label is its own run so
/// it keeps Veyra's label colour while the line stays white.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubtitleSpan {
    pub text: String,
    /// RGB of the run; white by default when left at zero.
    pub color: [u8; 3],
}

impl SubtitleSpan {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: [255, 255, 255],
        }
    }
}

/// One line of a subtitle band. `scale` grows the current lyric line, and
/// `progress` (0 to 1, negative for no fill) drives the karaoke sweep.
#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleBlock {
    pub spans: Vec<SubtitleSpan>,
    pub align: Option<TextAlign>,
    pub scale: f32,
    pub progress: f32,
}

impl Default for SubtitleBlock {
    fn default() -> Self {
        Self {
            spans: Vec::new(),
            align: None,
            scale: 1.0,
            progress: -1.0,
        }
    }
}

impl SubtitleBlock {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            spans: vec![SubtitleSpan::plain(text)],
            ..Self::default()
        }
    }
}

/// The last content of each band, so an F10 look change repaints what is up
/// instead of waiting for the next cue.
static LAST_ZONES: Mutex<[Vec<SubtitleBlock>; 4]> =
    Mutex::new([Vec::new(), Vec::new(), Vec::new(), Vec::new()]);

fn zone_index(zone: SubtitleZone) -> usize {
    match zone {
        SubtitleZone::Bottom => 0,
        SubtitleZone::Top => 1,
        SubtitleZone::LyricsLeft => 2,
        SubtitleZone::LyricsRight => 3,
    }
}

fn zone_place(zone: SubtitleZone) -> Place {
    match zone {
        SubtitleZone::Bottom => Place::Subtitle,
        SubtitleZone::Top => Place::SubtitleTop,
        SubtitleZone::LyricsLeft => Place::LyricsLeft,
        SubtitleZone::LyricsRight => Place::LyricsRight,
    }
}

/// How game subtitles are drawn now.
pub fn game_subtitle_look() -> GameSubtitleLook {
    *SUBTITLE_LOOK
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

/// Changes how game subtitles are drawn and repaints what is showing.
pub fn set_game_subtitle_look(look: GameSubtitleLook) {
    let look = GameSubtitleLook {
        background_opacity: if look.background_opacity.is_finite() {
            look.background_opacity.clamp(0.0, 1.0)
        } else {
            1.0
        },
        top_margin: look.top_margin.clamp(0.0, 0.2),
        bottom_margin: look.bottom_margin.clamp(0.0, 0.2),
        top_height: look.top_height.clamp(0.05, 0.35),
        bottom_height: look.bottom_height.clamp(0.05, 0.35),
        ..look
    };
    let mut held = SUBTITLE_LOOK
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if *held == look {
        return;
    }
    *held = look;
    drop(held);
    let zones = LAST_ZONES
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    for (index, blocks) in zones.iter().enumerate() {
        let zone = match index {
            0 => SubtitleZone::Bottom,
            1 => SubtitleZone::Top,
            2 => SubtitleZone::LyricsLeft,
            _ => SubtitleZone::LyricsRight,
        };
        repaint_zone(zone, blocks);
    }
}

/// Draws `blocks` into `zone`. An empty list clears the band.
pub fn set_game_subtitle_zone(zone: SubtitleZone, blocks: Vec<SubtitleBlock>) {
    {
        let mut held = LAST_ZONES
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        held[zone_index(zone)] = blocks.clone();
    }
    repaint_zone(zone, &blocks);
}

/// Clears one band without touching the others.
pub fn clear_game_subtitle_zone(zone: SubtitleZone) {
    set_game_subtitle_zone(zone, Vec::new());
}

fn repaint_zone(zone: SubtitleZone, blocks: &[SubtitleBlock]) {
    if blocks.is_empty() {
        take_away(zone_place(zone));
        return;
    }
    let blocks = blocks.to_vec();
    let painter: Painter = std::sync::Arc::new(move |width, height| {
        blocks_picture(&blocks, width, height, zone)
    });
    put_content(zone_place(zone), Content::Painted(painter));
}

/// Which single line a cue shows.
pub fn set_game_subtitle_single(single: SubtitleText) {
    set_game_subtitle_look(GameSubtitleLook {
        single,
        ..game_subtitle_look()
    });
}

/// Whether the untranslated original is shown above the chosen line.
pub fn set_game_subtitle_bilingual(on: bool) {
    set_game_subtitle_look(GameSubtitleLook {
        bilingual: on,
        ..game_subtitle_look()
    });
}

/// Whether a dark plate is drawn behind game subtitles.
pub fn set_game_subtitle_background(on: bool) {
    set_game_subtitle_look(GameSubtitleLook {
        background: on,
        ..game_subtitle_look()
    });
}

/// The plate's opacity, 0 to 1.
pub fn set_game_subtitle_background_opacity(opacity: f32) {
    set_game_subtitle_look(GameSubtitleLook {
        background_opacity: opacity,
        ..game_subtitle_look()
    });
}

/// Enables or disables one speaker-label category.
pub fn set_game_subtitle_speaker(category: u16, on: bool) {
    let mut speakers = game_subtitle_look().speakers;
    if on {
        speakers |= category;
    } else {
        speakers &= !category;
    }
    set_game_subtitle_look(GameSubtitleLook {
        speakers,
        ..game_subtitle_look()
    });
}

/// Whether the upper subtitle band is drawn.
pub fn set_game_subtitle_top_zone(on: bool) {
    set_game_subtitle_look(GameSubtitleLook {
        top_zone: on,
        ..game_subtitle_look()
    });
    if !on {
        clear_game_subtitle_zone(SubtitleZone::Top);
    }
}

/// Whether the upper band filters to police traffic only.
pub fn set_game_subtitle_top_police_only(on: bool) {
    set_game_subtitle_look(GameSubtitleLook {
        top_police_only: on,
        ..game_subtitle_look()
    });
}

/// Sets all four band margins and heights at once, already clamped so the
/// two horizontal bands cannot overlap and the middle of the screen stays
/// clear: at least 28% of the height between them.
pub fn set_game_subtitle_geometry(
    top_margin: f32,
    bottom_margin: f32,
    top_height: f32,
    bottom_height: f32,
) {
    set_game_subtitle_look(GameSubtitleLook {
        top_margin,
        bottom_margin,
        top_height,
        bottom_height,
        ..game_subtitle_look()
    });
}

/// Effective height of a band in pixels, with the overlap guard applied.
/// The upper and lower bands together may use at most 64% of the height,
/// leaving at least 28% of the picture clear between them.
pub fn subtitle_band_height(zone: SubtitleZone, screen_height: u32) -> u32 {
    let look = game_subtitle_look();
    let total = screen_height as f32;
    let wanted_top = (look.top_height * total).round().max(1.0);
    let wanted_bottom = (look.bottom_height * total).round().max(1.0);
    let room = (total - (look.top_margin + look.bottom_margin) * total - total * 0.28).max(0.0);
    let scale = if wanted_top + wanted_bottom > room {
        room / (wanted_top + wanted_bottom)
    } else {
        1.0
    };
    let height = match zone {
        SubtitleZone::Top => wanted_top * scale,
        SubtitleZone::Bottom => wanted_bottom * scale,
        SubtitleZone::LyricsLeft | SubtitleZone::LyricsRight => {
            (total * 0.45).min(total * 0.5)
        }
    };
    height.round().max(1.0) as u32
}

/// Side offset of a band in pixels.
pub fn subtitle_band_inset(zone: SubtitleZone, screen_width: u32, screen_height: u32) -> u32 {
    let look = game_subtitle_look();
    let (inset, of) = match zone {
        SubtitleZone::Top | SubtitleZone::Bottom => (
            look.top_margin.max(look.bottom_margin),
            screen_height,
        ),
        SubtitleZone::LyricsLeft | SubtitleZone::LyricsRight => (0.02, screen_width),
    };
    (inset * of as f32).round() as u32
}

fn caption_duration(characters: usize) -> Duration {
    Duration::from_millis((characters as u64).saturating_mul(75).clamp(2_500, 9_000))
}

fn hide_caption_if(number: u64) {
    let current = SLOTS[Place::Caption as usize]
        .panel
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|(current, _)| *current == number);
    if current {
        take_away(Place::Caption);
    }
}

fn caption_picture(text: &str, width: u32, height: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if width < 160 || height < 120 {
        return None;
    }

    let font_px = (height as f32 / 34.0).clamp(20.0, 42.0);
    let line_height = (font_px * 1.4).ceil() as u32;
    let padding_x = (font_px * 0.65).ceil() as u32;
    let padding_y = (font_px * 0.35).ceil() as u32;
    let max_width = (width * 9 / 10).min(1_600);
    let text_width = max_width.saturating_sub(padding_x * 2).max(1);
    // A cue is usually one line of source and one of translation; both may wrap,
    // so keep room for the pair before falling back to an ellipsis.
    let max_lines = ((height / 5) / line_height).clamp(1, 6) as usize;

    let mut lines = Vec::new();
    let mut truncated = false;
    for paragraph in text.split('\n') {
        if lines.len() >= max_lines {
            truncated = true;
            break;
        }
        wrap_paragraph(
            paragraph,
            font_px,
            text_width,
            max_lines - lines.len(),
            &mut lines,
            &mut truncated,
        );
        if truncated {
            break;
        }
    }
    if lines.is_empty() {
        return None;
    }
    if truncated {
        if let Some(last) = lines.last_mut() {
            last.push('…');
        }
    }

    let masks: Vec<_> = lines
        .iter()
        .map(|line| line_coverage(line, font_px))
        .collect();
    let content_width = masks.iter().map(|(w, _, _)| *w).max().unwrap_or(0);
    let picture_width = (content_width + padding_x * 2).min(width);
    let picture_height = masks.len() as u32 * line_height + padding_y * 2;
    if picture_width == 0 || picture_height > height {
        return None;
    }

    let look = game_subtitle_look();
    let plate = if look.background {
        (look.background_opacity.clamp(0.0, 1.0) * 255.0).round() as u8
    } else {
        0
    };
    let mut pixels = vec![[9, 13, 19, plate]; (picture_width * picture_height) as usize];
    for (index, (mask_width, mask_height, coverage)) in masks.iter().enumerate() {
        let x0 = (picture_width.saturating_sub(*mask_width)) / 2;
        let y0 = padding_y + index as u32 * line_height;
        for y in 0..*mask_height {
            let row = y0 + y;
            if row >= picture_height {
                break;
            }
            for x in 0..*mask_width {
                let column = x0 + x;
                if column >= picture_width {
                    break;
                }
                let alpha = coverage[(y * mask_width + x) as usize];
                if alpha != 0 {
                    let at = (row * picture_width + column) as usize;
                    pixels[at] = [255, 255, 255, alpha];
                }
            }
        }
    }
    Some((picture_width, picture_height, pixels))
}

/// Paints one band's blocks: coloured speaker runs, per-line alignment and
/// scale, and an optional karaoke sweep on the current lyric line.
fn blocks_picture(
    blocks: &[SubtitleBlock],
    width: u32,
    height: u32,
    zone: SubtitleZone,
) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if width < 160 || height < 120 || blocks.is_empty() {
        return None;
    }
    let look = game_subtitle_look();
    let side = matches!(zone, SubtitleZone::LyricsLeft | SubtitleZone::LyricsRight);
    let inset = subtitle_band_inset(zone, width, height);
    let band_h = subtitle_band_height(zone, height);
    let band_w = if side {
        (width * 24 / 100).min(width.saturating_sub(inset * 2)).max(96)
    } else {
        (width * 88 / 100).min(width)
    };
    let base_font = (if side {
        height as f32 / 42.0
    } else {
        band_h as f32 / 5.0
    })
    .clamp(15.0, 40.0);
    let padding_x = (base_font * 0.6).ceil() as u32;
    let padding_y = (base_font * 0.28).ceil() as u32;

    // Break spans at newlines so bilingual cues and old callers still work.
    let mut rows: Vec<(Vec<(u32, u32, Vec<u8>, [u8; 3])>, f32, TextAlign)> = Vec::new();
    for block in blocks {
        let mut lines: Vec<Vec<SubtitleSpan>> = vec![Vec::new()];
        for span in &block.spans {
            for (index, part) in span.text.split('\n').enumerate() {
                if index > 0 {
                    lines.push(Vec::new());
                }
                if !part.is_empty() {
                    lines
                        .last_mut()
                        .expect("a line")
                        .push(SubtitleSpan {
                            text: part.to_owned(),
                            color: span.color,
                        });
                }
            }
        }
        let font = (base_font * block.scale.clamp(0.6, 1.8)).clamp(12.0, 60.0);
        let align = if side {
            block.align.unwrap_or(look.lyrics_align)
        } else {
            block.align.unwrap_or(TextAlign::Center)
        };
        let sweeping = look.karaoke && (0.0..1.0).contains(&block.progress);
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let mut pieces = Vec::new();
            if sweeping {
                // Per-character masks give an even sweep across CJK and Latin.
                let mut chars = Vec::new();
                for span in &line {
                    for c in span.text.chars() {
                        let (w, h, mask) = line_coverage(&c.to_string(), font);
                        chars.push((w, h, mask, span.color));
                    }
                }
                let total: u32 = chars.iter().map(|c| c.0).sum();
                let cut = (total as f32 * block.progress).round() as u32;
                let mut at = 0u32;
                for (w, h, mask, color) in chars {
                    let painted = if at + w / 2 < cut {
                        speaker_color::PASSERBY
                    } else if color == [0, 0, 0] {
                        [255, 255, 255]
                    } else {
                        color
                    };
                    pieces.push((w, h, mask, painted));
                    at += w;
                }
            } else {
                for span in &line {
                    let (w, h, mask) = line_coverage(&span.text, font);
                    let color = if span.color == [0, 0, 0] {
                        [255, 255, 255]
                    } else {
                        span.color
                    };
                    pieces.push((w, h, mask, color));
                }
            }
            if !pieces.is_empty() {
                rows.push((pieces, font, align));
            }
        }
    }
    if rows.is_empty() {
        return None;
    }

    let line_height = (base_font * 1.32).ceil() as u32;
    let max_rows = (band_h / line_height.max(1)).clamp(1, 10) as usize;
    let truncated = rows.len() > max_rows;
    rows.truncate(max_rows);
    if truncated && !rows.is_empty() {
        let font = rows.last().expect("a row").1;
        let (w, h, mask) = line_coverage("…", font);
        *rows.last_mut().expect("a row") =
            (vec![(w, h, mask, [255, 255, 255])], font, TextAlign::Center);
    }
    let cell_width = rows
        .iter()
        .map(|(pieces, _, _)| pieces.iter().map(|p| p.0).sum::<u32>())
        .max()
        .unwrap_or(0);

    let picture_width = if side {
        band_w
    } else {
        (cell_width + padding_x * 2).min(band_w).max(1)
    };
    let picture_height = (rows.len() as u32 * line_height + padding_y * 2).min(band_h);
    if picture_height == 0 {
        return None;
    }

    let plate = if look.background {
        (look.background_opacity.clamp(0.0, 1.0) * 255.0).round() as u8
    } else {
        0
    };
    let mut pixels = vec![[9, 13, 19, plate]; (picture_width * picture_height) as usize];
    for (index, (pieces, _, align)) in rows.iter().enumerate() {
        let width: u32 = pieces.iter().map(|p| p.0).sum();
        let x0 = match align {
            TextAlign::Left => 0,
            TextAlign::Center => picture_width.saturating_sub(width) / 2,
            TextAlign::Right => picture_width.saturating_sub(width),
        };
        let mut x = x0;
        let row_top = padding_y + index as u32 * line_height;
        for (piece_width, piece_height, mask, color) in pieces {
            for y in 0..*piece_height {
                let row = row_top + y;
                if row >= picture_height {
                    break;
                }
                for col in 0..*piece_width {
                    let at_x = x + col;
                    if at_x >= picture_width {
                        break;
                    }
                    let alpha = mask[(y * piece_width + col) as usize];
                    if alpha != 0 {
                        pixels[(row * picture_width + at_x) as usize] =
                            [color[0], color[1], color[2], alpha];
                    }
                }
            }
            x = x.saturating_add(*piece_width);
        }
    }
    Some((picture_width, picture_height, pixels))
}

/// Appends `paragraph` broken to fit `width`, into at most `room` lines. Latin
/// text breaks between words; CJK breaks between characters but never before
/// closing punctuation. Sets `truncated` when the paragraph does not fit.
fn wrap_paragraph(
    paragraph: &str,
    font_px: f32,
    width: u32,
    room: usize,
    out: &mut Vec<String>,
    truncated: &mut bool,
) {
    let paragraph = paragraph.trim_end();
    if paragraph.trim().is_empty() {
        out.push(String::new());
        return;
    }
    if room == 0 {
        *truncated = true;
        return;
    }
    let characters = paragraph.chars().collect::<Vec<_>>();
    let fits = |text: &str| line_coverage(text, font_px).0 <= width;
    if fits(paragraph) {
        out.push(paragraph.to_owned());
        return;
    }
    let mut start = 0usize;
    let mut used = 0usize;
    while start < characters.len() {
        if used >= room {
            *truncated = true;
            return;
        }
        // Largest prefix of the remainder that still fits.
        let mut low = start + 1;
        let mut high = characters.len();
        while low < high {
            let middle = (low + high).div_ceil(2);
            let candidate = characters[start..middle].iter().collect::<String>();
            if fits(&candidate) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let mut end = low;
        if end < characters.len() {
            // Prefer the last space inside the line so words are not split.
            if let Some(space) = characters[start..end]
                .iter()
                .rposition(|character| character.is_whitespace())
            {
                if space > 0 {
                    end = start + space + 1;
                }
            } else if let Some(space) = characters[end..]
                .iter()
                .position(|character| character.is_whitespace())
            {
                // Let a single long word finish when it only overhangs a little.
                let candidate = characters[start..end + space + 1].iter().collect::<String>();
                if line_coverage(&candidate, font_px).0 <= width + width / 16 {
                    end += space + 1;
                }
            }
            // Never leave closing punctuation alone at the start of the next line.
            while end > start + 1 && starts_with_closing(&characters[end]) {
                end -= 1;
            }
        }
        let line = characters[start..end]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_owned();
        if !line.is_empty() {
            out.push(line);
            used += 1;
        }
        start = end;
        while start < characters.len() && characters[start].is_whitespace() {
            start += 1;
        }
    }
}

/// Punctuation that must not open a line.
fn starts_with_closing(character: &char) -> bool {
    matches!(
        character,
        '，' | '。'
            | '、'
            | '；'
            | '：'
            | '？'
            | '！'
            | '）'
            | '】'
            | '》'
            | '」'
            | '』'
            | '…'
            | '·'
            | ','
            | '.'
            | ';'
            | ':'
            | '?'
            | '!'
            | ')'
            | ']'
    )
}

/// Shows no full-frame picture from the next present on.
pub fn hide_frame() {
    take_away(Place::Frame);
}

/// Coverage of a whole line in Verdana, the face the performance panel uses for words.
/// Falls back to the bitmap font when GDI has no face.
pub fn line_coverage(text: &str, px: f32) -> (u32, u32, Vec<u8>) {
    if let Some(mask) = painted::text_coverage(text, px) {
        return mask;
    }
    let px = px.round().clamp(12.0, 64.0) as u32;
    let mut width = 0u32;
    let mut rows: Vec<(u32, u32, Vec<u8>)> = Vec::new();
    let mut height = px;
    for c in text.chars() {
        let glyph = glyph_coverage(c, px);
        height = glyph.1;
        width += glyph.0 + 1;
        rows.push(glyph);
    }
    let mut mask = vec![0u8; (width.max(1) * height) as usize];
    let mut x = 0u32;
    for (gw, gh, glyph) in rows {
        for row in 0..gh.min(height) {
            for col in 0..gw {
                let cover = glyph[(row * gw + col) as usize];
                if cover > 0 {
                    mask[(row * width + x + col) as usize] = cover;
                }
            }
        }
        x += gw + 1;
    }
    (width.max(1), height, mask)
}

/// Coverage mask of `c` (`width` by `height`, row-major, 0..=255).
/// ASCII comes from the overlay's own font; other characters from GDI.
pub fn glyph_coverage(c: char, height: u32) -> (u32, u32, Vec<u8>) {
    let height = height.clamp(12, 64);
    let ascii = if c.is_ascii() && !c.is_control() {
        c
    } else if (c as u32) < 0x80 {
        '?'
    } else {
        c
    };
    if (ascii as u32) < 0x80 {
        let glyph = font::glyph(ascii);
        let src_h = glyph.len() as u32;
        let src_w = (font::WIDTH * 2) as u32;
        let width = (height * src_w / src_h).max(1);
        let mut mask = vec![0u8; (width * height) as usize];
        for y in 0..height {
            for x in 0..width {
                let sx = (x * src_w / width) as usize;
                let sy = (y * src_h / height) as usize;
                if glyph[sy][sx] {
                    mask[(y * width + x) as usize] = 255;
                }
            }
        }
        return (width, height, mask);
    }
    let width = height;
    font::rasterize_unicode(ascii, width, height, false)
        .filter(|mask| mask.len() == (width * height) as usize)
        .map(|mask| (width, height, mask))
        .unwrap_or_else(|| glyph_coverage('?', height))
}

/// Shows no panel in the middle from the next present on.
pub fn hide() {
    take_away(Place::Middle);
    set_middle_geometry(None);
}

/// Shows in the corner, from the next present on, the picture `painter` paints.
pub(crate) fn show_painted_in_corner(painter: Painter) {
    put_content(Place::Corner, Content::Painted(painter));
}

/// Shows `panel` in the top left corner from the next present on, in place
/// of the one shown there.
pub(crate) fn show_in_corner(panel: Panel) {
    put(Place::Corner, panel);
}

/// Shows no panel in the corner from the next present on.
pub(crate) fn hide_corner() {
    take_away(Place::Corner);
}

/// Shows `panel` in the middle of the top from the next present on, in
/// place of the one shown there; its number, for [`hide_top_if`].
pub(crate) fn show_at_top(panel: Panel) -> u64 {
    put(Place::Top, panel)
}

/// Shows no panel at the top if the one there is still the one
/// [`show_at_top`] numbered `number` (the memory watch's notice leaves
/// another top panel, such as pipeline progress, alone).
pub(crate) fn hide_top_if(number: u64) {
    let slot = &SLOTS[Place::Top as usize];
    if slot
        .panel
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|p| p.0 == number)
    {
        take_away(Place::Top);
    }
}

/// Shows no panel at the top from the next present on.
pub(crate) fn hide_top() {
    take_away(Place::Top);
}

/// Whether a panel is to be drawn.
pub(crate) fn shown() -> bool {
    SHOWN.load(Ordering::Acquire)
}

/// A cell of the grid before scaling: the smoothed glyph (10 x 18) and a
/// pixel of space on either side and below it.
const CELL_W: u32 = 12;
const GLYPH_H: u32 = 18;
/// Rows' heights before scaling, and the panel's margin.
const ROW_H: u32 = 26;
const TITLE_H: u32 = 34;
const RULE_H: u32 = 12;
const MARGIN: u32 = 20;

/// How a panel is drawn: the scale of its pixels, and its spacing before
/// scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    /// Pixels of the picture for one before scaling; need not be whole.
    scale: f32,
    /// Around the rows, and between the panel's sides and its text.
    margin: u32,
    /// A plain row's height.
    row: u32,
    /// A line around the panel.
    border: bool,
}

impl Look {
    /// The settings menu's, at a whole scale.
    fn menu(scale: u32) -> Look {
        Look {
            scale: scale as f32,
            margin: MARGIN,
            row: ROW_H,
            border: true,
        }
    }

    /// The corner panel's: closer set, with no line around it.
    fn corner(scale: f32) -> Look {
        Look {
            scale,
            margin: 12,
            row: 22,
            border: false,
        }
    }

    /// A length before scaling, in the picture's pixels.
    fn px(&self, v: u32) -> u32 {
        (v as f32 * self.scale).round() as u32
    }
}

const BACKGROUND: [u8; 3] = [16, 18, 24];
const BORDER: [u8; 3] = [58, 74, 102];
const TITLE_BAND: [u8; 3] = [26, 32, 46];
const SELECTED_BAND: [u8; 3] = [36, 54, 86];
const RULE: [u8; 3] = [46, 54, 70];
const MARK: [u8; 3] = [238, 241, 246];

fn tone(tone: Tone) -> [u8; 3] {
    match tone {
        Tone::Heading => [238, 241, 246],
        Tone::Text => [214, 220, 230],
        Tone::Dim => [128, 138, 152],
        Tone::Value => [146, 210, 255],
        Tone::Fixed => [228, 182, 100],
        Tone::Now => [132, 204, 148],
        Tone::Later => [212, 170, 112],
        Tone::Rgb(colour) => colour,
    }
}

fn row_height(band: &Band, look: &Look) -> u32 {
    match band {
        Band::Title => TITLE_H,
        Band::Rule => RULE_H,
        Band::Bars(_) | Band::Head => 2 * look.row,
        Band::Meter { thick, .. } => u32::from(*thick) + 3,
        Band::Plain | Band::Selected => look.row,
    }
}

/// Where the first row starts before scaling: a title row against the
/// border, any other a margin below it.
fn top(panel: &Panel, look: &Look) -> u32 {
    if panel.rows.first().is_some_and(|r| r.band == Band::Title) {
        1
    } else {
        look.margin
    }
}

/// The panel's size in pixels before scaling.
fn size(panel: &Panel, look: &Look) -> (u32, u32) {
    let width = 2 * look.margin + u32::from(panel.columns) * CELL_W;
    let height = top(panel, look)
        + look.margin
        + panel
            .rows
            .iter()
            .map(|r| row_height(&r.band, look))
            .sum::<u32>();
    (width, height)
}

/// The largest whole scale at which the menu's panel fits the output, from
/// one for each 1080 rows of it; 0 if it does not fit at 1.
fn scale(panel: &Panel, width: u32, height: u32) -> u32 {
    let (w, h) = size(panel, &Look::menu(1));
    let mut s = (height / 1080).max(1);
    while s > 0 && (w * s > width || h * s > height) {
        s -= 1;
    }
    s
}

/// Where the middle panel's rows sit in the framebuffer, after the panel's
/// own scale and the squeeze that cancels a non-16:9 window's stretch. The
/// maths mirrors `raster` and `squeeze` so the recorded boxes match the pixels
/// the present actually copies.
fn report_middle(
    panel: &Panel,
    s: u32,
    sq: (u32, u32),
    picture: &Picture,
    frame: (u32, u32),
) {
    let (fx, fy) = (sq.0 as f32 / 4096.0, sq.1 as f32 / 4096.0);
    let squeezed = |v: u32, f: f32| {
        ((v as f32 * f).round() as usize)
            .clamp(1, v.max(1) as usize) as u32
    };
    let (w, h) = (squeezed(picture.width, fx), squeezed(picture.height, fy));
    if frame.0 < w || frame.1 < h {
        set_middle_geometry(None);
        return;
    }
    let (ox, oy) = (((frame.0 - w) / 2) as i32, ((frame.1 - h) / 2) as i32);
    let look = Look::menu(s);
    let mut y = top(panel, &look);
    let rows = panel
        .rows
        .iter()
        .map(|row| {
            let rh = row_height(&row.band, &look);
            let y0 = oy + (((look.px(y) as f32) * fy).round() as i32).min(h as i32);
            y += rh;
            let y1 = oy + (((look.px(y) as f32) * fy).round() as i32).min(h as i32);
            (y0, y1)
        })
        .collect();
    set_middle_geometry(Some(MiddleGeometry {
        frame,
        rect: (ox, oy, ox + w as i32, oy + h as i32),
        rows,
    }));
}

/// A panel drawn: `width` x `height` pixels, RGB, rows top to bottom.
pub(crate) struct Picture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Vec<[u8; 3]>,
    /// A painted picture's own pixels with their alpha: blended over the
    /// frame where the pass for it can be made (`blend`).
    pub(crate) rgba: Option<Vec<[u8; 4]>>,
}

/// Draws `panel` as `look` has it. An edge is its place before scaling
/// times the look's scale, rounded to a pixel. A glyph's pixels are laid
/// over the picture by how much of each of the picture's they cover, so
/// text keeps its shape at a scale that is not whole; at a whole scale
/// every pixel is covered wholly or not at all.
fn raster(panel: &Panel, look: Look) -> Picture {
    let (w, h) = size(panel, &look);
    let px = |v: u32| look.px(v);
    let (width, height) = (px(w).max(1), px(h).max(1));
    let one = px(1).max(1);
    let mut pixels = vec![BACKGROUND; (width * height) as usize];
    let mut fill = |x0: u32, y0: u32, x1: u32, y1: u32, colour: [u8; 3]| {
        let (x0, x1) = (x0.min(width), x1.min(width));
        for y in y0..y1.min(height) {
            let row = (y * width) as usize;
            if x0 < x1 {
                pixels[row + x0 as usize..row + x1 as usize].fill(colour);
            }
        }
    };
    if look.border {
        fill(0, 0, width, one, BORDER);
        fill(0, height - one, width, height, BORDER);
        fill(0, 0, one, height, BORDER);
        fill(width - one, 0, width, height, BORDER);
    }
    let mut y = top(panel, &look);
    // Text, drawn once the bands are down: column, top before scaling, the
    // glyphs' size (1, or 2 for a head row's first span), text, colour.
    let mut texts: Vec<(u32, u32, u32, &str, [u8; 3])> = Vec::new();
    for row in &panel.rows {
        let rh = row_height(&row.band, &look);
        let (y0, y1) = (px(y), px(y + rh));
        match &row.band {
            Band::Title => fill(one, y0, width - one, y1, TITLE_BAND),
            Band::Selected => fill(
                px(look.margin / 2),
                y0,
                width - px(look.margin / 2),
                y1,
                SELECTED_BAND,
            ),
            Band::Rule => {
                let line = px(y + rh / 2);
                fill(
                    px(look.margin),
                    line,
                    width - px(look.margin),
                    line + one,
                    RULE,
                );
            }
            Band::Bars(bars) => {
                // A baseline, and the bars standing on it in slots of three
                // (two of bar, one of gap) before scaling.
                let (left, right) = (look.margin, w - look.margin);
                let base = y + rh - 1;
                fill(px(left), px(base), px(right), y1, RULE);
                let shown = bars.len().min(((right - left) / 3) as usize);
                let mut x = right - shown as u32 * 3;
                for &(tall, tone_of) in &bars[bars.len() - shown..] {
                    let bar = (u32::from(tall) * (rh - 2) / 255).max(u32::from(tall > 0));
                    fill(px(x), px(base - bar), px(x + 2), px(base), tone(tone_of));
                    x += 3;
                }
                y += rh;
                continue;
            }
            Band::Meter { parts, mark, thick } => {
                let (left, right) = (px(look.margin), px(w - look.margin));
                let (top, bottom) = (px(y + 1), px(y + 1 + u32::from(*thick)));
                let bottom = bottom.max(top + 1);
                fill(left, top, right, bottom, RULE);
                let along =
                    |at: u64| left + (at * u64::from(right - left) / u64::from(u16::MAX)) as u32;
                let mut at = 0u64;
                for &(len, colour) in parts {
                    let next = (at + u64::from(len)).min(u64::from(u16::MAX));
                    fill(along(at), top, along(next), bottom, colour);
                    at = next;
                }
                if let Some(mark) = mark {
                    let x = along(u64::from(*mark)).min(right - one);
                    fill(x, y0, x + one, y1, MARK);
                }
                y += rh;
                continue;
            }
            Band::Plain | Band::Head => {}
        }
        // Glyphs sit in the middle of their row. In a head row the first
        // span's are twice the size and the others stand on its baseline (a
        // glyph's is 14 of its 18 rows down).
        let head = row.band == Band::Head;
        let first = y + rh.saturating_sub(GLYPH_H * if head { 2 } else { 1 }) / 2;
        for (n, span) in row.spans.iter().enumerate() {
            let (big, at) = match (head, n) {
                (true, 0) => (2, first),
                (true, _) => (1, first + 14),
                (false, _) => (1, first),
            };
            texts.push((
                u32::from(span.column),
                at,
                big,
                span.text.as_str(),
                tone(span.tone),
            ));
        }
        y += rh;
    }
    let is_zh_tw = larp_core::i18n::language() == "zh-TW";
    for (column, top, big, text, colour) in texts {
        let mut col = column;
        for c in text.chars() {
            let cw = larp_core::i18n::char_width(c) as u32 * big;
            if col + cw > u32::from(panel.columns) {
                break;
            }
            if c == ' ' {
                col += cw;
                continue;
            }
            if c.is_ascii() {
                let glyph = font::glyph(c);
                let left = look.margin + col * CELL_W + big;
                // The picture's pixels for one of the glyph's.
                let k = look.scale * big as f32;
                let (x0, y0) = (px(left), px(top));
                let x1 = px(left + glyph[0].len() as u32 * big).min(width);
                let y1 = px(top + GLYPH_H * big).min(height);
                for y in y0..y1 {
                    let (v0, v1) = ((y - y0) as f32 / k, (y + 1 - y0) as f32 / k);
                    for x in x0..x1 {
                        let (u0, u1) = ((x - x0) as f32 / k, (x + 1 - x0) as f32 / k);
                        let mut cover = 0.0f32;
                        for gy in (v0 as usize)..glyph.len().min(v1.ceil() as usize) {
                            let tall = v1.min(gy as f32 + 1.0) - v0.max(gy as f32);
                            for gx in (u0 as usize)..glyph[gy].len().min(u1.ceil() as usize) {
                                if glyph[gy][gx] {
                                    cover += tall * (u1.min(gx as f32 + 1.0) - u0.max(gx as f32));
                                }
                            }
                        }
                        let cover = (cover / ((u1 - u0) * (v1 - v0))).clamp(0.0, 1.0);
                        if cover > 0.0 {
                            let at = (y * width + x) as usize;
                            let under = pixels[at];
                            pixels[at] = std::array::from_fn(|n| {
                                (f32::from(under[n])
                                    + (f32::from(colour[n]) - f32::from(under[n])) * cover)
                                    .round() as u8
                            });
                        }
                    }
                }
            } else {
                let left = look.margin + col * CELL_W;
                let (x0, y0) = (px(left), px(top));
                let cell_w_px = px(cw * CELL_W).max(1);
                let cell_h_px = px(GLYPH_H * big).max(1);
                if let Some(mask) = font::rasterize_unicode(c, cell_w_px, cell_h_px, is_zh_tw) {
                    let x1 = (x0 + cell_w_px).min(width);
                    let y1 = (y0 + cell_h_px).min(height);
                    for y in y0..y1 {
                        let my = (y - y0) as usize;
                        for x in x0..x1 {
                            let mx = (x - x0) as usize;
                            let alpha = mask[my * cell_w_px as usize + mx];
                            if alpha > 0 {
                                let cover = f32::from(alpha) / 255.0;
                                let at = (y * width + x) as usize;
                                let under = pixels[at];
                                pixels[at] = std::array::from_fn(|n| {
                                    (f32::from(under[n])
                                        + (f32::from(colour[n]) - f32::from(under[n])) * cover)
                                        .round() as u8
                                });
                            }
                        }
                    }
                }
            }
            col += cw;
        }
    }
    Picture {
        width,
        height,
        pixels,
        rgba: None,
    }
}

/// How a back buffer's texel is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Texel {
    Rgba8,
    Bgra8,
    Rgb10a2,
    /// Four half floats; the colours are made linear.
    Rgba16f,
}

impl Texel {
    pub(crate) fn bytes(self) -> usize {
        if self == Texel::Rgba16f { 8 } else { 4 }
    }
}

/// An f32 in [0, 1] as an IEEE half (normal values and zero only).
fn half(v: f32) -> u16 {
    if v <= 0.0 {
        return 0;
    }
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    if exp <= 0 {
        return 0;
    }
    ((exp as u16) << 10) | ((bits >> 13) & 0x3FF) as u16
}

/// Writes `picture` into `to`, rows `pitch` bytes apart, as `texel`s.
/// The colours are display values: stored as they are in the eight- and
/// ten-bit formats (which the title's frame fills with display values),
/// made linear for the float one.
///
/// # Safety
/// `to` must be writable for `pitch * picture.height` bytes, and `pitch`
/// at least `picture.width * texel.bytes()`.
pub(crate) unsafe fn encode(picture: &Picture, texel: Texel, to: *mut u8, pitch: usize) {
    let linear = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    for y in 0..picture.height as usize {
        let row = &picture.pixels[y * picture.width as usize..(y + 1) * picture.width as usize];
        // SAFETY: inside the caller's rows.
        let out = unsafe { to.add(y * pitch) };
        for (x, &[r, g, b]) in row.iter().enumerate() {
            // SAFETY: as above; `x` is below the width.
            unsafe {
                match texel {
                    Texel::Rgba8 => out
                        .add(4 * x)
                        .cast::<[u8; 4]>()
                        .write_unaligned([r, g, b, 255]),
                    Texel::Bgra8 => out
                        .add(4 * x)
                        .cast::<[u8; 4]>()
                        .write_unaligned([b, g, r, 255]),
                    Texel::Rgb10a2 => {
                        let ten = |v: u8| u32::from(v) * 1023 / 255;
                        let v = ten(r) | ten(g) << 10 | ten(b) << 20 | 3 << 30;
                        out.add(4 * x).cast::<u32>().write_unaligned(v);
                    }
                    Texel::Rgba16f => {
                        let v = [half(linear(r)), half(linear(g)), half(linear(b)), half(1.0)];
                        out.add(8 * x).cast::<[u16; 4]>().write_unaligned(v);
                    }
                }
            }
        }
    }
}

/// The panel to draw at `place`: its number, its picture and the look it
/// was drawn with (`look_of` gives it, or none if the panel does not fit),
/// unless it is the one numbered `drawn`. Drawn outside the place's lock,
/// which [`show`] takes.
fn picture(
    place: Place,
    drawn: u64,
    output: (u32, u32),
    squeeze_by: (f32, f32),
    draw: impl FnOnce(&Panel) -> Option<(Picture, u32)>,
) -> Option<(u64, Picture, u32)> {
    let (number, panel) = {
        let panel = SLOTS[place as usize]
            .panel
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let (number, panel) = panel.as_ref()?;
        if *number == drawn {
            return None;
        }
        (*number, panel.clone())
    };
    match panel {
        Content::Panel(panel) => {
            let (picture, inset) = draw(&panel)?;
            Some((number, picture, inset))
        }
        Content::Painted(paint) => {
            let (width, height, pixels) = paint(output.0, output.1)?;
            if width == 0 || height == 0 || pixels.len() != (width * height) as usize {
                return None;
            }
            let rgb = pixels.iter().map(|&[r, g, b, _]| [r, g, b]).collect();
            let picture = Picture {
                width,
                height,
                pixels: rgb,
                rgba: Some(pixels),
            };
            let picture = if matches!(place, Place::Frame | Place::Caption | Place::Subtitle | Place::SubtitleTop | Place::LyricsLeft | Place::LyricsRight) {
                picture
            } else {
                squeeze(picture, squeeze_by.0, squeeze_by.1)
            };
            Some((number, picture, 0))
        }
    }
}

/// `picture` made `fx` as wide and `fy` as high, each pixel the mean of what it covers:
/// the window stretches the swap chain's buffer to another shape (a monitor wider than
/// 16:9), and the title's picture is drawn narrower to make up for it
/// (`planes::aspect_viewport`); so is a panel, or the window would stretch it.
fn squeeze(picture: Picture, fx: f32, fy: f32) -> Picture {
    let (w, h) = (picture.width as usize, picture.height as usize);
    let nw = ((w as f32 * fx).round() as usize).clamp(1, w.max(1));
    let nh = ((h as f32 * fy).round() as usize).clamp(1, h.max(1));
    if nw == w && nh == h {
        return picture;
    }
    // Each of `to` taking the mean of the `from` it covers, along one axis.
    fn weights(from: usize, to: usize) -> Vec<Vec<(usize, f32)>> {
        let step = from as f32 / to as f32;
        (0..to)
            .map(|i| {
                let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
                (a.floor() as usize..(b.ceil() as usize).min(from))
                    .map(|j| (j, ((j + 1) as f32).min(b) - (j as f32).max(a)))
                    .filter(|&(_, wt)| wt > 0.0)
                    .map(|(j, wt)| (j, wt / step))
                    .collect()
            })
            .collect()
    }
    // The pixels of `N` channels, `w` x `h`, made `nw` x `nh`.
    fn resample<const N: usize>(
        from: &[[u8; N]],
        (w, h): (usize, usize),
        (nw, nh): (usize, usize),
    ) -> Vec<[u8; N]> {
        let (wx, wy) = (weights(w, nw), weights(h, nh));
        let mut across = vec![[0f32; N]; nw * h];
        for y in 0..h {
            for (x, taps) in wx.iter().enumerate() {
                let mut sum = [0f32; N];
                for &(j, wt) in taps {
                    let p = from[y * w + j];
                    for n in 0..N {
                        sum[n] += f32::from(p[n]) * wt;
                    }
                }
                across[y * nw + x] = sum;
            }
        }
        let mut pixels = vec![[0u8; N]; nw * nh];
        for (y, taps) in wy.iter().enumerate() {
            for x in 0..nw {
                let mut sum = [0f32; N];
                for &(j, wt) in taps {
                    let p = across[j * nw + x];
                    for n in 0..N {
                        sum[n] += p[n] * wt;
                    }
                }
                pixels[y * nw + x] = sum.map(|v| v.round().clamp(0.0, 255.0) as u8);
            }
        }
        pixels
    }
    let rgba = picture
        .rgba
        .as_deref()
        .map(|p| resample(p, (w, h), (nw, nh)));
    let pixels = match &rgba {
        Some(rgba) => rgba.iter().map(|&[r, g, b, _]| [r, g, b]).collect(),
        None => resample(&picture.pixels, (w, h), (nw, nh)),
    };
    Picture {
        width: nw as u32,
        height: nh as u32,
        pixels,
        rgba,
    }
}

/// How much narrower (or lower) a panel is drawn on an output `width` x `height`, so that
/// the window's stretch gives it back its shape, in 4096ths: `(4096, 4096)` when the
/// window has the buffer's shape.
fn squeeze_of(width: u32, height: u32) -> (u32, u32) {
    match crate::planes::aspect_viewport([width, height]) {
        Some(vp) if width > 0 && height > 0 => (
            ((vp.Width / width as f32) * 4096.0)
                .round()
                .clamp(256.0, 4096.0) as u32,
            ((vp.Height / height as f32) * 4096.0)
                .round()
                .clamp(256.0, 4096.0) as u32,
        ),
        _ => (4096, 4096),
    }
}

/// How a picture painted at `frame`'s size is scaled into the back buffer so
/// the window's stretch cannot distort it. A painted overlay uses this to
/// report mouse hit boxes in framebuffer pixels.
pub fn frame_squeeze(frame: (u32, u32)) -> (f32, f32) {
    let (x, y) = squeeze_of(frame.0, frame.1);
    (x as f32 / 4096.0, y as f32 / 4096.0)
}

pub(crate) use copy::record;

/// A painted picture blended over the back buffer by each pixel's alpha:
/// one triangle whose pixel shader reads the picture from an upload
/// buffer (after Darner's see-through pass, host/overlay.rs).
mod blend {
    use std::sync::{Mutex, OnceLock};

    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::Common::*;
    use windows::core::s;

    use crate::host::{Host, transition};

    const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=8, b0), SRV(t0)"
cbuffer Set : register(b0) { uint left; uint top; uint pitch; uint linear_light; uint wide; uint high; uint pq; float paper_white; };
ByteAddressBuffer picture : register(t0);
static const float PQ_M1 = 0.1593017578125, PQ_M2 = 78.84375;
static const float PQ_C1 = 0.8359375, PQ_C2 = 18.8515625, PQ_C3 = 18.6875;
static const float3x3 BT709_TO_BT2020 = {
    0.6274039, 0.3292830, 0.0433131,
    0.0690973, 0.9195404, 0.0113623,
    0.0163914, 0.0880133, 0.8955953,
};
[RootSignature(RS)]
float4 corner(uint i : SV_VertexID) : SV_Position {
    return float4(float(i & 1) * 4.0 - 1.0, float(i >> 1) * 4.0 - 1.0, 0.0, 1.0);
}
[RootSignature(RS)]
float4 shade(float4 at : SV_Position) : SV_Target {
    // Kept inside the picture: helper lanes past its edge must not read
    // outside the buffer (a root view has no bounds check).
    uint2 p = uint2(clamp(int2(at.xy) - int2(left, top), int2(0, 0), int2(wide, high) - 1));
    uint word = picture.Load(p.y * pitch + p.x * 4);
    float4 c = float4(word & 255, (word >> 8) & 255, (word >> 16) & 255, word >> 24) / 255.0;
    if (linear_light != 0) {
        float3 lo = c.rgb / 12.92;
        float3 hi = pow((c.rgb + 0.055) / 1.055, 2.4);
        c.rgb = lerp(hi, lo, step(c.rgb, 0.04045));
    }
    if (pq != 0) {
        c.rgb = mul(BT709_TO_BT2020, pow(c.rgb, 2.2)) * (paper_white / 10000.0);
        float3 q = pow(saturate(c.rgb), PQ_M1);
        c.rgb = pow((PQ_C1 + PQ_C2 * q) / (1 + PQ_C3 * q), PQ_M2);
    }
    return c;
}
"#;

    struct Pass {
        root: ID3D12RootSignature,
        vs: Vec<u8>,
        ps: Vec<u8>,
        made: Mutex<Vec<(i32, Option<ID3D12PipelineState>)>>,
    }
    // SAFETY: D3D12 objects are free-threaded.
    unsafe impl Send for Pass {}
    // SAFETY: as above.
    unsafe impl Sync for Pass {}

    fn pass(host: &Host) -> Option<&'static Pass> {
        static PASS: OnceLock<Option<Pass>> = OnceLock::new();
        PASS.get_or_init(|| {
            let made = || -> windows::core::Result<Pass> {
                let vs = crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1"))?;
                let ps = crate::host::compile(SOURCE, s!("shade"), s!("ps_5_1"))?;
                // SAFETY: the root signature is inside the pixel shader.
                let root: ID3D12RootSignature = unsafe { host.device.CreateRootSignature(0, &ps[..])? };
                Ok(Pass { root, vs, ps, made: Mutex::default() })
            };
            made().inspect_err(|e| tracing::warn!(error = %e, "overlay: no blend pass, the menu is drawn solid")).ok()
        })
        .as_ref()
    }

    fn pipeline(host: &Host, pass: &Pass, format: DXGI_FORMAT) -> Option<ID3D12PipelineState> {
        let mut made = pass.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, p)) = made.iter().find(|m| m.0 == format.0) {
            return p.clone();
        }
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE {
            pShaderBytecode: bytes.as_ptr().cast(),
            BytecodeLength: bytes.len(),
        };
        let mut blend = D3D12_BLEND_DESC::default();
        blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D12_BLEND_SRC_ALPHA,
            DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D12_BLEND_OP_ADD,
            SrcBlendAlpha: D3D12_BLEND_ZERO,
            DestBlendAlpha: D3D12_BLEND_ONE,
            BlendOpAlpha: D3D12_BLEND_OP_ADD,
            RenderTargetWriteMask: 0x7,
            ..Default::default()
        };
        let mut formats = [DXGI_FORMAT(0); 8];
        formats[0] = format;
        // SAFETY: the description points at live data and never releases its pointer.
        let p = unsafe {
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&pass.root),
                VS: code(&pass.vs[..]),
                PS: code(&pass.ps[..]),
                BlendState: blend,
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: formats,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            };
            host.device.CreateGraphicsPipelineState::<ID3D12PipelineState>(&desc)
        }
        .inspect_err(|e| tracing::warn!(error = %e, format = format.0, "overlay: no blend pipeline for this format"))
        .ok();
        made.push((format.0, p.clone()));
        p
    }

    fn takes(format: DXGI_FORMAT) -> bool {
        [
            DXGI_FORMAT_R8G8B8A8_UNORM,
            DXGI_FORMAT_B8G8R8A8_UNORM,
            DXGI_FORMAT_R10G10B10A2_UNORM,
            DXGI_FORMAT_R16G16B16A16_FLOAT,
        ]
        .contains(&format)
    }

    /// Whether a picture can be blended over a back buffer of `format`.
    pub(super) fn ready(host: &Host, format: DXGI_FORMAT) -> bool {
        takes(format) && pass(host).is_some_and(|p| pipeline(host, p, format).is_some())
    }

    /// Records `picture` (RGBA rows `pitch` bytes apart, `size` pixels)
    /// blended over `back` (a copy destination, left so) at `at`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        host: &Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        (width, height): (u32, u32),
        picture: &ID3D12Resource,
        pitch: u32,
        at: (u32, u32),
        size: (u32, u32),
    ) -> bool {
        if !takes(format) || at.0 >= width || at.1 >= height {
            return false;
        }
        let Some(pass) = pass(host) else { return false };
        let Some(pipeline) = pipeline(host, pass, format) else {
            return false;
        };
        let rtv = host.rtv(0, Some(back), None);
        let linear = u32::from(format == DXGI_FORMAT_R16G16B16A16_FLOAT);
        let pq = u32::from(format == DXGI_FORMAT_R10G10B10A2_UNORM && crate::hdr::hdr_active());
        let words = [
            at.0,
            at.1,
            pitch,
            linear,
            size.0.max(1),
            size.1.max(1),
            pq,
            crate::hdr::paper_white().to_bits(),
        ];
        let rect = RECT {
            left: at.0 as i32,
            top: at.1 as i32,
            right: (at.0 + size.0).min(width) as i32,
            bottom: (at.1 + size.1).min(height) as i32,
        };
        // SAFETY: an open list; live resources; the pass lives as long as the process.
        unsafe {
            list.ResourceBarrier(&[transition(
                back,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
            )]);
            list.SetGraphicsRootSignature(&pass.root);
            list.SetPipelineState(&pipeline);
            list.SetGraphicsRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
            list.SetGraphicsRootShaderResourceView(1, picture.GetGPUVirtualAddress());
            list.OMSetRenderTargets(1, Some(&rtv), false, None);
            list.RSSetViewports(&[D3D12_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: width as f32,
                Height: height as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]);
            list.RSSetScissorRects(&[rect]);
            list.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY(4),
            );
            list.DrawInstanced(3, 1, 0, 0);
            list.ResourceBarrier(&[transition(
                back,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_COPY_DEST,
            )]);
        }
        true
    }
}

/// The copy of the drawn panel into the back buffer (D3D12).
mod copy {
    use std::sync::Mutex;

    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::Common::*;

    use super::{
        Look, PLACES, Panel, Place, SLOTS, Texel, encode, game_subtitle_look, picture, raster,
        report_middle, scale, size, squeeze, squeeze_of,
    };

    /// A place's drawn panel: an upload buffer laid out as a texture of the
    /// back buffer's format, for one output, and the number of the panel in
    /// it. A changed panel is drawn into a new buffer; the one before lives
    /// on with the lists that copy from it.
    struct Drawn {
        output: (u32, u32, i32, (u32, u32)),
        buffer: Option<(ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)>,
        number: u64,
        /// How far the picture stands in from the output's edges (the
        /// corner's panel).
        inset: u32,
        /// The buffer holds RGBA blended over the frame, not a texture copied.
        blend: bool,
    }

    /// Between the corner's panel and the output's edges, before scaling.
    const CORNER_INSET: u32 = 16;

    /// The scale the corner's panel is drawn at: the monitor's scale for
    /// text (its DPI over 96) times how much the picture is stretched into
    /// the window, so that the panel is as large on the screen as the
    /// system's setting asks of text. At 96 DPI it is 3/4: the font's lines
    /// are 18 pixels, a little above the system's own text. In eighths, so
    /// that the panel's edges fall the same from one drawing to the next.
    fn corner_scale(back_height: u32) -> f32 {
        const AT_96_DPI: f32 = 0.75;
        let (dpi, client_height) = crate::host::shown_dpi().unwrap_or((96, back_height));
        let stretch = if client_height > 0 {
            back_height as f32 / client_height as f32
        } else {
            1.0
        };
        ((dpi as f32 / 96.0 * AT_96_DPI * stretch * 8.0).round() / 8.0).clamp(0.5, 4.0)
    }

    static DRAWN: [Mutex<Option<Drawn>>; 6] = [const { Mutex::new(None) }; 6];

    fn texel(format: DXGI_FORMAT) -> Option<Texel> {
        Some(match format {
            DXGI_FORMAT_R8G8B8A8_UNORM => Texel::Rgba8,
            DXGI_FORMAT_B8G8R8A8_UNORM => Texel::Bgra8,
            DXGI_FORMAT_R10G10B10A2_UNORM => Texel::Rgb10a2,
            DXGI_FORMAT_R16G16B16A16_FLOAT => Texel::Rgba16f,
            _ => return None,
        })
    }

    /// Records into `list` the copies of the panels shown into `back` (in
    /// the copy-destination state, `width` x `height` of `format`), drawing
    /// a panel first if it changed. Returns the buffers copied from, which
    /// the caller keeps until the list has run; `None` if nothing was
    /// recorded.
    pub(crate) fn record(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        width: u32,
        height: u32,
    ) -> Option<Vec<ID3D12Resource>> {
        let texel = texel(format)?;
        let buffers: Vec<ID3D12Resource> = PLACES
            .iter()
            .filter(|&&place| {
                SLOTS[place as usize]
                    .shown
                    .load(std::sync::atomic::Ordering::Acquire)
            })
            .filter_map(|&place| record_one(host, list, back, format, texel, width, height, place))
            .collect();
        (!buffers.is_empty()).then_some(buffers)
    }

    /// [`record`] for the panel at `place`.
    #[allow(clippy::too_many_arguments)]
    fn record_one(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        texel: Texel,
        width: u32,
        height: u32,
        place: Place,
    ) -> Option<ID3D12Resource> {
        let mut drawn = DRAWN[place as usize]
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let sq = squeeze_of(width, height);
        let output = (width, height, format.0, sq);
        if drawn.as_ref().is_some_and(|d| d.output != output) {
            *drawn = None;
        }
        let d = drawn.get_or_insert_with(|| Drawn {
            output,
            buffer: None,
            number: 0,
            inset: 0,
            blend: false,
        });
        let (fx, fy) = (sq.0 as f32 / 4096.0, sq.1 as f32 / 4096.0);
        let draw = |panel: &Panel| {
            let (picture, inset) = match place {
                Place::Frame | Place::Caption | Place::Subtitle | Place::SubtitleTop | Place::LyricsLeft | Place::LyricsRight => return None,
                Place::Middle => {
                    let s = scale(panel, width, height);
                    (s > 0).then_some(())?;
                    let picture = raster(panel, Look::menu(s));
                    report_middle(panel, s, sq, &picture, (width, height));
                    (picture, 0)
                }
                Place::Corner | Place::Top => {
                    let look = Look::corner(corner_scale(height));
                    let (w, h) = size(panel, &look);
                    (look.px(w + 2 * CORNER_INSET) <= width
                        && look.px(h + 2 * CORNER_INSET) <= height)
                        .then_some(())?;
                    (raster(panel, look), look.px(CORNER_INSET))
                }
            };
            Some((squeeze(picture, fx, fy), inset))
        };
        if let Some((number, picture, inset)) =
            picture(place, d.number, (width, height), (fx, fy), draw)
        {
            if let Some(rgba) = picture
                .rgba
                .as_ref()
                .filter(|_| super::blend::ready(host, format))
            {
                let pitch = u64::from(picture.width) * 4;
                let (resource, data) = host.upload_buffer(
                    crate::hostmem::Pool::Upload,
                    pitch * u64::from(picture.height),
                )?;
                // SAFETY: the new buffer, mapped, holds the picture's rows; nothing reads it yet.
                unsafe {
                    std::ptr::copy_nonoverlapping(rgba.as_ptr().cast::<u8>(), data, rgba.len() * 4)
                };
                let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: 0,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        Width: picture.width,
                        Height: picture.height,
                        Depth: 1,
                        RowPitch: pitch as u32,
                    },
                };
                d.buffer = Some((resource, footprint));
                d.number = number;
                d.inset = 0;
                d.blend = true;
                return blended(host, list, back, format, width, height, d, place);
            }
            // A full-frame picture is mostly transparent. Copying it would
            // replace the game image, so it is drawn only by the blend pass.
            if matches!(place, Place::Frame | Place::Caption | Place::Subtitle | Place::SubtitleTop | Place::LyricsLeft | Place::LyricsRight) {
                d.number = number;
                d.blend = false;
                d.buffer = None;
                return None;
            }
            d.blend = false;
            let pitch = (picture.width as u64 * texel.bytes() as u64)
                .next_multiple_of(u64::from(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT));
            let (resource, data) = host.upload_buffer(
                crate::hostmem::Pool::Upload,
                pitch * u64::from(picture.height),
            )?;
            let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                Offset: 0,
                Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                    Format: format,
                    Width: picture.width,
                    Height: picture.height,
                    Depth: 1,
                    RowPitch: pitch as u32,
                },
            };
            // SAFETY: the new buffer, mapped, is `pitch` bytes a row for the
            // picture's rows, and nothing reads it yet.
            unsafe { encode(&picture, texel, data, pitch as usize) };
            d.buffer = Some((resource, footprint));
            d.number = number;
            d.inset = inset;
        }
        if d.blend {
            return blended(host, list, back, format, width, height, d, place);
        }
        let (buffer, footprint) = d.buffer.as_ref()?;
        let f = footprint.Footprint;
        let inset = d.inset;
        if f.Width + inset > width || f.Height + inset > height {
            return None;
        }
        let (x, y) = match place {
            Place::Frame => (0, 0),
            Place::Middle => ((width - f.Width) / 2, (height - f.Height) / 2),
            Place::Corner => super::panels::place((f.Width, f.Height), (width, height), inset),
            Place::Top => ((width - f.Width) / 2, inset),
            Place::Caption => (
                (width - f.Width) / 2,
                height.saturating_sub(f.Height + inset),
            ),
            Place::Subtitle => (
                (width - f.Width) / 2,
                height.saturating_sub(
                    f.Height
                        + (height as f32 * game_subtitle_look().bottom_margin).round() as u32,
                ),
            ),
            Place::SubtitleTop => (
                (width - f.Width) / 2,
                (height as f32 * game_subtitle_look().top_margin).round() as u32,
            ),
            Place::LyricsLeft => (
                (width as f32 * 0.02).round() as u32,
                (height - f.Height) / 2,
            ),
            Place::LyricsRight => (
                width.saturating_sub(f.Width + (width as f32 * 0.02).round() as u32),
                (height - f.Height) / 2,
            ),
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer the location never releases.
            pResource: unsafe { std::mem::transmute_copy(buffer) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: *footprint,
            },
        };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as above.
            pResource: unsafe { std::mem::transmute_copy(back) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        // SAFETY: an open list; the back buffer is a copy destination and
        // holds the footprint at (x, y); the caller keeps the buffer until
        // the list has run.
        unsafe { list.CopyTextureRegion(&to, x, y, 0, &from, None) };
        Some(buffer.clone())
    }

    /// The painted picture in `d`, blended over the middle of the output.
    fn blended(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        width: u32,
        height: u32,
        d: &Drawn,
        place: Place,
    ) -> Option<ID3D12Resource> {
        let (buffer, footprint) = d.buffer.as_ref()?;
        let f = footprint.Footprint;
        if f.Width > width || f.Height > height {
            return None;
        }
        let at = match place {
            Place::Frame => (0, 0),
            Place::Corner => super::panels::place(
                (f.Width, f.Height),
                (width, height),
                (14 * height).div_ceil(941),
            ),
            Place::Middle => ((width - f.Width) / 2, (height - f.Height) / 2),
            Place::Top => ((width - f.Width) / 2, d.inset),
            Place::Caption => (
                (width - f.Width) / 2,
                height.saturating_sub(f.Height + (height / 30).max(12)),
            ),
            Place::Subtitle => (
                (width - f.Width) / 2,
                height.saturating_sub(
                    f.Height
                        + (height as f32 * game_subtitle_look().bottom_margin).round() as u32,
                ),
            ),
            Place::SubtitleTop => (
                (width - f.Width) / 2,
                (height as f32 * game_subtitle_look().top_margin).round() as u32,
            ),
            Place::LyricsLeft => (
                (width as f32 * 0.02).round() as u32,
                (height - f.Height) / 2,
            ),
            Place::LyricsRight => (
                width.saturating_sub(f.Width + (width as f32 * 0.02).round() as u32),
                (height - f.Height) / 2,
            ),
        };
        super::blend::draw(
            host,
            list,
            back,
            format,
            (width, height),
            buffer,
            f.RowPitch,
            at,
            (f.Width, f.Height),
        )
        .then(|| buffer.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{Band, Panel, Row, Span, Tone, caption_duration, caption_picture};

    #[test]
    fn narration_caption_fits_and_contains_translucent_pixels() {
        let text =
            "This is a long narration line that should wrap within the caption area. ".repeat(12);
        let (width, height, pixels) = caption_picture(&text, 1920, 1080).unwrap();
        assert!(width <= 1600);
        assert!(height <= 1080 / 5);
        assert_eq!(pixels.len(), (width * height) as usize);
        assert!(pixels.iter().any(|pixel| pixel[3] == 220));
        assert!(pixels.iter().any(|pixel| pixel[3] == 0 || pixel[3] == 255));
    }

    #[test]
    fn narration_caption_duration_is_bounded() {
        assert_eq!(caption_duration(0), std::time::Duration::from_millis(2_500));
        assert_eq!(
            caption_duration(usize::MAX),
            std::time::Duration::from_millis(9_000)
        );
    }

    fn row(spans: &[(u16, &str)]) -> Row {
        Row {
            band: Band::Plain,
            spans: spans
                .iter()
                .map(|&(column, text)| Span {
                    column,
                    text: text.into(),
                    tone: Tone::Text,
                })
                .collect(),
        }
    }

    fn columns(row: &Row) -> Vec<u16> {
        row.spans.iter().map(|s| s.column).collect()
    }

    #[test]
    fn a_panel_whose_labels_fit_keeps_its_width() {
        let panel = Panel {
            columns: 30,
            rows: vec![row(&[(0, "named by no pool"), (24, "504 MB")])],
        }
        .fit(0);
        assert_eq!(panel.columns, 30);
        assert_eq!(columns(&panel.rows[0]), [0, 24]);
    }

    #[test]
    fn a_long_label_widens_the_panel_and_moves_its_value_out() {
        let panel = Panel {
            columns: 30,
            rows: vec![
                row(&[(0, "não nomeada por nenhum pool"), (24, "504 MB")]),
                row(&[(0, "RAM"), (24, "6.3 GB")]),
            ],
        }
        .fit(0);
        // 27 columns of label, two clear, six of value.
        assert_eq!(panel.columns, 35);
        assert_eq!(columns(&panel.rows[0]), [0, 29]);
        assert_eq!(columns(&panel.rows[1]), [0, 29]);
    }

    #[test]
    fn a_title_past_the_edge_widens_the_panel() {
        let panel = Panel {
            columns: 40,
            rows: vec![row(&[
                (0, "Carregando cache de pipelines"),
                (27, "46016 / 84251"),
            ])],
        }
        .fit(0);
        assert_eq!(panel.columns, 44);
        assert_eq!(columns(&panel.rows[0]), [0, 31]);
    }

    #[test]
    fn the_width_does_not_fall_under_the_least_asked() {
        let panel = Panel {
            columns: 30,
            rows: vec![row(&[(0, "RAM"), (24, "6.3 GB")])],
        }
        .fit(33);
        assert_eq!(panel.columns, 33);
        assert_eq!(columns(&panel.rows[0]), [0, 27]);
    }

    #[test]
    fn a_head_rows_large_figure_counts_twice() {
        let head = Row {
            band: Band::Head,
            spans: vec![
                Span {
                    column: 0,
                    text: "144".into(),
                    tone: Tone::Heading,
                },
                Span {
                    column: 7,
                    text: "(288)".into(),
                    tone: Tone::Text,
                },
                Span {
                    column: 13,
                    text: "fps".into(),
                    tone: Tone::Dim,
                },
                Span {
                    column: 23,
                    text: "6.9 ms".into(),
                    tone: Tone::Value,
                },
            ],
        };
        let panel = Panel {
            columns: 29,
            rows: vec![head],
        }
        .fit(0);
        assert_eq!(panel.columns, 29);
    }
}
