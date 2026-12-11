//! Per-window IME policy. Native context changes run on the HWND's thread.
use std::sync::atomic::{AtomicI32, AtomicU32};

use super::*;

const WM_APPLY: u32 = wm::WM_APP + 0x51;
const DETACHED: PCWSTR = w!("zlarp.ime.detached");
const CONTEXT: PCWSTR = w!("zlarp.ime.context");
static BLOCKED: AtomicBool = AtomicBool::new(true);
static WINDOWS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

#[cfg(test)]
pub(crate) fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[link(name = "imm32")]
unsafe extern "system" {
    fn ImmAssociateContext(hwnd: HWND, context: *mut c_void) -> *mut c_void;
    fn ImmGetContext(hwnd: HWND) -> *mut c_void;
    fn ImmReleaseContext(hwnd: HWND, context: *mut c_void) -> i32;
    fn ImmGetCompositionStringW(
        context: *mut c_void,
        index: u32,
        buf: *mut c_void,
        len: u32,
    ) -> i32;
    fn ImmSetCompositionWindow(context: *mut c_void, form: *const CompositionForm) -> i32;
    fn ImmSetCandidateWindow(context: *mut c_void, form: *const CandidateForm) -> i32;
}

/// `GCS_RESULTSTR`: the characters the input method just committed.
const GCS_RESULTSTR: u32 = 0x0800;
static COMPOSING: AtomicBool = AtomicBool::new(false);
static COMPOSED: Mutex<String> = Mutex::new(String::new());
static SUPPRESS: Mutex<String> = Mutex::new(String::new());
static CARET_X: AtomicI32 = AtomicI32::new(0);
static CARET_Y: AtomicI32 = AtomicI32::new(0);
static CARET_W: AtomicU32 = AtomicU32::new(0);
static CARET_H: AtomicU32 = AtomicU32::new(0);

#[repr(C)]
struct CompPoint {
    x: i32,
    y: i32,
}
#[repr(C)]
struct CompRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct CompositionForm {
    style: u32,
    pos: CompPoint,
    area: CompRect,
}
#[repr(C)]
struct CandidateForm {
    index: u32,
    style: u32,
    pos: CompPoint,
    area: CompRect,
}

const CFS_POINT: u32 = 0x0002;
const CFS_CANDIDATEPOS: u32 = 0x0040;
const CFS_FORCE_POSITION: u32 = 0x0020;

pub(crate) fn set_caret(x: i32, y: i32, frame_w: u32, frame_h: u32) {
    CARET_X.store(x, Ordering::Relaxed);
    CARET_Y.store(y, Ordering::Relaxed);
    CARET_W.store(frame_w, Ordering::Relaxed);
    CARET_H.store(frame_h, Ordering::Relaxed);
}

