//! The new look's rows for what the layer reads at its start from
//! elsewhere than the settings file: the start options kept in the menu's
//! own file (read by `larp run` before the title starts, the environment
//! and the command line going first), the mouse and camera lines of
//! `controls.ini` (read by `crate::modules::gameinput`), and NVIDIA's
//! shader heap (read at the start, set by `larp nv-profile` as
//! Administrator).

use std::sync::Mutex;

use crate::modules::gameinput::mouse;

use super::State;
use super::menu;

/// Where a start option is kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Store {
    /// The menu's own file, by its key.
    Menu,
    /// `controls.ini`, by its key.
    Controls,
}

/// A row the layer takes at its next start.
pub(super) struct Start {
    pub(super) key: &'static str,
    pub(super) store: Store,
    /// Its values as kept and the message key of each one's name (or the
    /// name itself when it has no key); the first is the default.
    pub(super) values: &'static [(&'static str, &'static str)],
    /// The variable or option of the command line that goes first.
    pub(super) first: Option<&'static str>,
}

const OFF_ON: &[(&str, &str)] = &[("0", "menu.choice.off"), ("1", "menu.choice.on")];
const ON_OFF: &[(&str, &str)] = &[("1", "menu.choice.on"), ("0", "menu.choice.off")];

/// Every start option, by its key in `LAYOUT` (`+key`).
pub(super) const STARTS: &[Start] = &[
    Start {
        key: "graphics_preset",
        store: Store::Menu,
        values: &[
            ("0", "look.preset.restore"),
            ("1", "look.preset.performance"),
        ],
        first: None,
    },
    Start {
        key: "keyboard_driving",
        store: Store::Controls,
        values: ON_OFF,
        first: Some("LARP_KEYBOARD_DRIVING"),
    },
    Start {
        key: "vehicle_auto_center",
        store: Store::Controls,
        values: &[
            ("1", "menu.choice.on"),
            ("auto", "menu.choice.auto"),
            ("0", "menu.choice.off"),
        ],
        first: Some("LARP_VEHICLE_AUTO_CENTER"),
    },
    Start {
        key: "sensitivity",
        store: Store::Controls,
        values: &[
            ("1", "1"),
            ("0.25", "0.25"),
            ("0.5", "0.5"),
            ("0.75", "0.75"),
            ("1.25", "1.25"),
            ("1.5", "1.5"),
            ("2", "2"),
            ("3", "3"),
        ],
        first: Some("LARP_MOUSE_SENS"),
    },
    Start {
        key: "invert_y",
        store: Store::Controls,
        values: OFF_ON,
        first: Some("LARP_MOUSE_INVERT_Y"),
    },
    Start {
        key: "wheel_invert",
        store: Store::Controls,
        values: OFF_ON,
        first: Some("LARP_WHEEL_SCROLL_INVERT"),
    },
    Start {
        key: "prompts",
        store: Store::Menu,
        values: &[
            ("auto", "menu.choice.auto"),
            ("xbox", "Xbox"),
            ("playstation", "PlayStation"),
            ("keys", "look.prompts.keys"),
        ],
        first: Some("LARP_PROMPTS"),
    },
    Start {
        key: "ds_triggers",
        store: Store::Menu,
        values: &[
            ("auto", "menu.choice.auto"),
            ("1", "menu.choice.on"),
            ("0", "menu.choice.off"),
        ],
        first: Some("LARP_DS_TRIGGERS"),
    },
    Start {
        key: "ds_trigger_strength",
        store: Store::Menu,
        values: &[
            ("strong", "look.intensity.strong"),
            ("medium", "look.intensity.medium"),
            ("weak", "look.intensity.weak"),
            ("off", "menu.choice.off"),
        ],
        first: Some("LARP_DS_TRIGGER_STRENGTH"),
    },
    Start {
        key: "ds_lightbar",
        store: Store::Menu,
        values: &[
            ("dynamic", "look.lightbar.dynamic"),
            ("off", "menu.choice.off"),
            ("blue", "look.lightbar.blue"),
            ("red", "look.lightbar.red"),
            ("amber", "look.lightbar.amber"),
            ("magenta", "look.lightbar.magenta"),
            ("white", "look.lightbar.white"),
        ],
        first: Some("LARP_DS_LIGHTBAR"),
    },
    Start {
        key: "ds_haptics",
        store: Store::Menu,
        values: &[
            ("auto", "menu.choice.auto"),
            ("1", "menu.choice.on"),
            ("0", "menu.choice.off"),
        ],
        first: Some("LARP_DS_HAPTICS"),
    },
    Start {
        key: "haptics_gain",
        store: Store::Menu,
        values: &[
            ("8", "+8 dB"),
            ("0", "0 dB"),
            ("4", "+4 dB"),
            ("6", "+6 dB"),
            ("10", "+10 dB"),
            ("12", "+12 dB"),
            ("14", "+14 dB"),
        ],
        first: Some("LARP_HAPTICS_GAIN_DB"),
    },
    Start {
        key: "mfg_unlocker",
        store: Store::Menu,
        values: OFF_ON,
        first: Some("LARP_MFG_UNLOCKER"),
    },
    Start {
        key: "dlss_preset",
        store: Store::Menu,
        values: &[
            ("auto", "menu.choice.auto"),
            ("J", "J"),
            ("K", "K"),
            ("L", "L"),
            ("M", "M"),
            ("A", "A"),
            ("B", "B"),
            ("C", "C"),
            ("D", "D"),
            ("E", "E"),
            ("F", "F"),
            ("G", "G"),
            ("H", "H"),
            ("I", "I"),
            ("N", "N"),
            ("O", "O"),
        ],
        first: Some("LARP_DLSS_PRESET"),
    },
    Start {
        key: "dlss_rr_preset",
        store: Store::Menu,
        values: &[
            ("default", "menu.choice.auto"),
            ("d", "D"),
            ("e", "E"),
            ("f", "F"),
        ],
        first: Some("LARP_DLSS_RR_PRESET"),
    },
    Start {
        // Official NGX / Streamline DLSS-G expose no model-preset API; keep the
        // row for future unlocker/proxy hooks and honest "not applied" status.
        key: "fg_preset",
        store: Store::Menu,
        values: &[
            ("default", "menu.choice.auto"),
            ("A", "A"),
            ("B", "B"),
            ("C", "C"),
        ],
        first: Some("LARP_FG_PRESET"),
    },
    Start {
        key: "sr_backend",
        store: Store::Menu,
        values: &[
            ("ngx", "look.sr_backend.ngx"),
            ("streamline", "look.sr_backend.streamline"),
        ],
        first: Some("LARP_SR_BACKEND"),
    },
    Start {
        key: "fg_backend",
        store: Store::Menu,
        values: &[
            ("auto", "menu.choice.auto"),
            ("ngx", "look.fg_backend.larp"),
            ("streamline", "look.fg_backend.streamline"),
        ],
        first: Some("LARP_FG_BACKEND"),
    },
    Start {
        key: "perf_overlay",
        store: Store::Menu,
        values: &[
            ("0", "menu.choice.off"),
            ("mini", "look.perf.small"),
            ("1", "look.perf.medium"),
        ],
        first: Some("LARP_PERF_OVERLAY"),
    },
    Start {
        key: "advisor",
        store: Store::Menu,
        values: ON_OFF,
        first: Some("LARP_NO_ADVISOR"),
    },
    Start {
        key: "panel_shown",
        store: Store::Menu,
        values: &[
            ("0", "menu.choice.off"),
            ("mini", "look.perf.small"),
            ("1", "look.perf.medium"),
        ],
        first: None,
    },
    Start {
        key: "panel_scale",
        store: Store::Menu,
        values: &[
            ("50", "50%"),
            ("60", "60%"),
            ("70", "70%"),
            ("80", "80%"),
            ("90", "90%"),
            ("100", "100%"),
            ("110", "110%"),
            ("120", "120%"),
            ("130", "130%"),
            ("140", "140%"),
            ("150", "150%"),
        ],
        first: Some("LARP_PANEL_SCALE"),
    },
    Start {
        key: "panel_corner",
        store: Store::Menu,
        values: &[
            ("top-left", "look.corner.top_left"),
            ("top-right", "look.corner.top_right"),
            ("bottom-left", "look.corner.bottom_left"),
            ("bottom-right", "look.corner.bottom_right"),
        ],
        first: Some("LARP_PANEL_CORNER"),
    },
    Start {
        key: "panel_opacity",
        store: Store::Menu,
        values: &[
            ("50", "50%"),
            ("0", "0%"),
            ("25", "25%"),
            ("75", "75%"),
            ("100", "100%"),
        ],
        first: Some("LARP_PANEL_OPACITY"),
    },
    Start {
        key: "panel_color",
        store: Store::Menu,
        values: &[
            ("black", "look.color.black"),
            ("plum", "look.color.plum"),
            ("graphite", "look.color.graphite"),
            ("navy", "look.color.navy"),
            ("petrol", "look.color.petrol"),
            ("forest", "look.color.forest"),
            ("wine", "look.color.wine"),
            ("violet", "look.color.violet"),
            ("brown", "look.color.brown"),
            ("midnight", "look.color.midnight"),
        ],
        first: Some("LARP_PANEL_COLOR"),
    },
    Start {
        key: "panel_small_detail",
        store: Store::Menu,
        values: ON_OFF,
        first: Some("LARP_PANEL_SMALL_DETAIL"),
    },
    Start {
        key: "display_mode",
        store: Store::Menu,
        values: &[
            ("windowed", "look.display.windowed"),
            ("borderless", "look.display.borderless"),
            ("exclusive", "look.display.exclusive"),
        ],
        first: Some("LARP_DISPLAY_MODE"),
    },
    Start {
        key: "stretch",
        store: Store::Menu,
        values: OFF_ON,
        first: Some("LARP_STRETCH"),
    },
    Start {
        key: "stream_budget",
        store: Store::Menu,
        values: &[
            ("", "menu.value.default"),
            ("2000", "2000 MB"),
            ("3000", "3000 MB"),
            ("4000", "4000 MB"),
            ("5000", "5000 MB"),
            ("6000", "6000 MB"),
        ],
        first: Some("--stream-budget"),
    },
    Start {
        key: "card_budget",
        store: Store::Menu,
        values: &[
            ("", "menu.value.default"),
            ("4096", "4096 MB"),
            ("6144", "6144 MB"),
            ("8192", "8192 MB"),
            ("10240", "10240 MB"),
            ("12288", "12288 MB"),
        ],
        first: Some("--card-budget"),
    },
];

