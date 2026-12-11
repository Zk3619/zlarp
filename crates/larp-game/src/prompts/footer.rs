//! Preserve the canonical action before native hotkeys become cached A/B text.
//!
//! Only ACCEPT/SELECT are unambiguous here. In particular canonical 397 and
//! the Back message also serve world interactions; neither proves menu ownership.

use std::collections::HashMap;

fn confirmation_token(canonical: u32) -> Option<&'static [u8]> {
    match canonical {
        396 => Some(b"~INPUTHC_0xC7B5340A~\0"),
        412 => Some(b"~INPUTHC_0x171910DC~\0"),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity {
    message: u32,
    provider: u32,
    slot: u16,
    group: u8,
    alias: u32,
}

#[derive(Default)]
struct Records(HashMap<usize, (Identity, u32)>);

impl Records {
    fn remove(&mut self, record: usize) {
        self.0.remove(&record);
    }

    fn insert(&mut self, record: usize, identity: Identity, canonical: Option<u32>) {
        // Every construction invalidates address reuse, including unknown
        // actions. Overflow fails closed instead of retaining an unbounded map.
        self.remove(record);
        if identity.alias != 0 {
            return;
        }
        if let Some(canonical) = canonical.filter(|&id| confirmation_token(id).is_some()) {
            if self.0.len() >= 4096 {
                self.0.clear();
            }
            self.0.insert(record, (identity, canonical));
        }
    }

    fn token(&self, record: usize, identity: Identity) -> Option<&'static [u8]> {
        let &(saved, canonical) = self.0.get(&record)?;
        (saved == identity)
            .then(|| confirmation_token(canonical))
            .flatten()
    }
}

#[derive(Default)]
struct Construction {
    ret: u64,
    message: u32,
    canonical: Option<u32>,
}

#[derive(Default)]
struct Scopes {
    constructions: Vec<Construction>,
    queries: Vec<(u64, u32, usize)>,
    formats: Vec<(u64, Option<&'static [u8]>)>,
}

impl Scopes {
    fn definition(&mut self, canonical: u32) {
        let Some(&(_, message, depth)) = self.queries.last() else {
            return;
        };
        if self.constructions.len() != depth {
            return;
        }
        if let Some(frame) = self
            .constructions
            .last_mut()
            .filter(|c| c.message == message)
        {
            // The native query visits all groups and the LAST matching
            // definition wins, even when that action is unknown to us.
            frame.canonical = Some(canonical);
        }
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use crate::prompts::{FooterOffsets, hook::Refused};
    use larp_loader::{
        LoadedImage,
        callhook::{self, Regs},
    };
    use std::cell::RefCell;
    use std::sync::{Mutex, OnceLock};

    struct Bridge {
        record_vtable: usize,
        constructed: usize,
        queried: usize,
        formatted: usize,
    }
    static BRIDGE: OnceLock<Bridge> = OnceLock::new();
    static RECORDS: std::sync::LazyLock<Mutex<Records>> =
        std::sync::LazyLock::new(|| Mutex::new(Records::default()));
    thread_local! { static SCOPES: RefCell<Scopes> = RefCell::new(Scopes::default()); }

    const CONSTRUCT: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54];
    const QUERY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
    const DESTROY: &[u8] = &[0x56, 0x48, 0x83, 0xec, 0x20];
    const REBIND: &[u8] = &[0x8b, 0x41, 0x08, 0x89, 0x82, 0xbc, 0, 0, 0];
    const FORMAT: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
    const CANONICAL_RESULT: &[u8] = &[0x44, 0x0f, 0xb7, 0xac, 0x81, 0x50, 0x2a, 0, 0];

    // SAFETY: pointers come from the verified native routines, which already
    // dereference these exact fields. Never call this on a speculative neighbour.
    unsafe fn read<T: Copy>(object: u64, offset: usize) -> T {
        unsafe { ((object as usize + offset) as *const T).read_unaligned() }
    }
    unsafe fn identity(record: u64) -> Option<Identity> {
        let bridge = BRIDGE.get()?;
        if record == 0 || unsafe { read::<usize>(record, 0) } != bridge.record_vtable {
            return None;
        }
        Some(Identity {
            message: unsafe { read(record, 0x0c) },
            provider: unsafe { read(record, 0xbc) },
            slot: unsafe { read(record, 0xd0) },
            group: unsafe { read(record, 0xd2) },
            alias: unsafe { read(record, 0xd4) },
        })
    }

