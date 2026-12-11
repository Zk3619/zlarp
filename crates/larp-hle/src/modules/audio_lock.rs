//! Optional APU page residency. Allocations own whole pages so VirtualUnlock
//! never releases pages still used by another live audio allocation.
use std::alloc::Layout;
use std::sync::OnceLock;

const CAP: usize = 1 << 30;
const SLACK: usize = 64 << 20;

fn enabled_value(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        let v = v.trim();
        !v.is_empty()
            && !["0", "off", "false", "no"]
                .iter()
                .any(|s| v.eq_ignore_ascii_case(s))
    })
}

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        cfg!(windows) && enabled_value(std::env::var("LARP_AUDIO_LOCK").ok().as_deref())
    })
}

fn page_layout(size: usize, align: usize, page: usize) -> Option<Layout> {
    if !page.is_power_of_two() {
        return None;
    }
    Layout::from_size_align(
        size.max(1).checked_next_multiple_of(page)?,
        align.max(16).max(page),
    )
    .ok()
}

pub(super) fn allocation_layout(size: usize, align: usize) -> Option<Layout> {
    #[cfg(windows)]
    if enabled() {
        use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
        let mut info: SYSTEM_INFO = unsafe { std::mem::zeroed() };
        // SAFETY: an output buffer of the required type.
        unsafe { GetSystemInfo(&mut info) };
        return page_layout(size, align, info.dwPageSize as usize);
    }
    Layout::from_size_align(size.max(1), align.max(16)).ok()
}

fn admitted(held: usize, size: usize) -> Option<usize> {
    held.checked_add(size).filter(|&total| total <= CAP)
}

fn quota(current: usize, total: usize) -> usize {
    current.max(total.saturating_add(SLACK))
}

#[cfg(windows)]
static HELD: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

pub(super) fn lock_pages(ptr: *mut u8, layout: Layout) -> bool {
    if !enabled() {
        return false;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Memory::VirtualLock;
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcess, GetProcessWorkingSetSize, SetProcessWorkingSetSize,
        };
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let Some(total) = admitted(*held, layout.size()) else {
            return false;
        };
        let (mut min, mut max) = (0, 0);
        // SAFETY: current process and valid output buffers. A refused quota or
        // lock simply leaves this block pageable, preserving audio playback.
        unsafe {
            let process = GetCurrentProcess();
            if GetProcessWorkingSetSize(process, &mut min, &mut max) != 0 {
                let wanted = quota(min, total);
                if wanted > min {
                    let _ = SetProcessWorkingSetSize(process, wanted, max.max(wanted));
                }
            }
            if VirtualLock(ptr.cast(), layout.size()) == 0 {
                static WARNED: OnceLock<()> = OnceLock::new();
                WARNED.get_or_init(|| {
                    tracing::warn!("audio page lock refused; continuing with pageable audio memory")
                });
                return false;
            }
        }
        *held = total;
        true
    }
    #[cfg(not(windows))]
    {
        let _ = (ptr, layout);
        false
    }
}

pub(super) fn unlock_pages(ptr: *mut u8, layout: Layout) {
    #[cfg(windows)]
    {
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: caller owns this complete allocation and successfully locked
        // it once. It is unlocked before being returned to the host allocator.
        unsafe { windows_sys::Win32::System::Memory::VirtualUnlock(ptr.cast(), layout.size()) };
        *held = held.saturating_sub(layout.size());
    }
    #[cfg(not(windows))]
    {
        let _ = (ptr, layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_is_opt_in() {
        for value in [
            None,
            Some(""),
            Some(" 0 "),
            Some("OFF"),
            Some("false"),
            Some("no"),
        ] {
            assert!(!enabled_value(value));
        }
        assert!(enabled_value(Some("1")));
    }

    #[test]
    fn blocks_own_complete_disjoint_pages() {
        let layout = page_layout(17, 16, 4096).unwrap();
        assert_eq!(layout.size(), 4096);
        assert_eq!(page_layout(4097, 8192, 4096).unwrap().align(), 8192);
        assert!(page_layout(usize::MAX, 16, 4096).is_none());
        assert!(page_layout(8, 16, 0).is_none());
        unsafe {
            let a = std::alloc::alloc_zeroed(layout);
            let b = std::alloc::alloc_zeroed(layout);
            assert!(!a.is_null() && !b.is_null());
            assert_eq!(a as usize % 4096, 0);
            assert_eq!(b as usize % 4096, 0);
            assert!((a as usize).abs_diff(b as usize) >= 4096);
            std::alloc::dealloc(a, layout);
            std::alloc::dealloc(b, layout);
        }
    }

    #[test]
    fn cap_and_quota_do_not_grow_per_allocation() {
        assert_eq!(admitted(CAP - 4096, 4096), Some(CAP));
        assert_eq!(admitted(CAP, 1), None);
        assert_eq!(admitted(usize::MAX, 1), None);
        let first = quota(0, 4096);
        for _ in 0..1000 {
            assert_eq!(quota(first, 4096), first);
        }
        assert_eq!(quota(first, CAP), CAP + SLACK);
    }
}
