//! The window's client pixels follow the successfully created present buffers.
//! Only the owning window thread changes the HWND; render threads post updates.

use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

static SIZE: AtomicU64 = AtomicU64::new(0);
thread_local! {
    static APPLYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Retain the latest completed size, including while fullscreen. A delayed
/// message reads this value instead of restoring an earlier queued size.
pub(super) fn queue(hwnd: HWND, width: u32, height: u32) {
    if width == 0 || height == 0 {
        return;
    }
    SIZE.store(
        (u64::from(width) << 32) | u64::from(height),
        Ordering::Release,
    );
    post(hwnd);
}

pub(super) fn post(hwnd: HWND) {
    // SetWindowPos emits WM_SIZE synchronously. The current update already
    // owns that change; do not turn DPI rounding into a message loop.
    if APPLYING.get() {
        return;
    }
    // SAFETY: a plain notification; no HWND mutation or synchronous callback.
    if let Err(error) =
        unsafe { PostMessageW(Some(hwnd), super::WM_APP_WINDOW_SIZE, WPARAM(0), LPARAM(0)) }
    {
        tracing::warn!(%error, "window: could not queue client size update");
    }
}

pub(super) fn apply(hwnd: HWND) -> windows::core::Result<()> {
    let size = SIZE.load(Ordering::Acquire);
    if size == 0 {
        return Ok(());
    }
    APPLYING.with(|applying| {
        let previous = applying.replace(true);
        let result = resize(hwnd, (size >> 32) as u32, size as u32);
        applying.set(previous);
        result
    })
}

pub(super) fn fixed_style(style: WINDOW_STYLE) -> WINDOW_STYLE {
    style & !(WS_THICKFRAME | WS_MAXIMIZEBOX)
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
}

struct PhysicalPixels(isize);

impl PhysicalPixels {
    fn enter() -> Self {
        // SAFETY: a predefined per-monitor V2 context; restored on this thread.
        Self(unsafe { SetThreadDpiAwarenessContext(-4) })
    }
}

impl Drop for PhysicalPixels {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: the context returned by our successful enter call.
            unsafe { SetThreadDpiAwarenessContext(self.0) };
        }
    }
}

pub(super) fn resize(hwnd: HWND, width: u32, height: u32) -> windows::core::Result<()> {
    let _pixels = PhysicalPixels::enter();
    // SAFETY: called on this HWND's owner thread, without render/window locks.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let fixed = fixed_style(WINDOW_STYLE(style as u32));
        if fixed.0 != style as u32 {
            SetWindowLongPtrW(hwnd, GWL_STYLE, fixed.0 as isize);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE
                    | SWP_NOSIZE
                    | SWP_NOZORDER
                    | SWP_NOOWNERZORDER
                    | SWP_NOACTIVATE
                    | SWP_FRAMECHANGED,
            )?;
        }
        // Keep minimization intact. WM_SIZE on restoration queues another
        // update, so a change made while minimized still takes effect.
        if IsIconic(hwnd).as_bool() {
            return Ok(());
        }
        if IsZoomed(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let mut info = WINDOWINFO {
            cbSize: std::mem::size_of::<WINDOWINFO>() as u32,
            ..Default::default()
        };
        GetWindowInfo(hwnd, &mut info)?;
        let client = info.rcClient;
        let outer = info.rcWindow;
        let current = (client.right - client.left, client.bottom - client.top);
        if current == (width as i32, height as i32) {
            return Ok(());
        }
        // Measure the actual non-client area after refreshing the frame.
        // This also handles title-owned HWNDs and DPI-scaled decorations;
        // output dimensions always describe physical client pixels.
        let frame = (
            outer.right - outer.left - current.0,
            outer.bottom - outer.top - current.1,
        );
        let mut requested = (width as i32 + frame.0, height as i32 + frame.1);
        for _ in 0..4 {
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                requested.0,
                requested.1,
                // These dimensions come from completed present buffers. Do not
                // let DefWindowProc clamp them to the monitor's tracking limits
                // (a decorated 2160-pixel client otherwise becomes 2130 pixels).
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOSENDCHANGING,
            )?;
            GetWindowInfo(hwnd, &mut info)?;
            let client = info.rcClient;
            let actual = (client.right - client.left, client.bottom - client.top);
            if actual == (width as i32, height as i32) {
                break;
            }
            requested.0 += width as i32 - actual.0;
            requested.1 += height as i32 - actual.1;
        }
        let actual = (
            info.rcClient.right - info.rcClient.left,
            info.rcClient.bottom - info.rcClient.top,
        );
        if actual != (width as i32, height as i32) {
            tracing::warn!(
                width,
                height,
                actual_width = actual.0,
                actual_height = actual.1,
                "window: DPI virtualization rounded the requested client size"
            );
        }
        tracing::info!(
            width,
            height,
            "window: client size follows present resolution; border resizing disabled"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::core::w;

    extern "system" fn procedure(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // SAFETY: this test window has no application-specific messages.
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    #[test]
    fn client_pixels_follow_resolution_without_a_resizable_frame() {
        let _pixels = PhysicalPixels::enter();
        // SAFETY: an independent hidden window on this test thread, destroyed
        // before unregistering its class; no GPU or application globals used.
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let class = w!("larp-window-size-test");
            assert_ne!(
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: instance.into(),
                    lpszClassName: class,
                    ..Default::default()
                }),
                0
            );
            let initial = WS_OVERLAPPEDWINDOW | WS_CLIPSIBLINGS;
            // A title can create an unaware or system-aware HWND before
            // the presenter exists; the fallback can use per-monitor DPI.
            for context in [-1, -2, -4] {
                let _creation = PhysicalPixels(SetThreadDpiAwarenessContext(context));
                let hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class,
                    class,
                    initial,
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
                let _measure = PhysicalPixels::enter();
                let result = std::panic::catch_unwind(|| {
                    for (width, height) in [
                        (3840, 2160),
                        (1920, 1080),
                        (3440, 1440),
                        (1080, 1920),
                        (320, 200),
                        (2560, 1440),
                    ] {
                        resize(hwnd, width, height).unwrap();
                        let mut info = WINDOWINFO {
                            cbSize: std::mem::size_of::<WINDOWINFO>() as u32,
                            ..Default::default()
                        };
                        GetWindowInfo(hwnd, &mut info).unwrap();
                        let client = info.rcClient;
                        let actual = (client.right - client.left, client.bottom - client.top);
                        if context == -1 {
                            // Unaware HWNDs use a logical pixel grid; fractional
                            // DPI can make a physical dimension unrepresentable.
                            assert!(
                                (actual.0 - width as i32).abs() <= 1
                                    && (actual.1 - height as i32).abs() <= 1,
                                "DPI awareness context {context}: {actual:?} vs {width}x{height}"
                            );
                        } else {
                            assert_eq!(
                                actual,
                                (width as i32, height as i32),
                                "DPI awareness context {context}"
                            );
                        }
                        let style = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
                        assert_eq!((style & (WS_THICKFRAME | WS_MAXIMIZEBOX)).0, 0);
                        assert_eq!((style & initial).0, fixed_style(initial).0);
                        assert!(!IsWindowVisible(hwnd).as_bool());
                    }
                });
                DestroyWindow(hwnd).unwrap();
                if let Err(panic) = result {
                    UnregisterClassW(class, Some(instance.into())).unwrap();
                    std::panic::resume_unwind(panic);
                }
            }
            UnregisterClassW(class, Some(instance.into())).unwrap();
        }
    }
}
