//! The settings menu over the game: toggled with F10, driven by a pad's
//! d-pad or left stick, A and B and the shoulders, or by the keyboard's
//! arrows, Enter, Escape, Tab and the page keys (`crate::modules::gameinput`
//! gives the buttons held at each of its polls). While it is open, and
//! until everything is let go after it closes, the title is given no pad
//! or keyboard input. Drawn by `larp_gpu::overlay`.

use std::time::{Duration, Instant};

use larp_core::i18n;
use larp_game::settings::{Page, Target, When};
use larp_gpu::overlay::{self, Band, Panel, Row, Span, Tone};

use crate::modules::gameinput::mouse;

use super::{Pick, QUEUED, Selection, State, extra, file, save, state};

/// The menu's actions, as bits of what is held.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
pub const TOGGLE: u32 = 0x100;
/// Not the menu's: F7 switches the `first_person` option, menu open or not.
pub const FIRST_PERSON: u32 = 0x200;
/// The row picked back to its default (X on a pad, Space).
pub const RESET: u32 = 0x400;
/// Every option of the tab back to its default, asked first (Y on a pad, F).
pub const RESET_ALL: u32 = 0x800;

/// Whether the last press came from a pad (the new look shows its buttons).
pub fn from_pad(pad: bool) {
    if let Some(s) = state().as_mut() {
        s.menu.look.pad = pad;
    }
}

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
/// A direction held repeats after this, then this often.
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
/// Upper bound on post-close / post-rebind input swallowing: long enough for
/// a slow controller close chord (e.g. holding View+Menu for ~1 s so View does
/// not leak into the title and open the map), yet short enough that a genuinely
/// stuck key or button cannot permanently lock out input devices (#1254).
pub(crate) const SWALLOW_MAX: Duration = Duration::from_secs(2);

/// Tracks every digital input held when closing the F10 menu (or finishing a
/// key rebind) so held keys/buttons are swallowed until released or
/// [`SWALLOW_MAX`] elapses. Analog stick/trigger drift or unrelated inputs
/// pressed after close cannot hold input blocked (#1254).
#[derive(Clone, Debug)]
pub(crate) struct Swallow {
    actions: u32,
    pad_buttons: u32,
    vks: Vec<u8>,
    deadline: Instant,
}

impl Swallow {
    pub(crate) fn start(actions: u32, pad_buttons: u32, raw_vks: &[u8], now: Instant) -> Self {
        Self {
            actions,
            pad_buttons,
            vks: raw_vks.to_vec(),
            deadline: now + SWALLOW_MAX,
        }
    }

    fn any_held(&self, held: u32, pad_buttons: u32, raw_vks: &[u8]) -> bool {
        // Directions also come from the analog stick. Physical D-pad buttons
        // and arrow keys are already tracked by their own bits and key codes.
        (held & self.actions & !DIRECTIONS) != 0
            || (pad_buttons & self.pad_buttons) != 0
            || self.vks.iter().any(|vk| raw_vks.contains(vk))
    }

    pub(crate) fn active(&self, held: u32, pad_buttons: u32, raw_vks: &[u8], now: Instant) -> bool {
        if now >= self.deadline {
            return false;
        }
        self.any_held(held, pad_buttons, raw_vks)
    }
}

const COLUMNS: u16 = 76;
/// Options shown at once; the list scrolls past them.
const VISIBLE: usize = 14;
const LABEL_AT: u16 = 2;
const VALUE_AT: u16 = 34;
const WHEN_AT: u16 = 60;
/// Rows of the selected option's description.
const ABOUT_ROWS: usize = 2;
/// Rows of when its change takes effect.
const EFFECT_ROWS: usize = 2;

const PAGE_COUNT: usize = 5;
const TAB_PICTURE: usize = 0;
const TAB_SUBTITLE: usize = 1;
const TAB_CONTROLS: usize = 2;
const TAB_PERFORMANCE: usize = 3;
const TAB_UNTESTED: usize = 4;

/// Look sensitivity multiplier presets offered in `F10 -> Controls`.
const SENS_STEPS: &[f32] = &[
    0.20, 0.35, 0.50, 0.75, 1.00, 1.25, 1.50, 2.00, 2.50, 3.00, 4.00, 5.00,
];

/// Rows of the `Controls` tab: MnK options, rebindable actions, and Reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlRow {
    Enabled,
    Sensitivity,
    InvertY,
    WheelInvert,
    VehicleAutoCenter,
    KeyboardDriving,
    /// Opt in to hover/click/scroll control of the F4, F12 and F10 panels.
    PanelMouse,
    ControllerLayout,
    Extra(usize),
    Bind(usize),
    ResetDefaults,
}

fn control_rows() -> Vec<ControlRow> {
    let mut rows = vec![
        ControlRow::Enabled,
        ControlRow::ControllerLayout,
        ControlRow::Extra(0),
        ControlRow::Extra(1),
        ControlRow::Extra(2),
        ControlRow::Sensitivity,
        ControlRow::InvertY,
        ControlRow::WheelInvert,
        ControlRow::VehicleAutoCenter,
        ControlRow::KeyboardDriving,
        ControlRow::PanelMouse,
    ];
    for i in 0..mouse::CONTROLS.len() {
        rows.push(ControlRow::Bind(i));
    }
    rows.push(ControlRow::ResetDefaults);
    rows
}

#[derive(Clone, Copy, Debug)]
struct Rebind {
    control_idx: usize,
    slot: usize,
    /// Wait for the Enter/A press that started rebinding to be released first.
    wait_release: bool,
}

#[derive(Default)]
pub(super) struct Menu {
    pub(super) review: Option<super::recommend::Review>,
    pub(super) prompt_due: bool,
    open: bool,
    page: usize,
    /// Per page: the option the cursor is on and the first one shown.
    cursor: [usize; PAGE_COUNT],
    top: [usize; PAGE_COUNT],
    /// While a value is being chosen: its index in the option's picks
    /// (0 the default on settings pages).
    edit: Option<usize>,
    /// While waiting for the user to press a key to rebind.
    rebind: Option<Rebind>,
    pub(super) binding_slot: usize,
    /// Ignore navigation keys until the bound key is released after a rebind finishes.
    rebind_swallow: Option<Swallow>,
    /// After the import's file dialog closed: `(started, until)` — the menu and
    /// title get no input until every key has been up for `DIALOG_RELEASE`,
    /// bounded by `started + SWALLOW_MAX` so a stuck key cannot wedge input.
    dialog_release: Option<(Instant, Instant)>,
    /// What was held at the last poll.
    held: u32,
    /// Digital gamepad button bitmask from the current poll (for targeted close swallow).
    last_pad_buttons: u32,
    /// Raw keyboard virtual keys from the current poll (for targeted close swallow).
    last_vks: Vec<u8>,
    /// The direction repeating and when it repeats next.
    repeat: Option<(u32, Instant)>,
    /// Closed, and the title ignores everything held at close until released (bounded by `SWALLOW_MAX`).
    swallow: Option<Swallow>,
    /// A line for the next panel (a confirmation or refused change).
    pub(super) note: Option<String>,
    /// The menu's own file (style, console, see-through and the start
    /// options), as key and value; `None` until read.
    pub(super) values: Option<std::collections::BTreeMap<String, String>>,
    /// Where the cursor is in the new look.
    pub(super) look: super::look::Place,
}

/// The menu's own file as it stands: read once, then as changed.
pub(super) fn values(s: &State) -> std::collections::BTreeMap<String, String> {
    s.menu
        .values
        .clone()
        .unwrap_or_else(|| super::menu_values(&s.path))
}

/// A value of the menu's own file.
pub(super) fn value(s: &State, key: &str) -> Option<String> {
    match &s.menu.values {
        Some(v) => v.get(key).cloned(),
        None => super::menu_values(&s.path).remove(key),
    }
}

/// A value of the menu's own file set (`None`: taken out) and the file written.
pub(super) fn set_value(s: &mut State, key: &str, to: Option<&str>) {
    let mut v = values(s);
    match to {
        Some(to) => v.insert(key.to_owned(), to.to_owned()),
        None => v.remove(key),
    };
    let text: String = v.iter().map(|(k, x)| format!("{k} = {x}\n")).collect();
    s.menu.values = Some(v);
    if let Err(e) = save(&super::menu_path(&s.path), &text) {
        println!("settings       menu: menu file not written ({e})");
    }
}

/// Whether the classic panel is shown: it is unless the menu file asks for the new look.
pub(super) fn classic(s: &State) -> bool {
    value(s, "style").as_deref() != Some("new")
}

/// The console chosen for the next start (true: Series S).
pub(super) fn series_s(s: &State) -> bool {
    match value(s, "console").as_deref() {
        Some("series-s") => true,
        Some("series-x") => false,
        _ => crate::console::current() == crate::console::Console::SeriesS,
    }
}

/// Whether the command line fixed the console.
pub(super) fn console_fixed() -> bool {
    super::CONSOLE_FROM_COMMAND_LINE.load(std::sync::atomic::Ordering::Relaxed)
}

