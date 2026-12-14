//! Journaled settings transaction (three-file imports and two-file recommendations). Never publish RAM before all replacements succeed.
//! A prepared journal is rolled back on restart; a committed one is only removed.
use std::{
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
};
pub(super) struct Write {
    pub path: PathBuf,
    pub before: Option<Vec<u8>>,
    pub after: Vec<u8>,
}
fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn durable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}
fn manifest<const N: usize>(paths: &[PathBuf; N]) -> Result<Vec<u8>, String> {
    let mut ids = Vec::new();
    for p in paths
        .iter()
        .cloned()
        .chain(paths.iter().map(|p| temporary(p)))
    {
        if let Ok(m) = fs::symlink_metadata(&p) {
            if m.file_type().is_symlink() || !m.is_file() {
                return Err(format!(
                    "Import destination is not a regular file: {}",
                    p.display()
                ));
            }
        }
        let id = if p.exists() {
            fs::canonicalize(&p)
        } else {
            p.parent().map(fs::canonicalize).transpose().map(|v| {
                v.unwrap_or_default()
                    .join(p.file_name().unwrap_or_default())
            })
        }
        .map_err(|e| e.to_string())?;
        let id = format!("{id:?}").to_lowercase();
        if ids.contains(&id) {
            return Err("Import destinations alias the same file".into());
        }
        ids.push(id);
    }
    Ok(format!("{ids:?}").into_bytes())
}
fn temporary(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".zlarp-import-new");
    PathBuf::from(name)
}
fn journal(path: &Path) -> PathBuf {
    path.with_file_name(".zlarp-settings-import")
}
fn replace(path: &Path, bytes: Option<&[u8]>) -> io::Result<()> {
    if let Some(bytes) = bytes {
        let tmp = temporary(path);
        durable(&tmp, bytes)?;
        let result = fs::rename(&tmp, path);
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    } else {
        match fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }
}
fn remove<const N: usize>(j: &Path) -> io::Result<()> {
    // Only our fixed manifest files; never recursively delete a computed path.
    for i in 0..N {
        for suffix in ["before", "after", "absent"] {
            let _ = fs::remove_file(j.join(format!("{i}.{suffix}")));
        }
    }
    for name in ["prepared", "committed", "paths"] {
        let _ = fs::remove_file(j.join(name));
    }
    fs::remove_dir(j)
}
pub(super) fn recover(paths: &[PathBuf; 3]) -> Result<(), String> {
    recover_named(paths, ".zlarp-settings-import")
}
pub(super) fn recover_named<const N: usize>(
    paths: &[PathBuf; N],
    name: &str,
) -> Result<(), String> {
    let j = if name == ".zlarp-settings-import" {
        journal(&paths[0])
    } else {
        paths[0].with_file_name(name)
    };
    if !j.exists() {
        return Ok(());
    }
    if !j.join("prepared").exists() || j.join("committed").exists() {
        return remove::<N>(&j).map_err(|e| e.to_string());
    }
    if fs::read(j.join("paths")).map_err(|e| e.to_string())? != manifest(paths)? {
        return Err("Import journal belongs to different file paths; retained for recovery".into());
    }
    let mut rollback = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        let before = if j.join(format!("{i}.absent")).exists() {
            None
        } else {
            Some(fs::read(j.join(format!("{i}.before"))).map_err(|e| e.to_string())?)
        };
        let after = fs::read(j.join(format!("{i}.after"))).map_err(|e| e.to_string())?;
        let now = read(path).map_err(|e| e.to_string())?;
        if now != before && now.as_deref() != Some(after.as_slice()) {
            return Err(format!(
                "Import recovery conflict in {}; journal retained at {}",
                path.display(),
                j.display()
            ));
        }
        let tmp = temporary(path);
        if let Some(bytes) = read(&tmp).map_err(|e| e.to_string())? {
            // A crash can leave a partially written replacement. Only remove a
            // regular sidecar matching bytes from this prepared journal.
            let m = fs::symlink_metadata(&tmp).map_err(|e| e.to_string())?;
            if !m.is_file()
                || m.file_type().is_symlink()
                || !(after.starts_with(&bytes)
                    || before.as_ref().is_some_and(|b| b.starts_with(&bytes)))
            {
                return Err(format!(
                    "Import temporary-file conflict: {}; journal retained",
                    tmp.display()
                ));
            }
        }
        rollback.push((path, before, now));
    }
    for (path, before, now) in rollback {
        let tmp = temporary(path);
        if tmp.exists() {
            fs::remove_file(&tmp).map_err(|e| e.to_string())?;
        }
        if now != before {
            replace(path, before.as_deref()).map_err(|e| e.to_string())?;
        }
    }
    remove::<N>(&j).map_err(|e| e.to_string())
}
pub(super) fn commit(writes: [Write; 3]) -> Result<(), String> {
    commit_with(writes, |_| Ok(()))
}
fn commit_with(
    writes: [Write; 3],
    before_replace: impl FnMut(usize) -> io::Result<()>,
) -> Result<(), String> {
    commit_named_with(writes, ".zlarp-settings-import", before_replace)
}
pub(super) fn commit_named<const N: usize>(writes: [Write; N], name: &str) -> Result<(), String> {
    commit_named_with(writes, name, |_| Ok(()))
}
fn commit_named_with<const N: usize>(
    writes: [Write; N],
    name: &str,
    mut before_replace: impl FnMut(usize) -> io::Result<()>,
) -> Result<(), String> {
    let paths: [PathBuf; N] = std::array::from_fn(|i| writes[i].path.clone());
    let ids = manifest(&paths)?;
    for p in &paths {
        if temporary(p).exists() {
            return Err(format!(
                "Import temporary file already exists: {}",
                temporary(p).display()
            ));
        }
    }
    let j = paths[0].with_file_name(name);
    fs::create_dir(&j)
        .map_err(|e| format!("Cannot reserve import journal {}: {e}", j.display()))?;
    // Reserve our journal first, then check the other transaction kind. If both
    // start together, at least one sees the other's reservation before any write.
    for other in [".zlarp-settings-import", ".zlarp-settings-recommend"] {
        if other != name && paths[0].with_file_name(other).exists() {
            let _ = remove::<N>(&j);
            return Err("Another settings transaction is active or needs recovery".into());
        }
    }
    let prepare = (|| -> io::Result<()> {
        durable(&j.join("paths"), &ids)?;
        for (i, w) in writes.iter().enumerate() {
            if read(&w.path)? != w.before {
                return Err(io::Error::other(format!(
                    "{} changed during import",
                    w.path.display()
                )));
            }
            if let Some(b) = &w.before {
                durable(&j.join(format!("{i}.before")), b)?;
            } else {
                durable(&j.join(format!("{i}.absent")), b"")?;
            }
            durable(&j.join(format!("{i}.after")), &w.after)?;
        }
        durable(&j.join("prepared"), b"1")
    })();
    if let Err(e) = prepare {
        let _ = remove::<N>(&j);
        return Err(e.to_string());
    }
    let apply = (|| -> io::Result<()> {
        for (i, w) in writes.iter().enumerate() {
            before_replace(i)?;
            if read(&w.path)? != w.before {
                return Err(io::Error::other(format!(
                    "{} changed during import",
                    w.path.display()
                )));
            }
            if w.before.as_deref() != Some(w.after.as_slice()) {
                replace(&w.path, Some(&w.after))?;
            }
        }
        durable(&j.join("committed"), b"1")
    })();
    if let Err(e) = apply {
        return match recover_named(&paths, name) {
            Ok(()) => Err(format!("Import rolled back: {e}")),
            Err(r) => Err(format!("{e}; {r}")),
        };
    }
    // A cleanup failure is not a failed commit; startup retries committed cleanup.
    if let Err(e) = remove::<N>(&j) {
        tracing::warn!("settings import journal cleanup: {e}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn fixture() -> (PathBuf, [Write; 3]) {
        let root = std::env::temp_dir().join(format!(
            "zlarp-import-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let w = std::array::from_fn(|i| {
            let path = root.join(format!("{i}.ini"));
            fs::write(&path, b"old").unwrap();
            Write {
                path,
                before: Some(b"old".to_vec()),
                after: b"new".to_vec(),
            }
        });
        (root, w)
    }
    fn cleanup(root: PathBuf, w: [Write; 3]) {
        for x in w {
            fs::remove_file(x.path).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn three_files_commit() {
        let (root, w) = fixture();
        let paths = std::array::from_fn(|i| w[i].path.clone());
        commit(w).unwrap();
        for p in &paths {
            assert_eq!(fs::read(p).unwrap(), b"new");
        }
        recover(&paths).unwrap();
        for p in paths {
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn failure_at_each_write_rolls_back() {
        for fail in 0..3 {
            let (root, w) = fixture();
            let copies = std::array::from_fn(|i| Write {
                path: w[i].path.clone(),
                before: w[i].before.clone(),
                after: w[i].after.clone(),
            });
            assert!(
                commit_with(w, |i| if i == fail {
                    Err(io::Error::other("injected"))
                } else {
                    Ok(())
                })
                .is_err()
            );
            for x in &copies {
                assert_eq!(fs::read(&x.path).unwrap(), b"old");
            }
            cleanup(root, copies);
        }
    }
    #[test]
    fn rollback_removes_new_files_that_were_originally_absent() {
        let (root, mut w) = fixture();
        let paths: [PathBuf; 3] = std::array::from_fn(|i| w[i].path.clone());
        fs::remove_file(&paths[0]).unwrap();
        w[0].before = None;
        assert!(
            commit_with(w, |i| if i == 1 {
                Err(io::Error::other("injected after new file"))
            } else {
                Ok(())
            })
            .is_err()
        );
        assert!(!paths[0].exists());
        for p in &paths[1..] {
            assert_eq!(fs::read(p).unwrap(), b"old");
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn rejects_stale_snapshot() {
        let (root, w) = fixture();
        fs::write(&w[1].path, b"external").unwrap();
        let copies = std::array::from_fn(|i| Write {
            path: w[i].path.clone(),
            before: w[i].before.clone(),
            after: w[i].after.clone(),
        });
        assert!(commit(w).is_err());
        assert_eq!(fs::read(&copies[1].path).unwrap(), b"external");
        cleanup(root, copies);
    }
    #[test]
    fn interrupted_replacement_recovers_partial_sidecar_and_originals() {
        let (root, w) = fixture();
        let paths = std::array::from_fn(|i| w[i].path.clone());
        let result = std::panic::catch_unwind(|| {
            let _ = commit_with(w, |i| {
                if i == 1 {
                    fs::write(temporary(&paths[1]), b"ne")?;
                    panic!("simulated termination");
                }
                Ok(())
            });
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&paths[0]).unwrap(), b"new");
        recover(&paths).unwrap();
        for p in paths {
            assert_eq!(fs::read(&p).unwrap(), b"old");
            assert!(!temporary(&p).exists());
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn recovery_preserves_external_conflict_until_resolved() {
        let (root, w) = fixture();
        let paths = std::array::from_fn(|i| w[i].path.clone());
        assert!(
            commit_with(w, |i| {
                if i == 1 {
                    fs::write(&paths[1], b"external")?;
                    return Err(io::Error::other("external editor"));
                }
                Ok(())
            })
            .unwrap_err()
            .contains("conflict")
        );
        assert_eq!(fs::read(&paths[0]).unwrap(), b"new");
        assert_eq!(fs::read(&paths[1]).unwrap(), b"external");
        assert!(journal(&paths[0]).exists());
        fs::write(&paths[1], b"old").unwrap();
        recover(&paths).unwrap();
        for p in paths {
            assert_eq!(fs::read(&p).unwrap(), b"old");
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn refuses_aliasing_destinations_before_any_write() {
        let (root, mut w) = fixture();
        let paths: [PathBuf; 3] = std::array::from_fn(|i| w[i].path.clone());
        w[1].path = w[0].path.clone();
        assert!(commit(w).unwrap_err().contains("alias"));
        for p in paths {
            assert_eq!(fs::read(&p).unwrap(), b"old");
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn recommendation_two_file_failure_and_restart_roll_back() {
        for interrupted in [false, true] {
            let (root, w) = fixture();
            let [first, second, third] = w;
            let paths = [first.path.clone(), second.path.clone()];
            let result = std::panic::catch_unwind(|| {
                commit_named_with([first, second], ".zlarp-settings-recommend", |i| {
                    if i == 1 {
                        if interrupted {
                            panic!("simulated termination");
                        }
                        return Err(io::Error::other("second file failed"));
                    }
                    Ok(())
                })
            });
            if interrupted {
                assert!(result.is_err());
            } else {
                assert!(result.unwrap().is_err());
            }
            recover_named(&paths, ".zlarp-settings-recommend").unwrap();
            for p in paths.into_iter().chain([third.path]) {
                assert_eq!(fs::read(&p).unwrap(), b"old");
                fs::remove_file(p).unwrap();
            }
            fs::remove_dir(root).unwrap();
        }
    }
    #[test]
    fn transaction_kinds_refuse_each_others_reservation() {
        for (name, other) in [
            (".zlarp-settings-import", ".zlarp-settings-recommend"),
            (".zlarp-settings-recommend", ".zlarp-settings-import"),
        ] {
            let (root, w) = fixture();
            fs::create_dir(root.join(other)).unwrap();
            assert!(
                commit_named(w, name)
                    .unwrap_err()
                    .contains("Another settings transaction")
            );
            assert!(!root.join(name).exists());
            fs::remove_dir(root.join(other)).unwrap();
            for i in 0..3 {
                let p = root.join(format!("{i}.ini"));
                assert_eq!(fs::read(&p).unwrap(), b"old");
                fs::remove_file(p).unwrap();
            }
            fs::remove_dir(root).unwrap();
        }
    }
}
