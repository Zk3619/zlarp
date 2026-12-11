//! Resolution changes committed at the title's stopped renderer boundary.
//! Output dimensions and the copy override share mutable frame-boundary state.
use anyhow::{Result, ensure};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

const RETAIL: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const POOLS: [(usize, [u8; 5]); 2] = [
    (0x0247_ad45, [0xb8, 0, 0, 0x20, 5]), // Series S: mov eax, 82 MiB
    (0x0247_ad4a, [0xb9, 0, 0, 0, 4]),    // Series X: mov ecx, 64 MiB
];
const UI_COMPARE: usize = 0x0248_d829;
const STOCK_COMPARE: [u8; 6] = [0x38, 0x05, 0xc5, 0x60, 0x4b, 0x08];
const UI_FLAG: usize = 0x0a94_38f4;
const RENDER_LAYOUT: usize = 0x0a94_38cc;
const UI_RELEASE_BRANCH: usize = 0x0248_d8c8;
// A resize can keep separate UI enabled. Release its old surfaces before the
// pool is freed, even in that case. The remaining native null/count guards stay.
const UI_RELEASE_ENABLED: [u8; 2] = [0x75, 0x61];
const UI_RELEASE_ANY_LAYOUT: [u8; 2] = [0x90, 0x90];
static INSTALLED: AtomicBool = AtomicBool::new(false);
static POOL_BYTES: AtomicU32 = AtomicU32::new(64 << 20);
static RECREATE_UI: AtomicU8 = AtomicU8::new(0);
static RESET_REQUEST: AtomicUsize = AtomicUsize::new(0);
static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);
static PROFILE: AtomicUsize = AtomicUsize::new(0);
const SETTINGS_COPY: usize = 0x01d7_0b98;
const SETTINGS_CAVE: usize = 0x055f_f285;

fn profile_code(base: usize, profile: usize) -> Result<Vec<u8>> {
    let mut code = vec![0xc5, 0xfe, 0x7f, 0x86, 0x38, 0x06, 0, 0];
    for (source, destination, byte) in [(8, 0x654u32, false), (0, 0x63c, false), (16, 0x638, true)]
    {
        code.extend_from_slice(if byte {
            &[0x8a, 0x05][..]
        } else {
            &[0x48, 0x8b, 0x05][..]
        });
        let next = base + SETTINGS_CAVE + code.len() + 4;
        code.extend_from_slice(
            &i32::try_from((profile + source) as i64 - next as i64)?.to_le_bytes(),
        );
        code.extend_from_slice(if byte {
            &[0x88, 0x86][..]
        } else {
            &[0x48, 0x89, 0x86][..]
        });
        code.extend_from_slice(&destination.to_le_bytes());
    }
    code.extend_from_slice(&[0xc5, 0xf8, 0x77, 0xe9]);
    let next = base + SETTINGS_CAVE + code.len() + 4;
    code.extend_from_slice(
        &i32::try_from((base + SETTINGS_COPY + 11) as i64 - next as i64)?.to_le_bytes(),
    );
    ensure!(
        code.len() <= 59,
        "live settings override exceeds code padding"
    );
    Ok(code)
}

pub fn request_ui_rebuild() {
    RECREATE_UI.store(1, Ordering::Release);
}

pub fn layout_changed(stage: (u32, u32), output: (u32, u32)) {
    // Startup default. At reset, use the actual native plane flag and buffer
    // count; output dimensions alone do not describe the allocation.
    let bytes = RenderLayout {
        stage,
        output,
        separate_ui: output != (3840, 2160),
        buffers: 2,
    }
    .pool_bytes()
    .expect("validated UI dimensions");
    POOL_BYTES.store(bytes, Ordering::Release);
    larp_core::NATIVE_OUTPUT.store(output);
    crate::hud_virtual::output_changed(output);
    let profile = PROFILE.load(Ordering::Acquire);
    if profile != 0 {
        // SAFETY: aligned process-lifetime storage. Only startup and the
        // stopped frame boundary write; native readers use aligned loads.
        unsafe {
            for (offset, pair) in [(0, stage), (8, output)] {
                (*((profile + offset) as *const std::sync::atomic::AtomicU64)).store(
                    u64::from(pair.0) | u64::from(pair.1) << 32,
                    Ordering::Release,
                );
            }
            (*((profile + 16) as *const AtomicU8))
                .store(u8::from(output != (3840, 2160)), Ordering::Release);
        }
    }
}