/// The see-through choices of the new look's background, in percent.
pub(super) const SEES: [u8; 9] = [0, 10, 20, 30, 40, 50, 60, 70, 80];
/// Darner's: a fifth of the game shows through.
pub(super) const SEE_DEFAULT: u8 = 20;

/// How much of the game shows through the new look, in percent.
pub(super) fn see(s: &State) -> u8 {
    value(s, "see")
        .and_then(|v| v.parse().ok())
        .filter(|v| SEES.contains(v))
        .unwrap_or(SEE_DEFAULT)
}

/// The see-through set to `to` and kept in the menu's file.
pub(super) fn set_see(s: &mut State, to: u8) {
    set_value(s, "see", Some(&to.to_string()));
}

/// The other console for the next start.
pub(super) fn switch_console(s: &mut State) {
    let to = !series_s(s);
    set_value(s, "console", Some(if to { "series-s" } else { "series-x" }));
    println!(
        "settings       menu: console at the next start -> {}",
        if to { "Series S" } else { "Series X" }
    );
}

/// The other style, kept in its file.
pub(super) fn switch_style(s: &mut State) {
    let to = !classic(s);
    set_value(s, "style", Some(if to { "classic" } else { "new" }));
}

/// The options of a settings page, by index.
fn on_page(s: &State, page: usize) -> Vec<usize> {
    let target = match page {
        TAB_PICTURE => Page::Picture,
        TAB_SUBTITLE => Page::Subtitle,
        TAB_PERFORMANCE => Page::Performance,
        TAB_UNTESTED => Page::Untested,
        _ => return Vec::new(),
    };
    let mut list: Vec<usize> = (0..s.opts.len())
        .filter(|&i| s.opts[i].def.page == target)
        .collect();
    // The first page ends with the menu's style: the way to the new look.
    if page == TAB_PICTURE {
        list.insert(0, DISPLAY_ROW);
        list.push(PRESET_ROW);
        for key in CLASSIC_START_KEYS {
            if let Some(i) = extra::start(key) {
                list.push(start_row(i));
            }
        }
        list.push(STYLE_ROW);
        list.extend([IMPORT_ROW, EXPORT_ROW, RECOMMEND_ROW]);
    }
    list
}

/// Start options shown on the classic Picture page (new look has them in LAYOUT).
/// `fg_preset` is omitted: official NGX/Streamline APIs cannot apply it.
const CLASSIC_START_KEYS: &[&str] = &[
    "dlss_preset",
    "dlss_rr_preset",
    "sr_backend",
    "fg_backend",
    "mfg_unlocker",
];

/// The menu's style as a row of the classic panel (not one of the options).
const IMPORT_ROW: usize = usize::MAX - 3;
const EXPORT_ROW: usize = usize::MAX - 4;
const RECOMMEND_ROW: usize = usize::MAX - 5;
const STYLE_ROW: usize = usize::MAX;
const DISPLAY_ROW: usize = usize::MAX - 1;
/// Encodes a `STARTS` index as a classic-panel sentinel (`START_ROW_BASE - i`).
const START_ROW_BASE: usize = usize::MAX - 32;

fn start_row(i: usize) -> usize {
    START_ROW_BASE - i
}

fn as_start_row(o: usize) -> Option<usize> {
    if o > START_ROW_BASE {
        return None;
    }
    let i = START_ROW_BASE - o;
    (i < extra::STARTS.len()).then_some(i)
}

fn display_option() -> usize {
    extra::start("display_mode").expect("display mode option")
}

const PRESET_ROW: usize = usize::MAX - 2;

#[cfg(test)]
mod preset_tests {
    use super::*;

