use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

static PATH: OnceLock<PathBuf> = OnceLock::new();
static DEV: OnceLock<bool> = OnceLock::new();

const RELEASE_CAP: u64 = 1 << 20;

pub fn dev() -> bool {
    *DEV.get().unwrap_or(&false)
}

pub fn init(dir: PathBuf) {
    let _ = DEV.set(dir.join("trainer.dev").exists());
    let path = dir.join("trainer.log");
    if !dev() && std::fs::metadata(&path).is_ok_and(|m| m.len() > RELEASE_CAP) {
        let _ = std::fs::remove_file(&path);
    }
    let _ = PATH.set(path);
}

fn worth_keeping(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    [
        "error",
        "fail",
        "could not",
        "cannot",
        "refused",
        "panic",
        "timeout",
        "not found",
        "unsupported",
        "unknown build",
        "game build",
        "vehicle spawn",
    ]
    .iter()
    .any(|w| t.contains(w))
}

pub fn beside(name: &str) -> Option<PathBuf> {
    Some(PATH.get()?.with_file_name(name))
}

/// The run's own log, which the host already collects: it captures the process's standard output into
/// `logs/release-*.log` (`play.log`), where the trainer's start-up line sits beside the GPU and settings
/// reports. Trainer lines go there too, under the same `trainer` key, so one file tells the whole run:
/// what was spawned, what a menu action answered, what failed. `writeln!` on a locked stream, with the
/// result dropped, rather than `println!`: these lines are said from hooks the title calls, which must not
/// unwind when the write fails.
fn runtime(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "trainer        {text}");
}

fn room() -> bool {
    PATH.get().is_some_and(|path| {
        dev() || !std::fs::metadata(path).is_ok_and(|m| m.len() > RELEASE_CAP)
    })
}

fn write(text: &str) {
    let Some(path) = PATH.get() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let _ = writeln!(f, "[{secs:.3}] {text}");
    }
}

/// An operation and its result: what the user asked the trainer to do, and what came of it. Kerosene
/// keeps these in `ViceHook.log` (`spawn "Emerus": made at …`, `vshop: …`); here they are kept in a
/// release build too, because they are what a report is read for. Everything reaching either log is
/// also said on the runtime log (see [`runtime`]).
pub fn action(text: &str) {
    // The runtime log is the host's, not ours: a full `trainer.log` stops that file, not the run's record.
    if room() {
        write(text);
    }
    runtime(text);
}

/// A line for whoever is reading the log while working on the trainer: kept only with `trainer.dev` beside the game,
/// so a release log stays short. The Mod Shop's per-slot counts go here (Kerosene's `vshop:` lines).
pub fn detail(text: &str) {
    if dev() {
        line(text);
    }
}

/// A diagnostic line. In a release build only the ones that name a failure are kept, so a long run cannot
/// fill the file with per-frame chatter; [`action`] is the door for the lines that always matter.
pub fn line(text: &str) {
    if !dev() && !worth_keeping(text) {
        return;
    }
    if !room() {
        return;
    }
    write(text);
    runtime(text);
}

#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log::line(&format!($($t)*)) };
}

#[cfg(test)]
mod tests {
    use super::{action, init};

    /// An operation and its answer are kept in a release log: no `trainer.dev` beside the game here, which
    /// is what made the release filter drop every menu line before. A diagnostic line without a failure in
    /// it is still dropped, so the file stays short.
    #[test]
    fn an_action_is_kept_where_a_plain_line_is_not() {
        let dir = std::env::temp_dir().join("larp-trainer-log-test");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join("trainer.log"));
        init(dir.clone());
        action("menu: Spawned Emerus");
        super::line("scriptthread: a line with nothing wrong in it");
        let text = std::fs::read_to_string(dir.join("trainer.log")).unwrap_or_default();
        assert!(text.contains("menu: Spawned Emerus"), "{text}");
        assert!(!text.contains("nothing wrong in it"), "{text}");
    }
}
