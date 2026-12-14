//! Optional mouse control for zlarp's drawn overlays (the trainer menu and the
//! SixM online panel).
//!
//! The overlays are textures painted over the game frame; the game window owns
//! the OS cursor and receives every mouse message. This module is the bridge:
//! a panel publishes the screen-space rectangles of its rows while it is open,
//! and [`on_message`] turns a mouse message into the same navigation actions
//! the keyboard already produces. The host then releases mouse capture while a
//! panel is open (see `gameinput::mouse`), so moving the pointer and clicking a
//! row highlights and activates it instead of aiming a weapon — a click on the
//! panel never reaches the title.
//!
//! Everything here is gated behind [`enabled`]: `LARP_PANEL_MOUSE` provides
//! the startup default, an explicit `panel_mouse=0/1` in `trainer.ini` (or the
//! F10 Controls row) overrides it. The default is **off**: without the opt-in,
//! behaviour is exactly as before and no overlay publishes a layout.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicI8, Ordering};
use std::sync::{LazyLock, Mutex};

/// The opt-in environment variable. `1`, `true`, `on` or `yes` (case
/// insensitive) turn panel mouse control on; anything else leaves it off.
pub const ENABLED_ENV: &str = "LARP_PANEL_MOUSE";

fn parse_enabled(value: Option<&str>) -> bool {
    matches!(
        value
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "1" | "true" | "on" | "yes"
    )
}

static ENABLED: LazyLock<bool> = LazyLock::new(|| parse_enabled(std::env::var(ENABLED_ENV).ok().as_deref()));
/// Runtime override from the F10 setting: -1 = follow the env var, 0 = off,
/// 1 = on. Kept as a signed byte so a single atomic holds all three states.
static OVERRIDE: AtomicI8 = AtomicI8::new(-1);

/// Whether panel mouse control is enabled (F10 setting > startup env var).
pub fn enabled() -> bool {
    match OVERRIDE.load(Ordering::Acquire) {
        0 => false,
        1 => true,
        _ => *ENABLED,
    }
}

/// Set the runtime override. `None` restores the startup env-var default.
pub fn set_enabled(value: Option<bool>) {
    OVERRIDE.store(
        value.map_or(-1, |on| if on { 1 } else { 0 }),
        Ordering::Release,
    );
    if !enabled() {
        // Turning the feature off must drop any captured layout immediately,
        // otherwise messages would keep being consumed with no visible panel.
        clear_all();
    }
}

fn clear_all() {
    let mut layout = lock();
    layout.panel = None;
    layout.rows.clear();
    ACTIVE.store(false, Ordering::Release);
}

/// Which overlay currently owns the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Trainer,
    Online,
    /// F10 settings panel (both the classic and the new look).
    Settings,
}

/// One selectable row's vertical span in client pixels. `index` is the row's
/// absolute index in the panel's list (not its position in the visible window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub top: i32,
    pub bottom: i32,
    pub index: usize,
}

/// The hit geometry published by an open panel. All coordinates are in the
/// game window's client space, which is also the space of a mouse message's
/// `lparam` low/high words.
#[derive(Clone, Debug, Default)]
struct Layout {
    panel: Option<Panel>,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    rows: Vec<Row>,
    selected: usize,
    /// Size of the surface the panel was drawn into, in its own pixels. Mouse
    /// client coordinates are scaled into this space for GPU-overlay panels.
    frame: (u32, u32),
}

static LAYOUT: Mutex<Layout> = Mutex::new(Layout {
    panel: None,
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
    rows: Vec::new(),
    selected: 0,
    frame: (0, 0),
});
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Last pointer position, used to resolve the screen-space coordinates of a
/// wheel message (which carries no client position of its own).
static CURSOR: Mutex<(i32, i32)> = Mutex::new((0, 0));

fn lock() -> std::sync::MutexGuard<'static, Layout> {
    LAYOUT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Publish an open panel's row rectangles. Call every frame (or whenever the
/// layout changes) from the panel's painter. `rect` is `(left, top, right,
/// bottom)` in client pixels; `rows` are the currently visible rows.
pub fn publish(panel: Panel, rect: (i32, i32, i32, i32), rows: Vec<Row>, selected: usize) {
    publish_on(panel, rect, rows, selected, (0, 0));
}

