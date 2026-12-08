//! Real HWND regression: observe the first show, before a presenter exists.
use super::*;
use std::ptr::null_mut;

#[derive(Default)]
struct Observed {
    shown: Vec<(i32, i32)>,
    visible_sizes: Vec<(i32, i32)>,
}

unsafe extern "system" fn observe(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message == wm::WM_NCCREATE {
            let create = &*(lparam as *const wm::CREATESTRUCTW);
            wm::SetWindowLongPtrW(hwnd, wm::GWLP_USERDATA, create.lpCreateParams as isize);
        }
        let state = wm::GetWindowLongPtrW(hwnd, wm::GWLP_USERDATA) as *mut Observed;
        if !state.is_null() {
            let mut rect = RECT::default();
            wm::GetClientRect(hwnd, &mut rect);
            let size = (rect.right - rect.left, rect.bottom - rect.top);
            if message == wm::WM_SHOWWINDOW && wparam != 0 {
                (*state).shown.push(size);
            }
            if message == wm::WM_WINDOWPOSCHANGED && wm::IsWindowVisible(hwnd) != 0 {
                (*state).visible_sizes.push(size);
            }
        }
        wm::DefWindowProcW(hwnd, message, wparam, lparam)
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
}

#[test]
fn first_show_uses_output_size_and_first_present_does_not_resize() {
    unsafe {
        let previous = SetThreadDpiAwarenessContext(-4);
        let class = w!("zlarp-initial-window-size-test");
        let instance =
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
        assert_ne!(
            wm::RegisterClassW(&wm::WNDCLASSW {
                lpfnWndProc: Some(observe),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            }),
            0
        );
        let result = std::panic::catch_unwind(|| {
            // Both title imports; windows stay off-screen and never activate.
            for ansi in [false, true] {
                for (width, height) in [(1920, 1080), (1280, 720), (1080, 1920), (3440, 1440)] {
                    let mut observed = Observed::default();
                    let style = wm::WS_OVERLAPPEDWINDOW | wm::WS_VISIBLE;
                    let hwnd = create_window(
                        null_mut(),
                        style,
                        (wm::WS_EX_NOACTIVATE | wm::WS_EX_TOOLWINDOW, false),
                        (-20000, -20000, 640, 480),
                        Some((width, height)),
                        |style, (x, y, w, h)| {
                            if ansi {
                                wm::CreateWindowExA(
                                    wm::WS_EX_NOACTIVATE | wm::WS_EX_TOOLWINDOW,
                                    windows_sys::core::s!("zlarp-initial-window-size-test"),
                                    windows_sys::core::s!("startup size test"),
                                    style,
                                    x,
                                    y,
                                    w,
                                    h,
                                    null_mut(),
                                    null_mut(),
                                    instance,
                                    (&raw mut observed).cast(),
                                )
                            } else {
                                wm::CreateWindowExW(
                                    wm::WS_EX_NOACTIVATE | wm::WS_EX_TOOLWINDOW,
                                    class,
                                    w!("startup size test"),
                                    style,
                                    x,
                                    y,
                                    w,
                                    h,
                                    null_mut(),
                                    null_mut(),
                                    instance,
                                    (&raw mut observed).cast(),
                                )
                            }
                        },
                    );
                    assert!(!hwnd.is_null());
                    // Clean up even if the original, visibly fitted path fails.
                    let check = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        assert_eq!(
                            observed.shown,
                            vec![(width as i32, height as i32)],
                            "first show must already match the configured output (ANSI={ansi})"
                        );
                        assert_ne!(wm::IsWindowVisible(hwnd), 0);
                        assert_eq!(
                            wm::GetWindowLongW(hwnd, wm::GWL_STYLE) as u32
                                & (wm::WS_THICKFRAME | wm::WS_MAXIMIZEBOX),
                            0
                        );
                        let count = observed.visible_sizes.len();
                        larp_gpu::prepare_window_size(hwnd, width, height).unwrap();
                        assert_eq!(
                            observed.visible_sizes.len(),
                            count,
                            "first presenter synchronization must be a no-op"
                        );
                    }));
                    wm::DestroyWindow(hwnd);
                    if let Err(error) = check {
                        std::panic::resume_unwind(error);
                    }
                }
            }
        });
        wm::UnregisterClassW(class, instance);
        if previous != 0 {
            SetThreadDpiAwarenessContext(previous);
        }
        if let Err(error) = result {
            std::panic::resume_unwind(error);
        }
    }
}
