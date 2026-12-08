//! Keep the title's simulation clock independent of the presentation cap.

use anyhow::{Result, ensure};

const RETAIL: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const MIN_STEP_RVA: usize = 0x0224_35e6;
const STOCK: [u8; 4] = [0xc5, 0xf2, 0x5e, 0xc0]; // vdivss xmm0, xmm1, xmm0 (1 / target FPS)
const REPLACEMENT: [u8; 4] = [0xc5, 0xf8, 0x57, 0xc0]; // vxorps xmm0, xmm0, xmm0
const CONTEXT_RVA: usize = MIN_STEP_RVA - 13;
const CONTEXT: [u8; 25] = [
    0xe8, 0xf2, 0xe9, 0xff, 0xff, // call target-FPS getter
    0xc5, 0xfa, 0x10, 0x0d, 0xf2, 0x38, 0xd8, 0x03, // load 1.0 into xmm1
    0xc5, 0xf2, 0x5e, 0xc0, // 1 / target FPS
    0xc5, 0xfa, 0x11, 0x05, 0x52, 0x62, 0x60, 0x04, // store timer minimum
];

fn validate_context(code: &[u8]) -> Result<()> {
    ensure!(
        code == CONTEXT,
        "title simulation-clock instruction mismatch at {CONTEXT_RVA:#x}"
    );
    Ok(())
}

