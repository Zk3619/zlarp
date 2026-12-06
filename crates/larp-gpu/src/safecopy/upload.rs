//! Bounded SSE2 stores for small writes to write-combined upload memory.
//! Large copies retain `rep movsb`. Every load and store stays inside the
//! requested spans, including the scalar tail at a page boundary.

std::arch::global_asm!(
    ".section .text,\"xr\"",
    ".p2align 4",
    ".globl larp_upload_in_place",
    ".def larp_upload_in_place; .scl 2; .type 32; .endef",
    ".seh_proc larp_upload_in_place",
    "larp_upload_in_place:",
    "push rdi",
    ".seh_pushreg rdi",
    "push rsi",
    ".seh_pushreg rsi",
    ".seh_endprologue",
    "mov rdi, rcx",
    "mov rsi, rdx",
    "mov rcx, r8",
    ".globl larp_upload_in_place_start",
    "larp_upload_in_place_start:",
    "cmp rcx, 2048",
    "ja 8f",
    "cmp rcx, 64",
    "jb 3f",
    "2:",
    "movdqu xmm0, [rsi]",
    "movdqu xmm1, [rsi + 16]",
    "movdqu xmm2, [rsi + 32]",
    "movdqu xmm3, [rsi + 48]",
    "movdqu [rdi], xmm0",
    "movdqu [rdi + 16], xmm1",
    "movdqu [rdi + 32], xmm2",
    "movdqu [rdi + 48], xmm3",
    "add rsi, 64",
    "add rdi, 64",
    "sub rcx, 64",
    "cmp rcx, 64",
    "jae 2b",
    "3:",
    "cmp rcx, 16",
    "jb 5f",
    "4:",
    "movdqu xmm0, [rsi]",
    "movdqu [rdi], xmm0",
    "add rsi, 16",
    "add rdi, 16",
    "sub rcx, 16",
    "cmp rcx, 16",
    "jae 4b",
    "5:",
    // Exact-width tail: do not read a vector beyond the source page.
    "test cl, 8",
    "jz 6f",
    "mov rax, [rsi]",
    "mov [rdi], rax",
    "add rsi, 8",
    "add rdi, 8",
    "6:",
    "test cl, 4",
    "jz 7f",
    "mov eax, [rsi]",
    "mov [rdi], eax",
    "add rsi, 4",
    "add rdi, 4",
    "7:",
    "test cl, 2",
    "jz 9f",
    "mov ax, [rsi]",
    "mov [rdi], ax",
    "add rsi, 2",
    "add rdi, 2",
    "9:",
    "test cl, 1",
    "jz 10f",
    "mov al, [rsi]",
    "mov [rdi], al",
    "jmp 10f",
    "8:",
    "rep movsb",
    ".globl larp_upload_in_place_end",
    "larp_upload_in_place_end:",
    "10:",
    "xor eax, eax",
    "pop rsi",
    "pop rdi",
    "ret",
    ".globl larp_upload_in_place_fault",
    "larp_upload_in_place_fault:",
    "mov eax, 1",
    "pop rsi",
    "pop rdi",
    "ret",
    ".seh_endproc",
);

unsafe extern "C" {
    fn larp_upload_in_place(dst: *mut u8, src: *const u8, len: usize) -> u32;
    static larp_upload_in_place_start: u8;
    static larp_upload_in_place_end: u8;
    static larp_upload_in_place_fault: u8;
}

/// The caller installs the fault handler before entering this routine.
/// Source and destination have the same validity requirements as
/// `safecopy::copy_known`; a fault can leave part of the destination written.
pub(super) unsafe fn copy(src: *const u8, dst: *mut u8, len: usize) -> bool {
    // SAFETY: the caller supplies the spans and installs the backstop.
    unsafe { larp_upload_in_place(dst, src, len) == 0 }
}

/// Only faults inside our bounded copier are handled, never its caller's.
pub(super) fn fault_target(ip: usize) -> Option<usize> {
    let start = std::ptr::addr_of!(larp_upload_in_place_start) as usize;
    let end = std::ptr::addr_of!(larp_upload_in_place_end) as usize;
    (start..end)
        .contains(&ip)
        .then_some(std::ptr::addr_of!(larp_upload_in_place_fault) as usize)
}
