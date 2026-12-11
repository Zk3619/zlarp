//! Bounded history of graphics pipelines actually drawn, not merely created.
//! A disk blob still needs a driver call. Replay this small working set into
//! live PSOs at the menu instead of paying for it on the first draw of a road.

use std::collections::{HashSet, VecDeque};
use std::io;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

const FILE: &str = "used-pipelines.txt";
const LIMIT: usize = 4096;
const TAG: &str = "ZLARP-USED-PSO-1";

#[derive(Default)]
struct History {
    order: VecDeque<String>,
    keys: HashSet<String>,
}

impl History {
    fn note(&mut self, key: &str) {
        if self.keys.contains(key) {
            self.order.retain(|entry| entry != key);
        } else {
            self.keys.insert(key.to_owned());
        }
        self.order.push_back(key.to_owned());
        while self.order.len() > LIMIT {
            if let Some(old) = self.order.pop_front() {
                self.keys.remove(&old);
            }
        }
    }

    fn read(dir: &Path) -> Self {
        // This is a hint, never trusted as a recipe or executable blob.
        // Bound corrupt input too; a bad/missing file means no warm set.
        let Ok(file) = std::fs::File::open(dir.join(FILE)) else {
            return Self::default();
        };
        use std::io::Read;
        let mut text = String::new();
        if file
            .take((LIMIT * 33 + TAG.len() + 2) as u64)
            .read_to_string(&mut text)
            .is_err()
        {
            return Self::default();
        }
        // Keep complete records only, while accepting legacy CRLF files.
        let complete = text.rfind('\n').map_or(0, |i| i + 1);
        let mut lines = text[..complete].lines();
        if lines.next() != Some(TAG) {
            return Self::default();
        }
        let mut history = Self::default();
        for key in lines {
            if key.len() == 32
                && key
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                history.note(key);
            }
        }
        history
    }

    fn text(&self) -> String {
        let mut text = format!("{TAG}\n");
        for key in &self.order {
            text.push_str(key);
            text.push('\n');
        }
        text
    }
}

fn previous() -> &'static History {
    static PREVIOUS: OnceLock<History> = OnceLock::new();
    PREVIOUS.get_or_init(|| {
        let history = super::blobs::dir()
            .map(|dir| History::read(dir))
            .unwrap_or_default();
        tracing::info!(
            pipelines = history.keys.len(),
            limit = LIMIT,
            "pipelines: previous draw working set loaded; residency depends on policy and commit headroom"
        );
        history
    })
}

/// Only the previous run's bounded set is pinned before first use.
pub(super) fn retain(key: &str) -> bool {
    previous().keys.contains(key)
}

/// Entries read at startup, independent of this process's resident PSOs.
pub(super) fn previous_count() -> usize {
    previous().keys.len()
}

#[derive(Default)]
struct Observed {
    history: History,
    revision: u64,
    saved: u64,
}

static OBSERVED: Mutex<Option<Observed>> = Mutex::new(None);
// One writer, including the normal shutdown save. Never hold OBSERVED over I/O.
static SAVE: Mutex<()> = Mutex::new(());

/// Called once per pipeline's first draw; only queues in memory.
pub(super) fn note(key: &str) {
    if super::blobs::dir().is_none() {
        return;
    }
    let prior = previous();
    let mut observed = OBSERVED.lock().unwrap_or_else(|e| e.into_inner());
    let observed = observed.get_or_insert_with(|| {
        let mut history = History::default();
        for key in &prior.order {
            history.note(key);
        }
        Observed {
            history,
            ..Default::default()
        }
    });
    observed.history.note(key);
    observed.revision += 1;
}

pub(super) fn waiting() -> bool {
    OBSERVED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|o| o.revision != o.saved)
}

fn save_to(dir: &Path, observed: &Mutex<Option<Observed>>) -> io::Result<()> {
    let Some((text, revision)) = observed
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|o| o.revision != o.saved)
        .map(|o| (o.history.text(), o.revision))
    else {
        return Ok(());
    };
    std::fs::create_dir_all(dir)?;
    let path = dir.join(FILE);
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    // Publish a complete bounded file. An interrupted write keeps the old one.
    let result = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result?;
    if let Some(o) = observed.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        o.saved = revision;
    }
    Ok(())
}

pub(super) fn save() {
    let Some(dir) = super::blobs::dir() else {
        return;
    };
    let _save = SAVE.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(error) = save_to(dir, &OBSERVED) {
        tracing::warn!(%error, "pipelines: draw working set was not saved; will retry");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn working_set_is_bounded_and_recent_use_survives() {
        let mut h = History::default();
        for i in 0..LIMIT {
            h.note(&format!("{i:032x}"));
        }
        h.note(&format!("{:032x}", 0));
        h.note(&format!("{LIMIT:032x}"));
        assert_eq!(h.keys.len(), LIMIT);
        assert!(h.keys.contains(&format!("{:032x}", 0)));
        assert!(!h.keys.contains(&format!("{:032x}", 1)));
        assert_eq!(h.order.len(), LIMIT);
    }

    #[test]
    fn truncated_journal_suffix_is_not_a_warm_hint() {
        let dir = std::env::temp_dir().join(format!("zlarp-pso-torn-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let complete = "123456789abcdef0123456789abcdef0";
        let suffix = "ffffffffffffffffffffffffffffffff";
        for (newline, tail) in [("\n", suffix), ("\n", &suffix[..16]), ("\r\n", suffix)] {
            std::fs::write(
                dir.join(FILE),
                format!("{TAG}{newline}{complete}{newline}{tail}"),
            )
            .unwrap();
            let h = History::read(&dir);
            assert!(h.keys.contains(complete));
            assert_eq!(h.keys.len(), 1);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn used_draws_round_trip_and_failed_save_stays_pending() {
        let dir = std::env::temp_dir().join(format!("zlarp-pso-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let key = "123456789abcdef0123456789abcdef0";
        let mut o = Observed::default();
        o.history.note(key);
        o.revision = 1;
        let observed = Mutex::new(Some(o));
        // A directory where the destination file belongs forces publication to fail.
        std::fs::create_dir(dir.join(FILE)).unwrap();
        assert!(save_to(&dir, &observed).is_err());
        assert_eq!(observed.lock().unwrap().as_ref().unwrap().saved, 0);
        std::fs::remove_dir(dir.join(FILE)).unwrap();
        save_to(&dir, &observed).unwrap();
        assert_eq!(observed.lock().unwrap().as_ref().unwrap().saved, 1);
        assert!(History::read(&dir).keys.contains(key));
        // Also replace an existing file (Windows).
        observed.lock().unwrap().as_mut().unwrap().revision += 1;
        save_to(&dir, &observed).unwrap();
        std::fs::write(
            dir.join(FILE),
            format!("{TAG}\n../not-a-key\n{key}\n{key}\n"),
        )
        .unwrap();
        assert_eq!(History::read(&dir).keys.len(), 1);
        std::fs::write(dir.join(FILE), format!("bad-version\n{key}\n")).unwrap();
        assert!(History::read(&dir).keys.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
