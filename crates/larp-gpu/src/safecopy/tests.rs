use super::{copy_known, copy_upload};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READWRITE, PAGE_WRITECOMBINE,
    VirtualAlloc, VirtualFree, VirtualProtect,
};

const PAGE: usize = 4096;
const SPAN: usize = 20 * PAGE;

struct Pages(*mut u8);

impl Pages {
    fn new(wc: bool) -> Self {
        // Leave inaccessible pages before and after the writable span.
        let base = unsafe {
            VirtualAlloc(
                std::ptr::null(),
                SPAN + 2 * PAGE,
                MEM_RESERVE | MEM_COMMIT,
                PAGE_NOACCESS,
            )
        };
        assert!(!base.is_null());
        let pages = Self(base.cast());
        let mut old = 0;
        let protection = PAGE_READWRITE | if wc { PAGE_WRITECOMBINE } else { 0 };
        assert_ne!(
            unsafe { VirtualProtect(pages.data().cast(), SPAN, protection, &mut old) },
            0
        );
        pages
    }

    fn data(&self) -> *mut u8 {
        unsafe { self.0.add(PAGE) }
    }

    fn end(&self) -> *mut u8 {
        unsafe { self.data().add(SPAN) }
    }
}

impl Drop for Pages {
    fn drop(&mut self) {
        assert_ne!(unsafe { VirtualFree(self.0.cast(), 0, MEM_RELEASE) }, 0);
    }
}

#[test]
fn upload_matches_guarded_copy_with_unaligned_spans_and_scalar_tails() {
    let src: Vec<u8> = (0..SPAN).map(|i| (i ^ (i >> 8)) as u8).collect();
    let mut reference = vec![0; SPAN];
    let mut result = vec![0; SPAN];
    for len in (0..=300).chain([
        511, 512, 513, 1023, 2047, 2048, 2049, 4095, 4096, 4097, 32767, 32768, 32769, 65537,
    ]) {
        for (s, d) in [(0, 0), (1, 15), (15, 1), (31, 63), (63, 31)] {
            reference.fill(0xa5);
            result.fill(0xa5);
            assert!(copy_known(
                unsafe { src.as_ptr().add(s) },
                unsafe { reference.as_mut_ptr().add(d) },
                len
            ));
            assert!(copy_upload(
                unsafe { src.as_ptr().add(s) },
                unsafe { result.as_mut_ptr().add(d) },
                len
            ));
            assert_eq!(
                reference, result,
                "len={len}, source offset={s}, destination offset={d}"
            );
        }
    }
}

#[test]
fn upload_neither_overreads_nor_overwrites_guarded_page_boundaries() {
    let src = Pages::new(false);
    unsafe { std::slice::from_raw_parts_mut(src.data(), SPAN) }.fill(0x6b);
    for wc in [false, true] {
        let dst = Pages::new(wc);
        for len in (0..=129).chain([
            255, 256, 257, 2047, 2048, 2049, 4095, 4096, 4097, 32767, 32768, 32769, 65537,
        ]) {
            unsafe { std::slice::from_raw_parts_mut(dst.data(), SPAN) }.fill(0xa5);
            assert!(
                copy_upload(
                    unsafe { src.end().sub(len) },
                    unsafe { dst.end().sub(len) },
                    len
                ),
                "len={len}, wc={wc}"
            );
            // Drain write-combined stores before validating the destination.
            unsafe { std::arch::x86_64::_mm_sfence() };
            let result = unsafe { std::slice::from_raw_parts(dst.data(), SPAN) };
            assert!(result[..SPAN - len].iter().all(|&v| v == 0xa5));
            assert!(result[SPAN - len..].iter().all(|&v| v == 0x6b));
        }
    }
}

