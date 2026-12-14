//! System cursor visibility belongs to the focused game window, independently
//! of relative camera input. The map draws its own cursor after releasing look.
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::UI::WindowsAndMessaging::{self as wm, HCURSOR};

const TIMER: usize = 0x5A4C_4356;
const SIZING: u8 = 1;
const MENU: u8 = 2;

thread_local! {
    static WINDOWS: RefCell<HashMap<usize, Cursor>> = RefCell::new(HashMap::new());
}

/// Set while an optional zlarp panel owns the mouse. The OS cursor must stay
/// visible so the user can point at rows, so [`Cursor::refresh`] reveals it
/// instead of hiding it for camera look.
static PANEL_POINTER: AtomicBool = AtomicBool::new(false);

pub(super) fn set_panel_pointer(on: bool) {
    if PANEL_POINTER.swap(on, Ordering::Release) != on {
        // Re-evaluate every tracked window on change so the arrow appears at
        // once even with no mouse movement.
        WINDOWS.with_borrow_mut(|windows| {
            for (hwnd, cursor) in windows.iter_mut() {
                cursor.refresh(&mut Window(*hwnd as HWND));
            }
        });
    }
}

#[derive(Default)]
struct Cursor {
    hidden: bool,
    restore: usize,
    timer: bool,
    suspended: u8,
    inactive: bool,
}

trait Host {
    fn focused(&self) -> bool;
    fn in_client(&self) -> bool;
    fn current(&self) -> usize;
    fn set(&mut self, cursor: usize);
    fn arrow(&self) -> usize;
    fn start_timer(&mut self) -> bool;
    fn stop_timer(&mut self);
}

impl Cursor {
    fn reveal(&mut self, host: &mut impl Host) {
        // Another window/component may already have supplied the right cursor.
        if self.hidden && host.current() == 0 {
            host.set(if self.restore == 0 {
                host.arrow()
            } else {
                self.restore
            });
        }
        self.hidden = false;
    }

    fn refresh(&mut self, host: &mut impl Host) {
        // An optional panel wants a visible pointer: reveal and stop hiding.
        if PANEL_POINTER.load(Ordering::Acquire) {
            if self.timer {
                host.stop_timer();
                self.timer = false;
            }
            self.reveal(host);
            return;
        }
        let active = !self.inactive && self.suspended == 0 && host.focused();
        if active && !self.timer {
            self.timer = host.start_timer();
        } else if !active && self.timer {
            host.stop_timer();
            self.timer = false;
        }
        if active && host.in_client() {
            let current = host.current();
            if !self.hidden && current != 0 {
                self.restore = current;
            }
            // Also repairs a game's/mod's SetCursor call while stationary.
            host.set(0);
            self.hidden = true;
        } else {
            self.reveal(host);
        }
    }