    unsafe extern "C" fn construct(regs: *mut Regs) {
        let r = unsafe { &mut *regs };
        let Some(bridge) = BRIDGE.get() else {
            return;
        };
        let message = unsafe { read::<u32>(r.rdx, 0) };
        SCOPES.with(|s| {
            s.borrow_mut().constructions.push(Construction {
                ret: r.ret,
                message,
                canonical: None,
            })
        });
        r.ret = bridge.constructed as u64;
    }
    unsafe extern "C" fn constructed(record: u64, ret: *mut u64) {
        let frame = SCOPES
            .with(|s| s.borrow_mut().constructions.pop())
            .expect("native hotkey constructor return");
        let mut records = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        records.remove(record as usize);
        if let Some(id) = unsafe { identity(record) }.filter(|id| id.message == frame.message) {
            records.insert(record as usize, id, frame.canonical);
        }
        unsafe {
            *ret = frame.ret;
        }
    }
    unsafe extern "C" fn query(regs: *mut Regs) {
        let r = unsafe { &mut *regs };
        let Some(bridge) = BRIDGE.get() else {
            return;
        };
        // All query returns have a frame, including nested queries unrelated
        // to construction; depth and message checks below prevent inheritance.
        let message = unsafe { read::<u32>(r.r9, 0) };
        SCOPES.with(|s| {
            let mut s = s.borrow_mut();
            let depth = s.constructions.len();
            s.queries.push((r.ret, message, depth));
        });
        r.ret = bridge.queried as u64;
    }
    unsafe extern "C" fn queried(_: u64, ret: *mut u64) {
        let (address, _, _) = SCOPES
            .with(|s| s.borrow_mut().queries.pop())
            .expect("native hotkey query return");
        unsafe {
            *ret = address;
        }
    }
    unsafe extern "C" fn canonical(regs: *mut Regs) {
        // After EVERY definition getter, including unknown/constant getters.
        // RAX is the canonical ID, before the native physical lookup discards
        // it. No source object or register is changed.
        SCOPES.with(|s| s.borrow_mut().definition(unsafe { (*regs).rax } as u32));
    }
    unsafe extern "C" fn destroy(regs: *mut Regs) {
        RECORDS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(unsafe { (*regs).rcx } as usize);
    }
    unsafe extern "C" fn rebind(regs: *mut Regs) {
        RECORDS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(unsafe { (*regs).rdx } as usize);
    }
    unsafe extern "C" fn format(regs: *mut Regs) {
        let r = unsafe { &mut *regs };
        let Some(bridge) = BRIDGE.get() else {
            return;
        };
        let token = unsafe { identity(r.rcx) }.and_then(|id| {
            RECORDS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .token(r.rcx as usize, id)
        });
        SCOPES.with(|s| s.borrow_mut().formats.push((r.ret, token)));
        r.ret = bridge.formatted as u64;
    }
    unsafe extern "C" fn formatted(_: u64, ret: *mut u64) {
        let (address, _) = SCOPES
            .with(|s| s.borrow_mut().formats.pop())
            .expect("native hotkey formatter return");
        unsafe {
            *ret = address;
        }
    }
    unsafe extern "C" fn icon_string(regs: *mut Regs) {
        let token = SCOPES.with(|s| s.borrow().formats.last().and_then(|f| f.1));
        if let Some(token) = token {
            // This native call stores the static C-string pointer in its parameter. The
            // semantic token survives later copies and redraws of cached text;
            // no record, physical-icon list or shared icon pool is rewritten.
            unsafe {
                (*regs).rdx = token.as_ptr() as u64;
            }
        }
    }

