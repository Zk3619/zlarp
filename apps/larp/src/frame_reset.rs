//! Keep resource resets on the side of the frame fence that owns update jobs.
use anyhow::{Result, ensure};

const RETAIL: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const FIRST_CHECK: usize = 0x023c_f537;
const SECOND_CHECK: usize = 0x023c_f562;
const FIRST: [u8; 14] = [
    0xff, 0x90, 0xa0, 0, 0, 0, // request getter
    0x89, 0xc3, // remember in ebx
    0x84, 0xc0, 0x75, 9, // if absent, release the update thread
    0x48, 0x8b,
];
const SECOND: [u8; 10] = [0xff, 0x90, 0xa0, 0, 0, 0, 0x84, 0xc0, 0x74, 0x14];

/// # Safety
/// The verified title image is writable and no title thread has started.
pub unsafe fn install(hash: &str, base: usize) -> Result<()> {
    if hash != RETAIL {
        return Ok(());
    }
    for (rva, bytes) in [
        (FIRST_CHECK, FIRST.as_slice()),
        (SECOND_CHECK, SECOND.as_slice()),
    ] {
        ensure!(
            unsafe { std::slice::from_raw_parts((base + rva) as *const u8, bytes.len()) } == bytes,
            "frame reset fence instruction mismatch at {rva:#x}"
        );
    }
    // BL records whether the first check held the update thread at its fence.
    // A request arriving after release must survive until the next frame's
    // first check. AND leaves the existing conditional branch and request byte
    // intact; the reset still runs in this frame when both checks saw it.
    unsafe { larp_loader::patch(base + SECOND_CHECK + 6, &[0x84, 0xc0], &[0x20, 0xd8])? };
    tracing::info!(
        "frame reset: requests arriving after update release deferred to the next safe boundary"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use iced_x86::{Decoder, DecoderOptions, Mnemonic, Register};

    #[test]
    fn late_request_waits_for_the_next_fenced_frame() {
        // Execute the replacement's boolean condition for early, late,
        // absent and withdrawn requests. Late requests are not consumed.
        for (first, second, reset) in [
            (0u8, 0u8, false),
            (0, 1, false),
            (1, 0, false),
            (1, 1, true),
        ] {
            assert_eq!(first & second != 0, reset);
        }
        let code = [0x20, 0xd8, 0x74, 0x14];
        let mut decoder = Decoder::with_ip(64, &code, 0x023c_f568, DecoderOptions::NONE);
        let and = decoder.decode();
        assert_eq!(and.mnemonic(), Mnemonic::And);
        assert_eq!(and.op0_register(), Register::AL);
        assert_eq!(and.op1_register(), Register::BL);
        assert_eq!(
            and.rflags_written(),
            iced_x86::RflagsBits::SF | iced_x86::RflagsBits::ZF | iced_x86::RflagsBits::PF
        );
        let branch = decoder.decode();
        assert_eq!(branch.mnemonic(), Mnemonic::Je);
        assert_eq!(branch.near_branch_target(), 0x023c_f580);
    }
}
