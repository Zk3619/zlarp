//! Portable semantic settings, with conflict checks and recoverable saving.
use super::{State, extra, file, menu, transaction};
use crate::modules::gameinput::mouse;
use larp_game::settings::Page;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
};
pub(super) fn help() -> &'static str {
    larp_core::i18n::text("settings.share.help")
}
pub(super) fn label(importing: bool) -> &'static str {
    larp_core::i18n::text(if importing {
        "settings.share.import"
    } else {
        "settings.share.export"
    })
}
const MAX_BYTES: u64 = 1 << 20;
type Values = BTreeMap<String, String>;
struct Import {
    settings: Values,
    menu: Values,
    controls: Values,
    skipped: usize,
}
fn excluded(k: &str) -> bool {
    super::LAYER_KEYS.contains(&k)
        || k.starts_with("performance_backup_")
        || matches!(
            k,
            "stream_budget" | "card_budget" | "graphics_preset" | "panel_shown"
        )
        || k.ends_with("_dir")
        || k.ends_with("_id")
        || ["path", "folder", "dll", "device", "guid", "serial"]
            .iter()
            .any(|x| k.contains(x))
}
fn menu_valid(k: &str, v: &str) -> bool {
    match k {
        "style" => ["classic", "new"].contains(&v),
        "see" => v.parse::<u8>().is_ok_and(|v| menu::SEES.contains(&v)),
        "text" => ["small", "medium", "large", "xlarge"].contains(&v),
        "console" => ["series-s", "series-x"].contains(&v),
        _ => extra::STARTS.iter().any(|s| {
            s.store == extra::Store::Menu && s.key == k && s.values.iter().any(|(x, _)| *x == v)
        }),
    }
}
fn parse(text: &str) -> Result<Import, String> {
    if text.len() as u64 > MAX_BYTES {
        return Err(larp_core::i18n::text("settings.share.too_large").into());
    }
    let mut section = String::new();
    let mut all = BTreeMap::<(String, String), String>::new();
    for raw in text.trim_start_matches('\u{feff}').lines() {
        let line = raw.split([';', '#']).next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_ascii_lowercase();
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or(larp_core::i18n::text("settings.share.malformed"))?;
        let k = k.trim().to_ascii_lowercase();
        // Resolve aliases before duplicate detection: old and current names
        // address the same option, including in community-format imports.
        let k = if section == "settings" {
            larp_game::settings::renamed_key(&k)
                .unwrap_or(&k)
                .to_owned()
        } else {
            k
        };
        let v = v.trim().to_owned();
        if k.is_empty() || all.insert((section.clone(), k), v).is_some() {
            return Err(larp_core::i18n::text("settings.share.duplicate_key").into());
        }
    }
    let header = |k: &str| {
        all.get(&("larp-settings".into(), k.into()))
            .map(String::as_str)
    };
    if header("format") != Some("larp-settings") || header("version") != Some("1") {
        return Err(larp_core::i18n::text("settings.share.unsupported_format").into());
    }
    let local = match header("layout") {
        Some("zlarp-semantic-v1") => true,
        None => false,
        _ => return Err(larp_core::i18n::text("settings.share.unknown_layout").into()),
    };
    let mut out = Import {
        settings: Values::new(),
        menu: Values::new(),
        controls: Values::new(),
        skipped: 0,
    };
    for ((section, k), v) in all {
        if section == "larp-settings" {
            continue;
        }
        if excluded(&k) || v.contains(['\\', '/', '\n', '\r']) {
            out.skipped += 1;
            continue;
        }
        match section.as_str() {
            "settings" => {
                out.settings.insert(k, v);
            }
            "menu" => {
                out.menu.insert(k, v);
            }
            "controls" => {
                out.controls.insert(k, v);
            }
            _ => out.skipped += 1,
        }
    }
    if !local {
        out.controls = community(out.controls, &mut out.skipped)?;
    }
    Ok(out)
}
// Community v1 keys name native pad buttons. Convert once to local actions.
fn community(mut input: Values, skipped: &mut usize) -> Result<Values, String> {
    if input.is_empty() {
        return Ok(input);
    }
    let profile = input
        .remove("profile")
        .unwrap_or("custom".into())
        .to_ascii_lowercase();
    if !["modern", "default", "classic", "custom"].contains(&profile.as_str()) {
        return Err(larp_core::i18n::text("settings.share.unknown_profile").into());
    }
    let mut source = Values::new();
    if profile != "custom" {
        for &(k, v) in COMMUNITY_DEFAULTS {
            source.insert(k.into(), v.into());
        }
    }
    if profile == "classic" {
        for &(k, v) in COMMUNITY_CLASSIC {
            source.insert(k.into(), v.into());
        }
    }
    // #3864: Classic used W/S as pitch. A file that still has that exact
    // flight block is the previous classic, so import it as W/S throttle.
    upgrade_previous_classic_flight(&mut input);
    source.extend(input);
    let mut out = Values::new();
    for (k, v) in source {
        let mapped = match k.as_str() {
            "sprint" => "jump",
            "jump" => "melee",
            "crouch" => "sprint",
            "reload" => "crouch",
            "horn" => "vehicle_horn",
            "headlights" => "vehicle_lights",
            "flight_throttle_up" => "aircraft_accelerate",
            "flight_throttle_down" => "aircraft_brake",
            "flight_pitch_down" => "aircraft_pitch_forward",
            "flight_pitch_up" => "aircraft_pitch_back",
            "flight_roll_left" => "aircraft_roll_left",
            "flight_roll_right" => "aircraft_roll_right",
            "flight_yaw_left" => "aircraft_yaw_left",
            "flight_yaw_right" => "aircraft_yaw_right",
            "flight_fire" => "aircraft_fire",
            "flight_gear" => "aircraft_gear",
            // Optional community overrides have no exact independent local action.
            "focus" | "radio_wheel" | "pause" | "map" | "interact" => {
                if v != "none" {
                    *skipped += 1;
                }
                continue;
            }
            _ => k.as_str(),
        };
        if out.insert(mapped.to_owned(), v).is_some() {
            return Err(larp_core::i18n::format(
                "settings.share.ambiguous_mapping",
                &[&mapped],
            ));
        }
    }
    // Explicit values have already been expanded; do not run another local preset.
    out.insert("profile".into(), "custom".into());
    Ok(out)
}