    #[test]
    fn classic_preset_row_can_confirm_navigate_and_change_pages() {
        let root = std::env::temp_dir().join(format!("larp-preset-menu-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        let text = "upscaler_mode = quality\ntexture_detail = default\n";
        std::fs::write(&path, text).unwrap();
        let mut s = super::super::preset::tests::state_for(path.clone(), text);
        s.menu.values = Some(Default::default());
        s.menu.open = true;
        let preset = on_page(&s, TAB_PICTURE)
            .iter()
            .position(|&i| i == PRESET_ROW)
            .unwrap();
        s.menu.cursor[TAB_PICTURE] = preset;
        act_on(&mut s, CONFIRM);
        assert!(super::super::preset::active(&s.file));
        assert!(s.menu.edit.is_none());
        let page = on_page(&s, TAB_PICTURE);
        let style = page.iter().position(|&i| i == STYLE_ROW).unwrap();
        assert!(style > preset);
        for _ in preset..style {
            act_on(&mut s, DOWN);
        }
        assert_eq!(
            on_page(&s, TAB_PICTURE)[s.menu.cursor[TAB_PICTURE]],
            STYLE_ROW
        );
        for _ in preset..style {
            act_on(&mut s, UP);
        }
        assert_eq!(s.menu.cursor[TAB_PICTURE], preset);
        act_on(&mut s, NEXT_PAGE);
        assert_eq!(s.menu.page, TAB_SUBTITLE);
        s.menu.page = TAB_PICTURE;
        act_on(&mut s, CONFIRM);
        assert!(!super::super::preset::active(&s.file));
        assert_eq!(s.file.get("upscaler_mode"), Some("quality"));
        assert_eq!(s.file.get("texture_detail"), Some("default"));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

/// Where `pick` stands in an option's picks: the default first.
pub(super) fn index(pick: Pick) -> usize {
    match pick {
        Some(Selection::Preset(i)) => i + 1,
        _ => 0,
    }
}

pub(super) fn pick(index: usize) -> Pick {
    index.checked_sub(1).map(Selection::Preset)
}

/// Whether the menu is shown (the map's mouse stays out of the way while it is).
pub fn is_open() -> bool {
    super::menu_open()
}

fn nearest_sens_idx(sens: f32) -> usize {
    SENS_STEPS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            ((*a - sens).abs())
                .partial_cmp(&((*b - sens).abs()))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map_or(4, |(i, _)| i)
}

/// How long every key must be up after the import's file dialog closed.
const DIALOG_RELEASE: Duration = Duration::from_millis(300);

/// One poll while the menu waits for the keys to come up after the file
/// dialog: the deadline to keep waiting for, or `None` when it is over. A key
/// down (the dialog's Enter, Esc, a click) puts the deadline off again.
fn release_step(until: Instant, now: Instant, anything: bool) -> Option<Instant> {
    if anything {
        Some(now + DIALOG_RELEASE)
    } else if now >= until {
        None
    } else {
        Some(until)
    }
}

/// Bounded variant of [`release_step`]: caps the post-dialog wait at
/// `started + SWALLOW_MAX` so a stuck key cannot wedge input indefinitely.
fn release_step_bounded(
    started: Instant,
    until: Instant,
    now: Instant,
    anything: bool,
) -> Option<Instant> {
    let cap = started + SWALLOW_MAX;
    if now >= cap {
        return None;
    }
    release_step(until.min(cap), now, anything).map(|next| next.min(cap))
}

/// Advances the post-close swallow state when the menu is closed.
/// Returns `(block_title, expired_while_held)` and clears `swallow` once
/// released or past [`SWALLOW_MAX`].
fn post_close_step(
    swallow: &mut Option<Swallow>,
    held: u32,
    pad_buttons: u32,
    raw_vks: &[u8],
    now: Instant,
) -> (bool, bool) {
    let Some(sw) = swallow.as_ref() else {
        return (false, false);
    };
    if sw.active(held, pad_buttons, raw_vks, now) {
        return (true, false);
    }
    let expired_while_held = sw.any_held(held, pad_buttons, raw_vks);
    *swallow = None;
    (false, expired_while_held)
}

/// The menu's share of a poll of the input: `held` menu actions, `pad_buttons`
/// (OR of digital button bitmasks across connected pads, excluding analog
/// stick/trigger drift), and `raw_vks` (currently held keyboard virtual keys).
/// Returns true if the title is to get no input from this poll.
pub fn input_with_state(held: u32, pad_buttons: u32, raw_vks: &[u8]) -> bool {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return false;
    };
    let now = Instant::now();
    s.menu.last_pad_buttons = pad_buttons;
    s.menu.last_vks.clear();
    s.menu.last_vks.extend_from_slice(raw_vks);
    // The settings import's file dialog ran on a thread of its own: take its
    // result, and give the title and the menu nothing while it is open.
    if let Some(result) = super::share::take_picked() {
        let note = super::share::finish_pick(s, result);
        s.menu.note = Some(note);
        s.menu.held = held;
        s.menu.dialog_release = Some((now, now + DIALOG_RELEASE));
        mouse::discard_motion();
        if s.menu.open {
            show(s);
        }
        return true;
    }
    if super::share::picking() {
        s.menu.held = held;
        mouse::discard_motion();
        return true;
    }
    if let Some((started, until)) = s.menu.dialog_release {
        let dialog_held = held != 0 || pad_buttons != 0 || !raw_vks.is_empty();
        s.menu.dialog_release =
            release_step_bounded(started, until, now, dialog_held).map(|next| (started, next));
        // The wait can end by the cap with a key still down: remember it as
        // held, so the next poll does not take it for a fresh press.
        s.menu.held = held;
        return true;
    }
    // While listening for a keybind press, capture the next keyboard key.
    if s.menu.open
        && let Some(mut rb) = s.menu.rebind
    {
        if rb.wait_release {
            let _ = mouse::take_rebind_mouse_vk();
            if (held & CONFIRM) == 0 && raw_vks.is_empty() {
                rb.wait_release = false;
                s.menu.rebind = Some(rb);
            }
            s.menu.held = held;
            return true;
        }
        // Prefer a side/middle mouse button click or non-modifier keyboard key
        // if multiple keys are held at once, while still allowing standalone
        // Shift / Ctrl / Alt bindings.
        let is_modifier = |vk: u8| matches!(vk, 0x10..=0x12 | 0xA0..=0xA5);
        let key_vk = mouse::take_rebind_mouse_vk()
            .or_else(|| {
                raw_vks
                    .iter()
                    .copied()
                    .find(|&vk| vk != 0x79 && !is_modifier(vk))
            })
            .or_else(|| raw_vks.iter().copied().find(|&vk| vk != 0x79));
        if let Some(vk) = key_vk {
            s.menu.rebind = None;
            mouse::set_capturing_rebind(false);
            s.menu.rebind_swallow = Some(Swallow::start(held, pad_buttons, raw_vks, now));
            s.menu.held = held;
            let meta = mouse::CONTROLS[rb.control_idx];
            if vk == 0x1B {
                s.menu.note = Some(i18n::text("controls.status.cancelled").to_owned());
            } else if vk == 0x2E {
                match mouse::rebind_control_slot(meta.key, rb.slot, None) {
                    Ok((_, path)) => {
                        s.menu.note = Some(i18n::format(
                            "controls.status.cleared",
                            &[
                                &meta.label(),
                                &path.file_name().unwrap_or_default().to_string_lossy(),
                            ],
                        ));
                    }
                    Err(e) => {
                        s.menu.note = Some(i18n::format(
                            "controls.status.clear_failed",
                            &[&meta.label(), &e],
                        ));
                    }
                }
            } else {
                match mouse::rebind_control_slot(meta.key, rb.slot, Some(vk)) {
                    Ok((name, path)) => {
                        println!(
                            "controls       rebound {} -> {} (written to {})",
                            meta.key,
                            name,
                            path.display()
                        );
                        s.menu.note = Some(i18n::format(
                            "controls.status.bound",
                            &[
                                &meta.label(),
                                &name,
                                &path.file_name().unwrap_or_default().to_string_lossy(),
                            ],
                        ));
                    }
                    Err(e) => {
                        s.menu.note = Some(i18n::format(
                            "controls.status.bind_failed",
                            &[&meta.label(), &e],
                        ));
                    }
                }
            }
            show(s);
        }
        return true;
    }

    if s.menu.open
        && let Some(ref sw) = s.menu.rebind_swallow
    {
        if !sw.active(held, pad_buttons, raw_vks, now) {
            s.menu.rebind_swallow = None;
            s.menu.held = held;
        } else {
            s.menu.held = held;
            return true;
        }
    }

    let pressed = held & !s.menu.held;
    s.menu.held = held;
    if s.menu.prompt_due && !s.menu.open {
        s.menu.prompt_due = false;
        if super::recommend::open(s, true) {
            s.menu.open = true;
            super::set_menu_open(true);
            s.menu.swallow = None;
            show(s);
            return true;
        }
    }
    if pressed & FIRST_PERSON != 0
        && let Some(o) = s
            .opts
            .iter()
            .position(|o| o.def.target == Target::FirstPerson)
    {
        // Its choices are off, on.
        change(
            s,
            o,
            Some(Selection::Preset(usize::from(!crate::firstperson::on()))),
        );
        if s.menu.open {
            show(s);
        }
    }
    if pressed & TOGGLE != 0 {
        if s.menu.open {
            close(s);
        } else {
            super::reload_resolution(s);
            s.menu.open = true;
            super::set_menu_open(true);
            s.menu.swallow = None;
            show(s);
        }
        return true;
    }
    if !s.menu.open {
        let snapshot = s
            .menu
            .swallow
            .as_ref()
            .map(|sw| (sw.actions, sw.pad_buttons));
        let (block, expired_while_held) =
            post_close_step(&mut s.menu.swallow, held, pad_buttons, raw_vks, now);
        if expired_while_held && let Some((actions, sw_pad)) = snapshot {
            tracing::warn!(
                actions = held & actions,
                pad_buttons = pad_buttons & sw_pad,
                "settings menu: post-close input swallow expired after {} ms with closing input still held",
                SWALLOW_MAX.as_millis()
            );
        }
        return block;
    }
    let mut act = pressed;
    match s.menu.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            s.menu.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => s.menu.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            s.menu.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    if act != 0 {
        act_on(s, act);
        if s.menu.open {
            show(s);
        }
    }
    true
}

/// Mouse actions for the F10 panel, produced by the host's window-message
/// path. An absolute `Select` needs its own setter because the keyboard has
/// no equivalent; the other gestures reuse the menu's keyboard actions.
pub fn feed_mouse(actions: &[larp_trainer::panel_mouse::Action]) {
    use larp_trainer::panel_mouse::Action;
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    if !s.menu.open {
        return;
    }
    let cursor_before = s.menu.cursor;
    let look_before = s.menu.look.row.clone();
    let mut repaint = false;
    for &action in actions {
        match action {
            // Hovering the same row must not repaint the panel on every move.
            Action::Select(index) => select_absolute(s, index),
            Action::Up => { act_on(s, UP); repaint = true; }
            Action::Down => { act_on(s, DOWN); repaint = true; }
            Action::Activate => { act_on(s, CONFIRM); repaint = true; }
            Action::Back => { act_on(s, BACK); repaint = true; }
            Action::Scroll(steps) => {
                let (key, n) = if steps < 0 { (UP, -steps) } else { (DOWN, steps) };
                for _ in 0..n.min(8) {
                    act_on(s, key);
                }
                repaint = true;
            }
        }
        if !s.menu.open {
            break;
        }
    }
    repaint |= cursor_before != s.menu.cursor || look_before != s.menu.look.row;
    if repaint && s.menu.open {
        show(s);
    }
}

fn select_absolute(s: &mut State, index: usize) {
    if s.menu.review.is_some() {
        return;
    }
    if !classic(s) {
        super::look::select(s, index);
        return;
    }
    let page = s.menu.page;
    let len = if page == TAB_CONTROLS {
        control_rows().len()
    } else {
        on_page(s, page).len()
    };
    s.menu.cursor[page] = index.min(len.saturating_sub(1));
    s.menu.note = None;
    keep_cursor_in_view(s);
}

/// Publish the hit boxes of the classic panel from the geometry the GPU
/// overlay recorded while painting it. `top` is the first option shown, so a
/// row's published index is its absolute index on the tab, not its slot.
/// Re-publish from the newest painted geometry. The panel is repainted on
/// the next present after a page change, so the layout captured in `show`
/// can be one paint behind until the pointer is actually used.
pub(super) fn refresh_mouse(s: &State) {
    if !s.menu.open || !classic(s) {
        return;
    }
    let page = s.menu.page;
    let (top, at, len) = if page == TAB_CONTROLS {
        (
            s.menu.top[TAB_CONTROLS],
            s.menu.cursor[TAB_CONTROLS],
            control_rows().len(),
        )
    } else {
        (s.menu.top[page], s.menu.cursor[page], on_page(s, page).len())
    };
    publish_mouse_rows(top, at.min(len.saturating_sub(1)), len);
}

fn publish_mouse_rows(top: usize, selected: usize, len: usize) {
    use larp_trainer::panel_mouse::{Panel, Row};
    if !larp_trainer::panel_mouse::enabled() {
        return;
    }
    let Some(geo) = overlay::middle_geometry() else {
        return;
    };
    // Rows 0..3 are the title, the page's "about" line and a rule.
    let rows = geo
        .rows
        .iter()
        .enumerate()
        .skip(3)
        .take(VISIBLE)
        .enumerate()
        .filter(|(slot, _)| top + slot < len)
        .map(|(slot, (_, &(top_px, bottom_px)))| Row {
            top: top_px,
            bottom: bottom_px,
            index: top + slot,
        })
        .collect();
    larp_trainer::panel_mouse::publish_on(
        Panel::Settings,
        geo.rect,
        rows,
        selected,
        geo.frame,
    );
}

pub(super) fn close(s: &mut State) {
    s.menu.review = None;
    s.menu.open = false;
    s.menu.look.choosing = None;
    super::set_menu_open(false);
    s.menu.edit = None;
    s.menu.rebind = None;
    s.menu.rebind_swallow = None;
    s.menu.dialog_release = None;
    mouse::set_capturing_rebind(false);
    s.menu.repeat = None;
    s.menu.note = None;
    s.menu.swallow = Some(Swallow::start(
        s.menu.held,
        s.menu.last_pad_buttons,
        &s.menu.last_vks,
        Instant::now(),
    ));
    overlay::hide();
}

fn keep_cursor_in_view(s: &mut State) {
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

fn act_on(s: &mut State, act: u32) {
    if s.menu.review.is_some() {
        super::recommend::act_on(s, act);
        return;
    }
    if super::look::act_on_mfg_ask(s, act) {
        return;
    }
    if !classic(s) {
        super::look::act_on(s, act);
        return;
    }
    let page = s.menu.page;
    if page == TAB_CONTROLS {
        act_on_controls(s, act);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let Some(&o) = list.get(at) else { return };
    s.menu.note = None;
    if matches!(o, IMPORT_ROW | EXPORT_ROW) && act & CONFIRM != 0 {
        super::share::action(s, o == IMPORT_ROW);
        return;
    }
    if o == RECOMMEND_ROW && act & CONFIRM != 0 {
        super::recommend::open(s, false);
        return;
    }
    if o == PRESET_ROW && act & CONFIRM != 0 {
        super::preset::set(s, !super::preset::active(&s.file));
        return;
    }
    if o == STYLE_ROW && act & CONFIRM != 0 {
        switch_style(s);
        return;
    }
    if let Some(e) = s.menu.edit.filter(|_| {
        o != STYLE_ROW
            && o != PRESET_ROW
            && o != IMPORT_ROW
            && o != EXPORT_ROW
            && o != RECOMMEND_ROW
    }) {
        let start_i = if o == DISPLAY_ROW {
            Some(display_option())
        } else {
            as_start_row(o)
        };
        let n = if let Some(i) = start_i {
            extra::STARTS[i].values.len()
        } else {
            s.opts[o].def.choices.len() + 1
        };
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + n - 1) % n);
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            if let Some(i) = start_i {
                if super::look::ask_before_mfg(s, i, e) {
                    return;
                }
                extra::set(s, i, e);
            } else {
                change(s, o, pick(e));
            }
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.cursor[page] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[page] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0
        && o != STYLE_ROW
        && o != PRESET_ROW
        && o != IMPORT_ROW
        && o != EXPORT_ROW
        && o != RECOMMEND_ROW
    {
        let start_i = if o == DISPLAY_ROW {
            Some(display_option())
        } else {
            as_start_row(o)
        };
        let fixed = if let Some(i) = start_i {
            extra::fixed(i).then(|| extra::STARTS[i].first.unwrap_or("LARP_*"))
        } else {
            s.opts[o].def.env.filter(|_| s.opts[o].env.is_some())
        };
        match fixed {
            Some(var) => {
                s.menu.note = Some(larp_core::i18n::format("menu.note.fixed_by_env", &[&var]));
            }
            None => {
                s.menu.edit = Some(if let Some(i) = start_i {
                    extra::current(s, i)
                } else {
                    index(s.opts[o].wanted)
                })
            }
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }
    keep_cursor_in_view(s);
}

fn control_choice_count(row: ControlRow) -> usize {
    match row {
        ControlRow::Extra(i) => mouse::extra_count(i),
        ControlRow::Enabled
        | ControlRow::InvertY
        | ControlRow::WheelInvert
        | ControlRow::KeyboardDriving
        | ControlRow::PanelMouse => 2,
        ControlRow::ControllerLayout
        | ControlRow::VehicleAutoCenter
        | ControlRow::ResetDefaults => 3,
        ControlRow::Sensitivity => SENS_STEPS.len(),
        ControlRow::Bind(_) => 0,
    }
}

fn control_current_edit_idx(row: ControlRow) -> usize {
    match row {
        ControlRow::Extra(i) => mouse::extra_value(i),
        ControlRow::ControllerLayout => mouse::controller_layout() as usize,
        ControlRow::Enabled => usize::from(mouse::live_enabled()),
        ControlRow::KeyboardDriving => usize::from(mouse::keyboard_driving_wanted()),
        ControlRow::PanelMouse => usize::from(larp_trainer::panel_mouse_enabled()),
        ControlRow::Sensitivity => nearest_sens_idx(mouse::look_sensitivity()),
        ControlRow::InvertY => usize::from(mouse::look_invert_y()),
        ControlRow::WheelInvert => usize::from(mouse::wheel_invert()),
        ControlRow::VehicleAutoCenter => match mouse::vehicle_auto_center_mode() {
            mouse::AutoCenterMode::Off => 0,
            mouse::AutoCenterMode::Auto => 1,
            mouse::AutoCenterMode::On => 2,
        },
        ControlRow::ResetDefaults => 0, // 0 = cancel, 1 = Standard, 2 = Standard FPS
        ControlRow::Bind(_) => 0,
    }
}

fn control_edit_choice_text(row: ControlRow, idx: usize) -> String {
    let key = match row {
        ControlRow::Extra(i) => return mouse::extra_choice(i, idx),
        ControlRow::ControllerLayout => match idx {
            1 => "controls.layout.classic",
            2 => "controls.layout.left_handed",
            _ => "controls.layout.default",
        },
        ControlRow::Enabled
        | ControlRow::InvertY
        | ControlRow::WheelInvert
        | ControlRow::KeyboardDriving
        | ControlRow::PanelMouse => {
            if idx == 0 {
                "menu.choice.off"
            } else {
                "menu.choice.on"
            }
        }
        ControlRow::VehicleAutoCenter => match idx {
            0 => "menu.choice.off",
            1 => "controls.choice.auto",
            _ => "menu.choice.on",
        },
        ControlRow::Sensitivity => {
            return format!("{:.2}", SENS_STEPS[idx.min(SENS_STEPS.len() - 1)]);
        }
        ControlRow::ResetDefaults => match idx {
            1 => "controls.choice.standard",
            2 => "controls.choice.fps",
            _ => "controls.choice.cancel",
        },
        ControlRow::Bind(_) => return String::new(),
    };
    i18n::text(key).to_owned()
}

fn apply_control_edit(s: &mut State, row: ControlRow, idx: usize) {
    // This preference lives in trainer.ini, not controls.ini, and takes
    // effect at once so the F4/F12 panels pick it up without a restart.
    if row == ControlRow::PanelMouse {
        larp_trainer::set_panel_mouse(idx != 0);
        let (label, _, _, _) = control_row_info(row);
        let value = i18n::text(if idx != 0 {
            "menu.choice.on"
        } else {
            "menu.choice.off"
        });
        let msg = i18n::format("controls.status.changed", &[&label, &value, &"trainer.ini"]);
        println!("controls       menu: {msg}");
        s.menu.note = Some(msg);
        return;
    }
    let res = match row {
        ControlRow::Extra(i) => mouse::set_extra(i, idx),
        ControlRow::ControllerLayout => mouse::set_controller_layout(idx),
        ControlRow::Enabled => mouse::set_live_enabled(idx != 0),
        ControlRow::KeyboardDriving => mouse::set_keyboard_driving(idx != 0),
        ControlRow::Sensitivity => {
            mouse::set_sensitivity(SENS_STEPS[idx.min(SENS_STEPS.len() - 1)])
        }
        ControlRow::InvertY => mouse::set_invert_y(idx != 0),
        ControlRow::WheelInvert => mouse::set_wheel_invert(idx != 0),
        ControlRow::VehicleAutoCenter => mouse::set_vehicle_auto_center_mode(match idx {
            0 => mouse::AutoCenterMode::Off,
            1 => mouse::AutoCenterMode::Auto,
            _ => mouse::AutoCenterMode::On,
        }),
        ControlRow::ResetDefaults => match idx {
            1 => mouse::reset_defaults(),
            2 => mouse::reset_standard_fps(),
            _ => return,
        },
        ControlRow::PanelMouse | ControlRow::Bind(_) => return,
    };
    let msg = match res {
        Ok(path) => {
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            match row {
                ControlRow::ResetDefaults => i18n::format(
                    if idx == 1 {
                        "controls.status.standard"
                    } else {
                        "controls.status.fps"
                    },
                    &[&file],
                ),
                _ => {
                    let (label, value, _, _) = control_row_info(row);
                    i18n::format("controls.status.changed", &[&label, &value, &file])
                }
            }
        }
        Err(e) => i18n::format("controls.status.save_failed", &[&e]),
    };
    println!("controls       menu: {msg}");
    s.menu.note = Some(msg);
}

fn act_on_controls(s: &mut State, act: u32) {
    let rows = control_rows();
    let at = s.menu.cursor[TAB_CONTROLS].min(rows.len().saturating_sub(1));
    let Some(&cur) = rows.get(at) else { return };
    s.menu.note = None;

    if let Some(e) = s.menu.edit {
        let n = control_choice_count(cur);
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + n - 1) % n);
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            apply_control_edit(s, cur, e);
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }

    if act & UP != 0 {
        s.menu.cursor[TAB_CONTROLS] = (at + rows.len() - 1) % rows.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[TAB_CONTROLS] = (at + 1) % rows.len();
    } else if matches!(cur, ControlRow::Bind(_)) && act & (LEFT | RIGHT) != 0 {
        s.menu.binding_slot = usize::from(act & RIGHT != 0);
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (TAB_CONTROLS + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (TAB_CONTROLS + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        match cur {
            ControlRow::Enabled if mouse::controls_mode() == mouse::ControlsMode::Pad => {
                s.menu.note = Some(i18n::text("controls.status.fixed").to_owned());
            }
            ControlRow::Bind(control_idx) => {
                begin_rebind(s, control_idx);
            }
            _ => {
                s.menu.edit = Some(control_current_edit_idx(cur));
            }
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }
    keep_cursor_in_view(s);
}

/// Shared by both menu styles; the selected slot is the only one replaced.
pub(super) fn begin_rebind(s: &mut State, control_idx: usize) {
    mouse::set_capturing_rebind(true);
    s.menu.rebind = Some(Rebind {
        control_idx,
        slot: s.menu.binding_slot,
        wait_release: true,
    });
    s.menu.note = Some(i18n::text("controls.rebind.prompt").to_owned());
}

/// The file's value of option `o` becomes `to`: written to the file at
/// once, and given to the title at once or at the next start.
pub(super) fn change(s: &mut State, o: usize, to: Pick) {
    if s.opts[o].wanted == to {
        return;
    }
    let def = s.opts[o].def;
    let fresh_text = match super::read_text_strict(&s.path) {
        Ok(text) => text,
        Err(e) => {
            s.menu.note = Some(i18n::format("settings.save_failed", &[&e.to_string()]));
            return;
        }
    };
    let mut file = file::File::parse(&fresh_text);
    if file.get(def.key) != s.file.get(def.key) {
        s.menu.note = Some(i18n::text("settings.external_conflict").into());
        return;
    }
    file.set(
        def.key,
        &to.map_or_else(|| "default".to_owned(), |pick| pick.text(def)),
        def.page,
    );
    // Layer-owned live options (FG, DLSS 5 NR, Reflex, …): apply before the
    // disk write. Waiting on antivirus / cloud sync of settings.ini made
    // Streamline FG and NR toggles look like they took effect late.
    let apply_before_save = !def.target.in_block();
    if apply_before_save {
        apply_change(s, o, to);
    }
    if let Err(e) = super::save_checked(&s.path, &file.text(), Some(&fresh_text)) {
        s.menu.note = Some(i18n::format("settings.save_failed", &[&e.to_string()]));
        // Live apply (if any) is kept; only the file failed.
        return;
    }
    s.file = file;
    if !apply_before_save {
        apply_change(s, o, to);
    }
}

/// Apply a menu choice to the running title / layer.
pub(super) fn apply_change(s: &mut State, o: usize, to: Pick) {
    let opt = &mut s.opts[o];
    let (was, def) = (opt.text(opt.wanted), opt.def);
    opt.wanted = to;
    let when = match opt.when(s.live) {
        When::Reset if matches!(def.target, Target::OutputSize { .. }) => {
            opt.queued = Some(to);
            super::OUTPUT_QUEUED.store(true, std::sync::atomic::Ordering::Release);
            "at the render-frame boundary, with back-buffer recreation".to_owned()
        }
        w @ (When::Now | When::Reset) if !def.target.in_block() => {
            opt.running = to;
            super::ours(def.target, to.map(|i| i.value(def)));
            if w == When::Now {
                "at once, by the layer"
            } else {
                "at the title's frame reset, which the layer asks for"
            }
            .to_owned()
        }
        w @ (When::Now | When::Reset) => {
            opt.queued = Some(to);
            QUEUED.store(true, std::sync::atomic::Ordering::Release);
            if w == When::Now {
                "at once"
            } else {
                "at once, by the title's frame reset"
            }
            .to_owned()
        }
        When::Start(why) => {
            if matches!(def.target, Target::OutputSize { .. }) {
                opt.queued = None;
                super::OUTPUT_QUEUED.store(false, std::sync::atomic::Ordering::Release);
            }
            format!("at the next start ({why})")
        }
    };
    println!(
        "settings       menu: {} {} -> {}, {when}; written",
        def.key,
        was,
        opt.text(to)
    );
}

/// Words / characters of `text` in lines of at most `width` display columns.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut col = 0usize;
    let mut is_first_word = true;
    for word in text.split_whitespace() {
        let word_w = larp_core::i18n::display_width(word);
        let need_space = usize::from(!is_first_word && col > 0);
        if col > 0 && col + need_space + word_w <= width {
            let line = lines.last_mut().expect("one line at least");
            if need_space > 0 {
                line.push(' ');
                col += 1;
            }
            line.push_str(word);
            col += word_w;
        } else if word_w <= width {
            if col > 0 {
                lines.push(String::new());
            }
            let line = lines.last_mut().expect("one line at least");
            line.push_str(word);
            col = word_w;
        } else {
            // Long CJK run or unspaced token: break on char boundaries by display width.
            if col > 0 && need_space > 0 {
                let first_cw = word.chars().next().map_or(1, larp_core::i18n::char_width);
                if col + 1 + first_cw <= width {
                    lines.last_mut().expect("one line at least").push(' ');
                    col += 1;
                } else {
                    lines.push(String::new());
                    col = 0;
                }
            }
            for ch in word.chars() {
                let cw = larp_core::i18n::char_width(ch);
                if col > 0 && col + cw > width {
                    lines.push(String::new());
                    col = 0;
                }
                lines.last_mut().expect("one line at least").push(ch);
                col += cw;
            }
        }
        is_first_word = false;
    }
    lines
}

/// Clip translated text on character boundaries, respecting CJK display columns.
fn fit_columns(text: &str, width: usize) -> String {
    if i18n::display_width(text) <= width {
        return text.to_owned();
    }
    let budget = width.saturating_sub(3);
    let mut used = 0;
    let mut result: String = text
        .chars()
        .take_while(|&ch| {
            used += i18n::char_width(ch);
            used <= budget
        })
        .collect();
    result.push_str(&"..."[..width.min(3)]);
    result
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span {
        column,
        text: text.into(),
        tone,
    }
}

fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

fn rule() -> Row {
    row(Band::Rule, Vec::new())
}

fn when_text(when: When) -> (&'static str, Tone) {
    match when {
        When::Now => (larp_core::i18n::text("menu.when.now"), Tone::Now),
        When::Reset => (larp_core::i18n::text("menu.when.reset"), Tone::Now),
        When::Start(_) => (larp_core::i18n::text("menu.when.start"), Tone::Later),
    }
}

pub(super) fn setting_label(def: &larp_game::settings::Setting) -> &str {
    let key = format!("setting.{}.label", def.key);
    larp_core::i18n::lookup(&key).unwrap_or(def.label)
}

pub(super) fn setting_about(def: &larp_game::settings::Setting) -> &str {
    let key = format!("setting.{}.about", def.key);
    larp_core::i18n::lookup(&key).unwrap_or(def.about)
}

fn title_row(page: usize) -> Row {
    let mut title = vec![span(1, larp_core::i18n::text("menu.title"), Tone::Heading)];
    let page_names = [
        larp_core::i18n::text("menu.page.picture"),
        larp_core::i18n::text("menu.page.subtitle"),
        i18n::text("menu.page.controls"),
        larp_core::i18n::text("menu.page.performance"),
        larp_core::i18n::text("menu.page.untested"),
    ];
    let tabs_width: u16 = page_names
        .iter()
        .map(|name| larp_core::i18n::display_width(name) as u16 + 4)
        .sum();
    let mut column = (COLUMNS - 2).saturating_sub(tabs_width);
    for (i, name) in page_names.iter().enumerate() {
        let tone = if i == page { Tone::Value } else { Tone::Dim };
        let text = if i == page {
            format!("[{name}]")
        } else {
            format!(" {name} ")
        };
        let width = larp_core::i18n::display_width(&text) as u16 + 2;
        title.push(span(column, text, tone));
        column += width;
    }
    row(Band::Title, title)
}

fn control_row_info(item: ControlRow) -> (&'static str, String, &'static str, &'static str) {
    let on_off = |v: bool| {
        if v {
            i18n::text("menu.choice.on").to_owned()
        } else {
            i18n::text("menu.choice.off").to_owned()
        }
    };
    match item {
        ControlRow::Extra(i) => (
            mouse::extra_label(i),
            mouse::extra_choice(i, mouse::extra_value(i)),
            "now",
            mouse::extra_about(i),
        ),
        ControlRow::ControllerLayout => (
            i18n::text("controls.layout.label"),
            control_edit_choice_text(item, mouse::controller_layout() as usize),
            "now",
            i18n::text("controls.layout.about"),
        ),
        ControlRow::Enabled => (
            i18n::text("controls.enabled.label"),
            on_off(mouse::live_enabled()),
            if mouse::controls_mode() == mouse::ControlsMode::Pad {
                "env"
            } else {
                "now"
            },
            i18n::text("controls.enabled.about"),
        ),
        ControlRow::Sensitivity => (
            i18n::text("look.start.sensitivity.label"),
            format!("{:.2}", mouse::look_sensitivity()),
            "now",
            i18n::text("controls.sensitivity.about"),
        ),
        ControlRow::InvertY => (
            i18n::text("look.start.invert_y.label"),
            on_off(mouse::look_invert_y()),
            "now",
            i18n::text("controls.invert_y.about"),
        ),
        ControlRow::WheelInvert => (
            i18n::text("look.start.wheel_invert.label"),
            on_off(mouse::wheel_invert()),
            "now",
            i18n::text("controls.wheel.about"),
        ),
        ControlRow::KeyboardDriving => (
            i18n::text("look.start.keyboard_driving.label"),
            on_off(mouse::keyboard_driving_wanted()),
            if crate::vehicle::keyboard_driving_supported() {
                "now"
            } else {
                "unsupported"
            },
            i18n::text("look.start.keyboard_driving.about"),
        ),
        ControlRow::PanelMouse => (
            i18n::text("controls.panel_mouse.label"),
            on_off(larp_trainer::panel_mouse_enabled()),
            "now",
            i18n::text("controls.panel_mouse.about"),
        ),
        ControlRow::VehicleAutoCenter => (
            i18n::text("look.start.vehicle_auto_center.label"),
            match mouse::vehicle_auto_center_mode() {
                mouse::AutoCenterMode::Off => i18n::text("menu.choice.off").to_owned(),
                mouse::AutoCenterMode::Auto => i18n::text("controls.choice.auto").to_owned(),
                mouse::AutoCenterMode::On => i18n::text("menu.choice.on").to_owned(),
            },
            if crate::vehicle::auto_center_hook_active() {
                "now"
            } else {
                "restart"
            },
            i18n::text("controls.vehicle.about"),
        ),
        ControlRow::Bind(i) => {
            let m = mouse::CONTROLS[i];
            (m.label(), mouse::format_binding(m.key), "rebind", m.about())
        }
        ControlRow::ResetDefaults => (
            i18n::text("controls.reset.label"),
            i18n::text("controls.choice.choose").to_owned(),
            "action",
            i18n::text("controls.reset.about"),
        ),
    }
}

fn show_controls(s: &State) {
    let list = control_rows();
    let at = s.menu.cursor[TAB_CONTROLS].min(list.len().saturating_sub(1));
    let top = s.menu.top[TAB_CONTROLS];
    let mut rows = Vec::new();
    rows.push(title_row(TAB_CONTROLS));
    rows.push(row(
        Band::Plain,
        vec![
            span(
                1,
                fit_columns(i18n::text("controls.page_about"), (WHEN_AT + 4) as usize),
                Tone::Dim,
            ),
            span(WHEN_AT + 6, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());

    for slot in 0..VISIBLE {
        let Some(&item) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = top + slot == at;
        let (label, mut value, tag, _) = control_row_info(item);
        if selected && let ControlRow::Bind(i) = item {
            value = mouse::format_binding_slot(mouse::CONTROLS[i].key, s.menu.binding_slot);
        }
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let mut spans = vec![span(
            LABEL_AT,
            fit_columns(label, (VALUE_AT - LABEL_AT - 1) as usize),
            label_tone,
        )];
        let tag_text = i18n::text(match tag {
            "unsupported" => "controls.driving.unavailable",
            "env" => "menu.when.env",
            "now" => "menu.when.now",
            "restart" => "menu.when.start",
            "rebind" => "controls.tag.rebind",
            _ => "controls.tag.action",
        });
        let tag_tone = match tag {
            "env" => Tone::Fixed,
            _ => Tone::Now,
        };
        if selected && s.menu.rebind.is_some() {
            spans.push(span(
                VALUE_AT,
                i18n::text("controls.rebind.press"),
                Tone::Later,
            ));
            spans.push(span(
                WHEN_AT,
                i18n::text("controls.tag.listening"),
                Tone::Later,
            ));
        } else if selected && let Some(e) = s.menu.edit {
            spans.push(span(
                VALUE_AT,
                format!("< {} >", control_edit_choice_text(item, e)),
                Tone::Value,
            ));
            spans.push(span(WHEN_AT, tag_text, tag_tone));
        } else {
            spans.push(span(VALUE_AT, value, Tone::Value));
            spans.push(span(WHEN_AT, tag_text, tag_tone));
        }
        if spans.iter().any(|sp| {
            sp.column == VALUE_AT && i18n::display_width(&sp.text) as u16 >= WHEN_AT - VALUE_AT
        }) {
            spans.retain(|sp| sp.column != WHEN_AT);
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }

    rows.push(rule());
    let selected_about = list
        .get(at)
        .map(|&item| control_row_info(item).3)
        .unwrap_or("");
    let mut about = wrap(selected_about, (COLUMNS - 2) as usize);
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }

    let effect_text = if s.menu.rebind.is_some() {
        i18n::text("controls.effect.rebind").to_owned()
    } else if matches!(list.get(at), Some(ControlRow::PanelMouse)) {
        i18n::text("controls.panel_mouse.effect").to_owned()
    } else if matches!(list.get(at), Some(ControlRow::KeyboardDriving)) {
        super::extra::driving_note()
            .unwrap_or(i18n::text("controls.effect.live"))
            .to_owned()
    } else if let Some(ControlRow::Bind(i)) = list.get(at).copied() {
        i18n::format(
            "controls.effect.default",
            &[&mouse::CONTROLS[i].default_text],
        )
    } else {
        i18n::text("controls.effect.live").to_owned()
    };
    let mut effect = wrap(&effect_text, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(
            Band::Plain,
            vec![span(
                1,
                line,
                if s.menu.rebind.is_some() {
                    Tone::Later
                } else {
                    Tone::Now
                },
            )],
        ));
    }

    let status = s.menu.note.clone().unwrap_or_else(|| {
        i18n::format("controls.status.file", &[&mouse::controls_path().display()])
    });
    let status = fit_columns(&status, (COLUMNS - 2) as usize);
    rows.push(row(Band::Plain, vec![span(1, status, Tone::Later)]));
    rows.push(rule());
    let hints = if s.menu.rebind.is_some() {
        i18n::text("controls.hints.rebind")
    } else if s.menu.edit.is_some() {
        i18n::text("menu.hints.edit")
    } else {
        i18n::text("controls.hints.browse")
    };
    for line in wrap(hints, (COLUMNS - 2) as usize) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Dim)]));
    }
    publish_mouse_rows(top, at, list.len());
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

/// The menu as it stands, shown from the next present: the new look, or
/// the classic panel if it is chosen or the new look cannot be painted.
/// MFG Unlocker confirm uses the look overlay even while classic is selected.
fn show(s: &State) {
    if s.menu.review.is_some() {
        super::recommend::show(s);
        return;
    }
    if (!classic(s) || s.menu.look.ask_mfg) && super::look::show(s) {
        return;
    }
    show_classic(s);
}

/// The classic panel for the menu as it stands.
fn show_classic(s: &State) {
    let page = s.menu.page;
    if page == TAB_CONTROLS {
        show_controls(s);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let top = s.menu.top[page];
    let mut rows = Vec::new();
    rows.push(title_row(page));
    let about_page = match page {
        TAB_PICTURE => larp_core::i18n::text("menu.page_about.picture"),
        TAB_SUBTITLE => larp_core::i18n::text("menu.page_about.subtitle"),
        TAB_PERFORMANCE => larp_core::i18n::text("menu.page_about.performance"),
        _ => larp_core::i18n::text("menu.page_about.untested"),
    };
    rows.push(row(
        Band::Plain,
        vec![
            span(1, about_page, Tone::Dim),
            span(WHEN_AT + 6, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());
    for slot in 0..VISIBLE {
        let Some(&o) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = top + slot == at;
        if o == DISPLAY_ROW || as_start_row(o).is_some() {
            let i = if o == DISPLAY_ROW {
                display_option()
            } else {
                as_start_row(o).expect("start row")
            };
            let fixed = extra::fixed(i);
            let choice = s
                .menu
                .edit
                .filter(|_| selected)
                .unwrap_or_else(|| extra::current(s, i));
            let value = extra::name(extra::STARTS[i].values[choice].1);
            let value = if selected && s.menu.edit.is_some() {
                format!("< {value} >")
            } else {
                value.to_owned()
            };
            let label_key = format!("look.start.{}.label", extra::STARTS[i].key);
            let label = i18n::text(&label_key).to_owned();
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                vec![
                    span(
                        LABEL_AT,
                        label,
                        if selected { Tone::Heading } else { Tone::Text },
                    ),
                    span(
                        VALUE_AT,
                        value,
                        if fixed { Tone::Fixed } else { Tone::Value },
                    ),
                    span(
                        WHEN_AT,
                        i18n::text(if fixed {
                            "menu.when.env"
                        } else {
                            "menu.when.now"
                        }),
                        if fixed { Tone::Fixed } else { Tone::Now },
                    ),
                ],
            ));
            continue;
        }
        if o == RECOMMEND_ROW {
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                vec![
                    span(LABEL_AT, i18n::text("recommend.row.label"), Tone::Text),
                    span(VALUE_AT, i18n::text("recommend.row.value"), Tone::Value),
                ],
            ));
            continue;
        }
        if matches!(o, IMPORT_ROW | EXPORT_ROW) {
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                vec![
                    span(LABEL_AT, super::share::label(o == IMPORT_ROW), Tone::Text),
                    span(VALUE_AT, "Enter", Tone::Value),
                ],
            ));
            continue;
        }
        if o == PRESET_ROW {
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                vec![
                    span(
                        LABEL_AT,
                        larp_core::i18n::text("look.start.graphics_preset.label"),
                        Tone::Text,
                    ),
                    span(
                        VALUE_AT,
                        larp_core::i18n::text(if super::preset::active(&s.file) {
                            "look.preset.performance"
                        } else {
                            "look.preset.restore"
                        }),
                        Tone::Now,
                    ),
                ],
            ));
            continue;
        }
        if o == STYLE_ROW {
            let tone = if selected { Tone::Heading } else { Tone::Text };
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                vec![
                    span(
                        LABEL_AT,
                        larp_core::i18n::text("look.menu_style.label"),
                        tone,
                    ),
                    span(
                        VALUE_AT,
                        larp_core::i18n::text("look.menu_style.classic"),
                        Tone::Value,
                    ),
                    span(WHEN_AT, larp_core::i18n::text("menu.when.now"), Tone::Now),
                ],
            ));
            continue;
        }
        let opt = &s.opts[o];
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let mut spans = vec![span(LABEL_AT, setting_label(opt.def), label_tone)];
        match (&opt.env, s.menu.edit.filter(|_| selected)) {
            (Some((_, value)), _) => {
                spans.push(span(
                    VALUE_AT,
                    super::display_choice(opt.def.target, &opt.number(*value)),
                    Tone::Fixed,
                ));
                spans.push(span(
                    WHEN_AT,
                    larp_core::i18n::text("menu.when.env"),
                    Tone::Fixed,
                ));
            }
            (None, Some(e)) => {
                spans.push(span(
                    VALUE_AT,
                    format!("< {} >", opt.display_text(pick(e))),
                    Tone::Value,
                ));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
            (None, None) => {
                spans.push(span(VALUE_AT, opt.display_text(opt.wanted), Tone::Value));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
        }
        // A value longer than its column: the when-column gives way to it.
        if spans.iter().any(|sp| {
            sp.column == VALUE_AT
                && larp_core::i18n::display_width(&sp.text) as u16 >= WHEN_AT - VALUE_AT
        }) {
            spans.retain(|sp| sp.column != WHEN_AT);
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }
    rows.push(rule());
    let style_row = list.get(at) == Some(&STYLE_ROW);
    let display_row = list.get(at) == Some(&DISPLAY_ROW);
    let start_about = list.get(at).and_then(|&o| {
        let i = if o == DISPLAY_ROW {
            Some(display_option())
        } else {
            as_start_row(o)
        }?;
        Some(format!("look.start.{}.about", extra::STARTS[i].key))
    });
    let selected = list
        .get(at)
        .filter(|&&o| {
            o != STYLE_ROW
                && o != DISPLAY_ROW
                && o != PRESET_ROW
                && o != IMPORT_ROW
                && o != EXPORT_ROW
                && o != RECOMMEND_ROW
                && as_start_row(o).is_none()
        })
        .map(|&o| &s.opts[o]);
    let mut about = match selected {
        Some(o) => wrap(setting_about(o.def), (COLUMNS - 2) as usize),
        None if matches!(list.get(at), Some(&IMPORT_ROW) | Some(&EXPORT_ROW)) => {
            wrap(super::share::help(), (COLUMNS - 2) as usize)
        }
        None if list.get(at) == Some(&PRESET_ROW) => wrap(
            larp_core::i18n::text("look.start.graphics_preset.about"),
            (COLUMNS - 2) as usize,
        ),
        None if list.get(at) == Some(&RECOMMEND_ROW) => {
            wrap(i18n::text("recommend.row.about"), (COLUMNS - 2) as usize)
        }
        None if style_row => wrap(
            larp_core::i18n::text("look.menu_style.about"),
            (COLUMNS - 2) as usize,
        ),
        None if display_row || start_about.is_some() => {
            let key = start_about
                .as_deref()
                .unwrap_or("look.start.display_mode.about");
            wrap(i18n::text(key), (COLUMNS - 2) as usize)
        }
        None => Vec::new(),
    };
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }
    let (effect, effect_tone, state_line) = match selected {
        Some(o) => match (&o.env, o.def.env) {
            (Some((text, _)), Some(var)) => (
                larp_core::i18n::format("menu.effect.env", &[&var, text]),
                Tone::Fixed,
                String::new(),
            ),
            _ => {
                let when = o.when(s.live);
                let tone = if matches!(when, When::Now | When::Reset) {
                    Tone::Now
                } else {
                    Tone::Later
                };
                let running = if o.wanted != o.running && !matches!(when, When::Now | When::Reset) {
                    larp_core::i18n::format("menu.status.this_run", &[&o.display_text(o.running)])
                } else {
                    super::ours_status(o.def.target)
                };
                (file::when_localized(when), tone, running)
            }
        },
        None if display_row || list.get(at).is_some_and(|&o| as_start_row(o).is_some()) => {
            (file::when_localized(When::Now), Tone::Now, String::new())
        }
        None => (String::new(), Tone::Dim, String::new()),
    };
    let mut effect = wrap(&effect, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, effect_tone)]));
    }
    let line = s.menu.note.clone().unwrap_or(state_line);
    rows.push(row(Band::Plain, vec![span(1, line, Tone::Later)]));
    if s.manager.is_none() && selected.is_some_and(|o| o.def.target.in_block()) {
        let last = rows.len() - 1;
        rows[last] = row(
            Band::Plain,
            vec![span(
                1,
                larp_core::i18n::text("menu.status.no_hooks"),
                Tone::Fixed,
            )],
        );
    }
    rows.push(rule());
    let hints = if s.menu.edit.is_some() {
        larp_core::i18n::text("menu.hints.edit")
    } else {
        larp_core::i18n::text("menu.hints.browse")
    };
    for line in wrap(hints, (COLUMNS - 2) as usize) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Dim)]));
    }
    publish_mouse_rows(top, at, list.len());
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

