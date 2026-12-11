//! Per-key preset transactions. Backups and values share one atomic file replacement.
use super::{State, file::File, menu, parse, save_checked};
use larp_game::settings::{Page, SETTINGS};

const KEYS: &[(&str, &str, &str)] = &[
    (
        "upscaler_mode",
        "ultra performance",
        "performance_backup_upscaler_mode",
    ),
    (
        "texture_detail",
        "2 levels down",
        "performance_backup_texture_detail",
    ),
];
const ABSENT: &str = "<absent>";

pub(super) fn metadata(key: &str) -> bool {
    KEYS.iter().any(|&(_, _, backup)| backup == key)
}
pub(super) fn active(file: &File) -> bool {
    KEYS.iter().any(|&(_, _, b)| file.get(b).is_some())
}

fn plan(
    baseline: &File,
    fresh: &File,
    enable: bool,
    fixed: impl Fn(&str) -> bool,
) -> (File, Vec<&'static str>, Vec<&'static str>) {
    let mut next = fresh.clone();
    let mut changed = Vec::new();
    let mut skipped = Vec::new();
    for &(key, target, backup) in KEYS {
        let current = fresh.get(key);
        let old = fresh.get(backup);
        // Preserve an external editor's touched values and backup metadata.
        if fixed(key) || current != baseline.get(key) || old != baseline.get(backup) {
            skipped.push(key);
            continue;
        }
        let def = SETTINGS
            .iter()
            .find(|d| d.key == key)
            .expect("preset setting");
        if enable {
            // An existing transaction owns its backup, including after a manual edit.
            if old.is_some() {
                skipped.push(key);
                continue;
            }
            if parse(def, current.unwrap_or("default")).is_none() {
                skipped.push(key);
                continue;
            }
            next.set(backup, current.unwrap_or(ABSENT), Page::Picture);
            next.set(key, target, def.page);
        } else {
            let Some(old) = old else { continue };
            if current != Some(target) || (old != ABSENT && parse(def, old).is_none()) {
                skipped.push(key);
                continue;
            }
            if old == ABSENT {
                next.remove(key);
            } else {
                next.set(key, old, def.page);
            }
            next.remove(backup);
        }
        changed.push(key);
    }
    (next, changed, skipped)
}