/// # Safety
/// `base` is the mapped image with the supplied original hash. No title
/// thread has started. The four-byte patch changes no call or branch.
pub unsafe fn install(hash: &str, base: usize) -> Result<()> {
    if hash != RETAIL {
        return Ok(());
    }
    // SAFETY: mapped, hash-verified retail image; no title thread exists yet.
    validate_context(unsafe {
        std::slice::from_raw_parts((base + CONTEXT_RVA) as *const u8, CONTEXT.len())
    })?;
    // The zero-cap/zero-sync target getter returns 30. The normal timer path
    // then clamps each measured delta up to 1/30, advancing the simulation
    // twice as fast at 60 native FPS. Even a finite cap can inflate time if
    // pacing overshoots it. Remove this display-derived minimum on EVERY
    // settings apply, retaining the separate presentation limiter and the
    // timer's independent positive floor, stall clamp, pause and time scale.
    // SAFETY: validated whole instruction, same length, before title startup.
    unsafe { larp_loader::patch(base + MIN_STEP_RVA, &STOCK, &REPLACEMENT)? };
    tracing::info!(
        "timing: simulation clock uses elapsed time independently of the presentation cap"
    );
    Ok(())
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;
    use iced_x86::{Decoder, DecoderOptions, Mnemonic, Register};

    #[test]
    fn patch_only_clears_the_timer_minimum_and_preserves_the_getter_and_store() {
        validate_context(&CONTEXT).unwrap();
        let mut patched = CONTEXT;
        patched[13..17].copy_from_slice(&REPLACEMENT);
        let instructions: Vec<_> =
            Decoder::with_ip(64, &patched, CONTEXT_RVA as u64, DecoderOptions::NONE)
                .into_iter()
                .collect();
        assert_eq!(instructions.len(), 4);
        assert_eq!(instructions[0].mnemonic(), Mnemonic::Call);
        assert_eq!(instructions[0].near_branch_target(), 0x0224_1fd0);
        assert_eq!(instructions[1].ip_rel_memory_address(), 0x05fc_6ed8);
        assert_eq!(instructions[2].mnemonic(), Mnemonic::Vxorps);
        for operand in 0..3 {
            assert_eq!(instructions[2].op_register(operand), Register::XMM0);
        }
        assert_eq!(instructions[2].len(), STOCK.len());
        assert_eq!(instructions[2].rflags_modified(), 0);
        assert_eq!(instructions[3].ip_rel_memory_address(), 0x0684_9844);
        assert_eq!(instructions[3].op1_register(), Register::XMM0);
        // Refuse a changed build/context instead of writing a nearby divide.
        let mut mismatch = CONTEXT;
        mismatch[0] ^= 1;
        assert!(validate_context(&mismatch).is_err());
        // SAFETY: unsupported hashes must be skipped before reading memory.
        unsafe {
            install("unknown", 0).unwrap();
        }
    }

    /// Replay the display-apply instruction and the normal clock-clamp path
    /// from retail RVAs 0x22435e6 and 0x222684e..0x222689c. Only memory loads
    /// become register moves; the AVX comparisons and blends are unchanged.
    #[target_feature(enable = "avx")]
    unsafe fn replay_step<const PATCHED: bool>(target_fps: f32, elapsed: f32) -> f32 {
        let minimum: f32;
        if PATCHED {
            // SAFETY: AVX is enabled; this is the same four-byte replacement
            // installed in production, operating only on volatile XMM0.
            unsafe {
                core::arch::asm!(
                    ".byte {b0}, {b1}, {b2}, {b3}",
                    b0 = const REPLACEMENT[0], b1 = const REPLACEMENT[1],
                    b2 = const REPLACEMENT[2], b3 = const REPLACEMENT[3],
                    inout("xmm0") target_fps => minimum, in("xmm1") 1.0f32,
                    options(nostack, nomem, preserves_flags),
                );
            }
        } else {
            // SAFETY: the same original instruction, with the same inputs.
            unsafe {
                core::arch::asm!(
                    "vdivss xmm0, xmm1, xmm0",
                    inout("xmm0") target_fps => minimum, in("xmm1") 1.0f32,
                    options(nostack, nomem, preserves_flags),
                );
            }
        }
        let step: f32;
        // SAFETY: AVX is enabled. The independent lower bound is set by the
        // title's timer initializer at RVA 0x2226190 (mov ... 0x39aec33e),
        // not the 1/30 value present in the file before initialization.
        unsafe {
            core::arch::asm!(
                "vminss xmm2, xmm0, xmm5",
                "vcmpltss xmm3, xmm5, xmm1",
                "vblendvps xmm2, xmm2, xmm1, xmm3",
                "vmovaps xmm1, xmm4",
                "vminss xmm3, xmm0, xmm2",
                "vcmpltss xmm2, xmm2, xmm1",
                "vblendvps xmm2, xmm3, xmm1, xmm2",
                "vminss xmm0, xmm0, xmm2",
                "vcmpltss xmm2, xmm2, xmm1",
                "vblendvps xmm0, xmm0, xmm1, xmm2",
                inout("xmm0") (1.0f32 / 15.0) => step,
                inout("xmm1") minimum => _, out("xmm2") _, out("xmm3") _,
                in("xmm4") f32::from_bits(0x39ae_c33e), in("xmm5") elapsed,
                options(nostack, nomem, preserves_flags),
            );
        }
        step
    }

    #[test]
    fn unlimited_without_vsync_does_not_advance_two_seconds_per_real_second() {
        if !is_x86_feature_detected!("avx") {
            return;
        }
        // The native target-FPS getter falls back to 30 when cap and sync
        // interval are both zero. This reproduces the reported FG-off bug.
        let elapsed = 1.0 / 60.0;
        // SAFETY: AVX support was checked above.
        let before = unsafe { replay_step::<false>(30.0, elapsed) } * 60.0;
        assert!((before - 2.0).abs() < 0.00001);
        // SAFETY: as above.
        let after = unsafe { replay_step::<true>(30.0, elapsed) } * 60.0;
        assert!(
            (after - 1.0).abs() < 0.00001,
            "simulation advanced {after} seconds in one second"
        );
    }

    #[test]
    fn simulation_tracks_elapsed_time_across_caps_sync_targets_and_repeated_applies() {
        if !is_x86_feature_detected!("avx") {
            return;
        }
        for target in [30.0, 60.0, 144.0, 30.0, 240.0, 40.0, 30.0] {
            for fps in [20.0, 30.0, 40.0, 60.0, 90.0, 120.0, 144.0, 240.0, 1000.0] {
                // SAFETY: AVX support was checked above.
                let seconds = unsafe { replay_step::<true>(target, 1.0 / fps) } * fps;
                assert!(
                    (seconds - 1.0).abs() < 0.00001,
                    "target {target}, actual {fps}: {seconds}"
                );
            }
        }
        // Keep the title's stall clamp and independent positive lower bound.
        // SAFETY: AVX support was checked above.
        unsafe {
            assert_eq!(replay_step::<true>(30.0, 1.0), 1.0 / 15.0);
            assert_eq!(replay_step::<true>(30.0, 0.0), f32::from_bits(0x39ae_c33e));
        }
    }
}
