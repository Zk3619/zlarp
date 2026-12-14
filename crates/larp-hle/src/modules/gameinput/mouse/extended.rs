//! Additive PC profiles; native controller layout and routing stay local.
use super::*;
use std::collections::BTreeMap;

pub(super) struct Extra {
    pub walk: Vec<u8>,
    pub left_drag: Vec<u8>,
    pub right_drag: Vec<u8>,
    pub walk_scale: f32,
    pub ads: f32,
    range: f32,
}
fn number(
    e: &HashMap<String, String>,
    key: &str,
    env: &str,
    default: f32,
    min: f32,
    max: f32,
) -> f32 {
    std::env::var(env)
        .ok()
        .or_else(|| e.get(key).cloned())
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| v.is_finite() && (min..=max).contains(v))
        .unwrap_or(default)
}
impl Extra {
    pub fn from_entries(e: &HashMap<String, String>) -> Self {
        let keys = |k| {
            (if k == "walk" {
                std::env::var("LARP_WALK_KEY").ok()
            } else {
                None
            })
            .or_else(|| e.get(k).cloned())
            .map(|s| parse_binding(&s))
            .unwrap_or_default()
        };
        Self {
            walk: keys("walk"),
            left_drag: keys("left_stick_drag"),
            right_drag: keys("right_stick_drag"),
            walk_scale: number(e, "walk_scale", "LARP_WALK_SCALE", 0.4, 0.05, 1.0),
            ads: number(e, "ads_sensitivity", "LARP_ADS_SENS", 1.0, 0.1, 2.0),
            range: number(
                e,
                "stick_drag_range",
                "LARP_STICK_DRAG_RANGE",
                400.0,
                20.0,
                4000.0,
            ),
        }
    }
    pub fn reserved(&self, vk: u8) -> bool {
        self.left_drag.iter().chain(&self.right_drag).any(|&b| {
            b == vk
                || matches!(
                    (b, vk),
                    (0x10, 0xA0..=0xA1) | (0x11, 0xA2..=0xA3) | (0x12, 0xA4..=0xA5)
                )
        })
    }
}
// PC profiles use local semantic actions, independently of native pad layouts.
const CLASSIC: &[(&str, &str)] = &[
    ("walk", "G"),
    ("jump", "Space"),
    ("melee", "Mouse3,B"),
    ("sprint", "Shift"),
    ("crouch", "Ctrl"),
    ("enter_vehicle", "F,E"),
    ("weapon_wheel", "Tab"),
    ("cover", "Q"),
    ("look_behind", "C"),
    ("view", "V,M"),
    ("menu", "Esc,P"),
    ("dpad_up", "Up,T"),
    ("dpad_down", "Down"),
    ("dpad_left", "Left"),
    ("dpad_right", "Right"),
    ("left_stick_drag", "Mouse4"),
    ("right_stick_drag", "Mouse5"),
    ("aircraft_accelerate", "NumAdd"),
    ("aircraft_brake", "NumSubtract"),
    ("aircraft_pitch_forward", "W,Num8"),
    ("aircraft_pitch_back", "S,Num5"),
    ("aircraft_roll_left", "A,Num4"),
    ("aircraft_roll_right", "D,Num6"),
    ("aircraft_yaw_left", "Q,Num7"),
    ("aircraft_yaw_right", "E,Num9"),
    ("aircraft_fire", "Space,Num0"),
];
fn profile_default(profile: &str, m: &ControlMeta) -> String {
    if profile == "classic" {
        if let Some((_, v)) = CLASSIC.iter().find(|(k, _)| *k == m.key) {
            return (*v).into();
        }
    }
    m.default_text.into()
}
pub(super) fn profile_entries(e: &HashMap<String, String>) -> HashMap<String, String> {
    let mut out = e.clone();
    let profile = e.get("profile").map(String::as_str).unwrap_or("local");
    if profile == "classic" {
        for &(key, value) in CLASSIC {
            let m = CONTROLS
                .iter()
                .find(|m| m.key == key)
                .expect("profile action");
            if !std::iter::once(m.key)
                .chain(m.aliases.iter().copied())
                .chain(std::iter::once(physical_key(
                    key,
                    ControllerLayout::from_entries(e),
                )))
                .any(|k| e.contains_key(k))
            {
                out.insert(key.into(), value.into());
            }
        }
    }
    // Preserve existing installs: an unspecified bicycle action starts with its
    // previous vehicle binding. An explicit bicycle value (including `none`)
    // overrides that inheritance and never adds the old key as an alternative.
    let layout = ControllerLayout::from_entries(&out);
    for (bike, vehicle) in [
        ("bike_pedal", "accelerate"),
        ("bike_sprint", "handbrake"),
        ("bike_jump", "vehicle_lights"),
        ("bike_bell", "vehicle_horn"),
    ] {
        if !e.contains_key(bike) {
            let keys = control_keys(&out, vehicle, layout);
            let value = if keys.is_empty() {
                "none".to_owned()
            } else {
                keys.iter()
                    .map(|vk| format!("0x{vk:02X}"))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            out.insert(bike.into(), value);
        }
    }
    out
}
pub(super) fn filtered_keys(cfg: &Bindings, keys: &[KeyState]) -> Vec<KeyState> {
    keys.iter()
        .filter(|k| !cfg.extra.reserved(k.virtual_key as u8))
        .copied()
        .collect()
}
pub(super) fn filtered_buttons(cfg: &Bindings, mut mb: u32) -> u32 {
    for (vk, bit) in [
        (1, MB_LEFT),
        (2, MB_RIGHT),
        (4, MB_MIDDLE),
        (5, MB_X1),
        (6, MB_X2),
    ] {
        if cfg.extra.reserved(vk) {
            mb &= !bit;
        }
    }
    mb
}
pub(super) fn aim_sensitivity(
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> f32 {
    let factor = ads_multiplier(cfg, keys, mb, seat, frontend);
    ADS_FACTOR.store(factor.to_bits(), Ordering::Relaxed);
    look_sensitivity() * factor
}
fn ads_multiplier(
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> f32 {
    let aim = if cfg.layout == ControllerLayout::LeftHanded {
        &cfg.right_trigger_vk
    } else {
        &cfg.left_trigger_vk
    };
    let filtered = filtered_keys(cfg, keys);
    let aimed = !frontend
        && matches!(
            seat,
            crate::vehicle::Seat::None | crate::vehicle::Seat::Passenger
        )
        && pair_held(&filtered, filtered_buttons(cfg, mb), aim);
    if aimed { cfg.extra.ads } else { 1.0 }
}
#[derive(Default)]
struct Drag {
    context: Option<(u64, u8)>,
    sticks: [Option<(f32, f32)>; 2],
    /// With both drags held, the mouse moves only the stick pressed last.
    right_newest: bool,
}
static DRAG: Mutex<Drag> = Mutex::new(Drag {
    context: None,
    sticks: [None, None],
    right_newest: false,
});
static ADS_FACTOR: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(1.0f32.to_bits());
pub(crate) fn effective_sensitivity() -> f32 {
    look_sensitivity() * f32::from_bits(ADS_FACTOR.load(Ordering::Relaxed))
}
pub(super) fn reset_drag() {
    ADS_FACTOR.store(1.0f32.to_bits(), Ordering::Relaxed);
    *DRAG.lock().unwrap_or_else(|e| e.into_inner()) = Drag::default();
}
fn advance(
    state: &mut Option<(f32, f32)>,
    held: bool,
    dx: f32,
    dy: f32,
    range: f32,
    invert: bool,
) -> (f32, f32) {
    if !held {
        *state = None;
        return (0.0, 0.0);
    }
    let (x, y) = state.unwrap_or_default();
    let next = normalize_unit_circle(
        x + dx / range,
        y + if invert { dy / range } else { -dy / range },
    );
    *state = Some(next);
    next
}
pub(super) fn apply_drag(
    pad: &mut PadState,
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    dx: f32,
    dy: f32,
    allowed: bool,
    seat: u8,
) {
    let mut state = DRAG.lock().unwrap_or_else(|e| e.into_inner());
    drag_frame(
        &mut state,
        pad,
        cfg,
        keys,
        mb,
        dx,
        dy,
        allowed,
        (CONFIG_REV.load(Ordering::Acquire), seat),
        INVERT_Y.load(Ordering::Relaxed),
    );
}
fn drag_frame(
    state: &mut Drag,
    pad: &mut PadState,
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    dx: f32,
    dy: f32,
    allowed: bool,
    context: (u64, u8),
    invert: bool,
) {
    if !allowed || state.context != Some(context) {
        *state = Drag::default();
    }
    state.context = if allowed { Some(context) } else { None };
    let left_held = allowed && pair_held(keys, mb, &cfg.extra.left_drag);
    let right_held = allowed && pair_held(keys, mb, &cfg.extra.right_drag);
    if right_held && state.sticks[1].is_none() {
        state.right_newest = true;
    }
    if left_held && state.sticks[0].is_none() {
        state.right_newest = false;
    }
    let both = left_held && right_held;
    let helds = [left_held, right_held];
    let moves = [!both || !state.right_newest, !both || state.right_newest];
    for (i, held) in helds.into_iter().enumerate() {
        let was = state.sticks[i].is_some();
        let (mdx, mdy) = if moves[i] { (dx, dy) } else { (0.0, 0.0) };
        let v = advance(
            &mut state.sticks[i],
            held,
            mdx,
            mdy,
            cfg.extra.range,
            invert,
        );
        if held || was {
            if i == 0 {
                pad.left_x = v.0;
                pad.left_y = v.1;
            } else {
                pad.right_x = v.0;
                pad.right_y = v.1;
            }
        }
    }
}
const PROFILES: &[&str] = &["local", "modern", "classic", "custom"];
const ADS: &[&str] = &["0.25", "0.5", "0.75", "1", "1.25", "1.5", "2"];
const WALK: &[&str] = &["0.2", "0.3", "0.4", "0.5", "0.6", "0.8", "1"];
fn choices(i: usize) -> &'static [&'static str] {
    match i {
        0 => PROFILES,
        1 => ADS,
        _ => WALK,
    }
}
fn key(i: usize) -> &'static str {
    match i {
        0 => "profile",
        1 => "ads_sensitivity",
        _ => "walk_scale",
    }
}
pub(crate) fn extra_label(i: usize) -> &'static str {
    larp_core::i18n::lookup(&format!("controls.extra.{}.label", key(i))).expect("controls label")
}
pub(crate) fn extra_about(i: usize) -> &'static str {
    larp_core::i18n::lookup(&format!("controls.extra.{}.about", key(i)))
        .expect("controls description")
}
pub(crate) fn extra_count(i: usize) -> usize {
    choices(i).len()
}
pub(crate) fn extra_choice(i: usize, j: usize) -> String {
    let value = choices(i)[j];
    if i == 0 {
        larp_core::i18n::text(&format!("controls.profile.{value}")).into()
    } else {
        value.into()
    }
}
pub(crate) fn extra_value(i: usize) -> usize {
    let s = store().lock().unwrap_or_else(|e| e.into_inner());
    let v = match i {
        1 => s.bindings.extra.ads.to_string(),
        2 => s.bindings.extra.walk_scale.to_string(),
        _ => s.entries.get(key(i)).cloned().unwrap_or("local".into()),
    };
    choices(i)
        .iter()
        .position(|x| *x == v)
        .unwrap_or(if i == 1 {
            3
        } else if i == 2 {
            2
        } else {
            0
        })
}
pub(crate) fn set_extra(i: usize, j: usize) -> Result<PathBuf, String> {
    if control_fixed(key(i)) {
        return Err(larp_core::i18n::text("controls.extra.fixed").into());
    }
    let value = choices(i)
        .get(j)
        .ok_or(larp_core::i18n::text("controls.extra.invalid"))?;
    mutate_and_save(|s| {
        if i == 0 {
            let old = profile_entries(&s.entries);
            let previous = s
                .entries
                .get("profile")
                .map(String::as_str)
                .unwrap_or("local")
                .to_owned();
            for m in CONTROLS {
                let current = control_keys(&old, m.key, s.bindings.layout);
                if *value == "custom" || current == parse_binding(&profile_default(&previous, m)) {
                    let v = if *value == "custom" {
                        if current.is_empty() {
                            "none".into()
                        } else {
                            current
                                .iter()
                                .map(|v| format!("0x{v:02X}"))
                                .collect::<Vec<_>>()
                                .join(",")
                        }
                    } else {
                        profile_default(value, m)
                    };
                    s.entries.insert(m.key.into(), v.clone());
                    s.raw_text = upsert_ini_key(&s.raw_text, m.key, m.aliases, &v);
                }
            }
        }
        s.entries.insert(key(i).into(), (*value).into());
        s.raw_text = upsert_ini_key(&s.raw_text, key(i), &[], value);
    })
}
pub(crate) fn share_snapshot() -> BTreeMap<String, String> {
    let s = store().lock().unwrap_or_else(|e| e.into_inner());
    let expanded = profile_entries(&s.entries);
    let mut out = BTreeMap::new();
    for m in CONTROLS {
        let keys = control_keys(&expanded, m.key, s.bindings.layout);
        out.insert(
            m.key.into(),
            if keys.is_empty() {
                "none".into()
            } else {
                keys.iter()
                    .map(|vk| format!("0x{vk:02X}"))
                    .collect::<Vec<_>>()
                    .join(",")
            },
        );
    }
    for k in [
        "profile",
        "controller_layout",
        "enabled",
        "sensitivity",
        "invert_y",
        "wheel_invert",
        "vehicle_auto_center",
        "keyboard_driving",
        "ads_sensitivity",
        "walk_scale",
        "stick_drag_range",
    ] {
        let v = match k {
            "profile" => s.entries.get(k).cloned().unwrap_or("local".into()),
            "controller_layout" => s.entries.get(k).cloned().unwrap_or("default".into()),
            "enabled" => u8::from(s.enabled).to_string(),
            "sensitivity" => s.sens.to_string(),
            "invert_y" => u8::from(s.invert_y).to_string(),
            "wheel_invert" => u8::from(s.wheel_invert).to_string(),
            "vehicle_auto_center" => s.vehicle_auto_center.ini_value().into(),
            "keyboard_driving" => u8::from(s.keyboard_driving).to_string(),
            "ads_sensitivity" => s.bindings.extra.ads.to_string(),
            "walk_scale" => s.bindings.extra.walk_scale.to_string(),
            _ => s.bindings.extra.range.to_string(),
        };
        out.insert(k.into(), v);
    }
    out
}
fn validated(key: &str, value: &str) -> bool {
    if CONTROLS.iter().any(|m| m.key == key) {
        return value.eq_ignore_ascii_case("none") || value.eq_ignore_ascii_case("unbound") || {
            let parts: Vec<_> = value.split(',').collect();
            parts.len() <= 2 && parts.iter().all(|p| parse_vk(p).is_some_and(|v| v != 0))
        };
    }
    match key {
        "profile" => PROFILES.contains(&value),
        "controller_layout" => ["default", "classic", "left_handed"].contains(&value),
        "enabled" | "invert_y" | "wheel_invert" | "keyboard_driving" => ["0", "1"].contains(&value),
        "vehicle_auto_center" => AutoCenterMode::parse(value).is_some(),
        "sensitivity" | "ads_sensitivity" | "walk_scale" | "stick_drag_range" => {
            value.parse::<f32>().is_ok_and(|v| {
                v.is_finite()
                    && match key {
                        "sensitivity" => (MIN_SENS..=MAX_SENS).contains(&v),
                        "ads_sensitivity" => (0.1..=2.0).contains(&v),
                        "walk_scale" => (0.05..=1.0).contains(&v),
                        _ => (20.0..=4000.0).contains(&v),
                    }
            })
        }
        _ => false,
    }
}
// Lock order: settings State -> controls store. Persist all files before publishing.
pub(crate) fn share_import<T>(
    changes: &BTreeMap<String, String>,
    persist: impl FnOnce(&Path, Option<Vec<u8>>, String, usize) -> Result<T, String>,
) -> Result<T, String> {
    let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
    let bytes = match std::fs::read(&s.path) {
        Ok(b) => Some(b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    let (next, skipped) = prepare_import(&s, bytes.as_deref(), changes, control_fixed);
    let result = persist(&next.path, bytes, next.raw_text.clone(), skipped)?;
    *s = next;
    sync_atomics(&s);
    Ok(result)
}
fn prepare_import(
    s: &LiveStore,
    bytes: Option<&[u8]>,
    changes: &BTreeMap<String, String>,
    fixed: impl Fn(&str) -> bool,
) -> (LiveStore, usize) {
    let fresh = bytes.map(decode_controls).unwrap_or_default();
    let current = parse_ini_text(&fresh);
    let mut next = s.clone();
    next.read_error = None;
    next.raw_text = fresh;
    next.entries = current.clone();
    let mut skipped = 0;
    for (key, value) in changes {
        let baseline = CONTROLS
            .iter()
            .find(|m| m.key == key)
            .map(|m| {
                std::iter::once(m.key)
                    .chain(m.aliases.iter().copied())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| {
                if key == "sensitivity" {
                    vec!["sensitivity", "mouse_sensitivity"]
                } else {
                    vec![key.as_str()]
                }
            });
        let action = CONTROLS.iter().any(|m| m.key == key);
        let mapping_changed = action
            && ([
                "profile",
                "controller_layout",
                "a",
                "b",
                "x",
                "y",
                "lb",
                "rb",
                "ls",
                "rs",
                "lt",
                "rt",
            ]
            .iter()
            .any(|k| current.get(*k) != s.entries.get(*k)));
        if fixed(key)
            || !validated(key, value)
            || mapping_changed
            || baseline
                .iter()
                .any(|k| current.get(*k) != s.entries.get(*k))
        {
            skipped += 1;
            continue;
        }
        next.entries.insert(key.clone(), value.clone());
        let aliases = CONTROLS
            .iter()
            .find(|m| m.key == key)
            .map(|m| m.aliases)
            .unwrap_or(if key == "sensitivity" {
                &["mouse_sensitivity"]
            } else {
                &[]
            });
        for alias in aliases {
            next.entries.remove(*alias);
        }
        next.raw_text = upsert_ini_key(&next.raw_text, key, aliases, value);
    }
    next.bindings = Arc::new(build_bindings(&next.entries));
    // Publish the fresh disk baseline as well as accepted imports. Removed keys
    // return to startup defaults instead of keeping stale in-memory settings.
    if !fixed("sensitivity") {
        next.sens = next
            .entries
            .get("sensitivity")
            .or_else(|| next.entries.get("mouse_sensitivity"))
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v >= 0.01)
            .unwrap_or(1.0);
    }
    for (k, target, default) in [
        ("invert_y", &mut next.invert_y, false),
        ("wheel_invert", &mut next.wheel_invert, false),
        ("keyboard_driving", &mut next.keyboard_driving, true),
    ] {
        if !fixed(k) {
            *target = next
                .entries
                .get(k)
                .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "on" | "true"))
                .unwrap_or(default);
            if k == "keyboard_driving" {
                *target = driving_preference(None, next.entries.get(k).map(String::as_str));
            }
        }
    }
    if !fixed("enabled") {
        next.enabled = next
            .entries
            .get("enabled")
            .is_none_or(|v| !matches!(v.to_ascii_lowercase().as_str(), "0" | "off" | "false"));
    }
    if !fixed("vehicle_auto_center") {
        next.vehicle_auto_center = next
            .entries
            .get("vehicle_auto_center")
            .and_then(|v| AutoCenterMode::parse(v))
            .unwrap_or(AutoCenterMode::On);
    }
    (next, skipped)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extended_actions_keep_two_unique_keys_without_swallowing_third_alternatives() {
        let cfg = build_bindings(&parse_ini_text(
            "walk=G,G,H,J\nleft_stick_drag=Mouse4,Mouse4,Mouse5,Mouse3\nright_stick_drag=O,O,P,R\n",
        ));
        let key = |vk| KeyState {
            virtual_key: vk,
            ..Default::default()
        };
        // A discarded drag alternative must remain available to its ordinary
        // gameplay action instead of silently consuming a third input.
        assert_eq!(filtered_buttons(&cfg, MB_X1 | MB_X2 | MB_MIDDLE), MB_MIDDLE);
        let filtered = filtered_keys(&cfg, &[key(b'O'), key(b'P'), key(b'R')]);
        assert_eq!(
            filtered.iter().map(|k| k.virtual_key).collect::<Vec<_>>(),
            vec![b'R']
        );
        for vk in [b'G', b'H', b'J'] {
            let pad = keyboard_pad(
                &cfg,
                &[key(b'W'), key(vk)],
                0,
                crate::vehicle::Seat::None,
                false,
                false,
            );
            let expected = if vk == b'J' { 1.0 } else { 0.4 };
            assert!((pad.left_y.abs() - expected).abs() < 0.0001);
        }
        for (vk, buttons, expected) in [
            (b'R', MB_MIDDLE, (0.0, 0.0)),
            (b'O', MB_X1, (0.5, 0.0)),
            // P already selects the right drag; MB_X2 is also a left-drag
            // alternative in this profile, so omit it to avoid selecting both.
            (b'P', 0, (0.0, 0.5)),
        ] {
            let mut state = Drag::default();
            let mut pad = PadState::default();
            drag_frame(
                &mut state,
                &mut pad,
                &cfg,
                &[key(vk)],
                buttons,
                200.0,
                0.0,
                true,
                (1, 0),
                false,
            );
            assert_eq!((pad.left_x, pad.right_x), expected);
        }
    }
    #[test]
    fn drag_holds_and_releases() {
        let mut s = None;
        assert_eq!(advance(&mut s, true, 200., 0., 400., false), (0.5, 0.));
        assert_eq!(advance(&mut s, true, 0., 0., 400., false), (0.5, 0.));
        assert_eq!(advance(&mut s, false, 100., 100., 400., false), (0., 0.));
        assert_eq!(s, None);
    }

    #[test]
    fn with_both_drags_held_the_mouse_moves_only_the_one_pressed_last() {
        let cfg = build_bindings(&parse_ini_text(
            "left_stick_drag=Mouse4\nright_stick_drag=Mouse5\nstick_drag_range=400\n",
        ));
        let mut state = Drag::default();
        let mut pad = PadState::default();
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1,
            400.0,
            0.0,
            true,
            (1, 0),
            false,
        );
        assert!((pad.left_x - 1.0).abs() < 1e-5 && pad.right_x == 0.0);
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1 | MB_X2,
            -400.0,
            0.0,
            true,
            (1, 0),
            false,
        );
        assert!(
            (pad.left_x - 1.0).abs() < 1e-5,
            "the left stick stays where it was"
        );
        assert!(
            (pad.right_x + 1.0).abs() < 1e-5,
            "the right stick goes left"
        );
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1 | MB_X2,
            0.0,
            -400.0,
            true,
            (1, 0),
            false,
        );
        assert!((pad.left_x - 1.0).abs() < 1e-5);
        assert!(pad.right_y > 0.5, "the newest drag keeps the mouse");
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1,
            0.0,
            400.0,
            true,
            (1, 0),
            false,
        );
        assert_eq!(pad.right_x, 0.0);
        assert!(
            pad.left_y < -0.5,
            "alone again, the left drag takes the mouse back"
        );
    }
    #[test]
    fn profile_preserves_explicit_bindings() {
        let e = profile_entries(&parse_ini_text("profile=classic\naircraft_fire=H\n"));
        assert_eq!(e["aircraft_fire"], "H");
        assert_eq!(e["aircraft_accelerate"], "NumAdd");
    }
    #[test]
    fn import_rejects_unknown_and_nonfinite() {
        for (k, v) in [
            ("walk_scale", "NaN"),
            ("profile", "console"),
            ("jump", "W,bogus"),
            ("performance_backup_x", "1"),
        ] {
            assert!(!validated(k, v));
        }
    }
    #[test]
    fn drag_does_not_leak_buttons() {
        let cfg = build_bindings(&parse_ini_text("profile=classic\n"));
        let pad = keyboard_pad(
            &cfg,
            &[],
            MB_X1 | MB_X2,
            crate::vehicle::Seat::None,
            false,
            false,
        );
        assert_eq!(pad.buttons, 0);
    }
    #[test]
    fn ads_tracks_aim_and_respects_menu_vehicle_and_left_handed_layout() {
        for layout in ["default", "left_handed"] {
            let cfg = build_bindings(&parse_ini_text(&format!(
                "ads_sensitivity=0.5\ncontroller_layout={layout}\n"
            )));
            assert_eq!(
                ads_multiplier(&cfg, &[], MB_RIGHT, crate::vehicle::Seat::None, false),
                0.5
            );
            assert_eq!(
                ads_multiplier(&cfg, &[], 0, crate::vehicle::Seat::None, false),
                1.0
            );
            assert_eq!(
                ads_multiplier(&cfg, &[], MB_RIGHT, crate::vehicle::Seat::Driver, false),
                1.0
            );
            assert_eq!(
                ads_multiplier(&cfg, &[], MB_RIGHT, crate::vehicle::Seat::None, true),
                1.0
            );
        }
    }

    fn fixture(text: &str) -> LiveStore {
        let entries = parse_ini_text(text);
        LiveStore {
            path: PathBuf::from("controls.ini"),
            raw_text: text.into(),
            read_error: None,
            bindings: Arc::new(build_bindings(&entries)),
            entries,
            sens: 1.0,
            invert_y: false,
            wheel_invert: false,
            vehicle_auto_center: AutoCenterMode::Auto,
            keyboard_driving: true,
            enabled: true,
        }
    }
    #[test]
    fn imports_only_nonconflicting_unlocked_keys_and_retains_unknowns() {
        let s = fixture("jump=Space\ncover=Q\nsensitivity=1\n");
        let incoming = BTreeMap::from([
            ("jump".into(), "H".into()),
            ("cover".into(), "E".into()),
            ("sensitivity".into(), "2".into()),
            ("walk_scale".into(), "NaN".into()),
        ]);
        let (next, skipped) = prepare_import(
            &s,
            Some(b"; external comment\njump=G\ncover=Q\nsensitivity=1\nprivate=keep\n"),
            &incoming,
            |k| k == "sensitivity",
        );
        assert_eq!(skipped, 3);
        assert_eq!(next.entries["jump"], "G");
        assert_eq!(next.entries["cover"], "E");
        assert_eq!(next.sens, 1.0);
        assert_eq!(next.entries["private"], "keep");
        assert!(next.raw_text.contains("; external comment"));
        assert_eq!(s.entries["cover"], "Q");
    }
    #[test]
    fn fresh_removals_and_legacy_sensitivity_replace_stale_memory() {
        let mut s = fixture("sensitivity=2\ninvert_y=1\nkeyboard_driving=0\n");
        s.sens = 2.0;
        s.invert_y = true;
        s.keyboard_driving = false;
        let incoming = BTreeMap::from([("sensitivity".into(), "3".into())]);
        let (next, skipped) =
            prepare_import(&s, Some(b"mouse_sensitivity=1.5\n"), &incoming, |_| false);
        assert_eq!(skipped, 1);
        assert_eq!(next.sens, 1.5);
        assert!(!next.invert_y);
        assert!(next.keyboard_driving);
        let (next, _) = prepare_import(&s, None, &BTreeMap::new(), |_| false);
        assert_eq!(next.sens, 1.0);
        assert!(!next.invert_y);
        assert!(next.keyboard_driving);
        let (next, skipped) = prepare_import(
            &fixture("mouse_sensitivity=2\n"),
            Some(b"mouse_sensitivity=2\n"),
            &incoming,
            |_| false,
        );
        assert_eq!(skipped, 0);
        assert_eq!(next.sens, 3.0);
        assert!(!next.raw_text.contains("mouse_sensitivity"));
        assert!(!next.entries.contains_key("mouse_sensitivity"));
        let (again, skipped) =
            prepare_import(&next, Some(next.raw_text.as_bytes()), &incoming, |_| false);
        assert_eq!(skipped, 0);
        assert_eq!(again.sens, 3.0);
    }
    #[test]
    fn external_legacy_mapping_changes_conflict_with_semantic_import() {
        let s = fixture("a=Space\n");
        let changes = BTreeMap::from([("jump".into(), "H".into())]);
        let (next, skipped) = prepare_import(&s, Some(b"a=G\n"), &changes, |_| false);
        assert_eq!(skipped, 1);
        assert_eq!(
            control_keys(&next.entries, "jump", ControllerLayout::Default),
            vec![b'G']
        );
    }
    #[test]
    fn classic_keeps_legacy_physical_binding() {
        let e = profile_entries(&parse_ini_text("profile=classic\na=H\n"));
        assert_eq!(
            control_keys(&e, "jump", ControllerLayout::Default),
            vec![b'H']
        );
    }
    #[test]
    fn drag_resets_on_mode_revision_seat_and_release_without_erasing_real_pad() {
        let cfg = build_bindings(&parse_ini_text(
            "left_stick_drag=Mouse4\nright_stick_drag=Mouse5\nstick_drag_range=400\n",
        ));
        let mut state = Drag::default();
        let mut pad = PadState::default();
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1 | MB_X2,
            200.,
            0.,
            true,
            (1, 0),
            false,
        );
        // With both drag buttons pressed in the same frame, the left stick is
        // the most recently selected one and receives the mouse delta.
        assert_eq!((pad.left_x, pad.right_x), (0.5, 0.0));
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            0,
            0.,
            0.,
            true,
            (1, 0),
            false,
        );
        assert_eq!((pad.left_x, pad.right_x), (0., 0.));
        for context in [(2, 0), (2, 1), (3, 1)] {
            drag_frame(
                &mut state,
                &mut pad,
                &cfg,
                &[],
                MB_X1,
                200.,
                0.,
                true,
                context,
                false,
            );
            assert_eq!(pad.left_x, 0.5);
        }
        pad.left_x = 0.75;
        pad.right_x = -0.25;
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1 | MB_X2,
            999.,
            999.,
            false,
            (3, 1),
            false,
        );
        assert_eq!((pad.left_x, pad.right_x), (0.75, -0.25));
        assert!(state.sticks.iter().all(Option::is_none));
        drag_frame(
            &mut state,
            &mut pad,
            &cfg,
            &[],
            MB_X1,
            0.,
            0.,
            true,
            (3, 1),
            false,
        );
        assert_eq!(pad.left_x, 0.);
    }
    #[test]
    fn walk_is_limited_to_on_foot_and_frontend_is_independent() {
        let cfg = build_bindings(&parse_ini_text("walk=G\nwalk_scale=0.4\nprofile=classic\n"));
        let keys = [
            KeyState {
                virtual_key: b'W',
                ..Default::default()
            },
            KeyState {
                virtual_key: b'G',
                ..Default::default()
            },
        ];
        let foot = keyboard_pad(&cfg, &keys, 0, crate::vehicle::Seat::None, false, false);
        assert!((foot.left_y.abs() - 0.4).abs() < 0.0001);
        let mut menu_keys = keys.to_vec();
        menu_keys.push(KeyState {
            virtual_key: 0x0D,
            ..Default::default()
        });
        let menu = keyboard_pad(
            &cfg,
            &menu_keys,
            MB_X1,
            crate::vehicle::Seat::None,
            true,
            false,
        );
        assert_eq!(menu.left_y.abs(), 1.);
        assert_ne!(menu.buttons, 0);
    }
}

fn control_fixed(key: &str) -> bool {
    let names: &[&str] = match key {
        "enabled" => &["LARP_CONTROLS", "DARNER_CONTROLS"],
        "sensitivity" => &["LARP_MOUSE_SENS", "DARNER_MOUSE_SENS"],
        "invert_y" => &["LARP_MOUSE_INVERT_Y", "DARNER_MOUSE_INVERT_Y"],
        "wheel_invert" => &["LARP_WHEEL_SCROLL_INVERT", "DARNER_WHEEL_SCROLL_INVERT"],
        "vehicle_auto_center" => &["LARP_VEHICLE_AUTO_CENTER", "DARNER_VEHICLE_AUTO_CENTER"],
        "keyboard_driving" => &["LARP_KEYBOARD_DRIVING"],
        "ads_sensitivity" => &["LARP_ADS_SENS"],
        "walk" => &["LARP_WALK_KEY"],
        "walk_scale" => &["LARP_WALK_SCALE"],
        "stick_drag_range" => &["LARP_STICK_DRAG_RANGE"],
        _ => &[],
    };
    names.iter().any(|n| std::env::var_os(n).is_some())
}
