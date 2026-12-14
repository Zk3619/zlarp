//! Windows SEH boundary for calls into the title and third-party addons.
//! The boundary is implemented in Rust/assembler and is available without cpp-backend.
use std::ffi::c_void;
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD, RtlUnwindEx};

// Save every nonvolatile register. A foreign fault unwinds to this frame, then
// takes the same epilogue as a successful call. No Rust-owned resource is created
// between entering the foreign callback and returning to this boundary.
core::arch::global_asm!(
    r#"
.text
.globl zlarp_foreign_call
.p2align 4
.seh_proc zlarp_foreign_call
zlarp_foreign_call:
 push rbp
 .seh_pushreg rbp
 push rbx
 .seh_pushreg rbx
 push rsi
 .seh_pushreg rsi
 push rdi
 .seh_pushreg rdi
 push r12
 .seh_pushreg r12
 push r13
 .seh_pushreg r13
 push r14
 .seh_pushreg r14
 push r15
 .seh_pushreg r15
 sub rsp, 200
 .seh_stackalloc 200
 movdqu [rsp+32], xmm6
 .seh_savexmm xmm6, 32
 movdqu [rsp+48], xmm7
 .seh_savexmm xmm7, 48
 movdqu [rsp+64], xmm8
 .seh_savexmm xmm8, 64
 movdqu [rsp+80], xmm9
 .seh_savexmm xmm9, 80
 movdqu [rsp+96], xmm10
 .seh_savexmm xmm10, 96
 movdqu [rsp+112], xmm11
 .seh_savexmm xmm11, 112
 movdqu [rsp+128], xmm12
 .seh_savexmm xmm12, 128
 movdqu [rsp+144], xmm13
 .seh_savexmm xmm13, 144
 movdqu [rsp+160], xmm14
 .seh_savexmm xmm14, 160
 movdqu [rsp+176], xmm15
 .seh_savexmm xmm15, 176
 .seh_endprologue
 mov rax, rcx
 mov rcx, rdx
 call rax
 xor eax, eax
 jmp zlarp_foreign_return
.globl zlarp_foreign_failed
zlarp_foreign_failed:
 mov eax, 1
zlarp_foreign_return:
 movdqu xmm6, [rsp+32]
 movdqu xmm7, [rsp+48]
 movdqu xmm8, [rsp+64]
 movdqu xmm9, [rsp+80]
 movdqu xmm10, [rsp+96]
 movdqu xmm11, [rsp+112]
 movdqu xmm12, [rsp+128]
 movdqu xmm13, [rsp+144]
 movdqu xmm14, [rsp+160]
 movdqu xmm15, [rsp+176]
 add rsp, 200
 pop r15
 pop r14
 pop r13
 pop r12
 pop rdi
 pop rsi
 pop rbx
 pop rbp
 ret
 .seh_handler zlarp_foreign_handler, @except
.seh_endproc
"#
);
unsafe extern "system" {
    fn zlarp_foreign_call(f: unsafe extern "system" fn(*mut c_void), arg: *mut c_void) -> u32;
    fn zlarp_foreign_failed();
}
#[unsafe(no_mangle)]
unsafe extern "system" fn zlarp_foreign_handler(
    record: *mut EXCEPTION_RECORD,
    frame: *mut c_void,
    _context: *mut CONTEXT,
    _dispatcher: *mut c_void,
) -> i32 {
    // Continue searching during unwind and for debugger break/single-step.
    let r = unsafe { &*record };
    if r.ExceptionFlags & 0x66 != 0 || matches!(r.ExceptionCode as u32, 0x80000003 | 0x80000004) {
        return 1;
    }
    let mut context: CONTEXT = unsafe { std::mem::zeroed() };
    unsafe {
        RtlUnwindEx(
            frame,
            zlarp_foreign_failed as *const () as *const c_void,
            record,
            std::ptr::null(),
            &mut context,
            std::ptr::null(),
        );
    }
    1
}
/// The callback must not hold Rust locks/resources across a foreign call which
/// may fault: SEH intentionally returns an error instead of unwinding Rust values.
pub unsafe fn invoke(f: unsafe extern "system" fn(*mut c_void), arg: *mut c_void) -> bool {
    unsafe { zlarp_foreign_call(f, arg) == 0 }
}

/// Keep closure captures and return storage outside the SEH frame.
/// The closure must not own guards/resources that require unwinding across a foreign fault.
pub fn guarded<R, F: FnMut() -> R>(mut f: F) -> Option<R> {
    struct Call<F, R> {
        f: *mut F,
        out: *mut std::mem::MaybeUninit<R>,
    }
    unsafe extern "system" fn thunk<F: FnMut() -> R, R>(p: *mut std::ffi::c_void) {
        let c = unsafe { &mut *(p as *mut Call<F, R>) };
        unsafe {
            (*c.out).write((*c.f)());
        }
    }
    let mut out = std::mem::MaybeUninit::uninit();
    let mut c = Call {
        f: &mut f,
        out: &mut out,
    };
    if unsafe { invoke(thunk::<F, R>, (&mut c as *mut Call<F, R>).cast()) } {
        Some(unsafe { out.assume_init() })
    } else {
        None
    }
}