pub(super) fn start(key: &str) -> Option<usize> {
    STARTS.iter().position(|s| s.key == key)
}

/// Whether start option `i` is the MFG Unlocker row (enable needs a confirm).
pub(super) fn is_mfg_unlocker(i: usize) -> bool {
    STARTS.get(i).is_some_and(|o| o.key == "mfg_unlocker")
}

/// Index of the On value for [`OFF_ON`] rows.
pub(super) const ON: usize = 1;

/// A value's name as shown.
pub(super) fn name(text: &'static str) -> &'static str {
    larp_core::i18n::lookup(text).unwrap_or(text)
}

/// Whether changing option `i` takes effect immediately in this run.
pub(super) fn live_now(i: usize) -> bool {
    let o = &STARTS[i];
    match o.key {
        "ds_trigger_strength"
        | "ds_lightbar"
        | "haptics_gain"
        | "graphics_preset"
        | "display_mode"
        | "sensitivity"
        | "invert_y"
        | "wheel_invert" => true,
        key if key.starts_with("panel_") => true,
        "keyboard_driving" => crate::vehicle::keyboard_driving_supported(),
        "vehicle_auto_center" => crate::vehicle::auto_center_hook_active(),
        "ds_haptics" => crate::modules::gameinput::dualsense_haptics_live(),
        _ => false,
    }
}

/// Explain a saved preference that cannot currently affect vehicle input.
pub(super) fn driving_note() -> Option<&'static str> {
    if !crate::vehicle::keyboard_driving_supported() {
        Some(larp_core::i18n::text("controls.driving.unsupported"))
    } else if mouse::keyboard_driving_wanted() && mouse::keyboard_driving_paused() {
        Some(larp_core::i18n::text("controls.driving.paused"))
    } else {
        None
    }
}

