//! MeterMicrogame sends its icons as integer UI properties, bypassing input
//! token rendering. Resolve its target direction into one keyboard prompt.

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::sync::OnceLock;

use larp_loader::LoadedImage;
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use super::{HookOffsets, hook::Refused};

/// The title allocates properties at 0x40-byte strides. Only the name, flags
/// and value are read by the checked serializer; the complete slot is retained
/// in a temporary copy so the source object and its cached value stay native.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NativeProperty {
    vtable: usize,
    reserved: usize,
    interface_a: usize,
    interface_b: usize,
    name: usize,
    name_hash: u32,
    flags: u32,
    value: u32,
    padding: u32,
    slot_padding: usize,
}

const _: () = assert!(size_of::<NativeProperty>() == 0x40);
const _: () = assert!(offset_of!(NativeProperty, name) == 0x20);
const _: () = assert!(offset_of!(NativeProperty, flags) == 0x2c);
const _: () = assert!(offset_of!(NativeProperty, value) == 0x30);

const NAMES: [&[u8]; 5] = [
    b"primaryIcon",
    b"primaryIconOffsetX",
    b"primaryIconOffsetY",
    b"primaryIconPressed",
    b"secondaryIcon",
];
const HASHES: [u32; 5] = [
    0xaca8_e08b,
    0xdf70_e1f2,
    0xf47e_0c14,
    0x7747_bd85,
    0xe9d5_83cb,
];

#[derive(Clone, Copy)]
struct PropertyTypes {
    integer: usize,
    float: usize,
    boolean: usize,
    interface_a: usize,
    interface_b: usize,
}

impl PropertyTypes {
    fn from_integer_vtable(integer: usize) -> Self {
        Self {
            integer,
            float: integer + 0x170,
            boolean: integer + 0x100,
            interface_a: integer + 0x68,
            interface_b: integer + 0x78,
        }
    }

    fn vtables(self) -> [usize; 5] {
        [
            self.integer,
            self.float,
            self.float,
            self.boolean,
            self.integer,
        ]
    }
}

type SetInteger = unsafe extern "system" fn(*const NativeProperty, *mut c_void) -> u8;

struct Bridge {
    original: SetInteger,
    types: PropertyTypes,
    resolve: fn(u32) -> Option<u32>,
}

static BRIDGE: OnceLock<Bridge> = OnceLock::new();

// The original integer property serializer (Series master): signed int at
// +0x30 -> xmm2, flags at +0x2c -> r9b, name at +0x20 -> rdx, tail call to
// the numeric UI setter. Checking these bytes also checks our stack-copy ABI.
const SERIALIZER: [u8; 24] = [
    0xc5, 0xfb, 0x2a, 0x51, 0x30, 0x48, 0x89, 0xd0, 0x44, 0x8a, 0x49, 0x2c, 0x48, 0x8b, 0x51, 0x20,
    0x48, 0x89, 0xc1, 0xe9, 0xe8, 0x04, 0x00, 0x00,
];

/// # Safety
/// Called once for the checked build, before any title thread runs.
pub(super) unsafe fn install(
    image: &LoadedImage,
    offsets: HookOffsets,
    resolve: fn(u32) -> Option<u32>,
) -> Result<(), Refused> {
    let slot = offsets.integer_property_setter.0;
    let expected = image.code_address(offsets.integer_property_target.0)?;
    // SAFETY: installation's pre-thread contract; LoadedImage bounds the slot.
    let original = unsafe { image.read_pointer(slot) }?;
    let mut bytes = [0; SERIALIZER.len()];
    if original != expected || !read_bytes(original, &mut bytes) || bytes != SERIALIZER {
        return Err(Refused::PropertyBridgeMismatch);
    }
    let integer_vtable = image.base() + slot as usize - 0x58;
    BRIDGE
        .set(Bridge {
            // SAFETY: pointer and the complete serializer instructions were checked.
            original: unsafe { std::mem::transmute::<usize, SetInteger>(original) },
            types: PropertyTypes::from_integer_vtable(integer_vtable),
            resolve,
        })
        .map_err(|_| Refused::AlreadyPlaced)?;
    // SAFETY: no title thread runs; the verified slot has the same signature.
    unsafe { image.write_pointer(slot, set_integer as SetInteger as usize) }?;
    tracing::info!(slot, "prompts: meter icon property bridge installed");
    Ok(())
}