/// Classic flight before #3864: W/S were pitch, and throttle was only the numpad.
const PREVIOUS_CLASSIC_FLIGHT: &[(&str, &str)] = &[
    ("flight_throttle_up", "NUMADD"),
    ("flight_throttle_down", "NUMSUBTRACT"),
    ("flight_yaw_left", "Q, NUM7"),
    ("flight_yaw_right", "E, NUM9"),
    ("flight_pitch_down", "W, NUM8"),
    ("flight_pitch_up", "S, NUM5"),
    ("flight_roll_left", "A, NUM4"),
    ("flight_roll_right", "D, NUM6"),
];

fn upgrade_previous_classic_flight(input: &mut Values) {
    let previous = PREVIOUS_CLASSIC_FLIGHT
        .iter()
        .all(|(k, v)| input.get(*k).is_some_and(|got| got.eq_ignore_ascii_case(v)));
    if !previous {
        return;
    }
    for (k, v) in COMMUNITY_CLASSIC
        .iter()
        .copied()
        .filter(|(k, _)| k.starts_with("flight_"))
    {
        input.insert((*k).into(), (*v).into());
    }
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
fn text(bytes: &Option<Vec<u8>>) -> Result<String, String> {
    super::decode_text_strict(bytes.as_deref().unwrap_or_default())
        .map_err(|_| larp_core::i18n::text("settings.share.destination_encoding").into())
}
fn flat(text: &str) -> Values {
    file::File::parse(text)
        .entries()
        .map(|e| (e.key.into(), e.value.into()))
        .collect()
}
pub(super) fn import(s: &mut State, path: &Path) -> Result<String, String> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let incoming = parse(
        &super::decode_text_strict(&bytes)
            .map_err(|_| larp_core::i18n::text("settings.share.import_encoding"))?,
    )?;
    let before = read(&s.path)?;
    let mut next = file::File::parse(&text(&before)?);
    let mp = super::menu_path(&s.path);
    let mb = read(&mp)?;
    let mut mf = file::File::parse(&text(&mb)?);
    let mv = flat(&text(&mb)?);
    let baseline = menu::values(s);
    let mut skipped = incoming.skipped;
    for (k, v) in incoming.settings {
        let Some(i) = s.opts.iter().position(|o| o.def.key == k) else {
            skipped += 1;
            continue;
        };
        let o = &s.opts[i];
        let backup = match k.as_str() {
            "upscaler_mode" => Some("performance_backup_upscaler_mode"),
            "texture_detail" => Some("performance_backup_texture_detail"),
            _ => None,
        };
        if o.env.is_some()
            || next.get(&k) != s.file.get(&k)
            || backup.is_some_and(|b| next.get(b).is_some() || next.get(b) != s.file.get(b))
        {
            skipped += 1;
            continue;
        }
        let Some(pick) = super::parse(o.def, &v) else {
            skipped += 1;
            continue;
        };
        next.set(&k, &v, o.def.page);
        let _ = pick;
    }
    for (k, v) in incoming.menu {
        let fixed = extra::STARTS
            .iter()
            .position(|x| x.key == k)
            .is_some_and(extra::fixed)
            || (k == "console" && menu::console_fixed());
        if !menu_valid(&k, &v) || fixed || mv.get(&k) != baseline.get(&k) {
            skipped += 1;
            continue;
        }
        mf.set(&k, &v, Page::Picture);
    }
    let controls_skipped = mouse::share_import(&incoming.controls, |cp, cb, ct, cs| {
        transaction::commit([
            transaction::Write {
                path: s.path.clone(),
                before,
                after: next.text().into_bytes(),
            },
            transaction::Write {
                path: mp,
                before: mb,
                after: mf.text().into_bytes(),
            },
            transaction::Write {
                path: cp.to_owned(),
                before: cb,
                after: ct.into_bytes(),
            },
        ])?;
        Ok(cs)
    })?;
    // Reload external edits too: the new baseline must describe the values
    // actually published in memory, or the next import could overwrite them.
    let accepted: Vec<_> = s
        .opts
        .iter()
        .enumerate()
        .filter(|(_, o)| o.env.is_none())
        .filter_map(|(i, o)| {
            let v = next
                .get(o.def.key)
                .and_then(|v| super::parse(o.def, v))
                .unwrap_or(None);
            (v != o.wanted).then_some((i, v))
        })
        .collect();
    s.file = next;
    s.menu.values = Some(flat(&mf.text()));
    for (i, pick) in accepted {
        menu::apply_change(s, i, pick);
    }
    Ok(larp_core::i18n::format(
        "settings.share.imported",
        &[&(skipped + controls_skipped)],
    ))
}
pub(super) fn export(s: &State) -> Result<String, String> {
    let mut out = String::from(
        "; zlarp portable settings. Local semantic action keys.\n[larp-settings]\nformat = larp-settings\nversion = 1\nlayout = zlarp-semantic-v1\n\n[settings]\n",
    );
    for o in &s.opts {
        if !excluded(o.def.key) {
            out.push_str(&format!("{} = {}\n", o.def.key, o.text(o.wanted)));
        }
    }
    out.push_str("\n[menu]\n");
    for (k, v) in menu::values(s) {
        if !excluded(&k) && menu_valid(&k, &v) {
            out.push_str(&format!("{k} = {v}\n"));
        }
    }
    out.push_str("\n[controls]\n");
    for (k, v) in mouse::share_snapshot() {
        out.push_str(&format!("{k} = {v}\n"));
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = s.path.with_file_name(format!("zlarp-settings-{stamp}.ini"));
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    file.write_all(out.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    const NOTE_COLUMNS: usize = 74;
    let path = path.to_string_lossy();
    let template = larp_core::i18n::format("settings.share.exported", &[&""]);
    let path_columns = NOTE_COLUMNS.saturating_sub(larp_core::i18n::display_width(&template));
    let path_note = shorten_path_tail(&path, path_columns);
    Ok(larp_core::i18n::format(
        "settings.share.exported",
        &[&path_note],
    ))
}

fn shorten_path_tail(path: &str, columns: usize) -> String {
    use larp_core::i18n::{char_width, display_width};

    if display_width(path) <= columns {
        return path.to_owned();
    }
    let mut used = 0usize;
    let mut start = path.len();
    for (at, character) in path.char_indices().rev() {
        let width = char_width(character);
        if used + width > columns.saturating_sub(3) {
            break;
        }
        used += width;
        start = at;
    }
    format!("...{}", &path[start..])
}
pub(super) fn action(s: &mut State, importing: bool) {
    s.menu.note = Some(if importing {
        // Capture baselines before leaving the game window.
        s.menu.values = Some(menu::values(s));
        let _ = mouse::share_snapshot();
        if start_picker(s.path.parent().map(Path::to_owned)) {
            larp_core::i18n::text("settings.share.choose").into()
        } else {
            larp_core::i18n::text("settings.share.unavailable").into()
        }
    } else {
        export(s).unwrap_or_else(|e| larp_core::i18n::format("settings.share.export_failed", &[&e]))
    });
    mouse::discard_motion();
}
pub(super) fn finish_pick(s: &mut State, result: Result<Option<PathBuf>, String>) -> String {
    match result {
        Ok(Some(path)) => import(s, &path)
            .unwrap_or_else(|e| larp_core::i18n::format("settings.share.import_failed", &[&e])),
        Ok(None) => larp_core::i18n::text("settings.share.cancelled").into(),
        Err(e) => larp_core::i18n::format("settings.share.import_failed", &[&e]),
    }
}
pub(super) fn recover(path: &Path) -> Result<(), String> {
    if !path.with_file_name(".zlarp-settings-import").exists() {
        return Ok(());
    }
    let cp = mouse::controls_path();
    transaction::recover(&[path.to_owned(), super::menu_path(path), cp])?;
    mouse::share_import(&Values::new(), |_, _, _, _| Ok(()))
}
#[cfg(test)]
mod tests {
    use super::*;
    const H: &str = "[larp-settings]\nformat=larp-settings\nversion=1\nlayout=zlarp-semantic-v1\n";
    #[test]
    fn export_path_note_fits_display_columns_with_cjk_paths() {
        let path = "C:\\用户\\游戏\\设置\\zlarp-settings-123.ini";
        let note = shorten_path_tail(path, 34);

        assert!(note.starts_with("..."));
        assert!(note.ends_with("zlarp-settings-123.ini"));
        assert!(larp_core::i18n::display_width(&note) <= 34);
        assert!(larp_core::i18n::display_width(&note) >= 32);
        assert_eq!(shorten_path_tail("short.ini", 34), "short.ini");
    }
    #[test]
    fn reject_duplicate_and_future() {
        assert!(parse(&format!("{H}[controls]\njump=W\njump=Q\n")).is_err());
        assert!(parse(&H.replace("version=1", "version=2")).is_err());
    }
    #[test]
    fn renamed_settings_imports_are_canonical_and_collisions_are_rejected() {
        for &(old, new) in larp_game::settings::RENAMED_KEYS {
            let p = parse(&format!("{H}[settings]\n{old}=default\n")).unwrap();
            assert_eq!(p.settings.get(new).map(String::as_str), Some("default"));
            assert!(!p.settings.contains_key(old));
            for keys in [
                format!("{old}=default\n{new}=default"),
                format!("{new}=default\n{old}=default"),
            ] {
                assert!(parse(&format!("{H}[settings]\n{keys}\n")).is_err());
                assert!(
                    parse(&format!(
                        "[larp-settings]\nformat=larp-settings\nversion=1\n[settings]\n{keys}\n"
                    ))
                    .is_err()
                );
            }
        }
    }
    #[test]
    fn backup_and_paths_are_excluded() {
        let p=parse(&format!("{H}[settings]\nperformance_backup_upscaler_mode=quality\npipeline_cache_dir=C:\\cache\ncard_budget=1024\n")).unwrap();
        assert_eq!(p.skipped, 3);
        assert!(p.settings.is_empty());
    }
    #[test]
    fn community_classic_is_semantic() {
        let p = parse(
            "[larp-settings]\nformat=larp-settings\nversion=1\n[controls]\nprofile=classic\n",
        )
        .unwrap();
        assert_eq!(p.controls["jump"], "SPACE");
        assert_eq!(p.controls["sprint"], "SHIFT");
        assert_eq!(p.controls["aircraft_accelerate"], "W, NUMADD");
        assert_eq!(p.controls["aircraft_pitch_forward"], "NUM8, I");
    }
    #[test]
    fn previous_classic_flight_block_imports_as_ws_throttle() {
        let p = parse(
            "[larp-settings]\nformat=larp-settings\nversion=1\n[controls]\n\
             flight_throttle_up=NUMADD\nflight_throttle_down=NUMSUBTRACT\n\
             flight_yaw_left=Q, NUM7\nflight_yaw_right=E, NUM9\n\
             flight_pitch_down=W, NUM8\nflight_pitch_up=S, NUM5\n\
             flight_roll_left=A, NUM4\nflight_roll_right=D, NUM6\n",
        )
        .unwrap();
        assert_eq!(p.controls["aircraft_accelerate"], "W, NUMADD");
        assert_eq!(p.controls["aircraft_pitch_forward"], "NUM8, I");
        assert_eq!(p.controls["aircraft_yaw_left"], "A, NUM7");
    }
    #[test]
    fn a_customized_old_flight_key_is_kept() {
        let p = parse(
            "[larp-settings]\nformat=larp-settings\nversion=1\n[controls]\n\
             flight_throttle_up=NUMADD\nflight_throttle_down=NUMSUBTRACT\n\
             flight_yaw_left=Q, NUM7\nflight_yaw_right=E, NUM9\n\
             flight_pitch_down=W, NUM8\nflight_pitch_up=S, NUM5\n\
             flight_roll_left=A, NUM4\nflight_roll_right=F, NUM6\n",
        )
        .unwrap();
        assert_eq!(p.controls["aircraft_accelerate"], "NUMADD");
        assert_eq!(p.controls["aircraft_roll_right"], "F, NUM6");
        assert_eq!(p.controls["profile"], "custom");
    }
    #[test]
    fn menu_values_are_whitelisted() {
        assert!(!menu_valid("garbage", "1"));
        assert!(!menu_valid("style", "old"));
        assert!(menu_valid("style", "new"));
    }
}

const COMMUNITY_DEFAULTS: &[(&str, &str)] = &[
    ("move_up", "W"),
    ("move_down", "S"),
    ("move_left", "A"),
    ("move_right", "D"),
    ("sprint", "Shift"),
    ("jump", "Space"),
    ("reload", "R"),
    ("enter_vehicle", "F"),
    ("interact", "E"),
    ("weapon_wheel", "Tab"),
    ("cover", "Q"),
    ("crouch", "Ctrl"),
    ("look_behind", "C"),
    ("focus", "CapsLock"),
    ("menu", "Esc"),
    ("view", "V"),
    ("dpad_up", "Up"),
    ("dpad_down", "Down"),
    ("dpad_left", "Left"),
    ("dpad_right", "Right"),
    ("shoot_key", "X"),
    ("aim_key", "Z"),
    ("handbrake", "Space"),
    ("right_stick_mouse", "Alt"),
    ("walk", "none"),
    ("horn", "none"),
    ("radio_wheel", "none"),
    ("headlights", "none"),
    ("left_stick_drag", "none"),
    ("right_stick_drag", "none"),
    ("flight_throttle_up", "none"),
    ("flight_throttle_down", "none"),
    ("flight_yaw_left", "none"),
    ("flight_yaw_right", "none"),
    ("flight_pitch_down", "none"),
    ("flight_pitch_up", "none"),
    ("flight_roll_left", "none"),
    ("flight_roll_right", "none"),
    ("flight_fire", "none"),
    ("flight_gear", "none"),
];

const COMMUNITY_CLASSIC: &[(&str, &str)] = &[
    ("move_up", "W"),
    ("move_down", "S"),
    ("move_left", "A"),
    ("move_right", "D"),
    ("walk", "G"),
    ("sprint", "SPACE"),
    ("jump", "MOUSE3, B"),
    ("crouch", "SHIFT"),
    ("reload", "CTRL"),
    ("enter_vehicle", "F, E"),
    ("interact", "none"),
    ("weapon_wheel", "TAB"),
    ("cover", "Q"),
    ("look_behind", "C"),
    ("focus", "CAPSLOCK"),
    ("confirm", "ENTER"),
    ("cancel", "BACKSPACE"),
    ("view", "V, M"),
    ("menu", "ESC"),
    ("pause", "P"),
    ("map", "none"),
    ("dpad_up", "UP, T"),
    ("dpad_down", "DOWN"),
    ("dpad_left", "LEFT"),
    ("dpad_right", "RIGHT"),
    ("aim_key", "Z"),
    ("shoot_key", "X"),
    ("handbrake", "SPACE"),
    ("right_stick_mouse", "ALT"),
    ("horn", "G"),
    ("radio_wheel", "Q"),
    ("headlights", "H"),
    ("left_stick_drag", "MOUSE4"),
    ("right_stick_drag", "MOUSE5"),
    ("flight_throttle_up", "W, NUMADD"),
    ("flight_throttle_down", "S, NUMSUBTRACT"),
    ("flight_yaw_left", "A, NUM7"),
    ("flight_yaw_right", "D, NUM9"),
    ("flight_pitch_down", "NUM8, I"),
    ("flight_pitch_up", "NUM5, K"),
    ("flight_roll_left", "NUM4, J"),
    ("flight_roll_right", "NUM6, L"),
    ("flight_fire", "SPACE, NUM0"),
    ("flight_gear", "G"),
];

#[derive(Default)]
enum Dialog {
    #[default]
    Idle,
    Running,
    /// The file chosen, none if cancelled, or why not.
    Done(Result<Option<PathBuf>, String>),
}

static DIALOG: Mutex<Dialog> = Mutex::new(Dialog::Idle);

fn dialog() -> std::sync::MutexGuard<'static, Dialog> {
    DIALOG.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the dialog is open. The menu takes all input meanwhile.
pub(super) fn picking() -> bool {
    matches!(*dialog(), Dialog::Running)
}

/// The dialog's result, once, if it has ended.
pub(super) fn take_picked() -> Option<Result<Option<PathBuf>, String>> {
    let mut state = dialog();
    if matches!(*state, Dialog::Done(_)) {
        match std::mem::take(&mut *state) {
            Dialog::Done(result) => Some(result),
            _ => None,
        }
    } else {
        None
    }
}

/// Opens the dialog (in `start`'s folder) on its own thread. False if a
/// dialog is open already or the thread cannot start.
pub(super) fn start_picker(start: Option<PathBuf>) -> bool {
    {
        let mut state = dialog();
        if !matches!(*state, Dialog::Idle) {
            return false;
        }
        *state = Dialog::Running;
    }
    let owner = game_window();
    let spawned = std::thread::Builder::new()
        .name("larp-import-dialog".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(|| pick_file(owner, start.as_deref()))
                .unwrap_or_else(|_| {
                    Err(larp_core::i18n::text("settings.share.unavailable").to_owned())
                });
            *dialog() = Dialog::Done(result);
        });
    if spawned.is_err() {
        *dialog() = Dialog::Idle;
        return false;
    }
    true
}

/// The window the dialog belongs to: the foreground window if it is ours (the
/// menu was just used in it), else none.
#[cfg(windows)]
fn game_window() -> isize {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    // SAFETY: plain queries; the handle is only passed on.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return 0;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId() {
            hwnd as isize
        } else {
            0
        }
    }
}