    /// # Safety
    /// Install only in the identified image, before title threads run.
    pub(crate) unsafe fn install(
        image: &LoadedImage,
        offsets: FooterOffsets,
    ) -> Result<(), Refused> {
        let hooks: [(crate::prompts::CodeOffset, &[u8], callhook::Before); 5] = [
            (offsets.construct, CONSTRUCT, construct),
            (offsets.query, QUERY, query),
            (offsets.destroy, DESTROY, destroy),
            (offsets.rebind, REBIND, rebind),
            (offsets.format, FORMAT, format),
        ];
        // Validate EVERY boundary before changing any of them.
        for (offset, bytes, _) in hooks {
            let address = image.code_address(offset.0)?;
            if unsafe { std::slice::from_raw_parts(address as *const u8, bytes.len()) } != bytes {
                return Err(Refused::FooterBridgeMismatch);
            }
        }
        let result = image.code_address(offsets.canonical_result.0)?;
        if unsafe { std::slice::from_raw_parts(result as *const u8, CANONICAL_RESULT.len()) }
            != CANONICAL_RESULT
        {
            return Err(Refused::FooterBridgeMismatch);
        }
        let site = image.code_address(offsets.icon_string_call.0)?;
        let target = image.code_address(offsets.string_parameter.0)?;
        if !callhook::is_call_to(
            unsafe { std::slice::from_raw_parts(site as *const u8, 5) },
            site,
            target,
        ) {
            return Err(Refused::FooterBridgeMismatch);
        }
        unsafe { image.read_pointer(offsets.record_vtable.0) }?;
        let fail = |_| Refused::FooterBridgeMismatch;
        BRIDGE
            .set(Bridge {
                record_vtable: image.base() + offsets.record_vtable.0 as usize,
                constructed: callhook::after_stub(constructed).map_err(fail)?,
                queried: callhook::after_stub(queried).map_err(fail)?,
                formatted: callhook::after_stub(formatted).map_err(fail)?,
            })
            .map_err(|_| Refused::AlreadyPlaced)?;
        for (offset, bytes, before) in hooks {
            unsafe { callhook::hook_entry(image.code_address(offset.0)?, bytes, before) }
                .map_err(fail)?;
        }
        // Query prologue: eight pushes (64 bytes) plus sub38. Starting from
        // entry RSP=8 mod16, this site is 0 mod16. The nine displaced bytes
        // are one non-RIP-relative MOVZX and have no interior branch targets.
        unsafe { callhook::hook_aligned_body(result, CANONICAL_RESULT, canonical) }
            .map_err(fail)?;
        unsafe { callhook::redirect_call(site, target, icon_string) }.map_err(fail)?;
        tracing::info!("prompts: native footer confirmation identity retained through text caches");
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn regs() -> Regs {
            Regs {
                r11: 0,
                r10: 0,
                r9: 0,
                r8: 0,
                rdx: 0,
                rcx: 0,
                rax: 0,
                flags: 0,
                ret: 0,
            }
        }

        #[test]
        fn native_callbacks_retain_cached_identity_and_restore_nested_returns() {
            const VTABLE: usize = 0x12340;
            BRIDGE
                .set(Bridge {
                    record_vtable: VTABLE,
                    constructed: 10,
                    queried: 20,
                    formatted: 30,
                })
                .unwrap_or_else(|_| panic!("isolated footer bridge test"));
            let message = 0x4557a5dfu32;
            let mut record = [0u8; 0xe0];
            record[..8].copy_from_slice(&VTABLE.to_le_bytes());
            record[0xc..0x10].copy_from_slice(&message.to_le_bytes());
            record[0xbc..0xc0].copy_from_slice(&12u32.to_le_bytes());
            record[0xd0..0xd2].copy_from_slice(&30u16.to_le_bytes());
            let address = record.as_mut_ptr() as u64;
            let original = record;
            let mut c = regs();
            c.ret = 101;
            c.rdx = &message as *const u32 as u64;
            unsafe {
                construct(&mut c);
            }
            assert_eq!(c.ret, 10);
            let mut q = regs();
            q.ret = 102;
            q.r9 = &message as *const u32 as u64;
            unsafe {
                query(&mut q);
            }
            assert_eq!(q.ret, 20);
            let mut value = regs();
            value.rax = 396;
            unsafe {
                canonical(&mut value);
            }
            assert_eq!(value.rax, 396);
            let mut ret = 0;
            unsafe {
                queried(0, &mut ret);
            }
            assert_eq!(ret, 102);
            unsafe {
                constructed(address, &mut ret);
            }
            assert_eq!(ret, 101);

            let native_icons = b"~INPUT_30~\0";
            let mut f = regs();
            f.ret = 103;
            f.rcx = address;
            unsafe {
                format(&mut f);
            }
            assert_eq!(f.ret, 30);
            let mut arg = regs();
            arg.rdx = native_icons.as_ptr() as u64;
            unsafe {
                icon_string(&mut arg);
            }
            let cached = unsafe { std::ffi::CStr::from_ptr(arg.rdx as *const i8) }
                .to_bytes()
                .to_vec();
            assert_eq!(cached, b"~INPUTHC_0xC7B5340A~");
            // An unrelated nested formatter must mask the outer action.
            let mut nested = regs();
            nested.ret = 104;
            unsafe {
                format(&mut nested);
            }
            arg.rdx = native_icons.as_ptr() as u64;
            unsafe {
                icon_string(&mut arg);
            }
            assert_eq!(arg.rdx, native_icons.as_ptr() as u64);
            unsafe {
                formatted(0, &mut ret);
            }
            assert_eq!(ret, 104);
            unsafe {
                icon_string(&mut arg);
            }
            assert_ne!(arg.rdx, native_icons.as_ptr() as u64);
            unsafe {
                formatted(0, &mut ret);
            }
            assert_eq!(ret, 103);
            assert_eq!(
                record, original,
                "native records and physical icons stay immutable"
            );

            // Cached text owns its action even after record invalidation.
            let mut re = regs();
            re.rdx = address;
            unsafe {
                rebind(&mut re);
            }
            assert!(
                RECORDS
                    .lock()
                    .unwrap()
                    .token(address as usize, unsafe { identity(address) }.unwrap())
                    .is_none()
            );
            for _paused in [false, true, false, true, false] {
                crate::prompts::context::push_token(&cached);
                crate::prompts::context::with_action(|a| assert_eq!(a, Some("FRONTEND_ACCEPT")));
                crate::prompts::context::pop();
            }
            // A later unknown getter must erase an earlier recognized action.
            c.ret = 105;
            unsafe {
                construct(&mut c);
                query(&mut q);
                canonical(&mut value);
            }
            value.rax = 0;
            unsafe {
                canonical(&mut value);
                queried(0, &mut ret);
                constructed(address, &mut ret);
            }
            assert_eq!(ret, 105);
            assert!(RECORDS.lock().unwrap().0.is_empty());
            let mut d = regs();
            d.rcx = address;
            unsafe {
                destroy(&mut d);
            }
            SCOPES.with(|s| {
                let s = s.borrow();
                assert!(s.constructions.is_empty() && s.queries.is_empty() && s.formats.is_empty());
            });
        }
    }
}

#[cfg(windows)]
pub(super) use native::install;

#[cfg(test)]
mod tests {
    use super::*;
    fn identity() -> Identity {
        Identity {
            message: 0x4557a5df,
            provider: 12,
            slot: 30,
            group: 0,
            alias: 0,
        }
    }