pub fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}

/// The native texture allocator reads this state, not the settings collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RenderLayout {
    output: (u32, u32),
    stage: (u32, u32),
    separate_ui: bool,
    buffers: u32,
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

impl RenderLayout {
    fn read(renderer: &[u8]) -> Self {
        Self {
            output: (word(renderer, 0), word(renderer, 4)),
            stage: (word(renderer, 0x20), word(renderer, 0x24)),
            separate_ui: renderer[0x28] != 0,
            buffers: word(renderer, 0x40),
        }
    }

    fn from_video(video: &[u8], buffers: u32) -> Self {
        Self {
            output: (word(video, 0x204), word(video, 0x208)),
            stage: (word(video, 0x1ec), word(video, 0x1f0)),
            separate_ui: video[0x1e8] != 0,
            buffers,
        }
    }

    fn pool_bytes(self) -> Option<u32> {
        if !matches!(self.buffers, 2 | 3)
            || [self.output.0, self.output.1]
                .iter()
                .any(|&v| v == 0 || v > 16384)
            || (self.separate_ui
                && [self.stage.0, self.stage.1]
                    .iter()
                    .any(|&v| v == 0 || v > 16384))
        {
            return None;
        }
        let surface =
            |(w, h): (u32, u32)| u64::from(w.div_ceil(128)) * u64::from(h.div_ceil(128)) * 65_536;
        let bytes = u64::from(self.buffers)
            * (surface(self.output)
                + if self.separate_ui {
                    surface(self.stage)
                } else {
                    0
                });
        u32::try_from(bytes.next_multiple_of(2 << 20)).ok()
    }

