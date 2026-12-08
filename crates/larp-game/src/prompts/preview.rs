//! Read-only identification of the selected native controller diagram.
//!
//! The settings diagram is independent of the player's current seat. Its
//! physical INPUT tokens need the selected preview's gameplay context. Only
//! the observed on-foot selector is admitted; other selectors stay unknown.

use std::{ffi::c_void, sync::OnceLock};

use windows_sys::Win32::System::{
    Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
};

const MODEL_BYTES: usize = 0x458;
const BUTTON_BYTES: usize = 0x3c;
const BUTTONS: usize = 18;

struct Binding {
    singleton_slot: usize,
    model_metadata: usize,
}

static BINDING: OnceLock<Binding> = OnceLock::new();

/// Bind only after the parent has verified the title build and image bounds.
/// `singleton_slot` is the native controller instance pointer slot, and
/// `model_metadata` is the native model's fixed metadata pointer at +0x440.
pub(super) fn bind(singleton_slot: usize, model_metadata: usize) -> bool {
    singleton_slot != 0
        && model_metadata != 0
        && BINDING
            .set(Binding {
                singleton_slot,
                model_metadata,
            })
            .is_ok()
}

fn read_bytes(address: usize, output: &mut [u8]) -> bool {
    let mut read = 0;
    // SAFETY: the OS probes the speculative native pointer, and the output
    // belongs to this function's caller. No native object is dereferenced.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            address as *const c_void,
            output.as_mut_ptr().cast(),
            output.len(),
            &mut read,
        )
    };
    ok != 0 && read == output.len()
}

fn numeric_input(token: &[u8]) -> bool {
    let token = token.strip_prefix(b"~").unwrap_or(token);
    let token = token
        .split(|byte| matches!(byte, b'~' | b'|'))
        .next()
        .unwrap_or(token);
    let Some(number) = token.strip_prefix(b"INPUT_") else {
        return false;
    };
    !number.is_empty() && number.iter().all(u8::is_ascii_digit)
}

fn u32_at(model: &[u8; MODEL_BYTES], offset: usize) -> u32 {
    u32::from_le_bytes(model[offset..offset + 4].try_into().unwrap())
}

fn u64_at(model: &[u8; MODEL_BYTES], offset: usize) -> u64 {
    u64::from_le_bytes(model[offset..offset + 8].try_into().unwrap())
}

fn observed_on_foot_model(model: &[u8; MODEL_BYTES], expected_metadata: usize) -> bool {
    // The verified live on-foot diagram has selector 0. Unknown selectors must
    // not inherit this interpretation. +0x454 enables visible label cycling.
    if u32_at(model, 0x43c) != 0
        || model[0x454] != 1
        || u64_at(model, 0x440) != expected_metadata as u64
        || u64_at(model, 0x448) == 0
    {
        return false;
    }
    // All eighteen fixed-capacity native button action lists must be intact;
    // this rejects unrelated or torn/stale objects before selecting a context.
    (0..BUTTONS).all(|index| {
        let offset = index * BUTTON_BYTES;
        u32_at(model, offset) == 5 && (1..=5).contains(&u32_at(model, offset + 4))
    })
}

/// True only for a physical numeric INPUT token while the verified native
/// model shows the observed on-foot settings preview. Semantic frontend and
/// gameplay tokens retain their own scopes, and inactive/unknown models fail
/// closed. Call this from the native token scope hook, not the input sampler.
pub(super) fn is_on_foot_diagram_token(token: &[u8]) -> bool {
    if !numeric_input(token) {
        return false;
    }
    let Some(binding) = BINDING.get() else {
        return false;
    };
    let mut pointer = [0; 8];
    if !read_bytes(binding.singleton_slot, &mut pointer) {
        return false;
    }
    let address = u64::from_le_bytes(pointer) as usize;
    if address == 0 {
        return false;
    }
    let mut model = [0; MODEL_BYTES];
    if !read_bytes(address, &mut model) || !observed_on_foot_model(&model, binding.model_metadata) {
        return false;
    }
    let mut current_pointer = [0; 8];
    read_bytes(binding.singleton_slot, &mut current_pointer) && current_pointer == pointer
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exact 0x458-byte model captured read-only from the user's on-foot
    // controller settings screen, including eighteen action lists and selectors.
    const ON_FOOT: &[u8; MODEL_BYTES] = include_bytes!("fixtures/controller-onfoot.bin");
    const METADATA: usize = 0x7ffe_b6fa_81b8;

    #[test]
    fn observed_on_foot_preview_overrides_only_physical_tokens() {
        assert!(observed_on_foot_model(ON_FOOT, METADATA));
        for token in [
            b"~INPUT_31~".as_slice(),
            b"INPUT_30",
            b"~INPUT_16|PromptStyle=1~",
        ] {
            assert!(numeric_input(token));
        }
        for token in [
            b"INPUT_FRONTEND_CANCEL".as_slice(),
            b"INPUT_DUCK",
            b"INPUT_VEH_EXIT",
            b"INPUT_",
            b"INPUT_31oops",
            b"",
        ] {
            assert!(!numeric_input(token));
        }
    }

    #[test]
    fn unknown_or_inactive_preview_and_mismatched_metadata_are_preserved() {
        for (offset, value) in [
            (0x43c, 1),
            (0x454, 0),
            (0x440, 0),
            (0x448, 0),
            (0, 0),
            (4, 6),
        ] {
            let mut model = *ON_FOOT;
            model[offset] = value;
            if offset == 0x448 {
                model[offset..offset + 8].fill(0);
            }
            assert!(
                !observed_on_foot_model(&model, METADATA),
                "offset {offset:x}"
            );
        }
        assert!(!observed_on_foot_model(ON_FOOT, METADATA + 8));
        assert!(!observed_on_foot_model(&[0; MODEL_BYTES], METADATA));
    }

    #[test]
    fn speculative_unreadable_pointer_is_rejected() {
        assert!(!read_bytes(1, &mut [0; 8]));
    }
}
