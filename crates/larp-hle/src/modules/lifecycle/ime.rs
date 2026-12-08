//! Per-window IME policy. Native context changes run on the HWND's thread.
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
}

pub(crate) fn set(block: bool) {
    BLOCKED.store(block, Ordering::Release);
    let windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
    for &hwnd in windows.iter() {
        // SAFETY: only posts to our registered windows. Destruction removes
        // each handle under this lock; no callback runs synchronously here.
        unsafe { wm::PostMessageW(hwnd as HWND, WM_APPLY, 0, 0); }
    }
}

pub(super) fn register(hwnd: HWND) {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).push(hwnd as usize);
    apply(hwnd, BLOCKED.load(Ordering::Acquire));
}

pub(super) fn unregister(hwnd: HWND) {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).retain(|&h| h != hwnd as usize);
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
        || (block && matches!(message,
            wm::WM_INPUTLANGCHANGEREQUEST
            | wm::WM_IME_STARTCOMPOSITION | wm::WM_IME_COMPOSITION
            | wm::WM_IME_ENDCOMPOSITION | wm::WM_IME_CHAR))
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
            let hwnd = wm::CreateWindowExW(0, w!("STATIC"), w!("IME policy test"),
                0, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(),
                std::ptr::null_mut(), std::ptr::null());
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