/// Read speculative neighbours through the OS: an unrelated integer property's
/// preceding/following address need not be mapped or belong to an allocation.
fn read_bytes(address: usize, output: &mut [u8]) -> bool {
    let mut read = 0;
    // SAFETY: the OS probes the source; output is our valid writable buffer.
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

fn name_matches(property: &NativeProperty, expected: &[u8]) -> bool {
    let mut bytes = [0; 32];
    let Some(output) = bytes.get_mut(..expected.len() + 1) else {
        return false;
    };
    read_bytes(property.name, output)
        && output[..expected.len()] == *expected
        && output[expected.len()] == 0
}

/// Recognise the actual contiguous MeterMicrogame property layout, not merely
/// an integer with the same icon ID. A primary stick has no single key: only
/// its matching, explicitly directed secondary icon supplies that meaning.
fn mapped_property(
    group: &[NativeProperty; 5],
    slot: usize,
    types: PropertyTypes,
    resolve: impl FnOnce(u32) -> Option<u32>,
) -> Option<NativeProperty> {
    if !matches!(slot, 0 | 4) {
        return None;
    }
    for (index, vtable) in types.vtables().into_iter().enumerate() {
        let property = &group[index];
        if property.vtable != vtable
            || property.name_hash != HASHES[index]
            || property.reserved != 0
            || property.flags != 1
            || property.name == 0
            || property.interface_a != types.interface_a
            || property.interface_b != types.interface_b
        {
            return None;
        }
    }
    let direction = group[4].value;
    if !matches!((group[0].value, direction), (17, 12..=15) | (26, 21..=24)) {
        return None;
    }
    let key = resolve(direction)?;
    let mut mapped = group[slot];
    // The secondary sprite is the target-direction overlay, horizontally
    // offset from the primary. Duplicating the keycap would draw D/D or J/J.
    // Its checked AS3 setter clears the overlay for non-positive icon IDs.
    mapped.value = if slot == 0 { key } else { 0 };
    Some(mapped)
}

unsafe extern "system" fn set_integer(property: *const NativeProperty, target: *mut c_void) -> u8 {
    let bridge = BRIDGE
        .get()
        .expect("property bridge installed before replacing its pointer");
    // SAFETY: the title's serializer contract supplies a live integer property.
    // Inspect only fields the original object owns before probing neighbours.
    let hash = unsafe { std::ptr::addr_of!((*property).name_hash).read_unaligned() };
    let slot = match hash {
        0xaca8_e08b => Some(0),
        0xe9d5_83cb => Some(4),
        _ => None,
    };
    if let Some(slot) = slot {
        if let Some(start) = property
            .addr()
            .checked_sub(slot * size_of::<NativeProperty>())
        {
            let mut bytes = [0; size_of::<[NativeProperty; 5]>()];
            if read_bytes(start, &mut bytes) {
                // SAFETY: the complete snapshot was read; all fields are integers.
                let group: [NativeProperty; 5] = unsafe {
                    bytes
                        .as_ptr()
                        .cast::<[NativeProperty; 5]>()
                        .read_unaligned()
                };
                if let Some(mapped) = mapped_property(&group, slot, bridge.types, bridge.resolve) {
                    if group
                        .iter()
                        .zip(NAMES)
                        .all(|(property, name)| name_matches(property, name))
                    {
                        // SAFETY: the verified serializer reads name/flags/value
                        // synchronously; it never stores the property pointer.
                        return unsafe { (bridge.original)(&mapped, target) };
                    }
                }
            }
        }
    }
    // SAFETY: pass the original arguments through when any check fails.
    unsafe { (bridge.original)(property, target) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values and exact strides/hashes/vtable relationships from the two live
    // MeterMicrogame instances. Addresses are rebased for a self-contained test.
    fn meter(primary: u32, secondary: u32) -> ([NativeProperty; 5], PropertyTypes) {
        let types = PropertyTypes::from_integer_vtable(0x1461_abec0);
        let offset_x = if primary == 17 {
            0x40f1_2c27
        } else {
            0xc0f1_2c27
        };
        let values = [primary, offset_x, 0, 0, secondary];
        let slots = std::array::from_fn(|i| NativeProperty {
            vtable: types.vtables()[i],
            reserved: 0,
            interface_a: types.interface_a,
            interface_b: types.interface_b,
            name: NAMES[i].as_ptr().addr(),
            name_hash: HASHES[i],
            flags: 1,
            value: values[i],
            padding: 0,
            slot_padding: 0,
        });
        (slots, types)
    }

    fn keys(direction: u32) -> Option<u32> {
        match direction {
            15 => Some(103),
            23 => Some(109),
            _ => None,
        }
    }

    #[test]
    fn inward_ignition_targets_show_one_keycap_without_changing_sources() {
        // Palette 103 is D, 109 is J; only target direction has one meaning.
        for (primary, secondary, expected) in [(17, 15, 103), (26, 23, 109)] {
            let (group, types) = meter(primary, secondary);
            let original = group;
            for slot in [0, 4] {
                let mapped = mapped_property(&group, slot, types, keys).unwrap();
                assert_eq!(mapped.value, if slot == 0 { expected } else { 0 });
                let mut expected_property = group[slot];
                expected_property.value = if slot == 0 { expected } else { 0 };
                assert_eq!(mapped, expected_property);
            }
            assert_eq!(group, original);
        }
    }

    #[test]
    fn native_device_and_unavailable_palette_keep_native_properties() {
        let (group, types) = meter(17, 15);
        for slot in [0, 4] {
            // The live resolver returns None for a real pad or before palette
            // creation; no replacement object is passed to the serializer.
            assert_eq!(mapped_property(&group, slot, types, |_| None), None);
        }
    }

    #[test]
    fn unrelated_properties_and_mismatched_stick_directions_are_preserved() {
        for (primary, secondary) in [(17, 23), (26, 15), (17, 17), (151, 15)] {
            let (group, types) = meter(primary, secondary);
            assert_eq!(mapped_property(&group, 0, types, |_| Some(103)), None);
        }
        let (group, types) = meter(17, 15);
        for index in 0..5 {
            let mut wrong = group;
            wrong[index].name_hash ^= 1;
            assert_eq!(mapped_property(&wrong, 0, types, keys), None);
            wrong = group;
            wrong[index].vtable ^= 8;
            assert_eq!(mapped_property(&wrong, 0, types, keys), None);
        }
        for slot in 1..4 {
            assert_eq!(mapped_property(&group, slot, types, keys), None);
        }
    }

    #[test]
    fn speculative_reads_and_names_fail_closed() {
        let mut bytes = [0; 32];
        assert!(!read_bytes(1, &mut bytes));
        let (mut group, _) = meter(17, 15);
        group[0].name = b"primaryIcon\0".as_ptr().addr();
        assert!(name_matches(&group[0], b"primaryIcon"));
        assert!(!name_matches(&group[0], b"secondaryIcon"));
        group[0].name = 1;
        assert!(!name_matches(&group[0], b"primaryIcon"));
    }
}
