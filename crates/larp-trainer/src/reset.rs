//! Reset Kerosene, ported from Kerosene 0.12.0 `reset.cpp`.
//!
//! Settings back to their defaults and Jason and Lucia back to their first good restore point. Every action asks for
//! a second press within five seconds. The old settings files are moved into a timestamped folder beside the trainer
//! instead of being deleted, and writes to them are dropped while the reset is in progress.
use crate::{lang::{format_text, tr}, menu};
use std::{path::{Path, PathBuf}, sync::{Mutex, OnceLock}, time::Instant};

const CONFIRM: f64 = 5.0;
const FILES: [&str; 3] = ["trainer.ini", "training.ini", "bodyshape.ini"];

#[derive(Default)]
struct State {
    armed: i32,
    armed_at: f64,
    busy: bool,
    last_backup: String,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// The confirmation toast for the first press; the second press within five seconds runs the reset.
fn confirmed(which: i32, what: &'static str) -> bool {
    let (armed, at) = {
        let s = state().lock().unwrap();
        (s.armed, s.armed_at)
    };
    let t = now();
    if armed == which && t - at <= CONFIRM {
        state().lock().unwrap().armed = -1;
        return true;
    }
    let mut s = state().lock().unwrap();
    s.armed = which;
    s.armed_at = t;
    menu::notify(tr(what).into());
    false
}

fn stamp() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
        let mut t = SYSTEMTIME {
            wYear: 0,
            wMonth: 0,
            wDayOfWeek: 0,
            wDay: 0,
            wHour: 0,
            wMinute: 0,
            wSecond: 0,
            wMilliseconds: 0,
        };
        // SAFETY: out parameter is a valid, writable SYSTEMTIME.
        unsafe { GetLocalTime(&mut t) };
        format!(
            "reset-{:04}{:02}{:02}-{:02}{:02}{:02}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
        )
    }
    #[cfg(not(windows))]
    {
        "reset".into()
    }
}

/// Every effect off, the way Turn Everything Off does it, plus what only a reset undoes.
fn effects_off(g: crate::locate::Game) {
    if crate::toggles::is_on(35) {
        crate::director::stop();
    }
    if crate::toggles::is_on(23) {
        crate::toggles::toggle(23);
    }
    if crate::toggles::is_on(29) {
        crate::toggles::toggle(29);
    }
    crate::autodrive::shutdown();
    crate::world_controls::shutdown();
    crate::visuals::reset();
    let _ = crate::settings::reset_all(&g);
}

fn hold(paths: Vec<PathBuf>) {
    crate::remember::hold(paths);
}

/// Settings back to how Kerosene comes, with the old files moved aside. False when a file couldn't be moved.
fn settings_now(g: crate::locate::Game) -> bool {
    let Some(dir) = crate::log::beside("trainer.ini").and_then(|p| p.parent().map(Path::to_path_buf)) else {
        return false;
    };
    let files: Vec<PathBuf> = FILES.iter().map(|f| dir.join(f)).collect();
    // No module may put the old file back while the reset runs (or until the next game start).
    hold(files.clone());
    effects_off(g);
    crate::bodyshape::off();
    crate::training::reset();
    let backup = dir.join("backup").join(stamp());
    let made = std::fs::create_dir_all(&backup).is_ok();
    let mut moved = 0;
    let mut missing = 0;
    let mut failed = 0;
    for (name, from) in FILES.iter().zip(&files) {
        if !from.exists() {
            missing += 1;
            continue;
        }
        let to = backup.join(name);
        if made && std::fs::rename(from, to).is_ok() {
            moved += 1;
        } else {
            failed += 1;
            crate::log!("reset: could not move {} aside", from.display());
        }
    }
    let label = format!("trainer/backup/{}", backup.file_name().unwrap_or_default().to_string_lossy());
    state().lock().unwrap().last_backup = label.clone();
    crate::log!(
        "reset: settings back to defaults: {} file{} moved to {} ({} not there)",
        moved,
        if moved == 1 { "" } else { "s" },
        label,
        missing
    );
    if failed > 0 {
        menu::notify(tr("Reset Kerosene: a settings file couldn't be moved aside (see ViceHook.log)").into());
        return false;
    }
    menu::notify(format_text(
        "Kerosene's settings are back to their defaults (the old ones are in %s). Restart the game to finish: until then nothing is saved",
        &[&label],
    ));
    true
}

fn characters_now(g: crate::locate::Game) -> usize {
    crate::wardrobe::stay_undressed_off("you reset your characters");
    let n = crate::failsafe::restore_both_now(g, true);
    crate::log!("reset: characters back to their first good points: {n}");
    n
}

fn characters(g: crate::locate::Game, then_settings: bool) -> bool {
    {
        let mut s = state().lock().unwrap();
        if s.busy {
            menu::notify(tr("Reset Kerosene is already running").into());
            return false;
        }
        s.busy = true;
    }
    crate::bodyshape::reset_all();
    crate::training::reset();
    // The job runs on a worker thread; the game calls inside are dispatched to the script thread.
    menu::queue_job(Box::new(move || {
        let n = characters_now(g);
        if n > 0 {
            menu::notify(format_text(
                "Reset Kerosene: %s back as they were. Save the game so it sticks",
                &[&tr(if n > 1 { "Jason and Lucia are" } else { "your character is" })],
            ));
        } else if crate::failsafe::have_point(0) || crate::failsafe::have_point(1) {
            menu::notify(tr("Reset Kerosene: the characters couldn't be put back now (see the message before). Try again as Jason or Lucia").into());
        } else {
            menu::notify(tr("Reset Kerosene: no restore point kept yet, so the characters weren't changed. Play Jason and Lucia for a few seconds first").into());
        }
        if then_settings {
            settings_now(g);
        }
        state().lock().unwrap().busy = false;
        String::new()
    }));
    true
}

/// The menu action. `0` everything, `1` settings, `2` characters.
pub fn activate(g: crate::locate::Game, which: u8) -> String {
    let text = match which {
        0 => "Press Reset Everything again within 5 s: every setting back to its default and your characters back as they were",
        1 => "Press Reset Settings to Defaults again within 5 s: your current settings are backed up first",
        _ => "Press Reset Characters to Original again within 5 s: Jason and Lucia go back to their first good look",
    };
    if !confirmed(i32::from(which), text) {
        return String::new();
    }
    match which {
        0 => {
            characters(g, true);
        }
        1 => {
            if state().lock().unwrap().busy {
                menu::notify(tr("Reset Kerosene is already running").into());
            } else {
                settings_now(g);
            }
        }
        _ => {
            characters(g, false);
        }
    }
    String::new()
}

/// The backup folder shown beside "What Stays" on the Reset page.
pub fn last_backup() -> String {
    state().lock().unwrap().last_backup.clone()
}
