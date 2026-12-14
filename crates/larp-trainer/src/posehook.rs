//! Whole-prologue post-call hooks for the title's skeleton jobs.
//! Derived from Kerosene's persistent pose trampoline; see KEROSENE-CREDITS.md.
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::{
            Debug::{
                CONTEXT, FlushInstructionCache, GetThreadContext, IMAGE_RUNTIME_FUNCTION_ENTRY,
                RtlAddFunctionTable,
            },
            ToolHelp::*,
        },
        Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualProtect},
        Threading::{
            GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, OpenThread, ResumeThread,
            SuspendThread, THREAD_GET_CONTEXT, THREAD_SUSPEND_RESUME,
        },
    },
};

#[repr(C)]
struct Page {
    magic: u64,
    target: u64,
    callback: AtomicU64,
    busy: AtomicI32,
    installed: u32,
    saved: [u8; 24],
    trampoline: u64,
    function: [u32; 3],
    unwind: [u8; 12],
    stub: [u8; 96],
    code: [u8; 64],
}
const MAGIC: u64 = 0x5A4C504F53453031;
pub struct Hook {
    page: usize,
}
unsafe impl Send for Hook {}
impl Hook {
    pub fn attach(
        base: u64,
        rva: u64,
        signature: &[u8],
        callback: unsafe extern "system" fn(u64),
    ) -> Option<Self> {
        let target = base + rva;
        let env = format!("ZLARP_POSE_{target:X}");
        if let Some(p) = std::env::var(&env)
            .ok()
            .and_then(|s| usize::from_str_radix(&s, 16).ok())
        {
            if crate::mem::read::<u64>(p as u64) == Some(MAGIC)
                && crate::mem::read::<u64>(p as u64 + 8) == Some(target)
                && crate::mem::read::<u32>(p as u64 + 28) == Some(1)
            {
                let h = unsafe { &*(p as *const Page) };
                let patched = crate::mem::read::<[u8; 14]>(target)?;
                let stub = std::ptr::addr_of!(h.stub) as u64;
                if patched[..6] == [0xff, 0x25, 0, 0, 0, 0] && patched[6..] == stub.to_le_bytes() {
                    h.callback
                        .store(callback as usize as u64, Ordering::Release);
                    return Some(Self { page: p });
                }
            }
        }
        if signature.len() < 14
            || signature.len() > 24
            || crate::mem::read_bytes(target, signature.len())?.as_slice() != signature
        {
            return None;
        }
        let p = unsafe {
            VirtualAlloc(
                std::ptr::null(),
                4096,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            )
        } as *mut Page;
        if p.is_null() {
            return None;
        }
        // The page remains mapped after detach. Threads returning through the stub
        // and the registered unwind table never observe freed code.
        let h = unsafe { &mut *p };
        h.magic = MAGIC;
        h.target = target;
        h.saved[..signature.len()].copy_from_slice(signature);
        h.code[..signature.len()].copy_from_slice(signature);
        let n = signature.len();
        h.code[n..n + 6].copy_from_slice(&[0xff, 0x25, 0, 0, 0, 0]);
        h.code[n + 6..n + 14].copy_from_slice(&(target + n as u64).to_le_bytes());
        h.trampoline = h.code.as_ptr() as u64;
        let mut code = Vec::with_capacity(96);
        let stub = h.stub.as_ptr() as u64;
        fn rel(code: &mut Vec<u8>, stub: u64, to: u64) {
            let d = to as i64 - (stub + code.len() as u64 + 4) as i64;
            code.extend_from_slice(&(d as i32).to_le_bytes());
        }
        code.extend_from_slice(&[
            0x53, 0x56, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xcb, 0xff, 0x15,
        ]);
        rel(&mut code, stub, std::ptr::addr_of!(h.trampoline) as u64);
        code.extend_from_slice(&[0x48, 0x89, 0xc6, 0xf0, 0xff, 0x05]);
        rel(&mut code, stub, std::ptr::addr_of!(h.busy) as u64);
        code.extend_from_slice(&[0x48, 0x8b, 0x05]);
        rel(&mut code, stub, std::ptr::addr_of!(h.callback) as u64);
        code.extend_from_slice(&[
            0x48, 0x85, 0xc0, 0x74, 0x05, 0x48, 0x89, 0xd9, 0xff, 0xd0, 0xf0, 0xff, 0x0d,
        ]);
        rel(&mut code, stub, std::ptr::addr_of!(h.busy) as u64);
        code.extend_from_slice(&[0x48, 0x89, 0xf0, 0x48, 0x83, 0xc4, 0x28, 0x5e, 0x5b, 0xc3]);
        h.stub[..code.len()].copy_from_slice(&code);
        h.unwind = [1, 6, 3, 0, 6, 0x42, 2, 0x60, 1, 0x30, 0, 0];
        h.function = [
            (stub - p as u64) as u32,
            (stub - p as u64 + code.len() as u64) as u32,
            (h.unwind.as_ptr() as u64 - p as u64) as u32,
        ];
        if !unsafe {
            RtlAddFunctionTable(
                h.function.as_ptr().cast::<IMAGE_RUNTIME_FUNCTION_ENTRY>(),
                1,
                p as u64,
            )
        } {
            return None;
        }
        let mut bytes = [0x90u8; 24];
        bytes[..6].copy_from_slice(&[0xff, 0x25, 0, 0, 0, 0]);
        bytes[6..14].copy_from_slice(&stub.to_le_bytes());
        let mut installed = false;
        for _ in 0..20 {
            if patch(target, &bytes[..n]) {
                installed = true;
                break;
            }
            std::thread::yield_now();
        }
        if !installed {
            return None;
        }
        h.installed = 1;
        h.callback
            .store(callback as usize as u64, Ordering::Release);
        unsafe {
            std::env::set_var(env, format!("{:X}", p as usize));
        }
        Some(Self { page: p as usize })
    }
    pub fn detach(&self) {
        let h = unsafe { &*(self.page as *const Page) };
        h.callback.store(0, Ordering::SeqCst);
        // A callback may already have been loaded from the stub. busy brackets
        // both its load and return, so unload waits for that callback as well.
        while h.busy.load(Ordering::SeqCst) != 0 {
            std::thread::yield_now();
        }
    }
    pub fn range(&self) -> (u64, u64) {
        let h = unsafe { &*(self.page as *const Page) };
        let s = h.stub.as_ptr() as u64;
        (s, s + 96)
    }
}
fn patch(target: u64, bytes: &[u8]) -> bool {
    let mut threads: [HANDLE; 1024] = [std::ptr::null_mut(); 1024];
    let mut held = [false; 1024];
    let mut count = 0;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut te: THREADENTRY32 = std::mem::zeroed();
        te.dwSize = size_of::<THREADENTRY32>() as u32;
        let pid = GetCurrentProcessId();
        let me = GetCurrentThreadId();
        let mut more = Thread32First(snap, &mut te) != 0;
        while more {
            if te.th32OwnerProcessID == pid && te.th32ThreadID != me {
                if count == threads.len() {
                    CloseHandle(snap);
                    for h in &threads[..count] {
                        CloseHandle(*h);
                    }
                    return false;
                }
                let h = OpenThread(
                    THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT,
                    0,
                    te.th32ThreadID,
                );
                if h.is_null() {
                    CloseHandle(snap);
                    for h in &threads[..count] {
                        CloseHandle(*h);
                    }
                    return false;
                }
                threads[count] = h;
                count += 1;
            }
            more = Thread32Next(snap, &mut te) != 0;
        }
        CloseHandle(snap);
        // No allocation, logging or locking while another thread is suspended.
        let mut ok = true;
        for i in 0..count {
            held[i] = SuspendThread(threads[i]) != u32::MAX;
            ok &= held[i];
        }
        for i in 0..count {
            if held[i] {
                let mut c: CONTEXT = std::mem::zeroed();
                c.ContextFlags = 0x100001;
                if GetThreadContext(threads[i], &mut c) == 0
                    || (c.Rip >= target && c.Rip < target + bytes.len() as u64)
                {
                    ok = false;
                }
            }
        }
        if ok {
            let mut old = 0;
            ok = VirtualProtect(
                target as *const _,
                bytes.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old,
            ) != 0;
            if ok {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), target as *mut u8, bytes.len());
                let mut ignored = 0;
                VirtualProtect(target as *const _, bytes.len(), old, &mut ignored);
                FlushInstructionCache(GetCurrentProcess(), target as *const _, bytes.len());
            }
        }
        for i in 0..count {
            if held[i] {
                ResumeThread(threads[i]);
            }
            CloseHandle(threads[i]);
        }
        ok
    }
}