pub(super) fn set(s: &mut State, enable: bool) {
    let fresh_text = match super::read_text_strict(&s.path) {
        Ok(text) => text,
        Err(e) => {
            s.menu.note = Some(larp_core::i18n::format(
                "settings.preset.save_failed",
                &[&e.to_string()],
            ));
            return;
        }
    };
    let fresh = File::parse(&fresh_text);
    let (next, changed, skipped) = plan(&s.file, &fresh, enable, |key| {
        s.opts.iter().any(|o| o.def.key == key && o.env.is_some())
    });
    if !changed.is_empty() {
        if let Err(e) = save_checked(&s.path, &next.text(), Some(&fresh_text)) {
            s.menu.note = Some(larp_core::i18n::format(
                "settings.preset.save_failed",
                &[&e.to_string()],
            ));
            return;
        }
        s.file = next;
        for key in &changed {
            if let Some(i) = s.opts.iter().position(|o| o.def.key == *key) {
                let pick = parse(s.opts[i].def, s.file.get(key).unwrap_or("default"))
                    .expect("validated preset");
                menu::apply_change(s, i, pick);
            }
        }
    }
    let retained = if skipped.is_empty() {
        String::new()
    } else {
        larp_core::i18n::format("settings.preset.retained", &[&skipped.join(", ")])
    };
    s.menu.note = Some(larp_core::i18n::format(
        "settings.preset.result",
        &[
            &changed.len().to_string(),
            &skipped.len().to_string(),
            &retained,
        ],
    ));
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::settings) fn state_for(path: std::path::PathBuf, text: &str) -> State {
        let file = File::parse(text);
        let opts = SETTINGS
            .iter()
            .filter(|d| KEYS.iter().any(|&(k, _, _)| k == d.key))
            .map(|def| {
                let wanted = parse(def, file.get(def.key).unwrap_or("default")).unwrap();
                super::super::Opt {
                    def,
                    wanted,
                    running: wanted,
                    queued: None,
                    title: None,
                    env: None,
                }
            })
            .collect();
        State {
            path,
            file,
            opts,
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        }
    }
    #[test]
    fn failed_save_keeps_runtime_and_transaction_unchanged() {
        let root = std::env::temp_dir().join(format!("larp-preset-failure-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        let text = "upscaler_mode = quality\ntexture_detail = default\n";
        std::fs::write(&path, text).unwrap();
        // A directory where the replacement file belongs forces a save failure.
        let blocked = path.with_extension("ini.new");
        std::fs::create_dir_all(&blocked).unwrap();
        let mut state = state_for(path.clone(), text);
        let wanted: Vec<_> = state.opts.iter().map(|o| o.wanted).collect();
        set(&mut state, true);
        assert!(!active(&state.file));
        assert_eq!(
            state.opts.iter().map(|o| o.wanted).collect::<Vec<_>>(),
            wanted
        );
        assert!(
            state
                .opts
                .iter()
                .all(|o| o.queued.is_none() && o.running == o.wanted)
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(
            state
                .menu
                .note
                .as_deref()
                .is_some_and(|note| !note.is_empty())
        );
        std::fs::remove_dir(&blocked).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&root).unwrap();
    }
    #[test]
    fn partial_environment_override_keeps_independent_backup() {
        let f = File::parse("upscaler_mode = quality\ntexture_detail = default\n");
        let (p, changed, _) = plan(&f, &f, true, |k| k == "upscaler_mode");
        assert_eq!(changed, ["texture_detail"]);
        assert_eq!(p.get(KEYS[0].2), None);
        let (restored, _, _) = plan(&p, &p, false, |_| false);
        assert_eq!(restored.get("texture_detail"), Some("default"));
        assert!(!active(&restored));
    }
    #[test]
    fn restart_repeated_apply_and_manual_edit_preserve_backup() {
        let f = File::parse("upscaler_mode = quality\n");
        let (p, _, _) = plan(&f, &f, true, |_| false);
        let mut p = File::parse(&p.text());
        p.set("upscaler_mode", "balanced", Page::Picture);
        let (again, changed, _) = plan(&p, &p, true, |_| false);
        assert!(changed.is_empty());
        assert_eq!(again.get(KEYS[0].2), Some("quality"));
        let (restored, changed, _) = plan(&again, &again, false, |_| false);
        assert_eq!(changed, ["texture_detail"]);
        assert_eq!(restored.get("texture_detail"), None);
        assert_eq!(restored.get("upscaler_mode"), Some("balanced"));
        assert_eq!(restored.get(KEYS[0].2), Some("quality"));
    }
    #[test]
    fn external_edits_and_invalid_backups_do_not_get_overwritten() {
        let f = File::parse("texture_detail = default\n");
        let mut fresh = f.clone();
        fresh.set("texture_detail", "1 level down", Page::Picture);
        fresh.set("unrelated", "42", Page::Picture);
        let (p, changed, _) = plan(&f, &fresh, true, |_| false);
        assert_eq!(changed, ["upscaler_mode"]);
        assert_eq!(p.get("texture_detail"), Some("1 level down"));
        assert_eq!(p.get("unrelated"), Some("42"));
        let mut p = p;
        p.set(KEYS[0].2, "invalid choice", Page::Picture);
        let (r, changed, _) = plan(&p, &p, false, |_| false);
        assert!(changed.is_empty());
        assert!(active(&r));
    }
    #[test]
    fn absent_and_explicit_defaults_restore_separately() {
        let f = File::parse("upscaler_mode = default\n");
        let (p, _, _) = plan(&f, &f, true, |_| false);
        let (r, changed, _) = plan(&p, &p, false, |_| false);
        assert_eq!(changed.len(), 2);
        assert_eq!(r.get("upscaler_mode"), Some("default"));
        assert_eq!(r.get("texture_detail"), None);
        assert!(!active(&r));
    }
    #[test]
    fn restoring_duplicate_metadata_removes_every_backup_line() {
        let f = File::parse(
            "upscaler_mode = balanced\nupscaler_mode = ultra performance\nperformance_backup_upscaler_mode = balanced\nperformance_backup_upscaler_mode = quality\n",
        );
        let (r, changed, _) = plan(&f, &f, false, |_| false);
        assert_eq!(changed, ["upscaler_mode"]);
        assert_eq!(r.get("upscaler_mode"), Some("quality"));
        assert!(!active(&File::parse(&r.text())));
    }
}