#[cfg(not(windows))]
fn game_window() -> isize {
    0
}

/// The native open-file dialog (`IFileOpenDialog`): the `.ini` chosen, none
/// if cancelled.
#[cfg(windows)]
fn pick_file(owner: isize, start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PATHMUSTEXIST, FileOpenDialog,
        IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, PCWSTR, w};

    const ERROR_CANCELLED: u32 = 1223;
    // SAFETY: COM on a thread of its own, initialised and uninitialised here;
    // every interface is released before `CoUninitialize`.
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if init.is_err() {
            return Err(larp_core::i18n::format(
                "settings.share.com_failed",
                &[&format!("{init:?}")],
            ));
        }
        let result = (|| -> windows::core::Result<Option<PathBuf>> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let options = dialog.GetOptions()?;
            dialog.SetOptions(
                options
                    | FOS_FORCEFILESYSTEM
                    | FOS_PATHMUSTEXIST
                    | FOS_FILEMUSTEXIST
                    | FOS_NOCHANGEDIR,
            )?;
            let wide_text = |key: &str| {
                larp_core::i18n::text(key)
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            };
            let title = wide_text("settings.share.dialog_title");
            let filter = wide_text("settings.share.dialog_filter");
            let all_files = wide_text("settings.share.dialog_all");
            dialog.SetTitle(PCWSTR(title.as_ptr()))?;
            let types = [
                COMDLG_FILTERSPEC {
                    pszName: PCWSTR(filter.as_ptr()),
                    pszSpec: w!("*.ini"),
                },
                COMDLG_FILTERSPEC {
                    pszName: PCWSTR(all_files.as_ptr()),
                    pszSpec: w!("*.*"),
                },
            ];
            dialog.SetFileTypes(&types)?;
            if let Some(start) = start {
                let wide: Vec<u16> = start
                    .as_os_str()
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                if let Ok(item) =
                    SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None)
                {
                    let _ = dialog.SetFolder(&item);
                }
            }
            let parent = (owner != 0).then(|| HWND(owner as *mut core::ffi::c_void));
            if let Err(e) = dialog.Show(parent) {
                if e.code() == HRESULT::from_win32(ERROR_CANCELLED) {
                    return Ok(None);
                }
                return Err(e);
            }
            let item = dialog.GetResult()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = PathBuf::from(OsString::from_wide(name.as_wide()));
            CoTaskMemFree(Some(name.0 as *const core::ffi::c_void));
            Ok(Some(path))
        })();
        CoUninitialize();
        result.map_err(|e| e.to_string())
    }
}

#[cfg(not(windows))]
fn pick_file(_owner: isize, _start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    Err(larp_core::i18n::text("settings.share.unavailable").to_owned())
}

#[cfg(test)]
mod encoding_regressions {
    use super::*;
    #[test]
    fn imports_decode_utf16_before_semantic_mapping() {
        let source = "[larp-settings]\nformat=larp-settings\nversion=1\nlayout=zlarp-semantic-v1\n[settings]\ntexture_detail=default\n";
        for little in [false, true] {
            let bytes = super::super::encoding_regressions::utf16(source, little);
            let decoded = text(&Some(bytes)).unwrap();
            let imported = parse(&decoded).unwrap();
            assert_eq!(imported.settings["texture_detail"], "default");
        }
        assert!(text(&Some(vec![0xff, 0xfe, 0])).is_err());
    }
}
