//! Mode changes run on the HWND owner; stable-frame Present runs on one
//! bounded background executor. Neither makes rendering wait for window
//! messages, and a driver/GPU wait in Present must not occupy the HWND owner.
//! No presenter/GPU lock is acquired by these jobs.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

const MESSAGE: u32 = 0x8000 + 0x52;
struct Job {
    hwnd: usize,
    run: Box<dyn FnOnce() + Send>,
}
fn jobs() -> &'static Mutex<HashMap<usize, Job>> {
    static JOBS: OnceLock<Mutex<HashMap<usize, Job>>> = OnceLock::new();
    JOBS.get_or_init(Mutex::default)
}

pub(super) struct Pending<T> {
    id: usize,
    result: mpsc::Receiver<T>,
}
impl<T> Pending<T> {
    pub(super) fn poll(&self) -> Result<Option<T>, mpsc::TryRecvError> {
        match self.result.try_recv() {
            Ok(value) => Ok(Some(value)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Block until the worker finishes. Used instead of dropping a native
    /// Present when the previous DXGI Present (Streamline FG) overruns a frame.
    pub(super) fn wait(self) -> Result<T, mpsc::RecvError> {
        self.result.recv()
    }
}
impl<T> Drop for Pending<T> {
    fn drop(&mut self) {
        let removed = jobs()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.id);
        drop(removed);
    }
}

fn register<T: Send + 'static>(hwnd: HWND, run: impl FnOnce() -> T + Send + 'static) -> Pending<T> {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (send, result) = mpsc::channel();
    jobs().lock().unwrap_or_else(|e| e.into_inner()).insert(
        id,
        Job {
            hwnd: hwnd.0 as usize,
            run: Box::new(move || {
                let _ = send.send(run());
            }),
        },
    );
    Pending { id, result }
}

pub(super) fn post<T: Send + 'static>(
    hwnd: HWND,
    run: impl FnOnce() -> T + Send + 'static,
) -> windows::core::Result<Pending<T>> {
    let pending = register(hwnd, run);
    // SAFETY: only a token crosses threads; dropping Pending cancels it.
    unsafe { PostMessageW(Some(hwnd), MESSAGE, WPARAM(pending.id), LPARAM(0))? };
    Ok(pending)
}

// A separate executor for stable-frame Present; mode changes keep using post().
pub(super) fn post_present<T: Send + 'static>(
    hwnd: HWND,
    run: impl FnOnce() -> T + Send + 'static,
) -> windows::core::Result<Pending<T>> {
    type Token = (usize, usize);
    static WORKER: OnceLock<Result<mpsc::SyncSender<Token>, std::io::Error>> = OnceLock::new();
    let sender = WORKER
        .get_or_init(|| {
            // One executing and at most one queued job, including during window
            // replacement. Idle workers sleep in recv; no polling or per-frame threads.
            let (send, receive) = mpsc::sync_channel::<Token>(1);
            std::thread::Builder::new()
                .name("larp-present".into())
                .spawn(move || {
                    while let Ok((window, id)) = receive.recv() {
                        execute(HWND(window as *mut _), id);
                    }
                })
                .map(|_| send)
        })
        .as_ref()
        .map_err(|error| {
            windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                format!("present worker: {error}"),
            )
        })?;
    let pending = register(hwnd, run);
    let token = (hwnd.0 as usize, pending.id);
    // Prefer try_send so a healthy path stays non-blocking; if the capacity-1
    // worker is still inside a long Streamline FG Present, **block** instead of
    // returning Full — dropping the Present caused stutter and FG colour flash
    // (play.log: hundreds of "full channel" in one second).
    match sender.try_send(token) {
        Ok(()) => {}
        Err(mpsc::TrySendError::Full(token)) => sender.send(token).map_err(|error| {
            windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                format!("present queue: {error}"),
            )
        })?,
        Err(mpsc::TrySendError::Disconnected(_)) => {
            return Err(windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                "present queue: disconnected",
            ));
        }
    }
    Ok(pending)
}

pub(super) fn handle(hwnd: HWND, message: u32, id: usize) -> bool {
    if message != MESSAGE {
        return false;
    }
    execute(hwnd, id);
    true
}

fn execute(hwnd: HWND, id: usize) {
    let job = {
        let mut jobs = jobs().lock().unwrap_or_else(|e| e.into_inner());
        if jobs.get(&id).is_some_and(|job| job.hwnd == hwnd.0 as usize) {
            jobs.remove(&id)
        } else {
            None
        }
    };
    // DXGI can reenter this window procedure. Never retain the queue lock.
    if let Some(job) = job {
        (job.run)();
    }
}

