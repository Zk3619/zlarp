use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

pub fn read_bytes(at: u64, len: usize) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; len];
    let mut got = 0usize;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            at as *const _,
            buf.as_mut_ptr().cast(),
            len,
            &mut got,
        )
    };
    (ok != 0 && got == len).then_some(buf)
}

pub fn read<T: Copy>(at: u64) -> Option<T> {
    let mut value = std::mem::MaybeUninit::<T>::uninit();
    let mut got = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            at as *const _,
            value.as_mut_ptr().cast(),
            size_of::<T>(),
            &mut got,
        )
    };
    (ok != 0 && got == size_of::<T>()).then(|| unsafe { value.assume_init() })
}

pub fn write<T: Copy>(at: u64, value: T) -> bool {
    let mut written = 0;
    unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            at as *mut _,
            (&value as *const T).cast(),
            size_of::<T>(),
            &mut written,
        ) != 0
            && written == size_of::<T>()
    }
}

pub fn write_bytes(at: u64, bytes: &[u8]) -> bool {
    let mut written = 0;
    unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            at as *mut _,
            bytes.as_ptr().cast(),
            bytes.len(),
            &mut written,
        ) != 0
            && written == bytes.len()
    }
}

pub fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}
