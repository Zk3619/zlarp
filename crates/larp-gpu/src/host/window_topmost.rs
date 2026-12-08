//! Persistent preference; HWND changes run only on its owning window thread.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

static WANTED: AtomicBool = AtomicBool::new(false);

pub(super) fn request(on: bool) {
    WANTED.store(on, Ordering::Release);
}

pub(super) fn apply(hwnd: HWND) -> windows::core::Result<()> {
    set(hwnd, WANTED.load(Ordering::Acquire))
}

fn set(hwnd: HWND, on: bool) -> windows::core::Result<()> {
    // SAFETY: called on this HWND's thread without render/window locks. The
    // flags preserve geometry, activation, visibility and owner placement.
    unsafe {
        SetWindowPos(
            hwnd,
            Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows::core::w;

    extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        // SAFETY: an independent test window with no custom messages.
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    #[test]
    fn toggles_topmost_without_resizing_showing_or_activating_window() {
        // SAFETY: hidden test HWND owned and destroyed by this test thread.
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let class = w!("zlarp-window-topmost-test");
            assert_ne!(
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: instance.into(),
                    lpszClassName: class,
                    ..Default::default()
                }),
                0
            );
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                class,
                WS_OVERLAPPEDWINDOW,
                100,
                100,
                640,
                480,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap();
            let result = std::panic::catch_unwind(|| {
                let mut rect = RECT::default();
                GetWindowRect(hwnd, &mut rect).unwrap();
                let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                let active = GetActiveWindow();
                for on in [true, false, true, true, false] {
                    set(hwnd, on).unwrap();
                    let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
                    assert_eq!(ex & WS_EX_TOPMOST.0 != 0, on);
                    let mut after = RECT::default();
                    GetWindowRect(hwnd, &mut after).unwrap();
                    assert_eq!(after, rect);
                    assert_eq!(GetWindowLongPtrW(hwnd, GWL_STYLE), style);
                    assert!(!IsWindowVisible(hwnd).as_bool());
                    assert_eq!(GetActiveWindow(), active);
                }
            });
            DestroyWindow(hwnd).unwrap();
            UnregisterClassW(class, Some(instance.into())).unwrap();
            result.unwrap();
        }
    }
}
