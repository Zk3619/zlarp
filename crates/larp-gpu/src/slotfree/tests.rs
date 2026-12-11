//! Reproduce a free whose tag store faults while unrelated recording
//! threads read another slot in the same descriptor stripe. No GPU needed.

use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::Foundation::{CloseHandle, EXCEPTION_ACCESS_VIOLATION, WAIT_OBJECT_0};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH,
    EXCEPTION_POINTERS, RemoveVectoredExceptionHandler,
};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree,
    VirtualProtect,
};
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};

static ADDRESS: AtomicUsize = AtomicUsize::new(0);
static FAULTED: AtomicUsize = AtomicUsize::new(0);
static RELEASE: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn delayed_write(info: *mut EXCEPTION_POINTERS) -> i32 {
    // Only our write fault; other tests and application handlers are untouched.
    let record = unsafe { &*(*info).ExceptionRecord };
    let address = ADDRESS.load(Ordering::Acquire);
    if address == 0
        || record.ExceptionCode != EXCEPTION_ACCESS_VIOLATION
        || record.NumberParameters < 2
        || record.ExceptionInformation[0] != 1
        || record.ExceptionInformation[1] != address
    {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    unsafe {
        SetEvent(FAULTED.load(Ordering::Relaxed) as _);
        // Bounded even if the test fails before releasing the writer.
        WaitForSingleObject(RELEASE.load(Ordering::Relaxed) as _, 5_000);
        let mut previous = 0;
        if VirtualProtect(address as _, 4096, PAGE_READWRITE, &mut previous) == 0 {
            return EXCEPTION_CONTINUE_SEARCH;
        }
    }
    EXCEPTION_CONTINUE_EXECUTION
}

#[test]
fn faulting_free_does_not_block_a_different_descriptor() {
    // Separate pages, identical stripe: (address >> 5) % 64 repeats every 2048 bytes.
    unsafe {
        let allocation = VirtualAlloc(
            std::ptr::null(),
            8192,
            MEM_RESERVE | MEM_COMMIT,
            PAGE_READWRITE,
        );
        assert!(!allocation.is_null());
        let slot = allocation as usize;
        let other = slot + 4096;
        let record = [u32::from_le_bytes(*b"vVIE"), 42, 7, 11, 12, 13, 14, 15];
        (slot as *mut [u32; 8]).write(record);
        (other as *mut [u32; 8]).write(record);
        let faulted = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let release = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert!(!faulted.is_null() && !release.is_null());
        FAULTED.store(faulted as usize, Ordering::Relaxed);
        RELEASE.store(release as usize, Ordering::Relaxed);
        ADDRESS.store(slot, Ordering::Release);
        let handler = AddVectoredExceptionHandler(1, Some(delayed_write));
        assert!(!handler.is_null());
        let mut previous = 0;
        assert_ne!(
            VirtualProtect(allocation, 4096, PAGE_READONLY, &mut previous),
            0
        );

        let writer = std::thread::spawn(move || super::clear_tag(slot as u64));
        let did_fault = WaitForSingleObject(faulted, 5_000) == WAIT_OBJECT_0;
        let (tx, rx) = std::sync::mpsc::channel();
        let reader = std::thread::spawn(move || {
            tx.send(crate::descriptor::read_record::<8>(other as u64))
                .unwrap();
        });
        let while_writer_blocked = rx.recv_timeout(std::time::Duration::from_millis(250));
        SetEvent(release);
        let written = writer.join();
        let read = reader.join();
        let cleared = (slot as *const [u32; 8]).read();
        ADDRESS.store(0, Ordering::Release);
        RemoveVectoredExceptionHandler(handler);
        CloseHandle(faulted);
        CloseHandle(release);
        VirtualFree(allocation, 0, MEM_RELEASE);

        written.unwrap();
        read.unwrap();
        assert!(
            did_fault,
            "test must hold the real free store inside a write fault"
        );
        assert_eq!(
            while_writer_blocked.ok(),
            Some(record),
            "an unrelated descriptor must remain readable during the free fault"
        );
        assert_eq!(
            cleared,
            [0, 42, 7, 11, 12, 13, 14, 15],
            "free invalidates only the tag"
        );
    }
}

#[test]
fn extracted_returns_allow_queue_and_submission_reentry() {
    static REENTERED: AtomicUsize = AtomicUsize::new(0);
    extern "system" fn callback(_: u64) -> u64 {
        if let Ok(mut q) = super::QUEUE.try_lock() {
            q.push(0, 0);
            let ready = q.take_ready(3, 1, 1, super::LIMIT);
            REENTERED.store(usize::from(ready.slots == [0]), Ordering::Release);
        }
        // With no installed detour, a nested submit remains an idle no-op.
        super::send();
        0
    }
    let ready = {
        let mut q = super::QUEUE.lock().unwrap();
        q.push(0, 0);
        q.take_ready(3, 1, 1, super::LIMIT)
    };
    super::finish_send(callback as *const () as usize, ready);
    assert_eq!(REENTERED.load(Ordering::Acquire), 1);
}
