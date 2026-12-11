//! Bounded snapshots for the policy's season-setter path. No borrowed title slices.

use std::mem::{MaybeUninit, size_of};
use windows_sys::Win32::System::{
    Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
};

/// # Safety
/// T must admit every bit pattern (integers, raw pointers, or their repr(C)
/// aggregates). Called on the title weather thread under its recursive lock.
pub(super) unsafe fn entry<T: Copy>(base: usize, index: usize, count: usize) -> Option<T> {
    if base == 0 || index >= count || size_of::<T>() == 0 {
        return None;
    }
    let addr = base.checked_add(index.checked_mul(size_of::<T>())?)?;
    addr.checked_add(size_of::<T>())?;
    let mut out = MaybeUninit::<T>::uninit();
    let mut copied = 0;
    // SAFETY: destination is owned and sized; the OS rejects unreadable source.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as *const _,
            out.as_mut_ptr().cast(),
            size_of::<T>(),
            &mut copied,
        )
    };
    if ok == 0 || copied != size_of::<T>() {
        return None;
    }
    // SAFETY: complete copy; caller guarantees T accepts the copied bits.
    Some(unsafe { out.assume_init() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_overflowing_and_unreadable_tables_defer_safely() {
        unsafe {
            assert_eq!(entry::<u32>(0, 0, 1), None);
            assert_eq!(entry::<u32>(usize::MAX - 2, 0, 1), None);
            assert_eq!(entry::<u32>(1, usize::MAX - 1, usize::MAX), None);
            assert_eq!(entry::<u32>(1, 0, 1), None);
        }
    }

    #[test]
    fn valid_snapshot_is_owned_and_respects_count() {
        let mut values = [11u32, 22];
        let addr = values.as_ptr() as usize;
        unsafe {
            let copy = entry::<u32>(addr, 1, values.len());
            values[1] = 99;
            assert_eq!(copy, Some(22));
            assert_eq!(entry::<u32>(addr, 2, values.len()), None);
        }
    }
}
