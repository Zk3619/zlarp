//! Per-build addresses in known title builds.
//!
//! Only per-build offsets live here (nothing of the title
//! itself). Every lookup checks the build's hash first.

/// First 16 hex digits of the BLAKE3 of the Series X 1.0.2.1 executable.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

/// The watchdog's heartbeat (title+0x71b6338): a time three of the title's
/// functions store there as it advances. The watchdog thread looks at it
/// once a second and ends the process when it has not changed for 30 looks
/// in a row, or when a section the title marked as GPU work has been open
/// for 300 s (the loop's first form only). The handler it calls decodes
/// "GPU Loc Sig" and writes 0x4d8bd421 to address 0: the kill the crash
/// reports show. Only the watchdog reads the heartbeat, and only to see
/// whether it changed, so a value written to it from outside counts as
/// the title advancing.
const HEARTBEAT: usize = 0x71b6338;

/// The address of the title's watchdog heartbeat ([`HEARTBEAT`]) in the
/// image at `base` whose original BLAKE3 is `hash`; `None` for another build.
pub fn watchdog_heartbeat(base: usize, hash: &blake3::Hash) -> Option<usize> {
    hash.to_hex()
        .starts_with(BUILD_1_0_2_1)
        .then_some(base + HEARTBEAT)
}

/// The watchdog's quit flag (bit 0 of the byte at title+0x71b6340): set,
/// its thread leaves before it counts (found in VIctory-NVIDIA #1428).
const WATCHDOG_QUIT: usize = 0x71b6340;

/// Where the watchdog kills the process (title+0x23cf683):
/// `mov dword ptr [0], 0x4d8bd421`.
const WATCHDOG_TRAP: usize = 0x23cf683;
const WATCHDOG_TRAP_BYTES: [u8; 11] = [
    0xc7, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0x21, 0xd4, 0x8b, 0x4d,
];

/// The address of the title's watchdog quit flag ([`WATCHDOG_QUIT`]) in the
/// image at `base` whose original BLAKE3 is `hash`, when the watchdog's trap
/// is where it was found; `None` for another build.
pub fn watchdog_quit_flag(base: usize, hash: &blake3::Hash) -> Option<usize> {
    if !hash.to_hex().starts_with(BUILD_1_0_2_1) {
        return None;
    }
    // SAFETY: inside the mapped image of the build the offsets were read
    // from; code is readable.
    let found = unsafe {
        std::slice::from_raw_parts(
            (base + WATCHDOG_TRAP) as *const u8,
            WATCHDOG_TRAP_BYTES.len(),
        )
    };
    (found == WATCHDOG_TRAP_BYTES).then_some(base + WATCHDOG_QUIT)
}

/// A title address with a documented cause and troubleshooting action.
pub(crate) struct KnownEnd {
    pub rvas: &'static [usize],
    pub cause: &'static str,
    pub what_helps: &'static str,
}

const KNOWN_ENDS: &[KnownEnd] = &[
    KnownEnd {
        rvas: &[0x3e42541],
        cause: "the game folder has no data\\ttdb\\graphics\\ttdb_graphics.ttpf (34,411,776 bytes), so the title's lookup in the graphics texture database fails as it enters the world",
        what_helps: "restore that file from a complete game package, and check that game-dir.txt names the complete game folder",
    },
    KnownEnd {
        rvas: &[0x247af2d],
        cause: "the title's check of its UI render-target pool, after `resolution` was set to an output size this build has no pool for",
        what_helps: "delete the `resolution` line from data\\7952987A\\settings.ini, or pick one of the sizes F10 lists under Picture, Resolution",
    },
    KnownEnd {
        rvas: &[0x2473e88],
        cause: "the title's render-target alias pool is full: the render targets it needs at one step (rax) are more than the pool holds (rcx)",
        what_helps: "lower the internal render size with `upscaler_mode = quality` or `balanced`; restore experimental quality options to `default`",
    },
    KnownEnd {
        rvas: &[0x2219650],
        cause: "on the reported Series S configuration, the title's render setup did not have room for native 1920x1080 DLAA (`upscaler_mode = native`)",
        what_helps: "set `upscaler_mode` to `quality` or `performance` in data\\7952987A\\settings.ini, or start with series-x.cmd",
    },
    KnownEnd {
        rvas: &[0x2237178, 0x2237320],
        cause: "the title could not mount its packages: appdata0.rpf is missing, damaged or renamed, or game_scarlett_master.exe is not in the folder of the .rpf files",
        what_helps: "keep game_scarlett_master.exe in the same folder as appdata0.rpf and the other .rpf files, then run configure.cmd again",
    },
    KnownEnd {
        rvas: &[0x1ce6e13, 0x29defb1],
        cause: "an extracted .rpf file may be smaller than expected or contain zeros at its expected size after an interrupted copy or extraction",
        what_helps: "compare the .rpf files with a fresh extraction from your verified original archive for the same build; compare size first, then SHA-256 if sizes match",
    },
    KnownEnd {
        rvas: &[0x4dcbc9d],
        cause: "the title could not set up the default playback device, went on without an audio output, and one of its audio command buffers filled",
        what_helps: "set Spatial sound on the playback device once in Windows Settings, then start again; include the audio setup lines from play.log in a report",
    },
    KnownEnd {
        rvas: &[0x2279daa],
        cause: "the title's streaming deadlock check: it was paused for a scripted prestream while its stream pool was full, reported on systems with a low stream budget",
        what_helps: "remove a custom `stream_budget` from options.ini to restore the automatic value; on low-memory GPUs, lower Texture Detail in F10",
    },
    KnownEnd {
        rvas: &[0x2215c35, WATCHDOG_TRAP],
        cause: "the title's 30-second watchdog ended the run because its main loop stood still (usually pipelines compiling for the first time, or a slow disk)",
        what_helps: "start again: pipelines compiled so far are kept. LARP_STACKS_AT_KILL=1 shows what stood still; LARP_TITLE_WATCHDOG=0 tells the watchdog to quit",
    },
    KnownEnd {
        rvas: &[0x29e0880],
        cause: "the title's 30-second watchdog ended the run by writing 0x4d795ee1 to address 0: its frame loop had not advanced for 30 s (the other form of the same kill, +0x23cf683)",
        what_helps: "start again: pipelines compiled so far are kept. The stacks printed with this exception name what stood still; LARP_TITLE_WATCHDOG=0 tells the watchdog to quit",
    },
    KnownEnd {
        rvas: &[0x22106e0],
        cause: "a title worker thread reached the title's own assertion stub while the process was already being torn down by its watchdog: this breakpoint follows the kill (+0x2215c35, +0x23cf683 or +0x29e0880) in the same crashes.log, and is not what ended the run",
        what_helps: "read the exception listed before this one in crashes.log: it names what actually ended the run",
    },
    KnownEnd {
        rvas: &[0x1e1d3a7],
        cause: "the title's resource allocation came back empty (the host refused the memory) and the title's own check trapped",
        what_helps: "make room: close memory-heavy applications, and give the page file space on a drive that has it (Windows commit was the limit in the reported case; see docs/troubleshooting-and-crashes.md)",
    },
];

