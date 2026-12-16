//! Option persistence is independent of saved outfits, vehicles, bindings and runtime recovery.
use crate::lang::tr;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};
const FILES: &[&str] = &[
    "abilities.ini",
    "director.ini",
    "speedometer.ini",
    "visuals.json",
    "vehicle_mods.ini",
    "vehicle_fuel.ini",
    "vehicle_spawn.ini",
    "autodrive.ini",
    "world.ini",
    "inspector.ini",
    "body_control.ini",
    "wear_look.ini",
    "bodyguards.json",
    "training.ini",
    "trainer.ini",
];
struct State {
    enabled: bool,
    current: BTreeMap<PathBuf, Vec<u8>>,
    forgotten: BTreeMap<PathBuf, Vec<u8>>,
    hold: Vec<PathBuf>,
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        let enabled = crate::log::beside("remember.ini")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .is_none_or(|s| !s.lines().any(|l| l.trim() == "remember_options=0"));
        Mutex::new(State {
            enabled,
            current: BTreeMap::new(),
            forgotten: BTreeMap::new(),
            hold: Vec::new(),
        })
    })
}
fn protected(k: &str) -> bool {
    k.starts_with("key_")
        || k.starts_with("pad_")
        || k.starts_with("slot")
        || k.starts_with("person")
        || k.ends_with("_orig")
        || matches!(
            k,
            "temper_orig" | "menu_corner" | "clean_mode" | "vehicle_jump_key" | "vehicle_jump_pad"
        )
}
fn preserved(bytes: &[u8]) -> Vec<u8> {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter(|l| l.split_once('=').is_some_and(|(k, _)| protected(k)))
        .map(|l| format!("{l}\n"))
        .collect::<String>()
        .into_bytes()
}
fn trainer(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n == "trainer.ini")
}
pub fn read(p: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    let p = p.as_ref();
    let s = state().lock().unwrap();
    if !s.enabled {
        if trainer(p) {
            return std::fs::read(p).map(|b| preserved(&b));
        }
        return Err(std::io::ErrorKind::NotFound.into());
    }
    std::fs::read(p)
}
pub fn read_to_string(p: impl AsRef<Path>) -> std::io::Result<String> {
    String::from_utf8(read(p)?).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}
/// Drop writes to these files until the next run: a reset moved them aside, and a module saving on the way out must
/// not put the old settings back (Kerosene `util::holdFiles`).
pub fn hold(paths: Vec<PathBuf>) {
    let mut s = state().lock().unwrap();
    for p in paths {
        if !s.hold.contains(&p) {
            s.hold.push(p);
        }
    }
}

pub fn write(p: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    let p = p.as_ref();
    let bytes = bytes.as_ref();
    let mut s = state().lock().unwrap();
    if s.hold.iter().any(|h| h == p) {
        return Ok(());
    }
    s.current.insert(p.to_owned(), bytes.to_vec());
    if !s.enabled {
        if trainer(p) {
            return std::fs::write(p, preserved(bytes));
        }
        return Ok(());
    }
    if let Some(base) = s.forgotten.get(p) {
        if trainer(p) {
            let base = String::from_utf8_lossy(base);
            let text = String::from_utf8_lossy(bytes);
            let kept = text
                .lines()
                .filter(|l| {
                    let Some((k, v)) = l.split_once('=') else {
                        return false;
                    };
                    protected(k) || !base.lines().any(|b| b.split_once('=') == Some((k, v)))
                })
                .map(|l| format!("{l}\n"))
                .collect::<String>();
            return std::fs::write(p, kept);
        }
        if base == bytes {
            return Ok(());
        }
    }
    std::fs::write(p, bytes)
}
pub fn enabled() -> bool {
    state().lock().unwrap().enabled
}
pub fn rows() -> Vec<(&'static str, String)> {
    vec![
        (
            "Remember Options",
            tr(if enabled() { "On" } else { "Off" }).into(),
        ),
        ("Forget Remembered Options", String::new()),
    ]
}
pub fn action(i: usize) -> String {
    let mut s = state().lock().unwrap();
    if i == 0 {
        s.enabled = !s.enabled;
        if let Some(p) = crate::log::beside("remember.ini") {
            if std::fs::write(p, format!("remember_options={}\n", u8::from(s.enabled))).is_err() {
                return tr("Failed to save settings").into();
            }
        }
        if s.enabled {
            // Match Kerosene's session semantics: turning remembering back on
            // starts a fresh remembered set. Settings already active in this
            // process stay active, but are written only after the user changes
            // them again; stale values from before the opt-out never return.
            s.current.clear();
            s.forgotten.clear();
        }
        return tr("Applied").into();
    }
    s.forgotten = s.current.clone();
    for name in FILES {
        if let Some(p) = crate::log::beside(name) {
            let result = if trainer(&p) {
                std::fs::read(&p).and_then(|b| std::fs::write(&p, preserved(&b)))
            } else {
                std::fs::remove_file(&p)
            };
            if result.is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound) {
                return tr("Failed to save settings").into();
            }
        }
    }
    tr("Remembered options forgotten; current settings remain active").into()
}