#[cfg(test)]
mod translation_tests {
    use super::*;

    #[test]
    fn classic_display_mode_can_be_saved_reloaded_and_cancelled() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-display-menu-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let mut s = State {
            path: dir.join("settings.ini"),
            file: file::File::parse(""),
            opts: Vec::new(),
            menu: Menu::default(),
            manager: None,
            live: true,
            applied: false,
        };
        let page = on_page(&s, TAB_PICTURE);
        assert_eq!(page.first(), Some(&DISPLAY_ROW));
        assert!(page.contains(&PRESET_ROW));
        for key in CLASSIC_START_KEYS {
            let i = extra::start(key).expect(key);
            assert!(page.contains(&start_row(i)), "{key}");
        }
        assert!(
            page.windows(3)
                .any(|w| w == [STYLE_ROW, IMPORT_ROW, EXPORT_ROW])
        );
        assert_eq!(extra::current(&s, display_option()), 0);
        act_on(&mut s, CONFIRM);
        act_on(&mut s, DOWN);
        act_on(&mut s, CONFIRM);
        assert_eq!(value(&s, "display_mode").as_deref(), Some("borderless"));
        s.menu.values = None; // Read back the actual file, as on the next launch.
        assert_eq!(extra::current(&s, display_option()), 1);
        act_on(&mut s, CONFIRM);
        act_on(&mut s, DOWN);
        act_on(&mut s, BACK);
        assert_eq!(value(&s, "display_mode").as_deref(), Some("borderless"));
        act_on(&mut s, CONFIRM);
        act_on(&mut s, DOWN);
        act_on(&mut s, CONFIRM);
        s.menu.values = None;
        assert_eq!(value(&s, "display_mode").as_deref(), Some("exclusive"));
        act_on(&mut s, CONFIRM);
        act_on(&mut s, DOWN);
        act_on(&mut s, CONFIRM);
        s.menu.values = None;
        assert_eq!(value(&s, "display_mode"), None); // Windowed is the default.
        assert_eq!(extra::current(&s, display_option()), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn topmost_choice_is_saved_and_applied_without_a_frame_reset() {
        let dir = std::env::temp_dir().join(format!(
            "zlarp-topmost-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("options.ini");
        let initial = "[picture]\nwindow_topmost = default\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let def = larp_game::settings::SETTINGS
            .iter()
            .find(|s| s.target == Target::WindowTopmost)
            .unwrap();
        assert_eq!(def.target.layer_default(), Some("off"));
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![super::super::Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                env: None,
            }],
            menu: Menu::default(),
            manager: None,
            live: false,
            applied: true,
        };
        assert!(on_page(&s, TAB_PICTURE).contains(&0));
        assert_eq!(s.opts[0].when(false), When::Now);
        for choice in ["on", "off", "on", "default"] {
            let pick = super::super::parse(def, choice).unwrap();
            change(&mut s, 0, pick);
            assert_eq!(s.opts[0].running, pick);
            assert_eq!(s.opts[0].queued, None);
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("; keep user comments"));
            let loaded = file::File::parse(&text);
            assert_eq!(
                super::super::parse(def, loaded.get(def.key).unwrap()),
                Some(pick)
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ime_choice_is_saved_and_applied_without_a_frame_reset() {
        let _serial = crate::modules::lifecycle::ime_test_lock();
        let dir = std::env::temp_dir().join(format!(
            "zlarp-ime-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("options.ini");
        let initial = "[picture]\nblock_ime = default\n; keep user comments\n";
        std::fs::write(&path, initial).unwrap();
        let def = larp_game::settings::SETTINGS
            .iter()
            .find(|s| s.target == Target::BlockIme)
            .unwrap();
        assert_eq!(def.target.layer_default(), Some("on"));
        let mut s = State {
            path: path.clone(),
            file: file::File::parse(initial),
            opts: vec![super::super::Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                env: None,
            }],
            menu: Menu::default(),
            manager: None,
            live: false,
            applied: true,
        };
        assert!(on_page(&s, TAB_PICTURE).contains(&0));
        assert_eq!(s.opts[0].when(false), When::Now);
        for choice in ["on", "off", "on", "default"] {
            let pick = super::super::parse(def, choice).unwrap();
            change(&mut s, 0, pick);
            assert_eq!(s.opts[0].running, pick);
            assert_eq!(s.opts[0].queued, None);
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("; keep user comments"));
            let loaded = file::File::parse(&text);
            assert_eq!(
                super::super::parse(def, loaded.get(def.key).unwrap()),
                Some(pick)
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_setting_has_translated_label_and_description() {
        for setting in larp_game::settings::SETTINGS {
            for field in ["label", "about"] {
                let key = format!("setting.{}.{field}", setting.key);
                assert!(i18n::lookup(&key).is_some(), "missing {key}");
            }
        }
    }

    #[test]
    fn every_bundled_language_is_selectable_in_settings() {
        let language = larp_game::settings::SETTINGS
            .iter()
            .find(|setting| setting.target == larp_game::settings::Target::Language)
            .unwrap();
        for (tag, _) in i18n::languages() {
            assert!(
                language.choices.iter().any(|choice| choice.text == tag),
                "missing language choice {tag}"
            );
        }
    }

    #[test]
    fn translated_columns_fit_without_splitting_utf8() {
        for text in [
            "繁體中文控制設定",
            "设置 Settings",
            "Français / Türkçe / Łódź",
        ] {
            for width in 0..32 {
                assert!(i18n::display_width(&fit_columns(text, width)) <= width);
                for line in wrap(text, 12) {
                    assert!(i18n::display_width(&line) <= 12);
                }
            }
        }
    }

    #[test]
    fn every_editable_control_has_a_label_and_description() {
        for control in mouse::CONTROLS {
            for field in ["label", "about"] {
                let key = format!("control.{}.{field}", control.key);
                assert!(i18n::lookup(&key).is_some(), "missing {key}");
            }
        }
    }

    #[test]
    fn keys_still_down_after_the_dialog_keep_the_menu_waiting() {
        let t0 = Instant::now();
        let until = t0 + DIALOG_RELEASE;
        // Enter still down: the wait starts over from now.
        let later = t0 + DIALOG_RELEASE * 2;
        assert_eq!(
            release_step(until, later, true),
            Some(later + DIALOG_RELEASE)
        );
        // Nothing down but the time is not up (focus may not be back yet).
        assert_eq!(
            release_step(until, t0 + Duration::from_millis(10), false),
            Some(until)
        );
        // Up for the whole time: over.
        assert_eq!(release_step(until, until, false), None);
        // Bounded variant stops extending once SWALLOW_MAX elapses even if a key stays stuck.
        assert_eq!(
            release_step_bounded(
                t0,
                until,
                t0 + SWALLOW_MAX - Duration::from_millis(50),
                true
            ),
            Some(t0 + SWALLOW_MAX)
        );
        assert_eq!(
            release_step_bounded(t0, until, t0 + SWALLOW_MAX, true),
            None
        );
    }
}

#[cfg(test)]
mod swallow_tests {
    use super::*;

    #[test]
    fn post_close_step_clears_swallow_on_release_and_reports_expiry_when_stuck() {
        let t0 = Instant::now();
        let mut sw = Some(Swallow::start(TOGGLE, 0x3, &[0x79], t0));
        // Held immediately after close: blocks title and keeps swallow armed.
        assert_eq!(
            post_close_step(
                &mut sw,
                TOGGLE,
                0x3,
                &[0x79],
                t0 + Duration::from_millis(50)
            ),
            (true, false)
        );
        assert!(sw.is_some());
        // Released cleanly: unblocks title, clears swallow, no expiry warning.
        assert_eq!(
            post_close_step(&mut sw, 0, 0, &[], t0 + Duration::from_millis(80)),
            (false, false)
        );
        assert!(sw.is_none());
        // Subsequent polls with no swallow stay unblocked.
        assert_eq!(
            post_close_step(&mut sw, 0, 0, &[b'W'], t0 + Duration::from_millis(100)),
            (false, false)
        );

        // Stuck key hitting SWALLOW_MAX: unblocks title, clears swallow, signals expiry.
        let mut stuck = Some(Swallow::start(TOGGLE, 0, &[0x79], t0));
        assert_eq!(
            post_close_step(&mut stuck, TOGGLE, 0, &[0x79], t0 + SWALLOW_MAX),
            (false, true)
        );
        assert!(stuck.is_none());
    }

    #[test]
    fn closing_swallow_ignores_unrelated_keys_and_analog_drift() {
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_millis(20);
        // Closed via Esc (0x1B) or gamepad B (bit 0x8):
        let sw = Swallow::start(BACK, 0x8, &[0x1B], t0);
        assert!(sw.active(BACK, 0x8, &[0x1B], t1));
        assert!(sw.active(0, 0x8, &[], t1));
        assert!(sw.active(0, 0, &[0x1B], t1));
        // Once closing inputs are released, unrelated movement keys, other
        // buttons, or analog stick drift (which does not set pad_buttons)
        // must not keep input blocked (#1254).
        assert!(!sw.active(0, 0, &[b'W'], t1));
        assert!(!sw.active(0, 0x4, &[], t1));
        assert!(!sw.active(0, 0, &[], t1));
    }

    #[test]
    fn closing_swallow_holds_controller_chord_until_both_buttons_release() {
        const VIEW: u32 = 0x2;
        const MENU: u32 = 0x1;
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_millis(20);
        let sw = Swallow::start(TOGGLE, VIEW | MENU, &[], t0);
        // Releasing View while Menu is still held keeps swallowing Menu so Pause does not leak.
        assert!(sw.active(0, MENU, &[], t1));
        // Once both buttons release, input resumes immediately.
        assert!(!sw.active(0, 0, &[], t1));
    }

    #[test]
    fn closing_swallow_keeps_slow_one_second_chord_swallowed_until_release_or_cap() {
        const VIEW: u32 = 0x2;
        const MENU: u32 = 0x1;
        let t0 = Instant::now();
        let sw = Swallow::start(TOGGLE, VIEW | MENU, &[], t0);
        let at_1s = t0 + Duration::from_secs(1);
        // Holding View+Menu for ~1 s (or releasing Menu first while View is
        // still held) must remain swallowed so View does not leak and open the
        // world map right after closing F10.
        assert!(sw.active(TOGGLE, VIEW | MENU, &[], at_1s));
        assert!(sw.active(0, VIEW, &[], at_1s));
        // Releasing the chord resumes title input immediately.
        assert!(!sw.active(0, 0, &[], at_1s + Duration::from_millis(50)));
        // If the chord stays held through the 2 s safety cap, input resumes at the cap.
        assert!(!sw.active(TOGGLE, VIEW | MENU, &[], t0 + SWALLOW_MAX));
    }

    #[test]
    fn closing_swallow_expires_at_deadline_even_if_key_stays_stuck() {
        let t0 = Instant::now();
        let sw = Swallow::start(TOGGLE, 0, &[0x79], t0);
        assert!(sw.active(TOGGLE, 0, &[0x79], t0 + Duration::from_secs(1)));
        assert!(!sw.active(TOGGLE, 0, &[0x79], t0 + SWALLOW_MAX));
    }
}

#[cfg(test)]
mod dialog_cap_tests {
    use super::*;

    fn install(menu: Menu) {
        *super::super::state() = Some(super::super::State {
            path: std::path::PathBuf::new(),
            file: super::super::file::File::parse(""),
            opts: vec![],
            menu,
            manager: None,
            live: false,
            applied: false,
        });
    }

    fn take_state() -> super::super::State {
        let s = super::super::state().take().expect("the installed state");
        super::super::set_menu_open(false);
        s
    }

    /// The wait after the dialog ends at its cap while a key is still down:
    /// that key was never released, so the polls after it must not read it as
    /// a new press.
    #[test]
    fn a_key_still_held_when_the_dialog_wait_hits_its_cap_does_not_fire() {
        let _serial = super::super::test_state_lock();
        for (action, vks) in [(TOGGLE, &[0x79u8][..]), (CONFIRM, &[0x0Du8][..])] {
            let mut menu = Menu::default();
            let now = Instant::now();
            let started = now - SWALLOW_MAX - Duration::from_millis(1);
            menu.dialog_release = Some((started, now));
            menu.held = action;
            install(menu);
            // Past the cap on the first poll, the key down through both.
            input_with_state(action, 0, vks);
            input_with_state(action, 0, vks);
            let s = take_state();
            assert_eq!(s.menu.held, action, "a held key was forgotten");
            assert!(!s.menu.open, "a held key opened the menu: {action:#x}");
            assert!(s.menu.dialog_release.is_none());
        }
    }
}