fn nearest_f32_choice(values: &[(&str, &str)], cur: f32) -> usize {
    values
        .iter()
        .enumerate()
        .min_by(|(_, (a, _)), (_, (b, _))| {
            let da = a.parse::<f32>().map_or(f32::INFINITY, |v| (v - cur).abs());
            let db = b.parse::<f32>().map_or(f32::INFINITY, |v| (v - cur).abs());
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map_or(0, |(idx, _)| idx)
}

/// The index of a start option's value as kept (0, the default, when not kept).
pub(super) fn current(s: &State, i: usize) -> usize {
    if STARTS[i].key == "graphics_preset" {
        return usize::from(super::preset::active(&s.file));
    }
    let o = &STARTS[i];
    if o.key == "panel_shown" {
        return larp_gpu::overlay::perf::size() as usize;
    }
    if o.key == "display_mode" && fixed(i) {
        return std::env::var("LARP_DISPLAY_MODE")
            .ok()
            .and_then(|v| larp_gpu::DisplayMode::parse(&v))
            .and_then(|mode| o.values.iter().position(|(v, _)| *v == mode.as_str()))
            .unwrap_or(0);
    }
    match o.store {
        Store::Menu => menu::value(s, o.key)
            .and_then(|k| o.values.iter().position(|(v, _)| *v == k))
            .unwrap_or_else(|| default_of(o)),
        Store::Controls => match o.key {
            "keyboard_driving" => usize::from(!mouse::keyboard_driving_wanted()),
            "vehicle_auto_center" => {
                let want = mouse::vehicle_auto_center_mode().ini_value();
                o.values.iter().position(|(v, _)| *v == want).unwrap_or(0)
            }
            "sensitivity" => nearest_f32_choice(o.values, mouse::look_sensitivity()),
            "invert_y" => usize::from(mouse::look_invert_y()),
            "wheel_invert" => usize::from(mouse::wheel_invert()),
            _ => 0,
        },
    }
}

pub(super) fn default(i: usize) -> usize {
    default_of(&STARTS[i])
}

fn default_of(o: &Start) -> usize {
    if o.key == "panel_scale" {
        o.values.iter().position(|(v, _)| *v == "100").unwrap_or(0)
    } else {
        0
    }
}

/// Whether an env value chooses a start option: blank / whitespace and
/// non-text (`to_str` fails) choose nothing, matching `env::var` readers.
pub fn env_chooses(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .is_some_and(|v| !v.trim().is_empty())
}

/// Whether what goes first (the environment, the command line) fixes the option.
pub(super) fn fixed(i: usize) -> bool {
    let o = &STARTS[i];
    if o.store == Store::Controls {
        // `mouse::LiveStore` lets `controls.ini` and live F10 edits override
        // `LARP_MOUSE_*` / `LARP_WHEEL_*` / `LARP_VEHICLE_AUTO_CENTER`.
        return false;
    }
    match o.first {
        Some(first) if first.starts_with("--") => {
            std::env::args().any(|a| a == first || a.starts_with(&format!("{first}=")))
        }
        Some(var) => {
            env_chooses(std::env::var_os(var).as_deref())
                && !SET_BY_MENU
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .contains(&var)
        }
        None => false,
    }
}

/// The variables `larp run` set from the menu's file (not fixed by the user).
static SET_BY_MENU: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Notes that `var` was set from the menu's file at the start.
pub fn set_by_menu(var: &'static str) {
    SET_BY_MENU
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(var);
}

/// A start option set to its value `to` and kept.
pub(super) fn set(s: &mut State, i: usize, to: usize) {
    if STARTS[i].key == "graphics_preset" {
        super::preset::set(s, to == 1);
        return;
    }
    let o = &STARTS[i];
    let value = o.values[to].0;
    if o.key == "panel_shown" {
        // At once and not kept: the panel at the start is `perf_overlay`'s.
        larp_gpu::overlay::perf::set_size(larp_gpu::overlay::perf::Size::of(to as u32));
        println!(
            "settings       menu: panel_shown -> {}",
            name(o.values[to].1)
        );
        return;
    }
    match o.store {
        Store::Menu => menu::set_value(
            s,
            o.key,
            (to != default_of(o) && !value.is_empty()).then_some(value),
        ),
        Store::Controls => {
            // Route through `mouse::LiveStore` so changes take effect live and stay
            // synchronized with classic `F10 -> Controls`, `[`/`]`, and `F8` (Issue #371).
            let res = match o.key {
                "keyboard_driving" => mouse::set_keyboard_driving(value == "1"),
                "vehicle_auto_center" => mouse::set_vehicle_auto_center_mode(
                    mouse::AutoCenterMode::parse(value).unwrap_or_default(),
                ),
                "sensitivity" => mouse::set_sensitivity(value.parse::<f32>().unwrap_or(1.0)),
                "invert_y" => mouse::set_invert_y(value == "1"),
                "wheel_invert" => mouse::set_wheel_invert(value == "1"),
                _ => Ok(mouse::controls_path()),
            };
            if let Err(e) = res {
                println!("settings       menu: controls.ini not written ({e})");
            }
            if o.key == "keyboard_driving" && !crate::vehicle::keyboard_driving_supported() {
                println!(
                    "settings       menu: keyboard_driving -> {} (unsupported title build)",
                    value
                );
                return;
            }
            if live_now(i) {
                println!("settings       menu: {} -> {}", o.key, name(o.values[to].1));
                return;
            }
        }
    }
    if o.key.starts_with("panel_") {
        // At once: the panels read it at their next painting.
        larp_gpu::overlay::panels::set(o.key, value);
        println!("settings       menu: {} -> {}", o.key, name(o.values[to].1));
        return;
    }
    if o.key == "display_mode" {
        // Also at once, as Alt+Enter does.
        let mode = larp_gpu::DisplayMode::parse(value).unwrap_or_default();
        let now = larp_gpu::set_display_mode(mode);
        println!(
            "settings       menu: display_mode -> {}{}",
            name(o.values[to].1),
            if now { "" } else { " at the next start" }
        );
        return;
    }
    if o.key == "ds_trigger_strength" {
        crate::modules::gameinput::set_dualsense_trigger_intensity(value);
        println!(
            "settings       menu: ds_trigger_strength -> {}",
            name(o.values[to].1)
        );
        return;
    }
    if o.key == "ds_lightbar" {
        crate::modules::gameinput::set_dualsense_lightbar((value != "dynamic").then_some(value));
        println!(
            "settings       menu: ds_lightbar -> {}",
            name(o.values[to].1)
        );
        return;
    }
    if o.key == "ds_haptics" {
        let now = crate::modules::gameinput::set_dualsense_haptics(value);
        println!(
            "settings       menu: ds_haptics -> {}{}",
            name(o.values[to].1),
            if now { "" } else { " at the next start" }
        );
        return;
    }
    if o.key == "haptics_gain" {
        if let Ok(db) = value.parse::<f32>() {
            crate::modules::gameinput::set_dualsense_haptics_gain_db(db);
        }
        println!(
            "settings       menu: haptics_gain -> {}",
            name(o.values[to].1)
        );
        return;
    }
    println!(
        "settings       menu: {} at the next start -> {}",
        o.key,
        name(o.values[to].1)
    );
}

// ---------------------------------------------------------------- restart

/// Starts larp again with the same command line and ends this run. The
/// variables `larp run` set from the menu's file are left out, so the new
/// run reads that file again. False if the new run could not be started.
pub(super) fn restart() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(std::env::args_os().skip(1));
    for var in SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        cmd.env_remove(var);
    }
    match cmd.spawn() {
        Ok(_) => {
            println!("settings       menu: restarting");
            crate::modules::gameinput::shutdown();
            std::process::exit(0);
        }
        Err(e) => {
            println!("settings       menu: restart not started ({e})");
            false
        }
    }
}