/// Like [`publish`] but for a panel drawn into a GPU framebuffer of `frame`
/// pixels. The host scales mouse client coordinates into this space so the
/// rectangles line up with what was painted. `(0, 0)` means client pixels.
pub fn publish_on(
    panel: Panel,
    rect: (i32, i32, i32, i32),
    rows: Vec<Row>,
    selected: usize,
    frame: (u32, u32),
) {
    if !enabled() {
        return;
    }
    let mut layout = lock();
    layout.panel = Some(panel);
    (layout.left, layout.top, layout.right, layout.bottom) = rect;
    layout.rows = rows;
    layout.selected = selected;
    layout.frame = frame;
    ACTIVE.store(true, Ordering::Release);
}

/// The framebuffer size the active layout was drawn in, or `(0, 0)` for
/// client-space geometry.
pub fn frame_dims() -> (u32, u32) {
    lock().frame
}

/// Clear the published layout when the owning panel closes. `panel` lets a
/// late clear from a panel that no longer owns the mouse do nothing.
pub fn clear(panel: Panel) {
    let mut layout = lock();
    if layout.panel == Some(panel) {
        layout.panel = None;
        layout.rows.clear();
        ACTIVE.store(false, Ordering::Release);
    }
}

/// Whether a mouse-capable overlay is currently open. The host uses this to
/// release capture and to decide whether to route mouse messages here.
/// `ACTIVE` is only ever set by [`publish`], which itself requires [`enabled`],
/// so a true flag already implies the opt-in.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// Which overlay owns the mouse right now.
pub fn owner() -> Option<Panel> {
    if active() { lock().panel } else { None }
}

/// Absolute row index under a client-space point, if any.
pub fn row_at(x: i32, y: i32) -> Option<usize> {
    if !active() {
        return None;
    }
    let layout = lock();
    if x < layout.left || x >= layout.right || y < layout.top || y >= layout.bottom {
        return None;
    }
    layout
        .rows
        .iter()
        .find(|row| y >= row.top && y < row.bottom)
        .map(|row| row.index)
}

/// Whether a client-space point falls inside the open panel.
pub fn inside(x: i32, y: i32) -> bool {
    if !active() {
        return false;
    }
    let layout = lock();
    x >= layout.left && x < layout.right && y >= layout.top && y < layout.bottom
}

/// A navigation action produced from a mouse gesture. These mirror the
/// keyboard navigation the panels already understand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Activate,
    Back,
    /// Move selection to an absolute row index (click / hover).
    Select(usize),
    /// Relative scroll used by the wheel.
    Scroll(i32),
}

/// Record a pointer position (client space). The game sends wheel coordinates
/// in screen space, so the host calls this on each `WM_MOUSEMOVE` and we reuse
/// the last position when a wheel event arrives.
pub fn set_cursor(x: i32, y: i32) {
    let mut cursor = CURSOR.lock().unwrap_or_else(|e| e.into_inner());
    *cursor = (x, y);
}

pub fn cursor() -> (i32, i32) {
    *CURSOR.lock().unwrap_or_else(|e| e.into_inner())
}

/// Translate one mouse window message into zero or more navigation actions.
/// `x`, `y` are client-space coordinates (for the wheel, the last cursor
/// position is used). Returns `true` when the message was consumed and must
/// not be forwarded to the title.
///
/// Message ids are the Win32 `WM_*` values, passed as numbers so this module
/// stays independent of `windows-sys`.
pub fn on_message(message: u32, wparam: usize, x: i32, y: i32) -> (Vec<Action>, bool) {
    if !active() {
        return (Vec::new(), false);
    }
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_RBUTTONDOWN: u32 = 0x0204;
    const WM_MOUSEWHEEL: u32 = 0x020A;

    match message {
        WM_MOUSEMOVE => {
            set_cursor(x, y);
            // Hover highlights a row. Emitting Select is harmless even when it
            // equals the current selection (the panels clamp/ignore a no-op).
            let actions = row_at(x, y).map(|index| vec![Action::Select(index)]).unwrap_or_default();
            (actions, inside(x, y))
        }
        WM_LBUTTONDOWN => {
            set_cursor(x, y);
            if !inside(x, y) {
                return (Vec::new(), false);
            }
            let mut actions = Vec::new();
            if let Some(index) = row_at(x, y) {
                actions.push(Action::Select(index));
            }
            actions.push(Action::Activate);
            (actions, true)
        }
        WM_RBUTTONDOWN => {
            set_cursor(x, y);
            if !inside(x, y) {
                return (Vec::new(), false);
            }
            (vec![Action::Back], true)
        }
        WM_MOUSEWHEEL => {
            // Positive delta = wheel up = move the selection up.
            let delta = ((wparam >> 16) as u16) as i16;
            let steps = (i32::from(delta) / 120).clamp(-4, 4);
            (vec![Action::Scroll(steps)], true)
        }
        _ => (Vec::new(), false),
    }
}