    #[test]
    fn cached_confirmation_retains_identity_without_pause_state() {
        let mut records = Records::default();
        records.insert(100, identity(), Some(396));
        let text = std::str::from_utf8(records.token(100, identity()).unwrap())
            .unwrap()
            .trim_end_matches('\0')
            .to_owned();
        for _paused in [false, true, false, true, false] {
            crate::prompts::context::push_token(text.as_bytes());
            crate::prompts::context::with_action(|action| {
                assert_eq!(action, Some("FRONTEND_ACCEPT"))
            });
            crate::prompts::context::pop();
        }
        for id in [49, 71, 375, 397, u32::MAX] {
            records.insert(100, identity(), Some(id));
            assert_eq!(records.token(100, identity()), None);
        }
    }

    #[test]
    fn destruction_rebind_reuse_and_identity_changes_invalidate() {
        let mut records = Records::default();
        records.insert(100, identity(), Some(412));
        let mut changed = identity();
        changed.provider += 1;
        assert!(records.token(100, changed).is_none());
        records.remove(100);
        assert!(records.token(100, identity()).is_none());
        records.insert(100, identity(), Some(396));
        records.insert(100, identity(), None);
        assert!(records.token(100, identity()).is_none());
        changed.alias = 1;
        records.insert(100, changed, Some(396));
        assert!(records.token(100, changed).is_none());
    }

    #[test]
    fn last_definition_wins_and_nested_queries_cannot_inherit() {
        let mut s = Scopes::default();
        s.constructions.push(Construction {
            message: 10,
            ..Default::default()
        });
        s.queries.push((1, 10, 1));
        s.definition(396);
        s.definition(397);
        assert_eq!(s.constructions[0].canonical, Some(397));
        s.queries.push((2, 11, 1));
        s.definition(412);
        assert_eq!(s.constructions[0].canonical, Some(397));
        s.queries.pop();
        s.constructions.push(Construction {
            message: 10,
            ..Default::default()
        });
        s.definition(412);
        assert_eq!(s.constructions[1].canonical, None);
    }
}