pub(super) fn destroyed(hwnd: HWND) {
    let removed: Vec<_> = {
        let mut jobs = jobs().lock().unwrap_or_else(|e| e.into_inner());
        let ids: Vec<_> = jobs
            .iter()
            .filter_map(|(id, job)| (job.hwnd == hwnd.0 as usize).then_some(*id))
            .collect();
        ids.into_iter().filter_map(|id| jobs.remove(&id)).collect()
    };
    drop(removed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if handle(hwnd, msg, wp.0) {
            return LRESULT(0);
        }
        if msg == WM_NCDESTROY {
            destroyed(hwnd);
        }
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    #[test]
    fn owner_waiting_for_render_does_not_deadlock_queued_dxgi_work() {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let class = w!("zlarp-window-call-test");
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
                0,
                0,
                64,
                64,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap();
            let result = std::panic::catch_unwind(|| {
                let owner = GetCurrentThreadId();
                let address = hwnd.0 as usize;
                // Reproduce the old cycle with a bounded native SendMessage:
                // owner waits for render, render waits for owner's wndproc.
                let (tx, rx) = mpsc::channel();
                let worker = std::thread::spawn(move || {
                    let sent = SendMessageTimeoutW(
                        HWND(address as *mut _),
                        WM_NULL,
                        WPARAM(0),
                        LPARAM(0),
                        SMTO_BLOCK | SMTO_ABORTIFHUNG,
                        100,
                        None,
                    );
                    tx.send(sent.0).unwrap();
                });
                assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), 0);
                worker.join().unwrap();

                let (tx, rx) = mpsc::channel();
                let worker = std::thread::spawn(move || {
                    let pending = post(HWND(address as *mut _), move || {
                        // Same-thread window notification now completes even
                        // when the operation reenters our window procedure.
                        SendMessageW(
                            HWND(address as *mut _),
                            WM_NULL,
                            Some(WPARAM(0)),
                            Some(LPARAM(0)),
                        );
                        GetCurrentThreadId()
                    })
                    .unwrap();
                    tx.send(pending).unwrap();
                });
                // Intentionally no message pumping until rendering returns.
                let pending = rx.recv_timeout(Duration::from_secs(2)).unwrap();
                worker.join().unwrap();
                assert!(pending.poll().unwrap().is_none());
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, Some(hwnd), MESSAGE, MESSAGE, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                assert_eq!(pending.poll().unwrap(), Some(owner));

                // Present must return to rendering before a driver notification
                // needs the owner, and its GPU wait must not occupy that owner.
                let (returned, render_returned) = mpsc::channel();
                let (started, present_started) = mpsc::channel();
                let (notified, notification_done) = mpsc::channel();
                let (release, gpu_ready) = mpsc::channel();
                let render = std::thread::spawn(move || {
                    let pending = post_present(HWND(address as *mut _), move || {
                        let worker = GetCurrentThreadId();
                        started.send(worker).unwrap();
                        let sent = SendMessageTimeoutW(
                            HWND(address as *mut _),
                            WM_NULL,
                            WPARAM(0),
                            LPARAM(0),
                            SMTO_BLOCK | SMTO_ABORTIFHUNG,
                            1000,
                            None,
                        );
                        notified.send(sent.0 != 0).unwrap();
                        gpu_ready.recv_timeout(Duration::from_secs(2)).unwrap();
                        worker
                    })
                    .unwrap();
                    returned.send(pending).unwrap();
                });
                let pending = render_returned
                    .recv_timeout(Duration::from_secs(2))
                    .unwrap();
                render.join().unwrap();
                // No owner message pumping: the old owner-dispatched Present
                // cannot even start here; a dedicated executor must start.
                let present_thread = present_started
                    .recv_timeout(Duration::from_millis(200))
                    .unwrap();
                assert_ne!(present_thread, owner);
                let deadline = std::time::Instant::now() + Duration::from_secs(1);
                loop {
                    // PeekMessage also dispatches cross-thread SendMessage.
                    let _ = PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_NOREMOVE);
                    if let Ok(sent) = notification_done.try_recv() {
                        assert!(sent);
                        break;
                    }
                    assert!(std::time::Instant::now() < deadline);
                    std::thread::yield_now();
                }
                // Driver notification is serviced, but simulated GPU work is
                // still pending. Owner tasks must run without waiting for it.
                let owner_job = post(hwnd, move || GetCurrentThreadId()).unwrap();
                while PeekMessageW(&mut msg, Some(hwnd), MESSAGE, MESSAGE, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                assert_eq!(owner_job.poll().unwrap(), Some(owner));
                assert!(pending.poll().unwrap().is_none());
                release.send(()).unwrap();
                let deadline = std::time::Instant::now() + Duration::from_secs(1);
                loop {
                    if let Some(thread) = pending.poll().unwrap() {
                        assert_eq!(thread, present_thread);
                        break;
                    }
                    assert!(std::time::Instant::now() < deadline);
                    std::thread::yield_now();
                }

                let pending = post(hwnd, || panic!("cancelled job ran")).unwrap();
                drop(pending);
                while PeekMessageW(&mut msg, Some(hwnd), MESSAGE, MESSAGE, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                let pending = post(hwnd, || panic!("destroyed window's job ran")).unwrap();
                DestroyWindow(hwnd).unwrap();
                assert!(matches!(
                    pending.poll(),
                    Err(mpsc::TryRecvError::Disconnected)
                ));
            });
            if IsWindow(Some(hwnd)).as_bool() {
                DestroyWindow(hwnd).unwrap();
            }
            UnregisterClassW(class, Some(instance.into())).unwrap();
            result.unwrap();
        }
    }
}