#[test]
fn upload_faults_return_failure_on_vector_tail_and_large_copy_paths() {
    let src = Pages::new(false);
    let dst = Pages::new(true);
    for len in [
        1, 2, 4, 8, 16, 32, 64, 65, 2048, 2049, 4096, 32768, 32769, 65537,
    ] {
        assert!(
            !copy_upload(src.end(), dst.data(), len),
            "source fault, len={len}"
        );
        assert!(
            !copy_upload(src.data(), dst.end(), len),
            "destination fault, len={len}"
        );
        if len > 1 {
            assert!(
                !copy_upload(unsafe { src.end().sub(len - 1) }, dst.data(), len),
                "crossing source, len={len}"
            );
            assert!(
                !copy_upload(src.data(), unsafe { dst.end().sub(len - 1) }, len),
                "crossing destination, len={len}"
            );
        }
    }
    // A fault must restore nonvolatile registers and leave the copier usable.
    assert!(copy_upload(src.data(), dst.data(), 128));
}

// Exercise the checked upload entry point as used by owned buffer uploads,
// including its host fallback, rather than only the raw assembly copier.
#[test]
fn checked_upload_preserves_view_checks_and_kernel_fallback() {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READWRITE, PAGE_WRITECOMBINE,
        VirtualAlloc, VirtualFree, VirtualProtect,
    };
    struct Mapping(*mut u8, bool);
    impl Drop for Mapping {
        fn drop(&mut self) {
            if self.1 {
                crate::titleviews::views_gone(self.0 as usize, 8192);
            }
            unsafe {
                VirtualFree(self.0.cast(), 0, MEM_RELEASE);
            }
        }
    }
    unsafe {
        let source = Mapping(
            VirtualAlloc(
                std::ptr::null(),
                8192,
                MEM_RESERVE | MEM_COMMIT,
                PAGE_READWRITE,
            )
            .cast::<u8>(),
            true,
        );
        let destination = Mapping(
            VirtualAlloc(
                std::ptr::null(),
                8192,
                MEM_RESERVE | MEM_COMMIT,
                PAGE_READWRITE | PAGE_WRITECOMBINE,
            )
            .cast::<u8>(),
            false,
        );
        assert!(!source.0.is_null() && !destination.0.is_null());
        let from = source.0.add(1);
        let to = destination.0.add(16);
        let bytes = 2048;
        for i in 0..8192 {
            source.0.add(i).write((i ^ (i >> 8)) as u8);
        }

        // Readable but not registered as title memory: the checked fast
        // path must refuse it, and the host must still read via the kernel.
        assert!(!super::read_upload(from, to, bytes));
        assert!(crate::host::read_title_upload(
            from,
            std::slice::from_raw_parts_mut(to, bytes)
        ));
        std::arch::x86_64::_mm_sfence();
        assert_eq!(
            std::slice::from_raw_parts(to, bytes),
            std::slice::from_raw_parts(from, bytes)
        );

        crate::titleviews::title_memory_view(source.0 as usize, 8192, source.0 as usize, 0);
        {
            let _changing = crate::watch::title_memory_remapping(source.0 as usize, 8192);
            assert!(!super::read_upload(from, to, bytes));
            assert!(crate::host::read_title_upload(
                from,
                std::slice::from_raw_parts_mut(to, bytes)
            ));
        }
        for len in [1, 15, 16, 17, 63, 64, 65, 256, 1024, 2048, 2049, 4096] {
            assert!(super::read_upload(from, to, len));
            std::arch::x86_64::_mm_sfence();
            assert_eq!(
                std::slice::from_raw_parts(to, len),
                std::slice::from_raw_parts(from, len)
            );
        }

        // A stale view can still fault: both vector and large copies must
        // return failure, with the same kernel fallback failure as before.
        let mut previous = 0;
        assert_ne!(
            VirtualProtect(
                source.0.add(4096).cast(),
                4096,
                PAGE_NOACCESS,
                &mut previous
            ),
            0
        );
        for len in [16, 65, 2048, 4096] {
            let crossing = source.0.add(4096 - len / 2);
            assert!(!super::read_upload(crossing, to, len));
            assert!(!crate::host::read_title_upload(
                crossing,
                std::slice::from_raw_parts_mut(to, len)
            ));
        }
        assert!(super::read_upload(from, to, bytes));
        crate::titleviews::views_gone(source.0 as usize, 8192);
        assert!(!super::read_upload(from, to, bytes));
    }
}