// ------------------------------------------------------------ shader heap

/// NVIDIA's shader heap for larp.exe as read at the start: none if it
/// could not be read (no NVIDIA driver), else the profile's size in MiB
/// (none: the driver's default, 512).
static HEAP: Mutex<Option<Option<u32>>> = Mutex::new(None);

/// The shader heap as `larp run` read it at the start.
pub fn shader_heap_is(read: Option<Option<u32>>) {
    if let Some(line) = heap_line(read) {
        println!("nvidia         {line}");
    }
    *HEAP.lock().unwrap_or_else(|e| e.into_inner()) = read;
}

fn heap_line(read: Option<Option<u32>>) -> Option<String> {
    Some(match read? {
        None => {
            "shader heap: 512 MiB, driver default (`.\\larp.exe nv-profile` raises it)".to_owned()
        }
        Some(mb) => format!("shader heap: {mb} MiB, from the driver profile"),
    })
}

pub(super) fn heap() -> Option<Option<u32>> {
    *HEAP.lock().unwrap_or_else(|e| e.into_inner())
}

/// The sizes `larp nv-profile` sets.
pub(super) const HEAPS: [u32; 2] = [1024, 2048];

/// The heap's size asked of `larp nv-profile` in this run, if any.
static ASKED: Mutex<Option<u32>> = Mutex::new(None);