/// Puts the input method's candidate window on the chat caret. Overlay pixels
/// are scaled into the window's client area, which is what the IME positions in.
pub(crate) fn aim(hwnd: HWND) {
    let (fw, fh) = (
        CARET_W.load(Ordering::Relaxed),
        CARET_H.load(Ordering::Relaxed),
    );
    if fw == 0 || fh == 0 {
        return;
    }
    let mut client = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` is the window procedure's window. The rect is ours.
    let ok = unsafe { wm::GetClientRect(hwnd, &mut client) };
    if ok == 0 {
        return;
    }
    let (cw, ch) = (client.right - client.left, client.bottom - client.top);
    if cw < 1 || ch < 1 {
        return;
    }
    let x = (i64::from(CARET_X.load(Ordering::Relaxed)) * i64::from(cw) / i64::from(fw)) as i32;
    let y = (i64::from(CARET_Y.load(Ordering::Relaxed)) * i64::from(ch) / i64::from(fh)) as i32;
    let composition = CompositionForm {
        style: CFS_POINT,
        pos: CompPoint { x, y },
        area: CompRect {
            left: x,
            top: y,
            right: x + 320,
            bottom: y + 28,
        },
    };
    let candidate = CandidateForm {
        index: 0,
        style: CFS_CANDIDATEPOS | CFS_FORCE_POSITION,
        pos: CompPoint {
            x,
            y: y.saturating_add(4),
        },
        area: CompRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
    };
    // SAFETY: the context belongs to this window and is released before return.
    unsafe {
        let context = ImmGetContext(hwnd);
        if context.is_null() {
            return;
        }
        let _ = ImmSetCompositionWindow(context, &composition);
        let _ = ImmSetCandidateWindow(context, &candidate);
        ImmReleaseContext(hwnd, context);
    }
}

pub(crate) fn set_composing(on: bool) {
    COMPOSING.store(on, Ordering::Release);
}

pub(crate) fn composing() -> bool {
    COMPOSING.load(Ordering::Acquire)
}

pub(crate) fn clear_pending() {
    COMPOSED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SUPPRESS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// The committed composition, if this message carries one. The same characters
/// often arrive again as `WM_CHAR`; [`eat_committed_char`] drops that copy.
pub(crate) fn capture_result(hwnd: HWND, message: u32, lparam: isize) {
    if message != wm::WM_IME_COMPOSITION || (lparam & GCS_RESULTSTR as isize) == 0 {
        return;
    }
    let Some(text) = composition_string(hwnd) else {
        return;
    };
    if text.is_empty() {
        return;
    }
    SUPPRESS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_str(&text);
    COMPOSED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_str(&text);
}

pub(crate) fn take_composed_text() -> Option<String> {
    let mut text = COMPOSED.lock().unwrap_or_else(|e| e.into_inner());
    if text.is_empty() {
        None
    } else {
        Some(std::mem::take(&mut *text))
    }
}

/// A commit that arrived as `WM_IME_CHAR` rather than a result string.
pub(crate) fn note_ime_char(c: char) {
    let pending = SUPPRESS.lock().unwrap_or_else(|e| e.into_inner());
    let already = pending.chars().next() == Some(c);
    drop(pending);
    if already {
        return;
    }
    SUPPRESS.lock().unwrap_or_else(|e| e.into_inner()).push(c);
    COMPOSED.lock().unwrap_or_else(|e| e.into_inner()).push(c);
}

/// `true` when `c` is the echo of a composition already inserted.
pub(crate) fn eat_committed_char(c: char) -> bool {
    let mut pending = SUPPRESS.lock().unwrap_or_else(|e| e.into_inner());
    let mut chars = pending.chars();
    if chars.next() == Some(c) {
        *pending = chars.as_str().to_string();
        true
    } else {
        pending.clear();
        false
    }
}

fn composition_string(hwnd: HWND) -> Option<String> {
    // SAFETY: `hwnd` is the window whose procedure is running. The context is
    // released before return; the buffer is ours.
    unsafe {
        let context = ImmGetContext(hwnd);
        if context.is_null() {
            return None;
        }
        let bytes = ImmGetCompositionStringW(context, GCS_RESULTSTR, std::ptr::null_mut(), 0);
        let text = if bytes > 0 {
            let mut units = vec![0u16; (bytes as usize) / 2];
            let wrote = ImmGetCompositionStringW(
                context,
                GCS_RESULTSTR,
                units.as_mut_ptr().cast(),
                bytes as u32,
            );
            if wrote > 0 {
                units.truncate((wrote as usize) / 2);
                Some(String::from_utf16_lossy(&units))
            } else {
                None
            }
        } else {
            None
        };
        ImmReleaseContext(hwnd, context);
        text
    }
}

pub(crate) fn set(block: bool) {
    BLOCKED.store(block, Ordering::Release);
    let windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
    for &hwnd in windows.iter() {
        // SAFETY: only posts to our registered windows. Destruction removes
        // each handle under this lock; no callback runs synchronously here.
        unsafe {
            wm::PostMessageW(hwnd as HWND, WM_APPLY, 0, 0);
        }
    }
}

/// Like [`set`], but applies on this thread. Chat opens on the window thread,
/// which is the thread that owns the input context.
pub(crate) fn set_now(block: bool) {
    BLOCKED.store(block, Ordering::Release);
    let windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for hwnd in windows {
        apply(hwnd as HWND, block);
    }
}

pub(crate) fn blocked() -> bool {
    BLOCKED.load(Ordering::Acquire)
}

pub(super) fn register(hwnd: HWND) {
    WINDOWS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(hwnd as usize);
    apply(hwnd, BLOCKED.load(Ordering::Acquire));
}

pub(super) fn unregister(hwnd: HWND) {
    WINDOWS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|&h| h != hwnd as usize);
    apply(hwnd, false);
}

fn apply(hwnd: HWND, block: bool) {
    // SAFETY: called only by creation/destruction or the owning WndProc.
    // Properties belong to this HWND, including a marker when the original
    // context was null. Never destroy a borrowed input context.
    unsafe {
        let detached = !wm::GetPropW(hwnd, DETACHED).is_null();
        if block && !detached {
            // Publish first: ImmAssociateContext can re-enter the WndProc.
            if wm::SetPropW(hwnd, DETACHED, 1usize as *mut c_void) == 0 {
                tracing::warn!("IME: could not mark the game window");
                return;
            }
            let previous = ImmAssociateContext(hwnd, std::ptr::null_mut());
            if !previous.is_null() && wm::SetPropW(hwnd, CONTEXT, previous) == 0 {
                ImmAssociateContext(hwnd, previous);
                wm::RemovePropW(hwnd, DETACHED);
                tracing::warn!("IME: could not retain the input context");
            }
        } else if block && detached {
            // A language/focus change may associate a context again. Keep
            // blocking it without overwriting the original restore handle.
            ImmAssociateContext(hwnd, std::ptr::null_mut());
        } else if !block && detached {
            let previous = wm::RemovePropW(hwnd, CONTEXT);
            wm::RemovePropW(hwnd, DETACHED);
            ImmAssociateContext(hwnd, previous);
        }
    }
}

pub(super) fn message(hwnd: HWND, message: u32) -> bool {
    let block = BLOCKED.load(Ordering::Acquire);
    if matches!(message, WM_APPLY | wm::WM_SETFOCUS | wm::WM_INPUTLANGCHANGE) {
        apply(hwnd, block);
    }
    // Let WM_IME_SETCONTEXT reach native handling: deactivating the old
    // context must still hide any candidate UI that was already open.
    // Our null association prevents activation of a composition context.
    message == WM_APPLY
        || (block
            && matches!(
                message,
                wm::WM_INPUTLANGCHANGEREQUEST
                    | wm::WM_IME_STARTCOMPOSITION
                    | wm::WM_IME_COMPOSITION
                    | wm::WM_IME_ENDCOMPOSITION
                    | wm::WM_IME_CHAR
            ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "imm32")]
    unsafe extern "system" {
        fn ImmCreateContext() -> *mut c_void;
        fn ImmDestroyContext(context: *mut c_void) -> i32;
        fn ImmGetContext(hwnd: HWND) -> *mut c_void;
        fn ImmReleaseContext(hwnd: HWND, context: *mut c_void) -> i32;
    }

    #[test]
    fn live_toggle_restores_the_original_context_and_preserves_null() {
        let _serial = test_lock();
        unsafe fn dispatch_changes(hwnd: HWND) {
            let mut msg = wm::MSG::default();
            // Deliver the same posted policy message as a live F10 change.
            unsafe {
                while wm::PeekMessageW(&mut msg, hwnd, WM_APPLY, WM_APPLY, wm::PM_REMOVE) != 0 {
                    wm::DispatchMessageW(&msg);
                }
            }
        }
        unsafe {
            let hwnd = wm::CreateWindowExW(
                0,
                w!("STATIC"),
                w!("IME policy test"),
                0,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!hwnd.is_null());
            let context = ImmCreateContext();
            assert!(!context.is_null());
            let original = ImmAssociateContext(hwnd, context);
            set(false);
            super::super::hook(hwnd);
            let allowed = ImmGetContext(hwnd);
            assert_eq!(allowed, context);
            ImmReleaseContext(hwnd, allowed);
            set(true);
            dispatch_changes(hwnd);
            assert!(ImmGetContext(hwnd).is_null());
            assert!(message(hwnd, wm::WM_IME_STARTCOMPOSITION));
            assert!(message(hwnd, wm::WM_INPUTLANGCHANGEREQUEST));
            assert!(!message(hwnd, wm::WM_KEYDOWN));
            assert!(!message(hwnd, wm::WM_IME_SETCONTEXT));
            // Focus changes must not overwrite the context saved for restore.
            ImmAssociateContext(hwnd, context);
            message(hwnd, wm::WM_SETFOCUS);
            assert!(ImmGetContext(hwnd).is_null());
            message(hwnd, wm::WM_SETFOCUS);
            set(false);
            dispatch_changes(hwnd);
            let restored = ImmGetContext(hwnd);
            assert_eq!(restored, context);
            ImmReleaseContext(hwnd, restored);
            assert!(!message(hwnd, wm::WM_IME_COMPOSITION));
            set(true);
            dispatch_changes(hwnd);
            assert!(ImmGetContext(hwnd).is_null());
            unregister(hwnd);
            assert_eq!(ImmAssociateContext(hwnd, std::ptr::null_mut()), context);
            // An intentionally context-free window stays context-free.
            register(hwnd);
            set(false);
            dispatch_changes(hwnd);
            assert!(ImmGetContext(hwnd).is_null());
            unregister(hwnd);
            ImmAssociateContext(hwnd, original);
            ImmDestroyContext(context);
            wm::DestroyWindow(hwnd);
            set(true);
        }
    }
}