/// Match only the known title image build and an exact documented RVA.
pub(crate) fn known_end(image: &str, rva: usize) -> Option<&'static KnownEnd> {
    let build = image
        .to_ascii_lowercase()
        .strip_prefix("larp-image-")?
        .strip_suffix(".dll")?
        .to_owned();
    if build != BUILD_1_0_2_1 {
        return None;
    }
    KNOWN_ENDS.iter().find(|end| end.rvas.contains(&rva))
}

#[cfg(test)]
mod known_end_tests {
    use super::*;

    const IMAGE: &str = "larp-image-b99f876b74d4a77f.dll";

    #[test]
    fn known_end_requires_exact_title_build_and_address() {
        assert!(known_end(IMAGE, 0x2279daa).is_some());
        assert!(known_end("LARP-IMAGE-B99F876B74D4A77F.DLL", WATCHDOG_TRAP).is_some());
        assert!(known_end("larp.exe", 0x2279daa).is_none());
        assert!(known_end("ntdll.dll", 0x2279daa).is_none());
        assert!(known_end("larp-image-0000000000000000.dll", 0x2279daa).is_none());
        assert!(known_end("larp-image-b99f876b74d4a77f.dll.bak", 0x2279daa).is_none());
        assert!(known_end(IMAGE, 0x2279dab).is_none());
        let boot = known_end(IMAGE, 0x1ce6e13).unwrap();
        assert!(std::ptr::eq(boot, known_end(IMAGE, 0x29defb1).unwrap()));
        assert!(boot.cause.contains("smaller than expected"));
        assert!(boot.cause.contains("zeros at its expected size"));
        assert!(
            boot.what_helps
                .contains("verified original archive for the same build")
        );
        assert!(boot.what_helps.contains("compare size first, then SHA-256"));
    }

    #[test]
    fn each_known_end_has_a_unique_address_and_action() {
        let mut seen = Vec::new();
        for end in KNOWN_ENDS {
            assert!(!end.rvas.is_empty());
            assert!(!end.cause.is_empty() && !end.what_helps.is_empty());
            for rva in end.rvas {
                assert!(!seen.contains(rva), "{rva:#x} is listed twice");
                seen.push(*rva);
            }
        }
    }

    fn documented() -> Vec<usize> {
        let page = include_str!("../../../docs/troubleshooting-and-crashes.md");
        let mut rvas = Vec::new();
        for heading in page.lines().filter(|line| line.starts_with("### `+0x")) {
            let title = heading.split('\u{2014}').next().unwrap();
            for part in title.split('`').filter_map(|part| part.strip_prefix("+0x")) {
                rvas.push(usize::from_str_radix(part, 16).expect(heading));
            }
        }
        rvas
    }

    #[test]
    fn documented_addresses_and_known_end_addresses_match() {
        let mut documented = documented();
        let mut known: Vec<usize> = KNOWN_ENDS
            .iter()
            .flat_map(|end| end.rvas.iter().copied())
            .collect();
        documented.sort_unstable();
        known.sort_unstable();
        assert_eq!(known, documented);
    }
}
