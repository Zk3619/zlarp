//! Optional fallback for a missing instance-map entry in the title's tint
//! lookup. The view-finish hook already filters unheld objects; this patch
//! guards the title's lookup loop itself for the one build whose bytes are
//! known. Keep it opt-in until the retail symptom is reproduced locally.

const KNOWN_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const STEP: usize = 0x050e_b9d1;
const STOCK_STEP: [u8; 7] = [0xff, 0xc0, 0xe9, 0x37, 0xfe, 0xff, 0xff];
const CAVE: usize = 0x055e_824d;
const CAVE_LEN: usize = 34;
const EXIT: usize = 0x050e_b910;
const LOOP: usize = 0x050e_b80f;

fn enabled(value: Option<&str>) -> bool {
    matches!(value.map(str::trim), Some("1" | "on" | "true"))
}

fn rel32(from_end: usize, to: usize) -> [u8; 4] {
    let delta = to as i64 - from_end as i64;
    i32::try_from(delta)
        .expect("known tint-fix branches fit rel32")
        .to_le_bytes()
}

fn cave_code(base: usize) -> [u8; CAVE_LEN] {
    let mut code = [
        0x4c, 0x8d, 0x1c, 0xc0, // lea r11, [rax+rax*8]
        0x49, 0xc1, 0xe3, 0x04, // shl r11, 4: 0x90-byte group stride
        0xc4, 0xa2, 0x79, 0x1c, 0x0c, 0x1a, // vpabsb xmm1, [rdx+r11]
        0xc5, 0x79, 0xd7, 0xd9, // vpmovmskb r11d, xmm1
        0x45, 0x85, 0xdb, // test r11d, r11d
        0x0f, 0x85, 0, 0, 0, 0, // jne EXIT when the slot is empty
        0xff, 0xc0, // inc eax
        0xe9, 0, 0, 0, 0, // jmp LOOP
    ];
    code[23..27].copy_from_slice(&rel32(base + CAVE + 27, base + EXIT));
    code[30..34].copy_from_slice(&rel32(base + CAVE + CAVE_LEN, base + LOOP));
    code
}

fn step_code(base: usize) -> [u8; 7] {
    let mut code = [0xe9, 0, 0, 0, 0, 0x90, 0x90];
    code[1..5].copy_from_slice(&rel32(base + STEP + 5, base + CAVE));
    code
}

pub(crate) fn install(blake3_hex: &str, base: usize) {
    if !enabled(std::env::var("LARP_TINT_FIX").ok().as_deref()) {
        return;
    }
    if !blake3_hex.eq_ignore_ascii_case(KNOWN_BLAKE3) {
        tracing::warn!(
            build = blake3_hex,
            "LARP_TINT_FIX: unsupported build; patch not installed"
        );
        return;
    }

    let cave = cave_code(base);
    // Install the unreachable code first. Only redirect execution after the
    // exact stock instruction bytes at STEP have been verified and replaced.
    // SAFETY: the caller installs title hooks before any title thread runs.
    if let Err(error) = unsafe { larp_loader::patch(base + CAVE, &[0xcc; CAVE_LEN], &cave) } {
        tracing::warn!(error = %error, "LARP_TINT_FIX: code cave not installed");
        return;
    }
    // SAFETY: same pre-title-thread contract; `patch` verifies the stock bytes.
    if let Err(error) = unsafe { larp_loader::patch(base + STEP, &STOCK_STEP, &step_code(base)) } {
        tracing::warn!(error = %error, "LARP_TINT_FIX: entry patch refused; code cave remains unused");
        return;
    }
    tracing::info!("LARP_TINT_FIX: missing tint-map slots now exit the lookup loop");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_bit(control: u8) -> bool {
        (control as i8).wrapping_abs() as u8 & 0x80 != 0
    }

    fn probe(
        groups: &[([u8; 16], [u32; 16])],
        tag: u8,
        key: u32,
    ) -> Result<Option<(usize, usize)>, ()> {
        for group_index in 0..64 {
            let (controls, keys) = &groups[group_index % groups.len()];
            if let Some(slot) = (0..16).find(|&slot| controls[slot] == tag && keys[slot] == key) {
                return Ok(Some((group_index % groups.len(), slot)));
            }
            if controls.iter().copied().any(empty_bit) {
                return Ok(None);
            }
        }
        Err(())
    }

    #[test]
    fn toggle_is_opt_in_and_trimmed() {
        assert!(!enabled(None));
        assert!(!enabled(Some("0")));
        assert!(!enabled(Some("TRUE")));
        assert!(enabled(Some(" 1 ")));
        assert!(enabled(Some("on")));
        assert!(enabled(Some("true")));
    }

    #[test]
    fn only_the_empty_control_byte_ends_a_probe() {
        for control in 0..=u8::MAX {
            assert_eq!(empty_bit(control), control == 0x80, "{control:#04x}");
        }

        let full = |tag: u8, key: u32| ([tag; 16], [key; 16]);
        let mut first = full(0x11, 1);
        first.0[3] = 0xfe; // deleted marker: continue probing
        let mut second = full(0x22, 7);
        second.1[5] = 42;
        second.0[5] = 0x33;
        let mut last = full(0x11, 1);
        last.0[9] = 0x80;
        let groups = [first, second, last];
        assert_eq!(probe(&groups, 0x33, 42), Ok(Some((1, 5))));
        assert_eq!(probe(&groups, 0x33, 43), Ok(None));
        assert_eq!(probe(&groups[..2], 0x33, 43), Err(()));
    }

    #[test]
    fn cave_and_entry_branches_target_the_known_sites() {
        let base = 0x0000_7ff6_0000_0000usize;
        let cave = cave_code(base);
        let jne_delta = i32::from_le_bytes(cave[23..27].try_into().unwrap()) as i64;
        assert_eq!((base + CAVE + 27) as i64 + jne_delta, (base + EXIT) as i64);
        let jmp_delta = i32::from_le_bytes(cave[30..34].try_into().unwrap()) as i64;
        assert_eq!(
            (base + CAVE + CAVE_LEN) as i64 + jmp_delta,
            (base + LOOP) as i64
        );

        let step = step_code(base);
        let entry_delta = i32::from_le_bytes(step[1..5].try_into().unwrap()) as i64;
        assert_eq!((base + STEP + 5) as i64 + entry_delta, (base + CAVE) as i64);
        assert_eq!(&step[5..], &[0x90, 0x90]);
    }
}