    fn publish(self, renderer: &mut [u8]) {
        for (offset, value) in [
            (0, self.output.0),
            (4, self.output.1),
            (0x20, self.stage.0),
            (0x24, self.stage.1),
        ] {
            renderer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        renderer[0x28] = u8::from(self.separate_ui);
    }
}

fn pool_stub(address: usize, eax: bool) -> Vec<u8> {
    // Preserve flags and all other registers, like the original mov immediate.
    let mut code = vec![0x48, if eax { 0xb8 } else { 0xb9 }];
    code.extend_from_slice(&(address as u64).to_le_bytes());
    code.extend_from_slice(&[0x8b, if eax { 0x00 } else { 0x09 }, 0xc3]);
    code
}

/// # Safety
/// `base` is the mapped, hash-verified image and no title thread has started.
/// A patch failure aborts startup; the partially patched image must not run.
pub unsafe fn install(hash: &str, base: usize, output: (u32, u32)) -> Result<()> {
    if hash != RETAIL {
        return Ok(());
    }
    ensure!(
        larp_hle::settings::live_output_size(output),
        "unsupported live output size"
    );
    // Validate every site before the first write. Both console branches must
    // read the current budget: a reset can change the separate-UI-plane flag.
    for (rva, stock) in POOLS {
        ensure!(
            unsafe { std::slice::from_raw_parts((base + rva) as *const u8, stock.len()) } == stock,
            "live output pool instruction mismatch at {rva:#x}"
        );
    }
    ensure!(
        unsafe {
            std::slice::from_raw_parts((base + UI_COMPARE) as *const u8, STOCK_COMPARE.len())
        } == STOCK_COMPARE,
        "live output back-buffer comparison mismatch"
    );
    ensure!(
        unsafe { ((base + 0x0247_af2b) as *const [u8; 2]).read_unaligned() } == [0x76, 1],
        "live output pool slack check mismatch"
    );
    for (rva, stock) in [
        // Native output setter, separate-UI dimensions reader, and cleanup
        // predicate anchor the data offsets written at the reset boundary.
        (
            0x0247_8130,
            &[
                0x89, 0x0d, 0x96, 0xb7, 0x4c, 0x08, 0x89, 0x15, 0x94, 0xb7, 0x4c, 0x08, 0xc3,
            ][..],
        ),
        (
            0x05eb_2614,
            &[
                0x44, 0x8b, 0x0d, 0xd5, 0x12, 0xa9, 0x04, 0x44, 0x8b, 0x05, 0xca, 0x12, 0xa9, 0x04,
            ][..],
        ),
        (
            0x0248_d8c1,
            &[
                0x80,
                0x3d,
                0x2c,
                0x60,
                0x4b,
                0x08,
                0,
                UI_RELEASE_ENABLED[0],
                UI_RELEASE_ENABLED[1],
            ][..],
        ),
        // The release loop already guards texture pointers; view release must
        // also accept null when a previous layout had no separate UI planes.
        (
            0x01b7_8860,
            &[0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x85, 0xc9, 0x74, 0x46][..],
        ),
    ] {
        ensure!(
            unsafe { std::slice::from_raw_parts((base + rva) as *const u8, stock.len()) } == stock,
            "live renderer layout instruction mismatch at {rva:#x}"
        );
    }
    let copy = unsafe { ((base + SETTINGS_COPY) as *const [u8; 11]).read_unaligned() };
    ensure!(
        blake3::hash(&copy).to_hex().as_str()
            == "9d8829e6720f7624fd7004b8905ccfd6e1d9c6610ec186100f8350e091344038",
        "live settings copy mismatch"
    );
    ensure!(
        unsafe { ((base + SETTINGS_CAVE) as *const [u8; 59]).read_unaligned() } == [0xcc; 59],
        "live settings padding mismatch"
    );
    let mode = unsafe { ((base + 0x0615_c100) as *const [u8; 16]).read_unaligned() };
    ensure!(
        blake3::hash(&mode).to_hex().as_str()
            == "abfb5438d8153b6a0b8d08f33f4f0066e5383925b55aacc5f669131f3f51d4cf",
        "live SDR mode mismatch"
    );
    let memory = larp_loader::near_data(base + SETTINGS_CAVE, 24)?;
    ensure!(memory % 8 == 0, "unaligned live settings storage");
    unsafe {
        (memory as *mut std::sync::atomic::AtomicU64).write(std::sync::atomic::AtomicU64::new(0));
        ((memory + 8) as *mut std::sync::atomic::AtomicU64)
            .write(std::sync::atomic::AtomicU64::new(0));
        ((memory + 16) as *mut AtomicU8).write(AtomicU8::new(0));
    }
    let code = profile_code(base, memory)?;
    PROFILE.store(memory, Ordering::Release);
    layout_changed((3840, 2160), output);
    for (rva, stock) in POOLS {
        let stub = pool_stub(&POOL_BYTES as *const _ as usize, stock[0] == 0xb8);
        unsafe { larp_loader::call_stub(base + rva, &stock, &stub)? };
    }
    let compare = crate::hud_virtual::recreate_ui_compare_stub(
        &RECREATE_UI as *const _ as usize,
        base + UI_FLAG,
    );
    unsafe { larp_loader::call_stub(base + UI_COMPARE, &STOCK_COMPARE, &compare)? };
    let mut jump = [0x90; 11];
    jump[0] = 0xe9;
    jump[1..5].copy_from_slice(
        &i32::try_from(SETTINGS_CAVE as i64 - SETTINGS_COPY as i64 - 5)?.to_le_bytes(),
    );
    let mut new_mode = mode;
    new_mode[..4].copy_from_slice(&output.0.to_le_bytes());
    new_mode[4..8].copy_from_slice(&output.1.to_le_bytes());
    unsafe {
        // This native check limits UNUSED slack, not allocation bounds.
        // Dynamic layouts may legitimately leave more than 2 MiB unused.
        larp_loader::patch(base + 0x0247_af2b, &[0x76, 1], &[0xeb, 1])?;
        larp_loader::patch(
            base + UI_RELEASE_BRANCH,
            &UI_RELEASE_ENABLED,
            &UI_RELEASE_ANY_LAYOUT,
        )?;
        larp_loader::patch(base + SETTINGS_CAVE, &vec![0xcc; code.len()], &code)?;
        larp_loader::patch(base + SETTINGS_COPY, &copy, &jump)?;
        larp_loader::patch(base + 0x0615_c100, &mode, &new_mode)?;
    }
    larp_hle::settings::on_output(|width, height| {
        let stage = larp_hle::modules::d3d12x::active_virtual_size().unwrap_or((3840, 2160));
        layout_changed(stage, (width, height));
    });
    INSTALLED.store(true, Ordering::Release);
    Ok(())
}

pub fn configure_live(base: usize, request: usize) {
    TITLE_BASE.store(base, Ordering::Release);
    RESET_REQUEST.store(request, Ordering::Release);
    larp_hle::settings::enable_live_output();
    tracing::info!(
        "resolution: custom output dimensions can change at the renderer frame boundary"
    );
}

pub fn frame_begins() {
    let request = RESET_REQUEST.load(Ordering::Acquire);
    if request != 0 && larp_hle::settings::output_pending() {
        // SAFETY: verified title reset byte, process lifetime. Raise only on
        // the render thread before its frame-end tests, never on update/UI.
        unsafe { (request as *mut u8).write_volatile(1) };
    }
}

pub fn resetting() {
    if RESET_REQUEST.load(Ordering::Acquire) == 0 || !larp_hle::settings::output_pending() {
        return;
    }
    // The reset's size readers use the title's active video settings, which
    // can be distinct from the settings manager's current collection.
    // SAFETY: the same hash-verified getter used by the virtual HUD hook.
    let video = unsafe {
        let getter: extern "system" fn() -> *mut u8 =
            std::mem::transmute(TITLE_BASE.load(Ordering::Acquire) + 0x0504_c1b0);
        getter()
    };
    if video.is_null() {
        return;
    }
    // SAFETY: the shared reset hook runs after the title waits for its jobs
    // and GPU, before the output/render-size and resource reset callbacks.
    if let Some(output) = unsafe { larp_hle::settings::output_resetting(video) } {
        RECREATE_UI.store(1, Ordering::Release);
        tracing::info!(
            width = output.0,
            height = output.1,
            pool_mib = POOL_BYTES.load(Ordering::Acquire) >> 20,
            "resolution: committed at renderer reset; rebuilding back buffers"
        );
    }
}

/// Publish after both the output queue and virtual-HUD queue have committed,
/// before the native size callback reads the renderer and rebuilds its targets.
pub fn sync_renderer_layout() {
    let base = TITLE_BASE.load(Ordering::Acquire);
    if !installed() || base == 0 || RESET_REQUEST.load(Ordering::Acquire) == 0 {
        return;
    }
    // SAFETY: install validated the retail getter's callers and renderer data
    // references. This callback runs while update jobs and the GPU are stopped.
    unsafe {
        let getter: extern "system" fn() -> *const u8 = std::mem::transmute(base + 0x0504_c1b0);
        let video = getter();
        if video.is_null() {
            return;
        }
        let renderer = std::slice::from_raw_parts_mut((base + RENDER_LAYOUT) as *mut u8, 0x44);
        let previous = RenderLayout::read(renderer);
        let next =
            RenderLayout::from_video(std::slice::from_raw_parts(video, 0x20c), previous.buffers);
        let Some(bytes) = next.pool_bytes() else {
            tracing::error!(?next, "resolution: invalid native renderer layout at reset");
            return;
        };
        next.publish(renderer);
        POOL_BYTES.store(bytes, Ordering::Release);
        if previous != next {
            request_ui_rebuild();
            tracing::info!(
                ?previous,
                ?next,
                pool_mib = bytes >> 20,
                "resolution: synchronized native renderer before target rebuild"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_x86::{Decoder, DecoderOptions, Mnemonic, Register};

    #[test]
    fn both_console_budget_stubs_preserve_the_destination_and_instruction_flags() {
        for (eax, wide, narrow) in [
            (true, Register::RAX, Register::EAX),
            (false, Register::RCX, Register::ECX),
        ] {
            let code = pool_stub(0x1234_5678, eax);
            let instructions: Vec<_> = Decoder::new(64, &code, DecoderOptions::NONE)
                .into_iter()
                .collect();
            assert_eq!(instructions.len(), 3);
            assert_eq!(instructions[0].mnemonic(), Mnemonic::Mov);
            assert_eq!(instructions[0].op0_register(), wide);
            assert_eq!(instructions[0].immediate64(), 0x1234_5678);
            assert_eq!(instructions[1].mnemonic(), Mnemonic::Mov);
            assert_eq!(instructions[1].op0_register(), narrow);
            assert_eq!(instructions[1].memory_base(), wide);
            assert_eq!(instructions[2].mnemonic(), Mnemonic::Ret);
        }
    }

    #[test]
    fn budgets_cover_repeated_low_to_high_resolution_changes_on_both_consoles() {
        for output in [
            (1920, 1080),
            (3840, 2160),
            (1280, 720),
            (2560, 1440),
            (1664, 936),
            (3440, 1440),
            (5120, 1440),
            (2560, 1600),
            (1080, 1920),
            (320, 200),
            (16384, 16384),
        ] {
            let surface = |(w, h): (u32, u32)| {
                u64::from(w.div_ceil(128)) * u64::from(h.div_ceil(128)) * 65_536
            };
            let required = 2 * surface(output)
                + if output == (3840, 2160) {
                    0
                } else {
                    2 * surface((3840, 2160))
                };
            let bytes = RenderLayout {
                output,
                stage: (3840, 2160),
                separate_ui: output != (3840, 2160),
                buffers: 2,
            }
            .pool_bytes()
            .unwrap();
            assert!(u64::from(bytes) >= required);
            assert_eq!(bytes % (2 << 20), 0);
        }
    }

    #[test]
    fn repeated_resets_publish_video_dimensions_before_native_size_readers() {
        let mut renderer = [0xa5; 0x44];
        renderer[0x40..0x44].copy_from_slice(&3u32.to_le_bytes());
        for (offset, value) in [(0, 3840u32), (4, 2160), (0x20, 3840), (0x24, 2160)] {
            renderer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        renderer[0x28] = 0;
        let mut video = [0; 0x20c];
        for output in [
            (1920, 1080),
            (2560, 1440),
            (3440, 1440),
            (1080, 1920),
            (3840, 2160),
            (1920, 1080),
        ] {
            let stage = if output.0 == 3440 {
                (5160u32, 2160u32)
            } else {
                (3840, 2160)
            };
            for (offset, value) in [
                (0x204, output.0),
                (0x208, output.1),
                (0x1ec, stage.0),
                (0x1f0, stage.1),
            ] {
                video[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            }
            video[0x1e8] = u8::from(output != (3840, 2160));
            let before = renderer;
            let desired = RenderLayout::from_video(&video, word(&renderer, 0x40));
            desired.publish(&mut renderer);
            assert_eq!(
                RenderLayout::read(&renderer),
                desired,
                "native renderer still uses the previous resolution"
            );
            for offset in 0..renderer.len() {
                if !matches!(offset, 0..=7 | 0x20..=0x28) {
                    assert_eq!(
                        renderer[offset], before[offset],
                        "unrelated native field {offset:#x} changed"
                    );
                }
            }
        }
    }

    #[test]
    fn native_pool_covers_the_actual_planes_and_buffer_count() {
        let surface =
            |(w, h): (u32, u32)| u64::from(w.div_ceil(128)) * u64::from(h.div_ceil(128)) * 65_536;
        for output in [(1920, 1080), (3840, 2160), (3440, 1440)] {
            for separate_ui in [false, true] {
                for buffers in [2, 3] {
                    let layout = RenderLayout {
                        output,
                        stage: (3840, 2160),
                        separate_ui,
                        buffers,
                    };
                    let bytes = u64::from(layout.pool_bytes().unwrap());
                    let mut cursor = 0;
                    // Native creation allocates the separate UI planes first.
                    for size in [
                        if separate_ui {
                            surface(layout.stage)
                        } else {
                            0
                        },
                        surface(output),
                    ] {
                        for _ in 0..buffers {
                            cursor += size;
                            assert!(
                                cursor <= bytes,
                                "native pool bounds INT3: {layout:?}: {cursor} > {bytes}"
                            );
                        }
                    }
                }
            }
        }
        // The crashing run committed 4K but kept separate UI enabled and an
        // old 1080p output: 63.75 MiB + 8.4375 MiB already exceeds 64 MiB.
        assert!(2 * surface((3840, 2160)) + surface((1920, 1080)) > 64 << 20);
    }

    #[test]
    fn invalid_native_layouts_cannot_produce_a_wrapped_pool_budget() {
        let valid = RenderLayout {
            output: (1920, 1080),
            stage: (3840, 2160),
            separate_ui: true,
            buffers: 2,
        };
        for layout in [
            RenderLayout {
                buffers: 0,
                ..valid
            },
            RenderLayout {
                buffers: 4,
                ..valid
            },
            RenderLayout {
                output: (0, 1080),
                ..valid
            },
            RenderLayout {
                stage: (16385, 2160),
                ..valid
            },
            RenderLayout {
                output: (16384, 16384),
                stage: (16384, 16384),
                buffers: 3,
                ..valid
            },
        ] {
            assert_eq!(layout.pool_bytes(), None);
        }
    }

    #[test]
    fn ui_cleanup_reaches_existing_null_guards_even_when_ui_remains_enabled() {
        // Actual native predicate and following pointer/null guard. Removing
        // only the first branch allows the existing release loop to run when
        // both the previous and next layout have separate UI surfaces.
        let mut code = vec![
            0x80, 0x3d, 0x2c, 0x60, 0x4b, 0x08, 0, 0x75, 0x61, 0x48, 0x83, 0x3d, 0xe6, 0x60, 0x4b,
            0x08, 0, 0x74, 0x57,
        ];
        assert_eq!(&code[7..9], UI_RELEASE_ENABLED);
        code[7..9].copy_from_slice(&UI_RELEASE_ANY_LAYOUT);
        let instructions: Vec<_> = Decoder::with_ip(
            64,
            &code,
            (UI_RELEASE_BRANCH - 7) as u64,
            DecoderOptions::NONE,
        )
        .into_iter()
        .collect();
        assert_eq!(
            instructions
                .iter()
                .map(|i| i.mnemonic())
                .collect::<Vec<_>>(),
            vec![
                Mnemonic::Cmp,
                Mnemonic::Nop,
                Mnemonic::Nop,
                Mnemonic::Cmp,
                Mnemonic::Je
            ]
        );
        assert_eq!(instructions[3].ip_rel_memory_address(), 0x0a94_39b8);
        assert_eq!(instructions[4].near_branch_target(), 0x0248_d92b);
    }

    #[test]
    fn settings_override_reads_each_mutable_field_and_returns_after_whole_instructions() {
        let base = 0x1_4000_0000;
        let profile = base + 0x0800_0000;
        let code = profile_code(base, profile).unwrap();
        let instructions: Vec<_> = Decoder::with_ip(
            64,
            &code,
            (base + SETTINGS_CAVE) as u64,
            DecoderOptions::NONE,
        )
        .into_iter()
        .collect();
        assert!(instructions.iter().all(|i| !i.is_invalid()));
        let loads: Vec<_> = instructions
            .iter()
            .filter(|i| i.is_ip_rel_memory_operand())
            .collect();
        assert_eq!(
            loads
                .iter()
                .map(|i| i.ip_rel_memory_address())
                .collect::<Vec<_>>(),
            vec![(profile + 8) as u64, profile as u64, (profile + 16) as u64]
        );
        let stores: Vec<_> = instructions
            .iter()
            .filter(|i| i.memory_base() == Register::RSI)
            .collect();
        assert_eq!(
            stores
                .iter()
                .map(|i| i.memory_displacement64())
                .collect::<Vec<_>>(),
            vec![0x638, 0x654, 0x63c, 0x638]
        );
        assert_eq!(
            instructions.last().unwrap().near_branch_target(),
            (base + SETTINGS_COPY + 11) as u64
        );
    }
}