/// Convert an absolute-row action into a relative jump from the selection the
/// panel last published. Used by overlays that can only accept up/down keys.
pub fn select_as_scroll(index: usize) -> Action {
    let layout = lock();
    let current = layout.selected;
    let delta = index as i64 - current as i64;
    Action::Scroll(delta.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        vec![
            Row { top: 40, bottom: 65, index: 0 },
            Row { top: 65, bottom: 90, index: 1 },
            Row { top: 90, bottom: 115, index: 2 },
        ]
    }

    // enabled() is env-driven and cached; test the parser directly.
    #[test]
    fn opt_in_parser() {
        for v in ["1", "true", "TRUE", " on ", "Yes"] {
            assert!(parse_enabled(Some(v)), "{v}");
        }
        for v in [None, Some(""), Some("0"), Some("false"), Some("no"), Some("2")] {
            assert!(!parse_enabled(v), "{v:?}");
        }
    }

    #[test]
    fn click_selects_the_row_and_activates() {
        // Publish directly through the layout so the test is independent of the
        // env-driven enabled() gate.
        {
            let mut l = lock();
            l.panel = Some(Panel::Trainer);
            l.left = 10; l.top = 20; l.right = 310; l.bottom = 200;
            l.rows = rows();
            l.selected = 0;
        }
        ACTIVE.store(true, Ordering::Release);
        let (actions, consumed) = on_message(0x0201, 0, 100, 75);
        assert!(consumed);
        assert_eq!(actions, vec![Action::Select(1), Action::Activate]);
        clear(Panel::Trainer);
    }

    #[test]
    fn wheel_maps_to_relative_scroll() {
        {
            let mut l = lock();
            l.panel = Some(Panel::Online);
            l.left = 0; l.top = 0; l.right = 100; l.bottom = 100;
            l.rows = rows();
            l.selected = 0;
        }
        ACTIVE.store(true, Ordering::Release);
        let (up, consumed) = on_message(0x020A, (120u16 as usize) << 16, 50, 50);
        assert!(consumed);
        assert_eq!(up, vec![Action::Scroll(1)]);
        let (down, _) = on_message(0x020A, ((-120i16) as u16 as usize) << 16, 50, 50);
        assert_eq!(down, vec![Action::Scroll(-1)]);
        clear(Panel::Online);
    }

    #[test]
    fn hover_highlights_and_right_click_goes_back() {
        {
            let mut l = lock();
            l.panel = Some(Panel::Trainer);
            l.left = 0; l.top = 0; l.right = 100; l.bottom = 200;
            l.rows = rows();
            l.selected = 0;
        }
        ACTIVE.store(true, Ordering::Release);
        let (hover, consumed) = on_message(0x0200, 0, 50, 100);
        assert!(consumed);
        assert_eq!(hover, vec![Action::Select(2)]);
        let (back, consumed) = on_message(0x0204, 0, 50, 100);
        assert!(consumed);
        assert_eq!(back, vec![Action::Back]);
        clear(Panel::Trainer);
    }

    #[test]
    fn clicks_outside_the_panel_are_not_consumed() {
        {
            let mut l = lock();
            l.panel = Some(Panel::Trainer);
            l.left = 10; l.top = 20; l.right = 100; l.bottom = 120;
            l.rows = rows();
            l.selected = 0;
        }
        ACTIVE.store(true, Ordering::Release);
        let (actions, consumed) = on_message(0x0201, 0, 500, 500);
        assert!(!consumed);
        assert!(actions.is_empty());
        clear(Panel::Trainer);
    }

    #[test]
    fn clear_is_scoped_to_the_owner() {
        {
            let mut l = lock();
            l.panel = Some(Panel::Trainer);
            l.rows = rows();
        }
        ACTIVE.store(true, Ordering::Release);
        clear(Panel::Online); // wrong owner: must not clear
        assert!(active());
        assert_eq!(owner(), Some(Panel::Trainer));
        clear(Panel::Trainer);
        assert!(!active());
    }
}