pub(super) fn asked() -> Option<u32> {
    *ASKED.lock().unwrap_or_else(|e| e.into_inner())
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        verb: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}

/// Runs `larp nv-profile --mb <mb>` as Administrator (Windows asks first)
/// for larp.exe and the title's executable. True if it was started.
pub(super) fn set_heap(mb: u32) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut params = format!("nv-profile --mb {mb}");
    // `larp run <title exe> ...`: the title's executable by its name.
    if let Some(title) = std::env::args().nth(2).as_deref().and_then(|a| {
        std::path::Path::new(a)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
    }) && title.to_ascii_lowercase().ends_with(".exe")
    {
        params.push_str(&format!(" --exe \"{title}\""));
    }
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(&params));
    // SAFETY: zero-ended strings that live through the call; no window.
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            0,
        )
    };
    let started = r > 32;
    if started {
        *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(mb);
    }
    println!(
        "settings       menu: shader heap {mb} MiB {}",
        if started {
            "asked as Administrator"
        } else {
            "not asked (refused)"
        }
    );
    started
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_heap_log_reports_driver_default_or_profile() {
        assert_eq!(heap_line(None), None);
        assert!(heap_line(Some(None)).unwrap().contains("512 MiB"));
        assert!(
            heap_line(Some(None))
                .unwrap()
                .contains(".\\larp.exe nv-profile")
        );
        assert_eq!(
            heap_line(Some(Some(2048))).unwrap(),
            "shader heap: 2048 MiB, from the driver profile"
        );
    }

    #[test]
    fn every_start_option_has_a_default_first_and_distinct_values() {
        for o in STARTS {
            let mut seen: Vec<&str> = Vec::new();
            for (v, _) in o.values {
                assert!(!seen.contains(v), "{}: {v} twice", o.key);
                seen.push(v);
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_variable_that_is_not_utf16_text_leaves_the_choice_to_the_menu() {
        use std::os::windows::ffi::OsStringExt;
        for wide in [
            &[0x30, 0xD800][..],
            &[0xD800][..],
            &[0x70, 0x61, 0x64, 0xD800][..],
        ] {
            let value = std::ffi::OsString::from_wide(wide);
            assert!(value.to_str().is_none(), "{wide:?} is not text");
            assert!(!env_chooses(Some(&value)), "{wide:?}");
        }
    }

    #[test]
    fn blank_and_whitespace_env_values_choose_nothing() {
        use std::ffi::OsStr;
        assert!(!env_chooses(None));
        assert!(!env_chooses(Some(OsStr::new(""))));
        assert!(!env_chooses(Some(OsStr::new("   "))));
        assert!(env_chooses(Some(OsStr::new("pad"))));
    }

    #[test]
    fn panel_controls_apply_live_and_reset_to_runtime_defaults() {
        for (key, value) in [
            ("panel_shown", "0"),
            ("panel_scale", "100"),
            ("panel_corner", "top-left"),
            ("panel_opacity", "50"),
            ("panel_color", "black"),
            ("panel_small_detail", "1"),
        ] {
            let i = start(key).expect(key);
            assert!(live_now(i), "{key} should apply live");
            assert_eq!(STARTS[i].values[default(i)].0, value, "{key}");
        }
    }

    #[test]
    fn sensitivity_choice_matches_live_float_values() {
        let idx = start("sensitivity").expect("sensitivity option exists");
        let vals = STARTS[idx].values;
        assert_eq!(vals[nearest_f32_choice(vals, 1.00)].0, "1");
        assert_eq!(vals[nearest_f32_choice(vals, 2.00)].0, "2");
        assert_eq!(vals[nearest_f32_choice(vals, 0.50)].0, "0.5");
        assert_eq!(vals[nearest_f32_choice(vals, 1.48)].0, "1.5");
        for key in ["sensitivity", "invert_y", "wheel_invert"] {
            let i = start(key).expect(key);
            assert!(live_now(i), "{key} should apply live");
            assert!(!fixed(i), "{key} should remain editable via LiveStore");
        }
        assert!(!fixed(
            start("vehicle_auto_center").expect("vehicle_auto_center")
        ));
    }
}