    fn message(
        &mut self,
        host: &mut impl Host,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> bool {
        match message {
            wm::WM_KILLFOCUS | wm::WM_NCDESTROY => self.inactive = true,
            wm::WM_CANCELMODE => {
                // Cancellation need not change focus (e.g. closing a native
                // menu). Reveal for cancellation, then let the next timer or
                // activation re-evaluate the real window state.
                self.reveal(host);
                return false;
            }
            wm::WM_SETFOCUS => self.inactive = false,
            wm::WM_ACTIVATEAPP => self.inactive = wparam == 0,
            wm::WM_ACTIVATE => self.inactive = wparam as u16 == wm::WA_INACTIVE as u16,
            wm::WM_SIZE if wparam == wm::SIZE_MINIMIZED as usize => self.inactive = true,
            wm::WM_ENTERSIZEMOVE => self.suspended |= SIZING,
            wm::WM_EXITSIZEMOVE => self.suspended &= !SIZING,
            wm::WM_ENTERMENULOOP => self.suspended |= MENU,
            wm::WM_EXITMENULOOP => self.suspended &= !MENU,
            _ => {}
        }
        // Let Windows supply title-bar/resize cursors, including when a client
        // child's WM_SETCURSOR was forwarded to its parent.
        if message == wm::WM_SETCURSOR && lparam as u16 != wm::HTCLIENT as u16 {
            self.reveal(host);
            return false;
        }
        self.refresh(host);
        (message == wm::WM_SETCURSOR && self.hidden) || (message == wm::WM_TIMER && wparam == TIMER)
    }
}

struct Window(HWND);
impl Host for Window {
    fn focused(&self) -> bool {
        // SAFETY: read-only queries of the window whose procedure is running.
        unsafe {
            wm::GetForegroundWindow() == self.0
                && wm::IsWindowVisible(self.0) != 0
                && wm::IsIconic(self.0) == 0
        }
    }
    fn in_client(&self) -> bool {
        let mut point = POINT::default();
        let mut rect = RECT::default();
        // SAFETY: valid output buffers; do not hide over native child controls,
        // another window, or the non-client frame of the game window.
        unsafe {
            wm::GetCursorPos(&mut point) != 0
                && wm::WindowFromPoint(point) == self.0
                && ScreenToClient(self.0, &mut point) != 0
                && wm::GetClientRect(self.0, &mut rect) != 0
                && point.x >= rect.left
                && point.x < rect.right
                && point.y >= rect.top
                && point.y < rect.bottom
        }
    }
    fn current(&self) -> usize {
        // SAFETY: queries this window thread's cursor.
        unsafe { wm::GetCursor() as usize }
    }
    fn set(&mut self, cursor: usize) {
        // SAFETY: null or a shared/current system cursor, on the owning thread.
        unsafe {
            wm::SetCursor(cursor as HCURSOR);
        }
    }
    fn arrow(&self) -> usize {
        // SAFETY: loads a shared system cursor, which must not be destroyed.
        unsafe { wm::LoadCursorW(std::ptr::null_mut(), wm::IDC_ARROW) as usize }
    }
    fn start_timer(&mut self) -> bool {
        // SAFETY: timer messages are delivered to this window's procedure.
        unsafe { wm::SetTimer(self.0, TIMER, 50, None) != 0 }
    }
    fn stop_timer(&mut self) {
        // SAFETY: cancels only our own window timer.
        unsafe {
            wm::KillTimer(self.0, TIMER);
        }
    }
}

/// Run before title/default handling. WM_SETCURSOR must return TRUE when hidden.
pub(super) fn before(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> bool {
    if !relevant(message) || (message == wm::WM_TIMER && wparam != TIMER) {
        return false;
    }
    // SAFETY: only top-level title windows own visibility; child/native controls
    // retain their usual pointer and do not replace a focused game's state.
    if unsafe { wm::GetAncestor(hwnd, wm::GA_ROOT) } != hwnd {
        return false;
    }
    WINDOWS.with_borrow_mut(|windows| {
        let mut host = Window(hwnd);
        if !windows.contains_key(&(hwnd as usize)) && !host.focused() {
            return false;
        }
        let cursor = windows.entry(hwnd as usize).or_default();
        let handled = cursor.message(&mut host, message, wparam, lparam);
        if message == wm::WM_NCDESTROY {
            windows.remove(&(hwnd as usize));
        }
        handled
    })
}

/// Repair cursor changes made by the title's original window procedure too.
pub(super) fn after(hwnd: HWND, message: u32) {
    if !relevant(message)
        || matches!(
            message,
            wm::WM_NCDESTROY | wm::WM_SETCURSOR | wm::WM_TIMER | wm::WM_CANCELMODE
        )
    {
        return;
    }
    WINDOWS.with_borrow_mut(|windows| {
        if let Some(cursor) = windows.get_mut(&(hwnd as usize)) {
            cursor.refresh(&mut Window(hwnd));
        }
    });
}

fn relevant(message: u32) -> bool {
    matches!(
        message,
        wm::WM_SETCURSOR
            | wm::WM_TIMER
            | wm::WM_MOUSEMOVE
            | wm::WM_NCMOUSEMOVE
            | wm::WM_SETFOCUS
            | wm::WM_KILLFOCUS
            | wm::WM_CANCELMODE
            | wm::WM_NCDESTROY
            | wm::WM_ACTIVATE
            | wm::WM_ACTIVATEAPP
            | wm::WM_SIZE
            | wm::WM_WINDOWPOSCHANGED
            | wm::WM_DPICHANGED
            | wm::WM_ENTERSIZEMOVE
            | wm::WM_EXITSIZEMOVE
            | wm::WM_ENTERMENULOOP
            | wm::WM_EXITMENULOOP
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        focus: bool,
        client: bool,
        cursor: usize,
        starts: u32,
        stops: u32,
    }
    impl Default for Fake {
        fn default() -> Self {
            Self {
                focus: true,
                client: true,
                cursor: 42,
                starts: 0,
                stops: 0,
            }
        }
    }
    impl Host for Fake {
        fn focused(&self) -> bool {
            self.focus
        }
        fn in_client(&self) -> bool {
            self.client
        }
        fn current(&self) -> usize {
            self.cursor
        }
        fn set(&mut self, cursor: usize) {
            self.cursor = cursor;
        }
        fn arrow(&self) -> usize {
            42
        }
        fn start_timer(&mut self) -> bool {
            self.starts += 1;
            true
        }
        fn stop_timer(&mut self) {
            self.stops += 1;
        }
    }

    #[test]
    fn map_release_and_stationary_cursor_reset_stay_hidden() {
        let (mut cursor, mut host) = (Cursor::default(), Fake::default());
        cursor.message(&mut host, wm::WM_SETFOCUS, 0, 0);
        // Camera release/map open is deliberately not an input to this policy.
        for _ in 0..100 {
            host.cursor = 73;
            assert!(cursor.message(&mut host, wm::WM_TIMER, TIMER, 0));
            assert_eq!(host.cursor, 0);
        }
        assert_eq!(host.starts, 1);
        host.focus = false;
        cursor.message(&mut host, wm::WM_KILLFOCUS, 0, 0);
        assert_eq!(host.cursor, 42);
        assert_eq!(host.stops, 1);
    }

    #[test]
    fn client_setcursor_is_consumed_but_native_frame_is_not() {
        let (mut cursor, mut host) = (Cursor::default(), Fake::default());
        assert!(cursor.message(&mut host, wm::WM_SETCURSOR, 0, wm::HTCLIENT as isize));
        host.client = false;
        assert!(!cursor.message(&mut host, wm::WM_SETCURSOR, 0, wm::HTCAPTION as isize));
        assert_eq!(host.cursor, 42);
        cursor.refresh(&mut host);
        assert_eq!(host.cursor, 42);
        host.client = true;
        cursor.refresh(&mut host);
        assert_eq!(host.cursor, 0);
    }

    #[test]
    fn nested_native_loops_restore_until_both_have_exited() {
        let (mut cursor, mut host) = (Cursor::default(), Fake::default());
        cursor.refresh(&mut host);
        cursor.message(&mut host, wm::WM_ENTERSIZEMOVE, 0, 0);
        cursor.message(&mut host, wm::WM_ENTERMENULOOP, 0, 0);
        cursor.message(&mut host, wm::WM_EXITSIZEMOVE, 0, 0);
        assert_eq!(host.cursor, 42);
        cursor.message(&mut host, wm::WM_EXITMENULOOP, 0, 0);
        assert_eq!(host.cursor, 0);
    }

    #[test]
    fn focus_loss_minimize_and_destroy_restore_idempotently() {
        for (message, wparam) in [
            (wm::WM_KILLFOCUS, 0),
            (wm::WM_ACTIVATE, wm::WA_INACTIVE as usize),
            (wm::WM_ACTIVATEAPP, 0),
            (wm::WM_SIZE, wm::SIZE_MINIMIZED as usize),
            (wm::WM_NCDESTROY, 0),
        ] {
            let (mut cursor, mut host) = (Cursor::default(), Fake::default());
            cursor.refresh(&mut host);
            cursor.message(&mut host, message, wparam, 0);
            cursor.refresh(&mut host); // post-title callback must not re-hide
            assert_eq!(host.cursor, 42);
            assert_eq!(host.stops, 1);
            cursor.message(&mut host, wm::WM_SETFOCUS, 0, 0);
            assert_eq!(host.cursor, 0);
        }
    }

    #[test]
    fn cancellation_without_focus_change_does_not_disable_hiding() {
        let (mut cursor, mut host) = (Cursor::default(), Fake::default());
        cursor.refresh(&mut host);
        cursor.message(&mut host, wm::WM_CANCELMODE, 0, 0);
        assert_eq!(host.cursor, 42);
        cursor.message(&mut host, wm::WM_TIMER, TIMER, 0);
        assert_eq!(host.cursor, 0);
    }

    #[test]
    fn background_window_does_not_hide_or_start_a_timer() {
        let (mut cursor, mut host) = (
            Cursor::default(),
            Fake {
                focus: false,
                ..Fake::default()
            },
        );
        assert!(!cursor.message(&mut host, wm::WM_SETCURSOR, 0, wm::HTCLIENT as isize));
        assert_eq!(host.cursor, 42);
        assert_eq!(host.starts, 0);
    }

    #[test]
    fn restoration_does_not_replace_another_components_cursor() {
        let (mut cursor, mut host) = (Cursor::default(), Fake::default());
        cursor.refresh(&mut host);
        host.cursor = 99;
        host.focus = false;
        cursor.refresh(&mut host);
        assert_eq!(host.cursor, 99);
    }
}
