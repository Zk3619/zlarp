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
