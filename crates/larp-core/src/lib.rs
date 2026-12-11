//! Shared plumbing for every larp crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`pacing`]: the frame rate asked for (`LARP_FRAME_RATE` / F10).
//! * [`runinfo`]: facts about the run that the log's summaries repeat.

pub mod config;
pub mod i18n;
pub mod logging;
pub mod pacing;
pub mod pad;
pub mod policy;
pub mod runinfo;
pub mod switch;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Committed non-16:9 output; readers take one coherent pair across frame resets.
pub struct NativeOutput(std::sync::atomic::AtomicU64);
impl NativeOutput {
    pub fn get(&self) -> Option<(u32, u32)> {
        let pair = self.0.load(std::sync::atomic::Ordering::Acquire);
        (pair != 0).then_some((pair as u32, (pair >> 32) as u32))
    }
    pub fn store(&self, output: (u32, u32)) {
        let pair = if u64::from(output.0) * 9 == u64::from(output.1) * 16 {
            0
        } else {
            u64::from(output.0) | u64::from(output.1) << 32
        };
        self.0.store(pair, std::sync::atomic::Ordering::Release);
    }
}
pub static NATIVE_OUTPUT: NativeOutput = NativeOutput(std::sync::atomic::AtomicU64::new(0));
