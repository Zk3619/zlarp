//! Full Mouse & Keyboard support for `larp` (`LARP_CONTROLS=auto|mnk|pad`).
//!
//! - Raw Input (`WM_INPUT`) mouse look mapped smoothly to the right analog stick
//! - Mouse buttons: LMB = Right Trigger (Shoot/Gas), RMB = Left Trigger (Aim/Brake),
//!   MMB = Right Stick Click, XButton1 = LB, XButton2 = RB
//! - Scroll wheel (`WM_MOUSEWHEEL`) for weapon/radio cycling (`LARP_WHEEL_SENS`, `LARP_WHEEL_SCROLL_INVERT`)
//! - Natural PC GTA keybinds + customizable `controls.ini` beside `larp`
//! - Auto cursor capture on window click (when in `mnk` mode or no controller used),
//!   auto release on focus loss, `F10` menu open, or `Alt+Tab`
//! - In gamepad-only mode, hide the OS cursor only over the client area while
//!   the game window is foreground; keep title-bar and resize cursors visible
//! - While captured, the OS cursor is centre-locked (`ClipCursor` 1×1) so relative
//!   Raw Input look does not stall at the window edges (#1063)
//! - On the world map the mouse is let go and drives the map (`crate::mapmouse`:
//!   click = waypoint, drag = pan, wheel = zoom); it is taken back when the map closes.
//!   With `LARP_MAP_MOUSE=wheel` it stays captured there (no cursor): the wheel
//!   zooms and the buttons press what they press in play

mod extended;
pub(super) mod semantic;
pub(crate) use extended::{
    effective_sensitivity, extra_about, extra_choice, extra_count, extra_label, extra_value,
    set_extra, share_import, share_snapshot,
};

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering,
};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::{
    A, B, DOWN, KeyState, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlsMode {
    Auto,
    Mnk,
    Pad,
}

pub fn controls_mode() -> ControlsMode {
    static MODE: OnceLock<ControlsMode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let v = std::env::var("LARP_CONTROLS")
            .or_else(|_| std::env::var("DARNER_CONTROLS"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        match v.as_str() {
            "mnk" | "kbm" | "kb" | "mouse" | "keyboard" => ControlsMode::Mnk,
            "pad" | "controller" | "gamepad" => ControlsMode::Pad,
            _ => ControlsMode::Auto,
        }
    })
}

pub fn mnk_enabled() -> bool {
    if controls_mode() == ControlsMode::Pad {
        return false;
    }
    if !STORE_INIT.load(Ordering::Acquire) {
        let _ = store();
    }
    MNK_LIVE_ENABLED.load(Ordering::Relaxed)
}

static RAW_DX: AtomicI32 = AtomicI32::new(0);
static RAW_DY: AtomicI32 = AtomicI32::new(0);
static WHEEL_QUEUE: Mutex<WheelQueue> = Mutex::new(WheelQueue::new());
/// The mouse buttons from the window's messages. The bits under
/// [`PRESSED_SHIFT`] are held now; the same bits above it went down since
/// the last poll, so a click whose up arrived before the poll (messages
/// handled in a burst after a hitch) still shows down once (#3364).
static MOUSE_BUTTONS: AtomicU32 = AtomicU32::new(0);
const PRESSED_SHIFT: u32 = 16;
const HELD: u32 = (1 << PRESSED_SHIFT) - 1;
#[cfg(test)]
static MOUSE_TEST_LOCK: Mutex<()> = Mutex::new(());
static CAPTURED: AtomicBool = AtomicBool::new(false);
static INPUT_WINDOW: AtomicUsize = AtomicUsize::new(0);
static CAPTURE_SUSPENDED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
const CAPTURE_TIMER: usize = 0x5A4C_4D43;
// Serialize OS registration with its HWND: a failed retarget must stay retryable.
static RAW_INPUT_HWND: Mutex<usize> = Mutex::new(0);
static STORE_INIT: AtomicBool = AtomicBool::new(false);
static MNK_LIVE_ENABLED: AtomicBool = AtomicBool::new(true);
static REBIND_CAPTURING: AtomicBool = AtomicBool::new(false);
static REBIND_MOUSE_VK: AtomicU8 = AtomicU8::new(0);
static CONFIG_REV: AtomicU64 = AtomicU64::new(0);
static SENS_BITS: AtomicU32 = AtomicU32::new(0);
static INVERT_Y: AtomicBool = AtomicBool::new(false);
static WHEEL_INVERT: AtomicBool = AtomicBool::new(false);
/// Vehicle camera auto-center mode (`vehicle_auto_center` / `LARP_VEHICLE_AUTO_CENTER`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum AutoCenterMode {
    /// Stock title behavior: auto-center vehicle camera normally.
    #[default]
    On = 0,
    /// Hold camera free for 1.5 s after mouse motion, then auto-center smoothly (GTA V PC feel).
    Auto = 1,
    /// Never auto-center vehicle camera while in a vehicle.
    Off = 2,
}

impl AutoCenterMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Auto => "auto",
            Self::Off => "off",
        }
    }

    pub fn ini_value(self) -> &'static str {
        match self {
            Self::On => "1",
            Self::Auto => "auto",
            Self::Off => "0",
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Auto,
            2 => Self::Off,
            _ => Self::On,
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        match v.trim().to_ascii_lowercase().as_str() {
            "auto" | "delay" | "pc" => Some(Self::Auto),
            "0" | "off" | "false" | "no" => Some(Self::Off),
            "1" | "on" | "true" | "yes" => Some(Self::On),
            _ => None,
        }
    }
}

static VEHICLE_AUTO_CENTER_MODE: AtomicU8 = AtomicU8::new(AutoCenterMode::On as u8);
/// `keyboard_driving` / `LARP_KEYBOARD_DRIVING` (on by default on verified builds; `crate::vehicle`).
static KEYBOARD_DRIVING: AtomicBool = AtomicBool::new(false);
/// The capture was let go because the world map opened; taken back when it closes.
static MAP_RELEASED: AtomicBool = AtomicBool::new(false);
// A pending F10 release is not eligible for restoration until the poll thread
// has observed the menu open. Focus loss and explicit capture changes cancel it.
const MENU_CAP_IDLE: u8 = 0;
const MENU_CAP_PENDING: u8 = 1;
const MENU_CAP_OPEN: u8 = 2;
static MENU_CAPTURE: AtomicU8 = AtomicU8::new(MENU_CAP_IDLE);

fn observed_menu_capture(state: u8, captured: bool, menu_open: bool) -> u8 {
    if menu_open && (captured || state == MENU_CAP_PENDING) {
        MENU_CAP_OPEN
    } else {
        state
    }
}

fn restore_menu_capture(
    state: u8,
    menu_open: bool,
    focused: bool,
    suspended: bool,
    on_map: bool,
) -> bool {
    state == MENU_CAP_OPEN && !menu_open && focused && !suspended && !on_map
}
/// True while the player holds `right_stick_mouse` (default Alt) under
/// `LARP_MOUSE_CAMERA=direct` to steer the 360-degree Right Stick with the mouse.
static RIGHT_STICK_MOUSE_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Cached map-open flag updated every 8 ms poll so high-rate `WM_INPUT` packets
/// avoid calling `mapmouse::is_map_active()` during live captured gameplay (with
/// a 50 ms staleness guard for hybrid `HOST_PAD_USED` sessions).
static MAP_OPEN_HINT: AtomicBool = AtomicBool::new(false);
static LAST_MAP_POLL_US: AtomicU64 = AtomicU64::new(0);
const MAP_HINT_MAX_AGE_US: u64 = 50_000;

pub fn right_stick_mouse_active() -> bool {
    RIGHT_STICK_MOUSE_ACTIVE.load(Ordering::Relaxed)
}

const MIN_SENS: f32 = 0.05;
const MAX_SENS: f32 = 10.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ControlMeta {
    pub(crate) key: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) label: &'static str,
    pub(crate) about: &'static str,
    pub(crate) default_text: &'static str,
}

impl ControlMeta {
    pub(crate) fn label(self) -> &'static str {
        larp_core::i18n::lookup(&format!("control.{}.label", self.key)).unwrap_or(self.label)
    }

    pub(crate) fn about(self) -> &'static str {
        larp_core::i18n::lookup(&format!("control.{}.about", self.key)).unwrap_or(self.about)
    }
}

/// Ordered list of controls editable live in `F10 -> Controls`.
pub(crate) const CONTROLS: &[ControlMeta] = &[
    ControlMeta {
        key: "move_up",
        aliases: &["moveup"],
        label: "Move forward",
        about: "Movement stick up.",
        default_text: "W",
    },
    ControlMeta {
        key: "move_down",
        aliases: &["movedown"],
        label: "Move backward",
        about: "Movement stick down.",
        default_text: "S",
    },
    ControlMeta {
        key: "move_left",
        aliases: &["moveleft"],
        label: "Move left",
        about: "Movement stick left.",
        default_text: "A",
    },
    ControlMeta {
        key: "move_right",
        aliases: &["moveright"],
        label: "Move right",
        about: "Movement stick right.",
        default_text: "D",
    },
    ControlMeta {
        key: "sprint",
        aliases: &[],
        label: "Run / Fast swim",
        about: "On-foot run; fast swim in water. Follows the selected native on-foot layout.",
        default_text: "Shift",
    },
    ControlMeta {
        key: "jump",
        aliases: &[],
        label: "Jump / Climb",
        about: "Jump/climb action. Melee block, swimming ascent and parachute deployment have independent bindings.",
        default_text: "Space",
    },
    ControlMeta {
        key: "crouch",
        aliases: &[],
        label: "Rest / Crouch while aiming",
        about: "Native rest button; crouch while aiming. Follows the selected on-foot layout.",
        default_text: "Ctrl",
    },
    ControlMeta {
        key: "enter_vehicle",
        aliases: &[],
        label: "Enter vehicle",
        about: "Enter action. Quick weapon switch and parachute detachment have independent bindings.",
        default_text: "F",
    },
    ControlMeta {
        key: "aim_key",
        aliases: &[],
        label: "Aim / Lock",
        about: "Aim/lock action. Context interaction and left parachute brake have independent bindings.",
        default_text: "Mouse2, Z",
    },
    ControlMeta {
        key: "shoot_key",
        aliases: &[],
        label: "Fire",
        about: "Fire action. Melee grab and right parachute brake have independent bindings.",
        default_text: "Mouse1, X",
    },
    ControlMeta {
        key: "melee",
        aliases: &["reload"],
        label: "Melee / Punch / Kick",
        about: "Native melee button; follows the selected on-foot layout.",
        default_text: "R",
    },
    ControlMeta {
        key: "cover",
        aliases: &[],
        label: "Take cover",
        about: "Cover action. Swimming dive has an independent binding.",
        default_text: "Q, Mouse5",
    },
    ControlMeta {
        key: "weapon_wheel",
        aliases: &[],
        label: "Equipment wheel",
        about: "Equipment wheel action. Holstering has an independent binding.",
        default_text: "Tab, Mouse4",
    },
    ControlMeta {
        key: "look_behind",
        aliases: &[],
        label: "Look behind / Aim zoom / Throw trajectory",
        about: "Native look-behind stick click; zoom/throw trajectory while aiming.",
        default_text: "C, Mouse3",
    },
    ControlMeta {
        key: "melee_block",
        aliases: &[],
        label: "Melee block",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Space",
    },
    ControlMeta {
        key: "melee_grab",
        aliases: &[],
        label: "Melee grab",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Mouse1, X",
    },
    ControlMeta {
        key: "swim_dive",
        aliases: &[],
        label: "Swim dive",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Q, Mouse5",
    },
    ControlMeta {
        key: "swim_surface",
        aliases: &[],
        label: "Swim surface",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Space",
    },
    ControlMeta {
        key: "parachute_deploy",
        aliases: &[],
        label: "Open parachute",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Space",
    },
    ControlMeta {
        key: "parachute_detach",
        aliases: &[],
        label: "Detach parachute",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "F",
    },
    ControlMeta {
        key: "parachute_left",
        aliases: &[],
        label: "Parachute left brake",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Mouse2, Z",
    },
    ControlMeta {
        key: "parachute_right",
        aliases: &[],
        label: "Parachute right brake",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Mouse1, X",
    },
    ControlMeta {
        key: "quick_swap_weapon",
        aliases: &[],
        label: "Quick weapon switch",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "F",
    },
    ControlMeta {
        key: "holster",
        aliases: &[],
        label: "Holster weapon",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Tab, Mouse4",
    },
    ControlMeta {
        key: "context_interact",
        aliases: &[],
        label: "Context interaction",
        about: "Independent native action; inherits the former shared keys until configured.",
        default_text: "Mouse2, Z",
    },
    ControlMeta {
        key: "look_up",
        aliases: &["right_stick_up", "rightstickup"],
        label: "Look up",
        about: "Camera / right stick up while the mouse is idle; mouse movement also controls the camera.",
        default_text: "I",
    },
    ControlMeta {
        key: "look_down",
        aliases: &["right_stick_down", "rightstickdown"],
        label: "Look down",
        about: "Camera / right stick down while the mouse is idle; shared across gameplay contexts.",
        default_text: "K",
    },
    ControlMeta {
        key: "look_left",
        aliases: &["right_stick_left", "rightstickleft"],
        label: "Look left",
        about: "Camera / right stick left while the mouse is idle; shared across gameplay contexts.",
        default_text: "J",
    },
    ControlMeta {
        key: "look_right",
        aliases: &["right_stick_right", "rightstickright"],
        label: "Look right",
        about: "Camera / right stick right while the mouse is idle; shared across gameplay contexts.",
        default_text: "L",
    },
    ControlMeta {
        key: "dpad_up",
        aliases: &["dpadup"],
        label: "Phone / Scope zoom in / Menu up",
        about: "Native D-pad Up; the game supplies the contextual action.",
        default_text: "Up",
    },
    ControlMeta {
        key: "dpad_down",
        aliases: &["dpaddown"],
        label: "Quick navigation / Scope zoom out / Menu down",
        about: "Native D-pad Down; the game supplies the contextual action.",
        default_text: "Down",
    },
    ControlMeta {
        key: "dpad_left",
        aliases: &["dpadleft"],
        label: "Radio / Shoulder switch / Menu left",
        about: "Native D-pad Left; aircraft uses vehicle menu.",
        default_text: "Left, WheelUp",
    },
    ControlMeta {
        key: "dpad_right",
        aliases: &["dpadright", "interact"],
        label: "Buddy menu / Detonate / Menu right",
        about: "Native D-pad Right; detonate while aiming.",
        default_text: "Right, WheelDown",
    },
    ControlMeta {
        key: "view",
        aliases: &["back", "select", "map"],
        label: "Map (View)",
        about: "Native View button opens the map.",
        default_text: "V",
    },
    ControlMeta {
        key: "menu",
        aliases: &["start", "pause"],
        label: "Pause (Menu)",
        about: "Native Menu button pauses the game.",
        default_text: "Esc",
    },
    ControlMeta {
        key: "confirm",
        aliases: &[],
        label: "Menu confirm (A)",
        about: "Frontend only; does not add a second on-foot A binding.",
        default_text: "Enter",
    },
    ControlMeta {
        key: "cancel",
        aliases: &[],
        label: "Menu back (B)",
        about: "Frontend only; does not add a second on-foot B binding.",
        default_text: "Backspace",
    },
    ControlMeta {
        key: "phone_cancel",
        aliases: &[],
        label: "Phone back",
        about: "Independent phone back action; does not press the crouch button.",
        default_text: "Backspace",
    },
    ControlMeta {
        key: "interaction_cancel",
        aliases: &[],
        label: "Interaction menu back",
        about: "Independent back action for world interaction menus.",
        default_text: "Backspace",
    },
    ControlMeta {
        key: "menu_action",
        aliases: &[],
        label: "Menu action",
        about: "Frontend only: native X; behavior is defined by the current menu.",
        default_text: "R",
    },
    ControlMeta {
        key: "menu_alternate",
        aliases: &[],
        label: "Menu alternate action",
        about: "Frontend only: native Y; behavior is defined by the current menu.",
        default_text: "F",
    },
    ControlMeta {
        key: "menu_previous",
        aliases: &[],
        label: "Previous tab",
        about: "Frontend only: native LB; behavior is defined by the current menu.",
        default_text: "Q",
    },
    ControlMeta {
        key: "menu_next",
        aliases: &[],
        label: "Next tab",
        about: "Frontend only: native RB; behavior is defined by the current menu.",
        default_text: "E",
    },
    ControlMeta {
        key: "menu_left_trigger",
        aliases: &[],
        label: "Menu left trigger",
        about: "Frontend only: native LT; behavior is defined by the current menu.",
        default_text: "Mouse2",
    },
    ControlMeta {
        key: "menu_right_trigger",
        aliases: &[],
        label: "Menu right trigger",
        about: "Frontend only: native RT; behavior is defined by the current menu.",
        default_text: "Mouse1",
    },
    ControlMeta {
        key: "menu_left_stick",
        aliases: &[],
        label: "Menu left stick click",
        about: "Frontend only: native LS; behavior is defined by the current menu.",
        default_text: "Shift",
    },
    ControlMeta {
        key: "menu_right_stick",
        aliases: &[],
        label: "Menu right stick click",
        about: "Frontend only: native RS; behavior is defined by the current menu.",
        default_text: "C",
    },
    ControlMeta {
        key: "menu_move_up",
        aliases: &[],
        label: "Menu stick up",
        about: "Frontend only: left stick up.",
        default_text: "W",
    },
    ControlMeta {
        key: "menu_move_down",
        aliases: &[],
        label: "Menu stick down",
        about: "Frontend only: left stick down.",
        default_text: "S",
    },
    ControlMeta {
        key: "menu_move_left",
        aliases: &[],
        label: "Menu stick left",
        about: "Frontend only: left stick left.",
        default_text: "A",
    },
    ControlMeta {
        key: "menu_move_right",
        aliases: &[],
        label: "Menu stick right",
        about: "Frontend only: left stick right.",
        default_text: "D",
    },
    ControlMeta {
        key: "accelerate",
        aliases: &[],
        label: "Accelerate",
        about: "RT: land/water accelerate. Bicycle pedal has its own binding.",
        default_text: "W",
    },
    ControlMeta {
        key: "brake",
        aliases: &[],
        label: "Brake / Reverse",
        about: "LT: land/water brake/reverse.",
        default_text: "S",
    },
    ControlMeta {
        key: "steer_left",
        aliases: &[],
        label: "Steer left",
        about: "LS left in land/water vehicles.",
        default_text: "A",
    },
    ControlMeta {
        key: "steer_right",
        aliases: &[],
        label: "Steer right",
        about: "LS right in land/water vehicles.",
        default_text: "D",
    },
    ControlMeta {
        key: "lean_forward",
        aliases: &[],
        label: "Lean forward",
        about: "LS up in land/water vehicles.",
        default_text: "Shift",
    },
    ControlMeta {
        key: "lean_back",
        aliases: &[],
        label: "Lean backward",
        about: "LS down in land/water vehicles.",
        default_text: "Ctrl",
    },
    ControlMeta {
        key: "handbrake",
        aliases: &[],
        label: "Handbrake",
        about: "A: native handbrake. Bicycle sprint has its own binding. Water behavior is supplied by the title.",
        default_text: "Space",
    },
    ControlMeta {
        key: "vehicle_exit",
        aliases: &[],
        label: "Exit vehicle / Dismount",
        about: "Y in land/water vehicles.",
        default_text: "F",
    },
    ControlMeta {
        key: "vehicle_fire",
        aliases: &[],
        label: "Vehicle fire",
        about: "RB in land/water vehicles.",
        default_text: "Mouse1",
    },
    ControlMeta {
        key: "vehicle_melee",
        aliases: &[],
        label: "Vehicle melee / Cinematic auto drive",
        about: "X in land/water vehicles; cinematic auto drive uses this native contextual button.",
        default_text: "R",
    },
    ControlMeta {
        key: "vehicle_lights",
        aliases: &[],
        label: "Lights / Dodge",
        about: "B in land/water vehicles. Bicycle jump has its own binding.",
        default_text: "H",
    },
    ControlMeta {
        key: "vehicle_horn",
        aliases: &[],
        label: "Horn / Boost",
        about: "LS click in land/water vehicles. Bicycle bell has its own binding.",
        default_text: "E",
    },
    ControlMeta {
        key: "vehicle_equipment",
        aliases: &[],
        label: "Vehicle equipment",
        about: "LB in land/water vehicles.",
        default_text: "Tab, Mouse4",
    },
    ControlMeta {
        key: "vehicle_look_behind",
        aliases: &[],
        label: "Vehicle look behind",
        about: "RS click in land/water vehicles.",
        default_text: "C, Mouse3",
    },
    ControlMeta {
        key: "bike_pedal",
        aliases: &[],
        label: "Bicycle pedal",
        about: "RT while riding a bicycle; independent of motor vehicle acceleration.",
        default_text: "W",
    },
    ControlMeta {
        key: "bike_sprint",
        aliases: &[],
        label: "Bicycle sprint",
        about: "A while riding a bicycle; independent of motor vehicle handbrake.",
        default_text: "Space",
    },
    ControlMeta {
        key: "bike_jump",
        aliases: &[],
        label: "Bicycle jump",
        about: "B while riding a bicycle; independent of motor vehicle lights/dodge.",
        default_text: "H",
    },
    ControlMeta {
        key: "bike_bell",
        aliases: &[],
        label: "Bicycle bell",
        about: "LS click while riding a bicycle; independent of motor vehicle horn/boost.",
        default_text: "E",
    },
    ControlMeta {
        key: "aircraft_accelerate",
        aliases: &[],
        label: "Aircraft accelerate",
        about: "RT while piloting.",
        default_text: "Shift",
    },
    ControlMeta {
        key: "aircraft_brake",
        aliases: &[],
        label: "Aircraft decelerate",
        about: "LT while piloting.",
        default_text: "Ctrl",
    },
    ControlMeta {
        key: "aircraft_pitch_forward",
        aliases: &[],
        label: "Aircraft pitch forward",
        about: "LS up while piloting.",
        default_text: "W",
    },
    ControlMeta {
        key: "aircraft_pitch_back",
        aliases: &[],
        label: "Aircraft pitch backward",
        about: "LS down while piloting.",
        default_text: "S",
    },
    ControlMeta {
        key: "aircraft_roll_left",
        aliases: &[],
        label: "Aircraft roll left",
        about: "LS left while piloting.",
        default_text: "A",
    },
    ControlMeta {
        key: "aircraft_roll_right",
        aliases: &[],
        label: "Aircraft roll right",
        about: "LS right while piloting.",
        default_text: "D",
    },
    ControlMeta {
        key: "aircraft_yaw_left",
        aliases: &["yaw_left", "yawleft"],
        label: "Aircraft yaw left",
        about: "X while piloting.",
        default_text: "Q",
    },
    ControlMeta {
        key: "aircraft_yaw_right",
        aliases: &["yaw_right", "yawright"],
        label: "Aircraft yaw right",
        about: "B while piloting.",
        default_text: "E",
    },
    ControlMeta {
        key: "aircraft_fire",
        aliases: &[],
        label: "Aircraft fire",
        about: "RB while piloting.",
        default_text: "Mouse1",
    },
    ControlMeta {
        key: "aircraft_exit",
        aliases: &[],
        label: "Exit aircraft",
        about: "Y while piloting.",
        default_text: "F",
    },
    ControlMeta {
        key: "aircraft_gear",
        aliases: &[],
        label: "Landing gear",
        about: "LS click while piloting.",
        default_text: "G",
    },
    ControlMeta {
        key: "aircraft_equipment",
        aliases: &[],
        label: "Aircraft equipment",
        about: "LB while piloting.",
        default_text: "Tab, Mouse4",
    },
    ControlMeta {
        key: "aircraft_look_behind",
        aliases: &[],
        label: "Aircraft look behind",
        about: "RS click while piloting.",
        default_text: "C, Mouse3",
    },
    ControlMeta {
        key: "aircraft_action",
        aliases: &[],
        label: "Aircraft A (unlisted)",
        about: "Optional native A; supplied aircraft preview lists no behavior. Disabled by default.",
        default_text: "none",
    },
    ControlMeta {
        key: "right_stick_mouse",
        aliases: &["rightstickmouse"],
        label: "Mouse to analog stick",
        about: "Hold during minigames to use mouse movement as the camera stick.",
        default_text: "Alt",
    },
    ControlMeta {
        key: "walk",
        aliases: &[],
        label: "Walk modifier",
        about: "Hold to scale on-foot movement, including diagonals.",
        default_text: "none",
    },
    ControlMeta {
        key: "left_stick_drag",
        aliases: &[],
        label: "Drag left stick",
        about: "Hold and move mouse to position left stick; release to center.",
        default_text: "none",
    },
    ControlMeta {
        key: "right_stick_drag",
        aliases: &[],
        label: "Drag right stick",
        about: "Hold and move mouse to position right stick; release to center.",
        default_text: "none",
    },
];

const MB_LEFT: u32 = 1 << 0;
const MB_RIGHT: u32 = 1 << 1;
const MB_MIDDLE: u32 = 1 << 2;
const MB_X1: u32 = 1 << 3;
const MB_X2: u32 = 1 << 4;

/// Native on-foot preset; must match the title's Controls menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerLayout {
    Default,
    Classic,
    LeftHanded,
}
impl ControllerLayout {
    fn from_entries(entries: &HashMap<String, String>) -> Self {
        match entries
            .get("controller_layout")
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("classic") => Self::Classic,
            Some("left_handed" | "left-handed" | "lefthanded") => Self::LeftHanded,
            _ => Self::Default,
        }
    }
    fn action(self, action: &str) -> u32 {
        match action {
            "sprint" => match self {
                Self::Classic => A,
                Self::Default => LEFT_STICK,
                Self::LeftHanded => RIGHT_STICK,
            },
            "jump" => {
                if self == Self::Classic {
                    X
                } else {
                    A
                }
            }
            "crouch" => {
                if self == Self::Classic {
                    LEFT_STICK
                } else {
                    B
                }
            }
            "look_behind" => {
                if self == Self::LeftHanded {
                    LEFT_STICK
                } else {
                    RIGHT_STICK
                }
            }
            "weapon_wheel" => {
                if self == Self::LeftHanded {
                    RIGHT_SHOULDER
                } else {
                    LEFT_SHOULDER
                }
            }
            "cover" => {
                if self == Self::LeftHanded {
                    LEFT_SHOULDER
                } else {
                    RIGHT_SHOULDER
                }
            }
            "melee" => {
                if self == Self::Classic {
                    B
                } else {
                    X
                }
            }
            _ => unreachable!("unknown layout action"),
        }
    }
}
pub fn controller_layout() -> ControllerLayout {
    load_config().layout
}
pub(crate) fn set_controller_layout(index: usize) -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        let name = ["default", "classic", "left_handed"][index.min(2)];
        s.raw_text = upsert_ini_key(&s.raw_text, "controller_layout", &[], name);
        s.entries.insert("controller_layout".into(), name.into());
    })
}

struct Bindings {
    layout: ControllerLayout,
    wheel_next: Vec<u8>,
    non_gameplay: Vec<(u8, u32)>,
    semantic: [Vec<u8>; larp_game::controls::ACTION_COUNT],
    extra: extended::Extra,
    buttons: Vec<(u8, u32)>,
    frontend: ContextBindings,
    land: ContextBindings,
    bicycle: ContextBindings,
    aircraft: ContextBindings,
    left_trigger_vk: Vec<u8>,
    right_trigger_vk: Vec<u8>,
    move_up: Vec<u8>,
    move_down: Vec<u8>,
    move_left: Vec<u8>,
    move_right: Vec<u8>,
    right_stick_mouse_vk: Vec<u8>,
    look_up: Vec<u8>,
    look_down: Vec<u8>,
    look_left: Vec<u8>,
    look_right: Vec<u8>,
}

fn parse_vk(name: &str) -> Option<u8> {
    let s = name.trim().to_ascii_uppercase();
    if s.len() == 1 {
        let b = s.as_bytes()[0];
        if b.is_ascii_alphanumeric() {
            return Some(b);
        }
    }
    if let Some(hex) = s.strip_prefix("0X") {
        if let Ok(v) = u8::from_str_radix(hex, 16) {
            return Some(v);
        }
    }
    if let Some(param) = crate::inputnames::param_by_name(&s) {
        return match param {
            1..=0xFF => Some(param as u8),
            0x1000 => Some(0x01),
            0x1001 => Some(0x02),
            0x1002 => Some(0x04),
            0x1003 => Some(0x05),
            0x1004 => Some(0x06),
            0x1008 => Some(0x0A),
            0x1009 => Some(0x0B),
            _ => None, // Analog axes and pad sources are not keyboard virtual keys.
        };
    }
    match s.as_str() {
        "WHEELUP" => Some(0x0A),
        "WHEELDOWN" => Some(0x0B),
        "MOUSE1" | "LMB" | "LEFTMOUSE" => Some(0x01),
        "MOUSE2" | "RMB" | "RIGHTMOUSE" => Some(0x02),
        "MOUSE3" | "MMB" => Some(0x04),
        "MOUSE4" | "XBUTTON1" => Some(0x05),
        "MOUSE5" | "XBUTTON2" => Some(0x06),
        "SPACE" | "SPACEBAR" => Some(0x20),
        "SHIFT" => Some(0x10),
        "LSHIFT" | "LEFT_SHIFT" | "LEFTSHIFT" => Some(0xA0),
        "RSHIFT" | "RIGHT_SHIFT" | "RIGHTSHIFT" => Some(0xA1),
        "CTRL" | "CONTROL" => Some(0x11),
        "LCTRL" | "LCONTROL" | "LEFT_CTRL" | "LEFTCTRL" => Some(0xA2),
        "RCTRL" | "RCONTROL" | "RIGHT_CTRL" | "RIGHTCTRL" => Some(0xA3),
        "ALT" | "MENU" => Some(0x12),
        "LALT" | "LMENU" | "LEFT_ALT" | "LEFTALT" => Some(0xA4),
        "RALT" | "RMENU" | "RIGHT_ALT" | "RIGHTALT" => Some(0xA5),
        "TAB" => Some(0x09),
        "ENTER" | "RETURN" => Some(0x0D),
        "ESC" | "ESCAPE" => Some(0x1B),
        "BACKSPACE" | "BACK" => Some(0x08),
        "UP" | "ARROW_UP" => Some(0x26),
        "DOWN" | "ARROW_DOWN" => Some(0x28),
        "LEFT" | "ARROW_LEFT" => Some(0x25),
        "RIGHT" | "ARROW_RIGHT" => Some(0x27),
        "CAPSLOCK" | "CAPS" => Some(0x14),
        "INSERT" | "INS" => Some(0x2D),
        "DELETE" | "DEL" => Some(0x2E),
        "HOME" => Some(0x24),
        "END" => Some(0x23),
        "PAGEUP" | "PGUP" => Some(0x21),
        "PAGEDOWN" | "PGDN" => Some(0x22),
        "F1" => Some(0x70),
        "F2" => Some(0x71),
        "F3" => Some(0x72),
        "F4" => Some(0x73),
        "F5" => Some(0x74),
        "F6" => Some(0x75),
        "F7" => Some(0x76),
        "F8" => Some(0x77),
        "F9" => Some(0x78),
        "F10" => Some(0x79),
        "F11" => Some(0x7A),
        "F12" => Some(0x7B),
        "NUMADD" | "NUMPADADD" => Some(0x6B),
        "NUMSUBTRACT" | "NUMPADSUBTRACT" => Some(0x6D),
        "NUMMULTIPLY" => Some(0x6A),
        "NUMDIVIDE" => Some(0x6F),
        "NUMDECIMAL" => Some(0x6E),
        "NUM0" | "NUMPAD0" => Some(0x60),
        "NUM1" | "NUMPAD1" => Some(0x61),
        "NUM2" | "NUMPAD2" => Some(0x62),
        "NUM3" | "NUMPAD3" => Some(0x63),
        "NUM4" | "NUMPAD4" => Some(0x64),
        "NUM5" | "NUMPAD5" => Some(0x65),
        "NUM6" | "NUMPAD6" => Some(0x66),
        "NUM7" | "NUMPAD7" => Some(0x67),
        "NUM8" | "NUMPAD8" => Some(0x68),
        "NUM9" | "NUMPAD9" => Some(0x69),
        "MINUS" | "-" => Some(0xBD),
        "EQUALS" | "PLUS" | "=" => Some(0xBB),
        "COMMA" | "," => Some(0xBC),
        "PERIOD" | "DOT" | "." => Some(0xBE),
        "SLASH" | "/" => Some(0xBF),
        "SEMICOLON" | ";" => Some(0xBA),
        "LBRACKET" | "[" => Some(0xDB),
        "RBRACKET" | "]" => Some(0xDD),
        "BACKSLASH" | "\\" => Some(0xDC),
        "GRAVE" | "TILDE" | "`" => Some(0xC0),
        "QUOTE" | "'" => Some(0xDE),
        _ => None,
    }
}

fn vk_name(vk: u8) -> String {
    if vk.is_ascii_uppercase() || vk.is_ascii_digit() {
        return (vk as char).to_string();
    }
    match vk {
        0x0A => "WheelUp".to_owned(),
        0x0B => "WheelDown".to_owned(),
        0x01 => "Mouse1".to_owned(),
        0x02 => "Mouse2".to_owned(),
        0x04 => "Mouse3".to_owned(),
        0x05 => "Mouse4".to_owned(),
        0x06 => "Mouse5".to_owned(),
        0x20 => "Space".to_owned(),
        0x10 => "Shift".to_owned(),
        0xA0 => "LShift".to_owned(),
        0xA1 => "RShift".to_owned(),
        0x11 => "Ctrl".to_owned(),
        0xA2 => "LCtrl".to_owned(),
        0xA3 => "RCtrl".to_owned(),
        0x12 => "Alt".to_owned(),
        0xA4 => "LAlt".to_owned(),
        0xA5 => "RAlt".to_owned(),
        0x09 => "Tab".to_owned(),
        0x0D => "Enter".to_owned(),
        0x1B => "Esc".to_owned(),
        0x08 => "Backspace".to_owned(),
        0x26 => "Up".to_owned(),
        0x28 => "Down".to_owned(),
        0x25 => "Left".to_owned(),
        0x27 => "Right".to_owned(),
        0x14 => "CapsLock".to_owned(),
        0x2D => "Insert".to_owned(),
        0x2E => "Delete".to_owned(),
        0x24 => "Home".to_owned(),
        0x23 => "End".to_owned(),
        0x21 => "PageUp".to_owned(),
        0x22 => "PageDown".to_owned(),
        0x70..=0x7B => format!("F{}", vk - 0x70 + 1),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0xBD => "Minus".to_owned(),
        0xBB => "Equals".to_owned(),
        0xBC => "Comma".to_owned(),
        0xBE => "Period".to_owned(),
        0xBF => "Slash".to_owned(),
        0xBA => "Semicolon".to_owned(),
        0xDB => "LBracket".to_owned(),
        0xDD => "RBracket".to_owned(),
        0xDC => "Backslash".to_owned(),
        0xC0 => "Grave".to_owned(),
        0xDE => "Quote".to_owned(),
        other => format!("0x{other:02X}"),
    }
}

fn normalize_rebind_vk(vk: u8) -> u8 {
    match vk {
        0xA0 | 0xA1 => 0x10, // LShift / RShift -> Shift
        0xA2 | 0xA3 => 0x11, // LCtrl / RCtrl -> Ctrl
        0xA4 | 0xA5 => 0x12, // LAlt / RAlt -> Alt
        other => other,
    }
}

fn parse_ini_text(text: &str) -> HashMap<String, String> {
    let mut custom = HashMap::new();
    for line in text.trim_start_matches('\u{FEFF}').lines() {
        let t = line.split([';', '#']).next().unwrap_or("").trim();
        if t.is_empty() || t.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let key = k.trim().trim_start_matches('\u{FEFF}').to_ascii_lowercase();
            let val = v.trim().to_owned();
            // Local action bindings deliberately support an explicit empty value
            // as unbound. Empty scalar settings must not hide an earlier value.
            let action = CONTROLS
                .iter()
                .any(|c| c.key == key || c.aliases.contains(&key.as_str()));
            if !key.is_empty() && (!val.is_empty() || action) {
                custom.insert(key, val);
            }
        }
    }
    custom
}

/// The text of the `controls.ini` at `path`, or none when it cannot be read:
/// UTF-16 by its byte order mark (LE or BE), else UTF-8 with any byte that
/// is not (a code page's accented letter in a comment) replaced. The keys
/// and values are ASCII, so no binding is lost to the encoding.
#[cfg(test)]
fn read_controls(path: &Path) -> Option<String> {
    editable_controls(path).ok().flatten()
}

fn editable_controls(path: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(decode_controls(&bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// A `controls.ini`'s bytes as text, as [`read_controls`] decodes them.
pub(crate) fn decode_controls(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], word: fn([u8; 2]) -> u16| {
        let words = rest.chunks_exact(2).map(|c| word([c[0], c[1]]));
        char::decode_utf16(words)
            .map(|c| c.unwrap_or('\u{FFFD}'))
            .collect()
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn key_held(keys: &[KeyState], vk: u8) -> bool {
    // `gameinput::host::keys()` intentionally omits generic VK_SHIFT/CONTROL/MENU
    // (0x10..=0x12) and reports left/right virtual keys (0xA0..=0xA5) instead.
    match vk {
        0x10 => keys
            .iter()
            .any(|k| matches!(k.virtual_key, 0x10 | 0xA0 | 0xA1)),
        0x11 => keys
            .iter()
            .any(|k| matches!(k.virtual_key, 0x11 | 0xA2 | 0xA3)),
        0x12 => keys
            .iter()
            .any(|k| matches!(k.virtual_key, 0x12 | 0xA4 | 0xA5)),
        _ => keys.iter().any(|k| k.virtual_key == vk),
    }
}

#[derive(Clone)]
struct LiveStore {
    path: PathBuf,
    raw_text: String,
    read_error: Option<String>,
    entries: HashMap<String, String>,
    bindings: Arc<Bindings>,
    sens: f32,
    invert_y: bool,
    wheel_invert: bool,
    vehicle_auto_center: AutoCenterMode,
    keyboard_driving: bool,
    enabled: bool,
}

// Keep search priority while avoiding duplicate Windows paths in diagnostics/IO.
fn controls_candidates(paths: impl IntoIterator<Item = PathBuf>, settings: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = paths.into_iter().collect();
    if let Some(parent) = settings.parent() {
        paths.push(parent.join("controls.ini"));
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|p| seen.insert(p.to_string_lossy().replace('/', "\\").to_ascii_lowercase()));
    paths
}

fn default_controls_save_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("LARP_CONTROLS_INI") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            if bin
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
                && let Some(root) = bin.parent()
            {
                return root.join("controls.ini");
            }
            return bin.join("controls.ini");
        }
    }
    PathBuf::from("controls.ini")
}

fn parse_binding(raw: &str) -> Vec<u8> {
    let mut keys = Vec::new();
    for vk in raw
        .split(',')
        .filter_map(|p| parse_vk(p.trim()))
        .filter(|&vk| vk != 0)
    {
        if !keys.contains(&vk) {
            keys.push(vk);
        }
        if keys.len() == 2 {
            break;
        }
    }
    keys
}

fn control_keys(entries: &HashMap<String, String>, key: &str, layout: ControllerLayout) -> Vec<u8> {
    // Split semantic actions inherit their former shared keys until explicitly configured.
    // Resolve identically for F10, editing, prompts and live input.
    if !entries.contains_key(key) {
        if let Some(parent) = larp_game::controls::ACTIONS
            .iter()
            .find(|a| a.key == key)
            .and_then(|a| a.inherit)
        {
            return control_keys(entries, parent, layout);
        }
    }
    let meta = CONTROLS
        .iter()
        .find(|m| m.key == key)
        .expect("catalog control");
    let trigger = physical_key(key, layout);
    let raw = std::iter::once(meta.key)
        .chain(meta.aliases.iter().copied())
        .chain(std::iter::once(trigger))
        .find_map(|k| entries.get(k))
        .map(String::as_str)
        .unwrap_or(meta.default_text);
    if raw.trim().eq_ignore_ascii_case("none") || raw.trim().eq_ignore_ascii_case("unbound") {
        return Vec::new();
    }
    parse_binding(raw)
}

fn physical_key(key: &str, layout: ControllerLayout) -> &'static str {
    let bit = match key {
        "sprint" | "jump" | "crouch" | "look_behind" | "weapon_wheel" | "cover" | "melee" => {
            layout.action(key)
        }
        "enter_vehicle" => Y,
        _ => 0,
    };
    let physical = match bit {
        A => "a",
        B => "b",
        X => "x",
        Y => "y",
        LEFT_SHOULDER => "lb",
        RIGHT_SHOULDER => "rb",
        LEFT_STICK => "ls",
        RIGHT_STICK => "rs",
        _ => "",
    };
    match key {
        "aim_key" if layout == ControllerLayout::LeftHanded => "rt",
        "shoot_key" if layout == ControllerLayout::LeftHanded => "lt",
        "aim_key" => "lt",
        "shoot_key" => "rt",
        _ => physical,
    }
}

/// A complete native input map for one context. No on-foot fallback is merged into it.
struct ContextBindings {
    buttons: Vec<(u8, u32)>,
    triggers: [Vec<u8>; 2], // LT, RT
    movement: [Vec<u8>; 4], // up, down, left, right
}

fn build_bindings(custom: &HashMap<String, String>) -> Bindings {
    let expanded = extended::profile_entries(custom);
    let custom = &expanded;
    let layout = ControllerLayout::from_entries(custom);
    let keys = |key: &str| control_keys(custom, key, layout);
    let common = [
        ("menu", MENU),
        ("view", VIEW),
        ("dpad_up", UP),
        ("dpad_down", DOWN),
        ("dpad_left", LEFT),
        ("dpad_right", RIGHT),
    ];
    let buttons_for = |actions: &[(&str, u32)]| -> Vec<(u8, u32)> {
        common
            .iter()
            .chain(actions)
            .flat_map(|&(key, bit)| keys(key).into_iter().map(move |vk| (vk, bit)))
            .collect()
    };
    let mut on_foot = vec![("enter_vehicle", Y)];
    for key in [
        "sprint",
        "jump",
        "crouch",
        "look_behind",
        "weapon_wheel",
        "cover",
        "melee",
    ] {
        on_foot.push((key, layout.action(key)));
    }
    let frontend = ContextBindings {
        buttons: buttons_for(&[
            ("confirm", A),
            ("cancel", B),
            ("menu_action", X),
            ("menu_alternate", Y),
            ("menu_previous", LEFT_SHOULDER),
            ("menu_next", RIGHT_SHOULDER),
            ("menu_left_stick", LEFT_STICK),
            ("menu_right_stick", RIGHT_STICK),
        ]),
        triggers: [keys("menu_left_trigger"), keys("menu_right_trigger")],
        movement: [
            keys("menu_move_up"),
            keys("menu_move_down"),
            keys("menu_move_left"),
            keys("menu_move_right"),
        ],
    };
    let land = ContextBindings {
        buttons: buttons_for(&[
            ("handbrake", A),
            ("vehicle_lights", B),
            ("vehicle_melee", X),
            ("vehicle_exit", Y),
            ("vehicle_equipment", LEFT_SHOULDER),
            ("vehicle_fire", RIGHT_SHOULDER),
            ("vehicle_horn", LEFT_STICK),
            ("vehicle_look_behind", RIGHT_STICK),
        ]),
        triggers: [keys("brake"), keys("accelerate")],
        movement: [
            keys("lean_forward"),
            keys("lean_back"),
            keys("steer_left"),
            keys("steer_right"),
        ],
    };
    let bicycle = ContextBindings {
        buttons: buttons_for(&[
            ("bike_sprint", A),
            ("bike_jump", B),
            ("vehicle_melee", X),
            ("vehicle_exit", Y),
            ("vehicle_equipment", LEFT_SHOULDER),
            ("vehicle_fire", RIGHT_SHOULDER),
            ("bike_bell", LEFT_STICK),
            ("vehicle_look_behind", RIGHT_STICK),
        ]),
        triggers: [keys("brake"), keys("bike_pedal")],
        movement: [
            keys("lean_forward"),
            keys("lean_back"),
            keys("steer_left"),
            keys("steer_right"),
        ],
    };
    let aircraft = ContextBindings {
        buttons: buttons_for(&[
            ("aircraft_action", A),
            ("aircraft_yaw_right", B),
            ("aircraft_yaw_left", X),
            ("aircraft_exit", Y),
            ("aircraft_equipment", LEFT_SHOULDER),
            ("aircraft_fire", RIGHT_SHOULDER),
            ("aircraft_gear", LEFT_STICK),
            ("aircraft_look_behind", RIGHT_STICK),
        ]),
        triggers: [keys("aircraft_brake"), keys("aircraft_accelerate")],
        movement: [
            keys("aircraft_pitch_forward"),
            keys("aircraft_pitch_back"),
            keys("aircraft_roll_left"),
            keys("aircraft_roll_right"),
        ],
    };
    let (aim, shoot) = (keys("aim_key"), keys("shoot_key"));
    let (lt, rt) = if layout == ControllerLayout::LeftHanded {
        (shoot, aim)
    } else {
        (aim, shoot)
    };
    Bindings {
        layout,
        wheel_next: keys("cover"),
        non_gameplay: if custom.get("profile").is_some_and(|p| p == "classic") {
            [
                ("crouch", B),
                ("sprint", layout.action("sprint")),
                ("jump", layout.action("jump")),
            ]
            .into_iter()
            .flat_map(|(key, bit)| keys(key).into_iter().map(move |vk| (vk, bit)))
            .collect()
        } else {
            Vec::new()
        },
        semantic: semantic::bindings(custom, layout),
        extra: extended::Extra::from_entries(custom),
        buttons: buttons_for(&on_foot),
        frontend,
        land,
        bicycle,
        aircraft,
        left_trigger_vk: lt,
        right_trigger_vk: rt,
        move_up: keys("move_up"),
        move_down: keys("move_down"),
        move_left: keys("move_left"),
        move_right: keys("move_right"),
        right_stick_mouse_vk: keys("right_stick_mouse"),
        look_up: keys("look_up"),
        look_down: keys("look_down"),
        look_left: keys("look_left"),
        look_right: keys("look_right"),
    }
}

struct ActiveBindings<'a> {
    buttons: &'a [(u8, u32)],
    triggers: [&'a [u8]; 2],
    movement: [&'a [u8]; 4],
    movement_on_right: bool,
}

fn active_bindings(
    cfg: &Bindings,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> ActiveBindings<'_> {
    use crate::vehicle::Seat;
    let context = if frontend {
        Some(&cfg.frontend)
    } else {
        match seat {
            Seat::Driver | Seat::BoatDriver => Some(&cfg.land),
            Seat::BicycleRider => Some(&cfg.bicycle),
            Seat::AircraftPilot => Some(&cfg.aircraft),
            Seat::None | Seat::Passenger => None,
        }
    };
    if let Some(c) = context {
        ActiveBindings {
            buttons: &c.buttons,
            triggers: [&c.triggers[0], &c.triggers[1]],
            movement: [
                &c.movement[0],
                &c.movement[1],
                &c.movement[2],
                &c.movement[3],
            ],
            movement_on_right: false,
        }
    } else {
        ActiveBindings {
            buttons: &cfg.buttons,
            triggers: [&cfg.left_trigger_vk, &cfg.right_trigger_vk],
            movement: [
                &cfg.move_up,
                &cfg.move_down,
                &cfg.move_left,
                &cfg.move_right,
            ],
            movement_on_right: cfg.layout == ControllerLayout::LeftHanded,
        }
    }
}

fn active_seat() -> crate::vehicle::Seat {
    if !FORCE_ON_FOOT_MODE.load(Ordering::Relaxed) && crate::vehicle::keyboard_driving() {
        crate::vehicle::seat()
    } else {
        crate::vehicle::Seat::None
    }
}

/// Updates `key = value` inside an INI text in place while preserving comments,
/// sections, and unrelated lines. Removes duplicate `aliases` so old alias keys
/// cannot shadow a newly edited value.
fn upsert_ini_key(text: &str, key: &str, aliases: &[&str], value: &str) -> String {
    let matches_target = |k: &str| -> bool {
        k.eq_ignore_ascii_case(key) || aliases.iter().any(|a| k.eq_ignore_ascii_case(a))
    };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out_lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for raw_line in text.trim_start_matches('\u{FEFF}').lines() {
        let trimmed = raw_line.trim();
        let code = trimmed.split([';', '#']).next().unwrap_or("").trim();
        if !code.is_empty()
            && !code.starts_with('[')
            && let Some((lhs, _)) = code.split_once('=')
            && matches_target(lhs.trim())
        {
            if !replaced {
                out_lines.push(format!("{key} = {value}"));
                replaced = true;
            }
            continue;
        }
        out_lines.push(raw_line.to_owned());
    }
    if !replaced {
        if out_lines.is_empty() {
            out_lines.push(
                "# Mouse & Keyboard controls for larp (editable live via F10 -> Controls)"
                    .to_owned(),
            );
        }
        out_lines.push(format!("{key} = {value}"));
    }
    let mut joined = out_lines.join(eol);
    if text.starts_with('\u{FEFF}') {
        joined.insert(0, '\u{FEFF}');
    }
    joined.push_str(eol);
    joined
}

fn save_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("ini.new");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

fn sync_atomics(s: &LiveStore) {
    SENS_BITS.store(s.sens.to_bits(), Ordering::Relaxed);
    INVERT_Y.store(s.invert_y, Ordering::Relaxed);
    WHEEL_INVERT.store(s.wheel_invert, Ordering::Relaxed);
    VEHICLE_AUTO_CENTER_MODE.store(s.vehicle_auto_center as u8, Ordering::Relaxed);
    crate::vehicle::set_auto_center_mode(s.vehicle_auto_center);
    KEYBOARD_DRIVING.store(s.keyboard_driving, Ordering::Relaxed);
    MNK_LIVE_ENABLED.store(s.enabled, Ordering::Relaxed);
    extended::reset_drag();
    CONFIG_REV.fetch_add(1, Ordering::Release);
    STORE_INIT.store(true, Ordering::Release);
}

// INI overrides environment; missing or invalid values retain the default.
fn driving_preference(env: Option<&str>, ini: Option<&str>) -> bool {
    let parse = |s: &str| match s.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ => None,
    };
    ini.and_then(parse)
        .or_else(|| env.and_then(parse))
        .unwrap_or(true)
}

fn store() -> &'static Mutex<LiveStore> {
    static STORE: OnceLock<Mutex<LiveStore>> = OnceLock::new();
    STORE.get_or_init(|| {
        let mut sens = std::env::var("LARP_MOUSE_SENS")
            .or_else(|_| std::env::var("DARNER_MOUSE_SENS"))
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.05)
            .unwrap_or(1.0);
        let mut invert_y = std::env::var("LARP_MOUSE_INVERT_Y")
            .or_else(|_| std::env::var("DARNER_MOUSE_INVERT_Y"))
            .is_ok_and(|v| v.trim() == "1");
        let mut wheel_inv = std::env::var("LARP_WHEEL_SCROLL_INVERT")
            .or_else(|_| std::env::var("DARNER_WHEEL_SCROLL_INVERT"))
            .is_ok_and(|v| v.trim() == "1");
        let mut auto_center = std::env::var("LARP_VEHICLE_AUTO_CENTER")
            .or_else(|_| std::env::var("DARNER_VEHICLE_AUTO_CENTER"))
            .ok()
            .and_then(|v| AutoCenterMode::parse(&v))
            .unwrap_or(AutoCenterMode::On);
        let mut keyboard_driving = driving_preference(
            std::env::var("LARP_KEYBOARD_DRIVING").ok().as_deref(), None,
        );
        let mut enabled = controls_mode() != ControlsMode::Pad;

        let mut custom: HashMap<String, String> = HashMap::new();
        let mut raw_text = String::new();
        let mut loaded_path: Option<PathBuf> = None;
        let mut read_error = None;
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(explicit) = std::env::var("LARP_CONTROLS_INI") {
            let trimmed = explicit.trim();
            if !trimmed.is_empty() {
                candidates.push(PathBuf::from(trimmed));
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(root) = exe.parent().and_then(|p| p.parent()) {
                candidates.push(root.join("controls.ini"));
                candidates.push(root.join("data").join("7952987A").join("controls.ini"));
            }
            if let Some(bin) = exe.parent() {
                candidates.push(bin.join("controls.ini"));
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("controls.ini"));
        }
        let candidates = controls_candidates(candidates, &crate::runtime::title().settings_file());
        let mut tried: Vec<String> = Vec::new();
        for path in &candidates {
            tried.push(path.display().to_string());
            match editable_controls(path) {
                Ok(Some(text)) => {
                    custom = parse_ini_text(&text);
                    raw_text = text;
                    loaded_path = Some(path.clone());
                    tracing::info!(path = %path.display(), entries = custom.len(), "loaded custom controls.ini");
                    break;
                }
                Ok(None) => {}
                Err(e) => {
                    loaded_path = Some(path.clone());
                    read_error = Some(format!("{}: {e}", path.display()));
                    tracing::warn!(path = %path.display(), %e, "controls.ini not read; edits disabled to preserve existing file");
                    break;
                }
            }
        }
        if loaded_path.is_none() {
            tracing::warn!(
                searched = %tried.join("; "),
                "no controls.ini found (default keybinds in use). To customise keys, copy controls.example.ini to controls.ini in your Larp folder (next to options.ini), or set LARP_CONTROLS_INI to its full path"
            );
        }

        if let Some(v) = custom
            .get("sensitivity")
            .or_else(|| custom.get("mouse_sensitivity"))
            .and_then(|s| s.parse::<f32>().ok())
        {
            if v.is_finite() && v >= 0.01 {
                sens = v;
            }
        }
        if let Some(v) = custom.get("invert_y") {
            invert_y = v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
        }
        if let Some(v) = custom.get("wheel_invert") {
            wheel_inv = v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
        }
        if let Some(v) = custom.get("vehicle_auto_center")
            && let Some(mode) = AutoCenterMode::parse(v)
        {
            auto_center = mode;
        }
        if controls_mode() == ControlsMode::Auto
            && let Some(v) = custom.get("enabled")
        {
            enabled = !(v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("off"));
        }
        keyboard_driving = driving_preference(
            Some(if keyboard_driving { "1" } else { "0" }),
            custom.get("keyboard_driving").map(String::as_str),
        );

        let bindings = Arc::new(build_bindings(&custom));
        tracing::info!(
            sensitivity = sens,
            invert_y,
            wheel_invert = wheel_inv,
            keyboard_driving,
            controls_path = ?loaded_path,
            binds = bindings.buttons.len(),
            "mouse & keyboard config ready"
        );

        let live = LiveStore {
            path: loaded_path.unwrap_or_else(default_controls_save_path),
            raw_text,
            read_error,
            entries: custom,
            bindings,
            sens,
            invert_y,
            wheel_invert: wheel_inv,
            vehicle_auto_center: auto_center,
            keyboard_driving,
            enabled,
        };
        sync_atomics(&live);
        Mutex::new(live)
    })
}

/// Returns the active bindings snapshot (cached per thread via `CONFIG_REV` so
/// the 8 ms poll never contends on `store()` unless settings were edited).
fn load_config() -> Arc<Bindings> {
    if !STORE_INIT.load(Ordering::Acquire) {
        let _ = store();
    }
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(u64, Arc<Bindings>)>> = const { std::cell::RefCell::new(None) };
    }
    let rev = CONFIG_REV.load(Ordering::Acquire);
    CACHE.with(|cell| {
        if let Some((cached_rev, ref b)) = *cell.borrow()
            && cached_rev == rev
        {
            return Arc::clone(b);
        }
        let guard = store().lock().unwrap_or_else(|e| e.into_inner());
        let b = Arc::clone(&guard.bindings);
        let cur_rev = CONFIG_REV.load(Ordering::Acquire);
        drop(guard);
        *cell.borrow_mut() = Some((cur_rev, Arc::clone(&b)));
        b
    })
}

fn mutate_and_save(f: impl FnOnce(&mut LiveStore)) -> Result<PathBuf, String> {
    let mut guard = store().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(error) = &guard.read_error {
        return Err(error.clone());
    }
    let fresh = editable_controls(&guard.path)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    if fresh != guard.raw_text {
        return Err("controls.ini changed externally; reload before editing".into());
    }
    let mut next = guard.clone();
    f(&mut next);
    // Keep the conflict baseline identical to the bytes we publish, including
    // aliases removed while changing profiles or rebinding an action.
    next.entries = parse_ini_text(&next.raw_text);
    next.bindings = Arc::new(build_bindings(&next.entries));
    save_atomic(&next.path, &next.raw_text).map_err(|e| e.to_string())?;
    let path = next.path.clone();
    *guard = next;
    sync_atomics(&guard);
    Ok(path)
}

pub(crate) fn controls_path() -> PathBuf {
    store()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .path
        .clone()
}

pub(crate) fn set_capturing_rebind(capturing: bool) {
    REBIND_CAPTURING.store(capturing, Ordering::Relaxed);
    REBIND_MOUSE_VK.store(0, Ordering::Relaxed);
}

/// While F10 waits for a key, mouse buttons are the key being bound and must
/// reach the rebind path rather than the panel's row navigation.
pub(crate) fn capturing_rebind() -> bool {
    REBIND_CAPTURING.load(Ordering::Relaxed)
}

pub(crate) fn take_rebind_mouse_vk() -> Option<u8> {
    match REBIND_MOUSE_VK.swap(0, Ordering::Relaxed) {
        0 => None,
        vk => Some(vk),
    }
}

pub(crate) fn live_enabled() -> bool {
    mnk_enabled()
}

pub(crate) fn set_live_enabled(on: bool) -> Result<PathBuf, String> {
    if controls_mode() == ControlsMode::Pad {
        return Err("fixed by LARP_CONTROLS=pad".to_owned());
    }
    mutate_and_save(|s| {
        s.enabled = on;
        let val = if on { "1" } else { "0" };
        s.entries.insert("enabled".to_owned(), val.to_owned());
        s.raw_text = upsert_ini_key(&s.raw_text, "enabled", &[], val);
    })
}

pub(crate) fn set_keyboard_driving(on: bool) -> Result<PathBuf, String> {
    let result = mutate_and_save(|s| {
        s.keyboard_driving = on;
        let value = if on { "1" } else { "0" };
        s.entries
            .insert("keyboard_driving".to_owned(), value.to_owned());
        s.raw_text = upsert_ini_key(&s.raw_text, "keyboard_driving", &[], value);
    });
    tracing::info!(
        requested = on,
        supported = crate::vehicle::keyboard_driving_supported(),
        "keyboard driving preference changed"
    );
    result
}

pub(crate) fn keyboard_driving_paused() -> bool {
    FORCE_ON_FOOT_MODE.load(Ordering::Relaxed)
}

pub(crate) fn set_sensitivity(sens: f32) -> Result<PathBuf, String> {
    let clamped = if sens.is_finite() {
        sens.clamp(MIN_SENS, MAX_SENS)
    } else {
        1.0
    };
    mutate_and_save(|s| {
        s.sens = clamped;
        let val = format!("{clamped:.2}");
        s.entries.insert("sensitivity".to_owned(), val.clone());
        s.entries.remove("mouse_sensitivity");
        s.raw_text = upsert_ini_key(&s.raw_text, "sensitivity", &["mouse_sensitivity"], &val);
    })
}

pub(crate) fn adjust_sensitivity(factor: f32) -> f32 {
    let cur = look_sensitivity();
    let next = (cur * factor).clamp(MIN_SENS, MAX_SENS);
    let _ = set_sensitivity(next);
    next
}

pub(crate) fn set_invert_y(on: bool) -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        s.invert_y = on;
        let val = if on { "1" } else { "0" };
        s.entries.insert("invert_y".to_owned(), val.to_owned());
        s.raw_text = upsert_ini_key(&s.raw_text, "invert_y", &[], val);
    })
}

pub(crate) fn wheel_invert() -> bool {
    let _ = load_config();
    WHEEL_INVERT.load(Ordering::Relaxed)
}

pub(crate) fn set_wheel_invert(on: bool) -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        s.wheel_invert = on;
        let val = if on { "1" } else { "0" };
        s.entries.insert("wheel_invert".to_owned(), val.to_owned());
        s.raw_text = upsert_ini_key(&s.raw_text, "wheel_invert", &[], val);
    })
}

pub(crate) fn set_vehicle_auto_center_mode(mode: AutoCenterMode) -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        s.vehicle_auto_center = mode;
        let val = mode.ini_value();
        s.entries
            .insert("vehicle_auto_center".to_owned(), val.to_owned());
        s.raw_text = upsert_ini_key(&s.raw_text, "vehicle_auto_center", &[], val);
    })
}

pub(crate) fn binding_slots(control_key: &str) -> [Option<u8>; 2] {
    let guard = store().lock().unwrap_or_else(|e| e.into_inner());
    let entries = extended::profile_entries(&guard.entries);
    let keys = control_keys(
        &entries,
        control_key,
        ControllerLayout::from_entries(&entries),
    );
    [keys.first().copied(), keys.get(1).copied()]
}

pub(crate) fn format_binding(control_key: &str) -> String {
    binding_slots(control_key)
        .map(|k| k.map(vk_name).unwrap_or_else(|| "—".to_owned()))
        .join("  |  ")
}

pub(crate) fn format_binding_slot(control_key: &str, slot: usize) -> String {
    binding_slots(control_key)
        .into_iter()
        .enumerate()
        .map(|(i, k)| {
            let name = k.map(vk_name).unwrap_or_else(|| "—".to_owned());
            if i == slot { format!("[{name}]") } else { name }
        })
        .collect::<Vec<_>>()
        .join("  |  ")
}

fn replace_binding_slot(mut pair: [Option<u8>; 2], slot: usize, vk: Option<u8>) -> Vec<u8> {
    pair[slot.min(1)] = vk.map(normalize_rebind_vk);
    let mut keys = Vec::new();
    for key in pair.into_iter().flatten() {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

pub(crate) fn rebind_control_slot(
    control_key: &str,
    slot: usize,
    raw_vk: Option<u8>,
) -> Result<(String, PathBuf), String> {
    let meta = CONTROLS
        .iter()
        .find(|m| m.key == control_key)
        .ok_or_else(|| format!("unknown control: {control_key}"))?;
    let mut saved = String::new();
    let path = mutate_and_save(|s| {
        let entries = extended::profile_entries(&s.entries);
        let keys = control_keys(&entries, meta.key, ControllerLayout::from_entries(&entries));
        let pair = [keys.first().copied(), keys.get(1).copied()];
        let keys = replace_binding_slot(pair, slot, raw_vk);
        saved = if keys.is_empty() {
            "none".to_owned()
        } else {
            keys.into_iter().map(vk_name).collect::<Vec<_>>().join(", ")
        };
        for &alias in meta.aliases {
            s.entries.remove(alias);
        }
        s.entries.insert(meta.key.to_owned(), saved.clone());
        s.raw_text = upsert_ini_key(&s.raw_text, meta.key, meta.aliases, &saved);
    })?;
    Ok((saved, path))
}

fn default_controls_ini_text() -> String {
    let mut lines = vec![
        "# Mouse & Keyboard controls for larp (editable live via F10 -> Controls)".to_owned(),
        "enabled = 1".to_owned(),
        "profile = local".to_owned(),
        "ads_sensitivity = 1".to_owned(),
        "walk_scale = 0.4".to_owned(),
        "stick_drag_range = 400".to_owned(),
        "controller_layout = default".to_owned(),
        "keyboard_driving = 1".to_owned(),
        "sensitivity = 1.00".to_owned(),
        "invert_y = 0".to_owned(),
        "wheel_invert = 0".to_owned(),
        "vehicle_auto_center = 1".to_owned(),
    ];
    for m in CONTROLS {
        lines.push(format!("{} = {}", m.key, m.default_text));
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

pub(crate) fn reset_defaults() -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        let mut text = default_controls_ini_text();
        text = upsert_ini_key(
            &text,
            "keyboard_driving",
            &[],
            if s.keyboard_driving { "1" } else { "0" },
        );
        text = upsert_ini_key(
            &text,
            "controller_layout",
            &[],
            s.entries
                .get("controller_layout")
                .map(String::as_str)
                .unwrap_or("default"),
        );
        s.raw_text = text;
        s.entries = parse_ini_text(&s.raw_text);
        s.sens = 1.0;
        s.invert_y = false;
        s.wheel_invert = false;
        s.vehicle_auto_center = AutoCenterMode::On;
        s.enabled = controls_mode() != ControlsMode::Pad;
    })
}

pub(crate) fn reset_standard_fps() -> Result<PathBuf, String> {
    mutate_and_save(|s| {
        let mut text = default_controls_ini_text();
        text = upsert_ini_key(
            &text,
            "keyboard_driving",
            &[],
            if s.keyboard_driving { "1" } else { "0" },
        );
        text = upsert_ini_key(
            &text,
            "controller_layout",
            &[],
            s.entries
                .get("controller_layout")
                .map(String::as_str)
                .unwrap_or("default"),
        );
        // Keyboard actions stay Shift sprint / Ctrl crouch in every native preset.
        s.raw_text = text;
        s.entries = parse_ini_text(&s.raw_text);
        s.sens = 1.0;
        s.invert_y = false;
        s.wheel_invert = false;
        s.vehicle_auto_center = AutoCenterMode::On;
        s.enabled = controls_mode() != ControlsMode::Pad;
    })
}

/// The keys mouse & keyboard binds to each gamepad control (`controls.ini`,
/// or the defaults), first choice first: what the key-cap prompts show
/// (`larp_game::prompts::use_bound_keys`). Includes all 24 native channels
/// and selects the same context as the actual input output.
pub fn bound_keys() -> Vec<(larp_core::pad::PadControl, Vec<u8>)> {
    let cfg = load_config();
    bound_keys_in_context(&cfg, active_seat(), crate::vehicle::frontend_active())
}

#[cfg(test)]
fn bound_keys_of(cfg: &Bindings) -> Vec<(larp_core::pad::PadControl, Vec<u8>)> {
    bound_keys_in_context(cfg, crate::vehicle::Seat::None, false)
}

fn bound_keys_in_context(
    cfg: &Bindings,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> Vec<(larp_core::pad::PadControl, Vec<u8>)> {
    use larp_core::pad::PadControl as C;
    let active = active_bindings(cfg, seat, frontend);
    let keys = |bit| {
        let mut keys = Vec::new();
        for &(vk, b) in active.buttons {
            let movement_key = matches!(vk, 0x01 | 0x02 | 0x04 | 0x05 | 0x06)
                && active
                    .movement
                    .iter()
                    .any(|movement| movement.contains(&vk));
            if b == bit && !movement_key && !keys.contains(&vk) {
                keys.push(vk);
            }
        }
        keys
    };
    let mut result: Vec<_> = [
        (C::Menu, MENU),
        (C::View, VIEW),
        (C::A, A),
        (C::B, B),
        (C::X, X),
        (C::Y, Y),
        (C::Up, UP),
        (C::Down, DOWN),
        (C::Left, LEFT),
        (C::Right, RIGHT),
        (C::LeftShoulder, LEFT_SHOULDER),
        (C::RightShoulder, RIGHT_SHOULDER),
        (C::LeftStick, LEFT_STICK),
        (C::RightStick, RIGHT_STICK),
    ]
    .into_iter()
    .map(|(c, b)| (c, keys(b)))
    .collect();
    result.extend([
        (C::LeftTrigger, active.triggers[0].to_vec()),
        (C::RightTrigger, active.triggers[1].to_vec()),
    ]);
    let movement = if active.movement_on_right {
        [
            C::RightStickUp,
            C::RightStickDown,
            C::RightStickLeft,
            C::RightStickRight,
        ]
    } else {
        [
            C::LeftStickUp,
            C::LeftStickDown,
            C::LeftStickLeft,
            C::LeftStickRight,
        ]
    };
    let camera = if active.movement_on_right {
        [
            C::LeftStickUp,
            C::LeftStickDown,
            C::LeftStickLeft,
            C::LeftStickRight,
        ]
    } else {
        [
            C::RightStickUp,
            C::RightStickDown,
            C::RightStickLeft,
            C::RightStickRight,
        ]
    };
    result.extend(
        movement
            .into_iter()
            .zip(active.movement.map(<[u8]>::to_vec)),
    );
    result.extend(
        camera.into_iter().zip(
            [
                &cfg.look_up,
                &cfg.look_down,
                &cfg.look_left,
                &cfg.look_right,
            ]
            .map(|keys| {
                keys.iter()
                    .copied()
                    .filter(|&vk| camera_key_available(cfg, seat, frontend, vk))
                    .collect()
            }),
        ),
    );
    if !frontend {
        for (_, keys) in &mut result {
            keys.retain(|&vk| !cfg.extra.reserved(vk));
        }
    }
    result
}

/// Resolve sprites from the same context map as the actual keyboard/controller output.
/// An unbound action leaves the stock controller sprite intact.
pub fn live_icon_for(number: u32) -> Option<u32> {
    if !mnk_enabled() || super::pad_last_active() {
        return None;
    }
    scoped_prompt_icon(
        &load_config(),
        number,
        active_seat(),
        crate::vehicle::frontend_active(),
    )
}

fn scoped_prompt_icon(
    cfg: &Bindings,
    number: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> Option<u32> {
    // Serialized key caps may be revisited inside a different action's scope.
    // They already identify a keyboard key and must not be interpreted again.
    if (100..=158).contains(&number) {
        return None;
    }
    let context = larp_game::prompts::context::current();
    if let Some(icon) = larp_game::prompts::context::with_action(|action| {
        action
            .and_then(larp_game::controls::token_hash)
            .map(|hash| {
                semantic::icon_for(cfg, hash, context.uses_frontend(frontend)).unwrap_or(number)
            })
    }) {
        return Some(icon);
    }
    icon_for_prompt(cfg, number, seat, context, frontend)
}

pub fn semantic_prompt_icon(hash: u32) -> Option<u32> {
    if !mnk_enabled() || super::pad_last_active() {
        return None;
    }
    semantic::icon(hash)
}

/// Keep canonical UI action identity until the prompt is serialized.
pub fn semantic_prompt_icon_for_id(id: u32) -> Option<u32> {
    larp_game::controls::id_hash(id).and_then(semantic_prompt_icon)
}

fn icon_for_prompt(
    cfg: &Bindings,
    number: u32,
    seat: crate::vehicle::Seat,
    context: larp_game::prompts::context::PromptContext,
    frontend: bool,
) -> Option<u32> {
    use larp_game::prompts::context::PromptContext;
    let seat = if context == PromptContext::OnFoot {
        crate::vehicle::Seat::None
    } else {
        seat
    };
    icon_for_context(cfg, number, seat, context.uses_frontend(frontend))
}

#[cfg(test)]
fn icon_for_bindings(cfg: &Bindings, number: u32) -> Option<u32> {
    icon_for_bindings_in_context(cfg, number, false)
}

#[cfg(test)]
fn icon_for_bindings_in_context(cfg: &Bindings, number: u32, frontend: bool) -> Option<u32> {
    icon_for_context(cfg, number, crate::vehicle::Seat::None, frontend)
}

fn icon_for_context(
    cfg: &Bindings,
    number: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
) -> Option<u32> {
    let controls = larp_game::prompts::keycap_controls(number)?;
    let bindings = bound_keys_in_context(cfg, seat, frontend);
    let keys: Option<Vec<u8>> = controls
        .iter()
        .map(|control| {
            bindings
                .iter()
                .find(|(c, _)| c == control)?
                .1
                .first()
                .copied()
        })
        .collect();
    match keys?.as_slice() {
        [vk] => larp_game::prompts::palette_icon_for_vk(*vk),
        [0x26, 0x28] => Some(larp_game::prompts::PALETTE_ICON_UP_DOWN),
        [0x25, 0x27] => Some(larp_game::prompts::PALETTE_ICON_LEFT_RIGHT),
        [b'W', b'A', b'S', b'D'] => Some(larp_game::prompts::PALETTE_ICON_WASD),
        [b'I', b'J', b'K', b'L'] => Some(larp_game::prompts::PALETTE_ICON_IJKL),
        [0x26, 0x25, 0x28, 0x27] | [0x26, 0x28, 0x25, 0x27] => {
            Some(larp_game::prompts::PALETTE_ICON_ARROWS)
        }
        _ => None,
    }
}

pub fn mouse_captured() -> bool {
    CAPTURED.load(Ordering::Relaxed) && input_focused()
}

/// Poll independently of activation messages: another application can take focus
/// before our window thread gets a chance to process WM_KILLFOCUS.
pub(super) fn input_focused() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, IsIconic, IsWindowVisible,
        };
        let hwnd = INPUT_WINDOW.load(Ordering::Relaxed) as windows_sys::Win32::Foundation::HWND;
        if hwnd.is_null() {
            return super::host::focused();
        }
        // SAFETY: queries only; a destroyed window fails these checks.
        unsafe {
            GetForegroundWindow() == hwnd && IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0
        }
    }
    #[cfg(not(windows))]
    {
        true
    }
}

pub(super) fn discard_input() {
    MOUSE_BUTTONS.store(0, Ordering::Relaxed);
    RIGHT_STICK_MOUSE_ACTIVE.store(false, Ordering::Relaxed);
    discard_motion();
}

// Adapted from upstream #776: each wheel notch needs an observable press and
// release, rather than a single poll that a slower title frame can miss.
const WHEEL_PRESS_MS: u64 = 45;
const WHEEL_GAP_MS: u64 = 25;
const WHEEL_QUEUE_CAP: usize = 8;

struct WheelQueue {
    rest: i32,
    events: VecDeque<i8>,
    active: Option<(i8, Instant)>,
    gap_until: Option<Instant>,
}

impl WheelQueue {
    const fn new() -> Self {
        Self {
            rest: 0,
            events: VecDeque::new(),
            active: None,
            gap_until: None,
        }
    }

    fn scroll(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        let dir = delta.signum();
        if self.rest.signum() != dir {
            self.rest = 0;
        }
        if self
            .events
            .front()
            .is_some_and(|&queued| i32::from(queued) != dir)
        {
            self.events.clear();
        }
        let total = i64::from(self.rest) + i64::from(delta);
        let count = (total.unsigned_abs() / 120).min(WHEEL_QUEUE_CAP as u64) as usize;
        self.rest = (total % 120) as i32;
        // Bound both memory and work, even for an extreme injected wheel delta.
        self.events.extend(std::iter::repeat_n(
            dir as i8,
            count.min(WHEEL_QUEUE_CAP - self.events.len()),
        ));
    }

    fn poll(&mut self, now: Instant) -> Option<i8> {
        if let Some((dir, until)) = self.active {
            if now < until {
                return Some(dir);
            }
            self.active = None;
            self.gap_until = Some(now + Duration::from_millis(WHEEL_GAP_MS));
        }
        if self.gap_until.is_some_and(|until| now < until) {
            return None;
        }
        self.gap_until = None;
        let dir = self.events.pop_front()?;
        self.active = Some((dir, now + Duration::from_millis(WHEEL_PRESS_MS)));
        Some(dir)
    }
}

pub(crate) fn discard_motion() {
    extended::reset_drag();
    RIGHT_STICK_MOUSE_ACTIVE.store(false, Ordering::Relaxed);
    RAW_DX.store(0, Ordering::Relaxed);
    RAW_DY.store(0, Ordering::Relaxed);
    MOUSE_BUTTONS.fetch_and(HELD, Ordering::Relaxed);
    *WHEEL_QUEUE.lock().unwrap_or_else(|e| e.into_inner()) = WheelQueue::new();
    crate::mousehook::clear_motion();
    let mut f = LOOK_FILTER.lock().unwrap_or_else(|e| e.into_inner());
    f.vx = 0.0;
    f.vy = 0.0;
    f.last = None;
    f.last_motion = None;
}

/// A mouse button went down (its window message): held, and pressed since
/// the last poll, in one step (#3364).
fn mouse_down(bit: u32) {
    MOUSE_BUTTONS.fetch_or(bit | bit << PRESSED_SHIFT, Ordering::Relaxed);
}

/// The mouse buttons a poll sees: held now, or pressed since the last poll.
/// Reading them and taking the presses is one step.
fn polled_mouse_buttons(captured: bool) -> u32 {
    let state = MOUSE_BUTTONS.fetch_and(HELD, Ordering::Relaxed);
    if captured {
        (state | state >> PRESSED_SHIFT) & HELD
    } else {
        0
    }
}

/// The look sensitivity (`controls.ini` `sensitivity`, `LARP_MOUSE_SENS`; 1.0 by default),
/// also the direct camera's multiplier (`mousehook`).
pub fn look_sensitivity() -> f32 {
    let _ = load_config();
    f32::from_bits(SENS_BITS.load(Ordering::Relaxed)).max(0.01)
}

/// Vehicle camera auto-center mode (`vehicle_auto_center`, `LARP_VEHICLE_AUTO_CENTER`).
pub fn vehicle_auto_center_mode() -> AutoCenterMode {
    let _ = load_config();
    AutoCenterMode::from_u8(VEHICLE_AUTO_CENTER_MODE.load(Ordering::Relaxed))
}

/// Whether the title's vehicle camera auto-center is enabled (`on` or `auto`).
pub fn vehicle_auto_center() -> bool {
    vehicle_auto_center_mode() != AutoCenterMode::Off
}

/// Whether keyboard driving is asked for (`keyboard_driving`,
/// `LARP_KEYBOARD_DRIVING`; on by default for verified builds). `crate::vehicle::keyboard_driving`
/// says whether it is on.
pub fn keyboard_driving_wanted() -> bool {
    let _ = load_config();
    KEYBOARD_DRIVING.load(Ordering::Relaxed)
}

/// Whether the mouse's vertical look is inverted (`invert_y`).
pub fn look_invert_y() -> bool {
    let _ = load_config();
    INVERT_Y.load(Ordering::Relaxed)
}

// Keep the OS side effect and its tracked target in the same critical section.
// Failure leaves the previous target intact so a later capture can retry.
#[cfg(any(windows, test))]
fn retarget_raw_mouse(target: &Mutex<usize>, hwnd: usize, register: impl FnOnce() -> bool) -> bool {
    if hwnd == 0 {
        return false;
    }
    let mut registered = target.lock().unwrap_or_else(|e| e.into_inner());
    if *registered == hwnd {
        return true;
    }
    if !register() {
        return false;
    }
    tracing::info!(
        from = *registered,
        to = hwnd,
        "mouse: Raw Input target registered"
    );
    *registered = hwnd;
    true
}

#[cfg(windows)]
pub fn register_raw_mouse(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RegisterRawInputDevices};
    if hwnd.is_null() || !mnk_enabled() {
        return false;
    }
    let _ = load_config();
    retarget_raw_mouse(&RAW_INPUT_HWND, hwnd as usize, || {
        let rid = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: 0,
            hwndTarget: hwnd,
        };
        // SAFETY: one valid descriptor, no pointer escapes the call.
        if unsafe { RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0 {
            tracing::warn!("mouse: RegisterRawInputDevices failed");
            false
        } else {
            true
        }
    })
}

#[cfg(windows)]
pub fn set_capture(hwnd: windows_sys::Win32::Foundation::HWND, capture: bool) -> bool {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        ClipCursor, GetClientRect, KillTimer, SetCursorPos, SetTimer,
    };
    // Camera capture only controls confinement and relative input. The window
    // lifecycle owns system cursor visibility, including while the map is open.
    unsafe {
        let owner = INPUT_WINDOW.load(Ordering::Relaxed);
        if !hwnd.is_null() && CAPTURED.load(Ordering::Relaxed) && owner != hwnd as usize {
            return false;
        }
        if capture {
            if hwnd.is_null() {
                return false;
            }
            if !register_raw_mouse(hwnd) {
                return false;
            }
            INPUT_WINDOW.store(hwnd as usize, Ordering::Relaxed);
            let mut rc = RECT::default();
            let mut center = POINT::default();
            if !input_focused()
                || GetClientRect(hwnd, &mut rc) == 0
                || rc.right <= rc.left
                || rc.bottom <= rc.top
            {
                set_capture(hwnd, false);
                return false;
            }
            center.x = rc.left + (rc.right - rc.left) / 2;
            center.y = rc.top + (rc.bottom - rc.top) / 2;
            if ClientToScreen(hwnd, &mut center) == 0
                || SetCursorPos(center.x, center.y) == 0
                || ClipCursor(&RECT {
                    left: center.x,
                    top: center.y,
                    right: center.x + 1,
                    bottom: center.y + 1,
                }) == 0
            {
                set_capture(hwnd, false);
                return false;
            }
            // Re-establish clipping if Windows/another component releases it,
            // even when no mouse movement or raw-input packet arrives.
            if !CAPTURED.load(Ordering::Relaxed) && SetTimer(hwnd, CAPTURE_TIMER, 50, None) == 0 {
                ClipCursor(std::ptr::null());
                set_capture(hwnd, false);
                return false;
            }
            if !CAPTURED.swap(true, Ordering::Relaxed) {
                discard_input();
                tracing::debug!("mouse: captured for camera look");
            }
        } else {
            // Cleanup must also run when the flag already says released: the
            // button-up may have gone to a different window.
            discard_input();
            if !hwnd.is_null() {
                KillTimer(hwnd, CAPTURE_TIMER);
            }
            if CAPTURED.swap(false, Ordering::Relaxed) {
                ClipCursor(std::ptr::null());
                tracing::debug!("mouse: released");
            }
        }
    }
    capture && CAPTURED.load(Ordering::Relaxed)
}

// Background/helper windows must not replace the input owner or release its
// capture. A foreground replacement may take over after the old owner releases.
#[cfg(any(windows, test))]
fn should_hide_pad_cursor(message: u32, lparam: isize, foreground: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    message == wm::WM_SETCURSOR && foreground && (lparam as u16) == wm::HTCLIENT as u16
}

#[cfg(any(windows, test))]
fn accepts_window_message(
    current: usize,
    candidate: usize,
    foreground: usize,
    captured: bool,
) -> bool {
    candidate != 0 && (candidate == current || (!captured && candidate == foreground))
}

#[cfg(windows)]
static EARLY_SINK: std::sync::atomic::AtomicPtr<()> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Called at the start of [`handle_window_message`]. Returning true consumes
/// the message, so the title does not see it.
#[cfg(windows)]
pub fn set_early_message_sink(sink: fn(u32, usize, isize) -> bool) {
    EARLY_SINK.store(sink as *mut (), std::sync::atomic::Ordering::Release);
}

#[cfg(windows)]
fn early_sink(message: u32, wparam: usize, lparam: isize) -> bool {
    let sink = EARLY_SINK.load(std::sync::atomic::Ordering::Acquire);
    if sink.is_null() {
        return false;
    }
    // SAFETY: `set_early_message_sink` stores a fn pointer of this type.
    let sink: fn(u32, usize, isize) -> bool = unsafe { std::mem::transmute(sink) };
    sink(message, wparam, lparam)
}

/// Route a pointer message to the optional panel-mouse layer. Returns true
/// when the message was consumed. While a panel owns the mouse we also keep
/// camera capture released so the OS cursor is visible and free to move.
#[cfg(windows)]
fn panel_mouse_message(
    hwnd: windows_sys::Win32::Foundation::HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    if !larp_trainer::panel_mouse::active() || capturing_rebind() {
        return false;
    }
    // Only pointer messages are ours; keyboard (F4/F10/F12 toggles) still
    // flows to the normal sink so overlays stay reachable.
    let pointer = matches!(
        message,
        wm::WM_MOUSEMOVE
            | wm::WM_LBUTTONDOWN
            | wm::WM_LBUTTONUP
            | wm::WM_RBUTTONDOWN
            | wm::WM_RBUTTONUP
            | wm::WM_MBUTTONDOWN
            | wm::WM_MBUTTONUP
            | wm::WM_XBUTTONDOWN
            | wm::WM_XBUTTONUP
            | wm::WM_MOUSEWHEEL
    );
    if !pointer {
        return false;
    }

    // Hand the mouse over for as long as the panel is open: drop capture so
    // the OS cursor is visible, and keep it off (the re-capture paths below
    // only fire when already captured). A click over the panel cannot reach
    // the camera because we consume the message here.
    if CAPTURED.load(Ordering::Relaxed) {
        set_capture(hwnd, false);
        MAP_RELEASED.store(true, Ordering::Relaxed);
    }
    crate::modules::lifecycle::set_panel_pointer(true);

    // Pointer coordinates in `lparam` are relative to the window client area.
    let (mut x, mut y) = (lparam as i16 as i32, (lparam >> 16) as i16 as i32);
    // A GPU-overlay panel publishes geometry in framebuffer pixels; stretch
    // the client coordinates into that space so hit rectangles line up.
    let frame = larp_trainer::panel_mouse::frame_dims();
    if frame.0 > 0 && frame.1 > 0 {
        let mut rc = windows_sys::Win32::Foundation::RECT::default();
        if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc) } != 0
            && rc.right > 0 && rc.bottom > 0
        {
            x = (x as f32 * frame.0 as f32 / rc.right as f32).round() as i32;
            y = (y as f32 * frame.1 as f32 / rc.bottom as f32).round() as i32;
        }
    }
    if larp_trainer::panel_mouse::owner()
        == Some(larp_trainer::panel_mouse::Panel::Settings)
    {
        crate::settings::refresh_panel_mouse();
    }
    let (actions, _consumed) = larp_trainer::panel_mouse::on_message(message, wparam, x, y);
    if !actions.is_empty() {
        super::note_kbm_activity();
        match larp_trainer::panel_mouse::owner() {
            Some(larp_trainer::panel_mouse::Panel::Settings) => {
                crate::settings::feed_panel_mouse(&actions);
            }
            _ => larp_trainer::feed_mouse_actions(&actions),
        }
    }
    // Consume every pointer message while the panel owns the mouse: none of
    // it should move the camera or fire a weapon.
    true
}

#[cfg(windows)]
pub fn handle_window_message(
    hwnd: windows_sys::Win32::Foundation::HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> bool {
    use windows_sys::Win32::UI::Input::{
        GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTHEADER, RID_INPUT, RIM_TYPEMOUSE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;

    // Record key edges before overlay sinks swallow the message. Online/chat
    // early_sink returning true used to skip the WM_KEYDOWN arm and drop short
    // taps that begin and end between 8 ms polls.
    if input_focused() && matches!(message, wm::WM_KEYDOWN | wm::WM_SYSKEYDOWN) {
        super::KEY_EDGES.down(wparam);
    }

    // Optional panel mouse (LARP_PANEL_MOUSE): while a zlarp overlay is open,
    // it owns the mouse. Route pointer messages to the panel's hit-testing and
    // consume them so a click highlights/activates a row instead of firing in
    // the game. This runs before the SixM chat sink, which otherwise swallows
    // WM_MOUSEWHEEL, and releases capture so the OS cursor can move freely.
    if panel_mouse_message(hwnd, message, wparam, lparam) {
        return true;
    }

    if early_sink(message, wparam, lparam) {
        return true;
    }

    let current = INPUT_WINDOW.load(Ordering::Relaxed);
    let candidate = hwnd as usize;
    let foreground = unsafe {
        if wm::IsWindowVisible(hwnd) != 0 && wm::GetAncestor(hwnd, wm::GA_ROOT) == hwnd {
            wm::GetForegroundWindow() as usize
        } else {
            0
        }
    };
    if !accepts_window_message(
        current,
        candidate,
        foreground,
        CAPTURED.load(Ordering::Relaxed),
    ) {
        return false;
    }
    if current != candidate {
        if INPUT_WINDOW
            .compare_exchange(current, candidate, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
        {
            return false;
        }
        // Registration below retargets atomically, retaining the prior target on failure.
    }
    // Handle lifecycle messages before map routing, which can return early.
    if message == wm::WM_KILLFOCUS
        || message == wm::WM_CANCELMODE
        || (message == wm::WM_ACTIVATE && wparam & 0xFFFF == 0)
        || (message == wm::WM_ACTIVATEAPP && wparam == 0)
        || (message == wm::WM_SIZE && wparam == wm::SIZE_MINIMIZED as usize)
        || matches!(message, wm::WM_DESTROY | wm::WM_NCDESTROY)
    {
        super::KEY_EDGES.take();
        CAPTURE_SUSPENDED.store(false, Ordering::Relaxed);
        MAP_RELEASED.store(false, Ordering::Relaxed);
        MENU_CAPTURE.store(MENU_CAP_IDLE, Ordering::Relaxed);
        crate::mapmouse::on_focus_lost();
        set_capture(hwnd, false);
        if matches!(message, wm::WM_DESTROY | wm::WM_NCDESTROY) {
            INPUT_WINDOW.store(0, Ordering::Relaxed);
            let mut registered = RAW_INPUT_HWND.lock().unwrap_or_else(|e| e.into_inner());
            if *registered == candidate {
                *registered = 0;
            }
        }
        return false;
    }
    if matches!(message, wm::WM_ENTERSIZEMOVE | wm::WM_ENTERMENULOOP) {
        CAPTURE_SUSPENDED.fetch_or(CAPTURED.load(Ordering::Relaxed), Ordering::Relaxed);
        set_capture(hwnd, false);
        return false;
    }
    if matches!(message, wm::WM_EXITSIZEMOVE | wm::WM_EXITMENULOOP) {
        if CAPTURE_SUSPENDED.swap(false, Ordering::Relaxed)
            && mnk_enabled()
            && input_focused()
            && !crate::settings::is_open()
        {
            set_capture(hwnd, true);
        }
        return false;
    }
    let menu_open = crate::settings::is_open();
    let captured = CAPTURED.load(Ordering::Relaxed);
    MENU_CAPTURE.store(
        observed_menu_capture(MENU_CAPTURE.load(Ordering::Relaxed), captured, menu_open),
        Ordering::Relaxed,
    );
    if menu_open && captured {
        set_capture(hwnd, false);
    }
    if message == wm::WM_TIMER && wparam == CAPTURE_TIMER {
        if CAPTURED.load(Ordering::Relaxed) {
            set_capture(
                hwnd,
                mnk_enabled() && !crate::settings::is_open() && input_focused(),
            );
        }
        return true;
    }
    if CAPTURED.load(Ordering::Relaxed)
        && matches!(
            message,
            wm::WM_WINDOWPOSCHANGED
                | wm::WM_MOVE
                | wm::WM_SIZE
                | wm::WM_DPICHANGED
                | wm::WM_MOUSEMOVE
        )
    {
        set_capture(hwnd, true);
    }

    if !mnk_enabled() {
        MENU_CAPTURE.store(MENU_CAP_IDLE, Ordering::Relaxed);
        if CAPTURED.load(Ordering::Relaxed) {
            set_capture(hwnd, false);
        }
        let foreground = unsafe { wm::GetForegroundWindow() == hwnd };
        if should_hide_pad_cursor(message, lparam, foreground) {
            unsafe { wm::SetCursor(std::ptr::null_mut()) };
            return true;
        }
        return false;
    }
    let _ = register_raw_mouse(hwnd);

    // Fast path for high-rate captured `WM_INPUT` packets: skip `mapmouse::is_map_active()`
    // when the 8 ms poll recently confirmed the map is closed.
    let hint_fresh = {
        let last = LAST_MAP_POLL_US.load(Ordering::Acquire);
        last != 0 && super::now().saturating_sub(last) <= MAP_HINT_MAX_AGE_US
    };
    let on_map = if message == wm::WM_INPUT
        && CAPTURED.load(Ordering::Relaxed)
        && !MAP_RELEASED.load(Ordering::Relaxed)
        && hint_fresh
        && !MAP_OPEN_HINT.load(Ordering::Relaxed)
    {
        false
    } else {
        crate::mapmouse::is_map_active()
    };
    if on_map && !menu_open && crate::mapmouse::wheel_only() {
        // Preserve the local input owner, menu/focus handling and capture routing.
        // Only the wheel goes to the map; other input keeps the normal pad path.
        if message == wm::WM_MOUSEWHEEL {
            if crate::mapmouse::on_message(hwnd, message, wparam, lparam) {
                super::note_kbm_activity();
            }
            return false;
        }
    } else if on_map && !menu_open {
        let pad_active = super::pad_last_active();
        if CAPTURED.load(Ordering::Relaxed) && !pad_active {
            set_capture(hwnd, false);
            MAP_RELEASED.store(true, Ordering::Relaxed);
        }
        if matches!(
            message,
            wm::WM_MOUSEMOVE
                | wm::WM_LBUTTONDOWN
                | wm::WM_LBUTTONUP
                | wm::WM_RBUTTONDOWN
                | wm::WM_RBUTTONUP
                | wm::WM_MBUTTONDOWN
                | wm::WM_MBUTTONUP
                | wm::WM_XBUTTONDOWN
                | wm::WM_MOUSEWHEEL
        ) {
            if !CAPTURED.load(Ordering::Relaxed) {
                if crate::mapmouse::on_message(hwnd, message, wparam, lparam) {
                    super::note_kbm_activity();
                }
            } else if matches!(
                message,
                wm::WM_LBUTTONDOWN
                    | wm::WM_RBUTTONDOWN
                    | wm::WM_MBUTTONDOWN
                    | wm::WM_XBUTTONDOWN
                    | wm::WM_MOUSEWHEEL
            ) {
                // Gamepad user deliberately clicked or scrolled on the open map:
                // hand control smoothly to mouse-on-map. Activate the game's cursor first on
                // blind LMB/RMB/MMB clicks (avoiding placing a waypoint at an unseen
                // position); forward wheel and side buttons immediately.
                super::note_kbm_activity();
                set_capture(hwnd, false);
                MAP_RELEASED.store(true, Ordering::Relaxed);
                if matches!(message, wm::WM_XBUTTONDOWN | wm::WM_MOUSEWHEEL) {
                    let _ = crate::mapmouse::on_message(hwnd, message, wparam, lparam);
                }
            }
            return false;
        }
        if message == wm::WM_INPUT && CAPTURED.load(Ordering::Relaxed) && pad_active {
            // While a gamepad is driving the open map, stay captured unless the user
            // deliberately moves the mouse (>= 4 raw counts), avoiding popping the OS
            // cursor on stray 1-count desk vibrations (Issue #222).
            let mut raw = std::mem::MaybeUninit::<RAWINPUT>::zeroed();
            let mut size = size_of::<RAWINPUT>() as u32;
            let got = unsafe {
                GetRawInputData(
                    lparam as HRAWINPUT,
                    RID_INPUT,
                    raw.as_mut_ptr().cast(),
                    &mut size,
                    size_of::<RAWINPUTHEADER>() as u32,
                )
            };
            if got != u32::MAX {
                let raw = unsafe { raw.assume_init() };
                if raw.header.dwType == RIM_TYPEMOUSE as u32 {
                    let m = unsafe { raw.data.mouse };
                    if (m.usFlags & 1) == 0
                        && m.lLastX
                            .unsigned_abs()
                            .saturating_add(m.lLastY.unsigned_abs())
                            >= 4
                    {
                        super::note_kbm_activity();
                        set_capture(hwnd, false);
                        MAP_RELEASED.store(true, Ordering::Relaxed);
                    }
                }
            }
            return false;
        }
    }
    let menu_restore = restore_menu_capture(
        MENU_CAPTURE.load(Ordering::Relaxed),
        menu_open,
        input_focused(),
        CAPTURE_SUSPENDED.load(Ordering::Relaxed),
        on_map && !crate::mapmouse::wheel_only(),
    );
    if (menu_restore
        || (MAP_RELEASED.load(Ordering::Relaxed) && !on_map && !super::pad_last_active()))
        && matches!(message, wm::WM_MOUSEMOVE | wm::WM_INPUT)
        && !menu_open
        && input_focused()
        && !CAPTURE_SUSPENDED.load(Ordering::Relaxed)
    {
        if set_capture(hwnd, true) {
            MAP_RELEASED.store(false, Ordering::Relaxed);
            MENU_CAPTURE.store(MENU_CAP_IDLE, Ordering::Relaxed);
        }
    }

    match message {
        wm::WM_LBUTTONDOWN => {
            if menu_open
                || MENU_CAPTURE.load(Ordering::Relaxed) == MENU_CAP_PENDING
                || REBIND_CAPTURING.load(Ordering::Relaxed)
            {
                return false;
            }
            super::note_kbm_activity();
            if !CAPTURED.load(Ordering::Relaxed) && super::maps_keys() {
                MENU_CAPTURE.store(MENU_CAP_IDLE, Ordering::Relaxed);
                return set_capture(hwnd, true);
            }
            if CAPTURED.load(Ordering::Relaxed) {
                mouse_down(MB_LEFT);
            }
            false
        }
        wm::WM_LBUTTONUP => {
            MOUSE_BUTTONS.fetch_and(!MB_LEFT, Ordering::Relaxed);
            false
        }
        wm::WM_RBUTTONDOWN => {
            if CAPTURED.load(Ordering::Relaxed) {
                super::note_kbm_activity();
            }
            if CAPTURED.load(Ordering::Relaxed) {
                mouse_down(MB_RIGHT);
            }
            false
        }
        wm::WM_RBUTTONUP => {
            MOUSE_BUTTONS.fetch_and(!MB_RIGHT, Ordering::Relaxed);
            false
        }
        wm::WM_MBUTTONDOWN => {
            if REBIND_CAPTURING.load(Ordering::Relaxed) {
                REBIND_MOUSE_VK.store(0x04, Ordering::Relaxed);
                return true;
            }
            if CAPTURED.load(Ordering::Relaxed) {
                super::note_kbm_activity();
            }
            if CAPTURED.load(Ordering::Relaxed) {
                mouse_down(MB_MIDDLE);
            }
            false
        }
        wm::WM_MBUTTONUP => {
            MOUSE_BUTTONS.fetch_and(!MB_MIDDLE, Ordering::Relaxed);
            false
        }
        wm::WM_XBUTTONDOWN => {
            let hi = (wparam >> 16) as u16;
            if REBIND_CAPTURING.load(Ordering::Relaxed) {
                if hi == 1 {
                    REBIND_MOUSE_VK.store(0x05, Ordering::Relaxed);
                    return true;
                } else if hi == 2 {
                    REBIND_MOUSE_VK.store(0x06, Ordering::Relaxed);
                    return true;
                }
            }
            if CAPTURED.load(Ordering::Relaxed) {
                super::note_kbm_activity();
            }
            if CAPTURED.load(Ordering::Relaxed) && hi == 1 {
                mouse_down(MB_X1);
            } else if CAPTURED.load(Ordering::Relaxed) && hi == 2 {
                mouse_down(MB_X2);
            }
            false
        }
        wm::WM_XBUTTONUP => {
            let hi = (wparam >> 16) as u16;
            if hi == 1 {
                MOUSE_BUTTONS.fetch_and(!MB_X1, Ordering::Relaxed);
            } else if hi == 2 {
                MOUSE_BUTTONS.fetch_and(!MB_X2, Ordering::Relaxed);
            }
            false
        }
        wm::WM_MOUSEWHEEL => {
            if CAPTURED.load(Ordering::Relaxed) {
                super::note_kbm_activity();
                let delta = ((wparam >> 16) as u16) as i16;
                let signed = if WHEEL_INVERT.load(Ordering::Relaxed) {
                    -i32::from(delta)
                } else {
                    i32::from(delta)
                };
                WHEEL_QUEUE
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .scroll(signed);
            }
            false
        }
        wm::WM_SYSKEYDOWN if wparam == 0x79 => {
            // KEY_EDGES already recorded above (before early_sink).
            if CAPTURED.load(Ordering::Relaxed) && !menu_open {
                set_capture(hwnd, false);
                MENU_CAPTURE.store(MENU_CAP_PENDING, Ordering::Relaxed);
            }
            false
        }
        wm::WM_KEYDOWN => {
            // KEY_EDGES already recorded above (before early_sink).
            // F10 releases mouse capture cleanly; F5 toggles force on-foot mode,
            // F6 toggles cursor capture, F8 cycles vehicle camera auto-center when hooked,
            // and '[' / ']' adjust look sensitivity live.
            let is_repeat = (lparam & (1 << 30)) != 0;
            if wparam == 0x79
            /* VK_F10 */
            {
                if CAPTURED.load(Ordering::Relaxed) && !menu_open {
                    set_capture(hwnd, false);
                    MENU_CAPTURE.store(MENU_CAP_PENDING, Ordering::Relaxed);
                }
            } else if !is_repeat
                && !crate::settings::is_open()
                && !REBIND_CAPTURING.load(Ordering::Relaxed)
            {
                if wparam == 0x74
                /* VK_F5 */
                {
                    let next = !FORCE_ON_FOOT_MODE.fetch_xor(true, Ordering::SeqCst);
                    tracing::info!(active = next, "mouse: force on-foot mode toggled (F5)");
                    return true;
                } else if wparam == 0x75
                /* VK_F6 */
                {
                    MENU_CAPTURE.store(MENU_CAP_IDLE, Ordering::Relaxed);
                    let next = !CAPTURED.load(Ordering::Relaxed);
                    if !next {
                        MAP_RELEASED.store(false, Ordering::Relaxed);
                    }
                    set_capture(hwnd, next);
                    return true;
                } else if wparam == 0x77 /* VK_F8 */
                    && crate::vehicle::auto_center_hook_active()
                {
                    let next = crate::vehicle::cycle_auto_center();
                    let _ = set_vehicle_auto_center_mode(next);
                    return true;
                } else if wparam == 0x7A /* VK_F11 */ && larp_gpu::dlssnr::ready() {
                    // Only once NR is available so F11 stays free for controls.ini otherwise.
                    let ctrl = unsafe {
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x11) < 0
                    };
                    if ctrl {
                        larp_gpu::dlssnr::cycle_split();
                    } else {
                        larp_gpu::dlssnr::toggle();
                    }
                    return true;
                } else if CAPTURED.load(Ordering::Relaxed) {
                    if wparam == 0xDB
                    /* '[' */
                    {
                        let next = adjust_sensitivity(1.0 / 1.15);
                        tracing::info!(sensitivity = next, "mouse sensitivity decreased");
                        return true;
                    } else if wparam == 0xDD
                    /* ']' */
                    {
                        let next = adjust_sensitivity(1.15);
                        tracing::info!(sensitivity = next, "mouse sensitivity increased");
                        return true;
                    }
                }
            }
            false
        }
        wm::WM_INPUT => {
            if !CAPTURED.load(Ordering::Relaxed) {
                return false;
            }
            let mut raw = std::mem::MaybeUninit::<RAWINPUT>::zeroed();
            let mut size = size_of::<RAWINPUT>() as u32;
            let got = unsafe {
                GetRawInputData(
                    lparam as HRAWINPUT,
                    RID_INPUT,
                    raw.as_mut_ptr().cast(),
                    &mut size,
                    size_of::<RAWINPUTHEADER>() as u32,
                )
            };
            if got != u32::MAX {
                let raw = unsafe { raw.assume_init() };
                if raw.header.dwType == RIM_TYPEMOUSE as u32 {
                    let m = unsafe { raw.data.mouse };
                    if (m.usFlags & 1) == 0 {
                        // Relative motion
                        if m.lLastX
                            .unsigned_abs()
                            .saturating_add(m.lLastY.unsigned_abs())
                            >= 4
                        {
                            super::note_kbm_activity();
                        }
                        RAW_DX.fetch_add(m.lLastX, Ordering::Relaxed);
                        RAW_DY.fetch_add(m.lLastY, Ordering::Relaxed);
                        if m.lLastX != 0 || m.lLastY != 0 {
                            crate::vehicle::note_mouse_motion();
                        }
                        // The direct camera's share (LARP_MOUSE_CAMERA=direct; nothing otherwise).
                        if !RIGHT_STICK_MOUSE_ACTIVE.load(Ordering::Relaxed) {
                            crate::mousehook::add_motion(m.lLastX, m.lLastY);
                        }
                    }
                }
            }
            false
        }
        _ => false,
    }
}

struct LookFilter {
    vx: f32,
    vy: f32,
    last: Option<Instant>,
    last_motion: Option<Instant>,
}

static LOOK_FILTER: Mutex<LookFilter> = Mutex::new(LookFilter {
    vx: 0.0,
    vy: 0.0,
    last: None,
    last_motion: None,
});

/// Converts raw mouse counts into a responsive right-stick vector using Darner's
/// velocity-filtered radial deadzone-clear curve (`0.24 + 0.76 * len.min(1.0)`).
/// Clearing the game's ~0.24 right-stick deadzone radially preserves exact aim
/// direction while keeping slow and fast mouse sweeps responsive (Issues #11, #30).
fn smooth_mouse_stick(dx: f32, dy: f32, sens: f32, invert_y: bool) -> (f32, f32) {
    let now = Instant::now();
    let (vx, vy) = {
        let mut f = LOOK_FILTER.lock().unwrap_or_else(|e| e.into_inner());
        let dt = f
            .last
            .replace(now)
            .map(|t| now.duration_since(t).as_secs_f32())
            .unwrap_or(0.004)
            .clamp(0.001, 0.05);
        if dx != 0.0 || dy != 0.0 {
            f.last_motion = Some(now);
        }
        if f.last_motion
            .is_none_or(|t| now.duration_since(t).as_millis() >= 40)
        {
            f.vx = 0.0;
            f.vy = 0.0;
            return (0.0, 0.0);
        }
        // Exponential smoothing (~20 ms tau, matching Darner's mnk.rs)
        let weight = 1.0 - (-dt / 0.020).exp();
        // Scale so `sensitivity = 1.0` maps ~800 counts/sec to full stick deflection
        // (responsive PC-like feel; scales linearly with `sensitivity` in controls.ini).
        let scale = sens * 0.00125 / dt;
        let y_sign = if invert_y { 1.0 } else { -1.0 };
        let target_x = dx * scale;
        let target_y = dy * y_sign * scale;
        f.vx += weight * (target_x - f.vx);
        f.vy += weight * (target_y - f.vy);
        (f.vx, f.vy)
    };

    let length = vx.hypot(vy);
    if length <= 0.001 {
        return (0.0, 0.0);
    }
    // Darner radial deadzone clear (0.24 floor, linear to 1.0) preserving exact angle.
    let gain = (0.24 + 0.76 * length.min(1.0)) / length;
    ((vx * gain).clamp(-1.0, 1.0), (vy * gain).clamp(-1.0, 1.0))
}

/// Whether a Windows Alt system chord (`Alt+Enter`, `Alt+Tab`, `Alt+F4`) is
/// currently held, so those keys do not leak into gameplay bindings or stick drags.
fn is_alt_system_chord(keys: &[KeyState]) -> bool {
    key_held(keys, 0x12) && (key_held(keys, 0x0D) || key_held(keys, 0x09) || key_held(keys, 0x73))
}

fn bound_vk_held(keys: &[KeyState], mb: u32, vk: u8) -> bool {
    if matches!(vk, 0x09 | 0x0D | 0x12 | 0x73 | 0xA4 | 0xA5) && is_alt_system_chord(keys) {
        return false;
    }
    match vk {
        0x01 => mb & MB_LEFT != 0,
        0x02 => mb & MB_RIGHT != 0,
        0x04 => mb & MB_MIDDLE != 0,
        0x05 => mb & MB_X1 != 0,
        0x06 => mb & MB_X2 != 0,
        _ => key_held(keys, vk),
    }
}

/// `F5` temporarily overrides `keyboard_driving` back to on-foot bindings
/// (useful in scripted vehicle seats where the game expects normal prompts).
static FORCE_ON_FOOT_MODE: AtomicBool = AtomicBool::new(false);

fn normalize_unit_circle(x: f32, y: f32) -> (f32, f32) {
    let len = x.hypot(y);
    if len > 1.0 {
        (x / len, y / len)
    } else {
        (x, y)
    }
}

fn pair_held(keys: &[KeyState], mb: u32, pair: &[u8]) -> bool {
    pair.iter().any(|&vk| bound_vk_held(keys, mb, vk))
}

fn buttons_from(active: &ActiveBindings<'_>, keys: &[KeyState], mb: u32) -> u32 {
    active
        .buttons
        .iter()
        .filter(|(vk, _)| {
            !matches!(*vk, 0x01 | 0x02 | 0x04 | 0x05 | 0x06)
                || !active.movement.iter().any(|movement| movement.contains(vk))
        })
        .filter(|(vk, _)| bound_vk_held(keys, mb, *vk))
        .fold(0, |all, (_, bit)| all | bit)
}

#[cfg(test)]
fn eval_buttons(
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    seat: crate::vehicle::Seat,
    _cinematic: bool,
    _direct_active: bool,
    radial: bool,
) -> u32 {
    keyboard_pad(cfg, keys, mb, seat, false, radial).buttons
}

/// Pure keyboard/mouse-button output, shared by runtime and regression tests.
/// Cinematic mode and wheels do not merge extra bindings into native buttons.
fn camera_key_available(
    cfg: &Bindings,
    seat: crate::vehicle::Seat,
    frontend: bool,
    vk: u8,
) -> bool {
    const NAVIGATION: u32 = MENU | VIEW | UP | DOWN | LEFT | RIGHT;
    frontend
        || seat != crate::vehicle::Seat::AircraftPilot
        || (!cfg
            .aircraft
            .buttons
            .iter()
            .any(|&(key, bit)| key == vk && bit & NAVIGATION == 0)
            && !cfg
                .aircraft
                .triggers
                .iter()
                .chain(cfg.aircraft.movement.iter())
                .any(|keys| keys.contains(&vk)))
}

#[cfg(test)]
fn keyboard_pad(
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
    radial: bool,
) -> PadState {
    keyboard_pad_for_camera(cfg, keys, mb, seat, frontend, radial, false)
}

fn keyboard_pad_for_camera(
    cfg: &Bindings,
    keys: &[KeyState],
    mb: u32,
    seat: crate::vehicle::Seat,
    frontend: bool,
    radial: bool,
    non_gameplay: bool,
) -> PadState {
    let filtered = if frontend {
        keys.to_vec()
    } else {
        extended::filtered_keys(cfg, keys)
    };
    let keys = filtered.as_slice();
    let mb = if frontend {
        mb
    } else {
        extended::filtered_buttons(cfg, mb)
    };
    let mut active = active_bindings(cfg, seat, frontend);
    let driving = matches!(
        seat,
        crate::vehicle::Seat::Driver
            | crate::vehicle::Seat::BoatDriver
            | crate::vehicle::Seat::BicycleRider
            | crate::vehicle::Seat::AircraftPilot
    );
    // Wheel context overrides only the configured next-panel keys. Releasing
    // the wheel immediately returns to the independent vehicle action map.
    let wheel = !frontend
        && driving
        && (radial
            || active
                .buttons
                .iter()
                .any(|&(vk, bit)| bit == LEFT_SHOULDER && bound_vk_held(keys, mb, vk)));
    let replacement: Vec<(u8, u32)> = if wheel {
        cfg.wheel_next
            .iter()
            .map(|&vk| (vk, RIGHT_SHOULDER))
            .collect()
    } else if !frontend && driving && non_gameplay {
        cfg.non_gameplay.clone()
    } else {
        Vec::new()
    };
    let claimed = |vk: u8| replacement.iter().any(|&(key, _)| key == vk);
    let buttons: Vec<(u8, u32)> = active
        .buttons
        .iter()
        .copied()
        .filter(|&(vk, _)| !claimed(vk))
        .chain(replacement.iter().copied())
        .collect();
    let movement = active.movement.map(|pair| {
        pair.iter()
            .copied()
            .filter(|&vk| !claimed(vk))
            .collect::<Vec<_>>()
    });
    active.buttons = &buttons;
    active.movement = [&movement[0], &movement[1], &movement[2], &movement[3]];
    let on = |pair: &[u8]| {
        f32::from(
            pair.iter()
                .any(|&vk| !claimed(vk) && bound_vk_held(keys, mb, vk)),
        )
    };
    let buttons = buttons_from(&active, keys, mb);
    let movement = if radial
        && !frontend
        && matches!(
            seat,
            crate::vehicle::Seat::Driver
                | crate::vehicle::Seat::BoatDriver
                | crate::vehicle::Seat::AircraftPilot
                | crate::vehicle::Seat::BicycleRider
        ) {
        (0.0, 0.0)
    } else {
        (
            on(active.movement[3]) - on(active.movement[2]),
            on(active.movement[0]) - on(active.movement[1]),
        )
    };
    let movement = if !frontend
        && matches!(
            seat,
            crate::vehicle::Seat::None | crate::vehicle::Seat::Passenger
        )
        && pair_held(keys, mb, &cfg.extra.walk)
    {
        let (x, y) = normalize_unit_circle(movement.0, movement.1);
        (x * cfg.extra.walk_scale, y * cfg.extra.walk_scale)
    } else {
        movement
    };
    let look = |pair: &[u8]| {
        f32::from(pair.iter().any(|&vk| {
            camera_key_available(cfg, seat, frontend, vk) && bound_vk_held(keys, mb, vk)
        }))
    };
    let camera = normalize_unit_circle(
        look(&cfg.look_right) - look(&cfg.look_left),
        look(&cfg.look_up) - look(&cfg.look_down),
    );
    let (left, right) = if active.movement_on_right {
        (camera, movement)
    } else {
        (movement, camera)
    };
    PadState {
        buttons,
        left_trigger: on(active.triggers[0]),
        right_trigger: on(active.triggers[1]),
        left_x: left.0,
        left_y: left.1,
        right_x: right.0,
        right_y: right.1,
    }
}

/// Builds a `PadState` from PC Mouse & Keyboard when `LARP_CONTROLS=mnk` or mouse is captured.
pub(super) fn mnk_pad(keys: &[KeyState]) -> PadState {
    let cfg = load_config();

    let direct_active = crate::mousehook::active();
    let captured = CAPTURED.load(Ordering::Relaxed);
    MAP_OPEN_HINT.store(crate::mapmouse::is_map_active(), Ordering::Relaxed);
    LAST_MAP_POLL_US.store(super::now(), Ordering::Release);
    // Keep the OS cursor visible only while an optional panel owns the mouse;
    // restore the game's normal hide-on-client behaviour when it closes.
    crate::modules::lifecycle::set_panel_pointer(larp_trainer::panel_mouse::active());
    let wheel_open = crate::mousehook::refresh_radial_wheel_cache();

    let mb = polled_mouse_buttons(captured);

    let wheel = WHEEL_QUEUE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .poll(Instant::now());
    let mut held = keys.to_vec();
    if let Some(step) = wheel {
        held.push(KeyState {
            virtual_key: if step > 0 { 0x0A } else { 0x0B },
            ..KeyState::default()
        });
    }
    let keys = held.as_slice();
    semantic::publish(&cfg, keys, mb);
    // Right-Stick mouse hold (default Alt) for carjacking / lockpicking / fishing
    // under `LARP_MOUSE_CAMERA=direct`: temporarily pauses direct camera look and
    // steers the 360-degree analog right stick directly with the mouse.
    let alt_chord = is_alt_system_chord(keys);
    let drag_allowed = captured
        && !CAPTURE_SUSPENDED.load(Ordering::Relaxed)
        && !REBIND_CAPTURING.load(Ordering::Relaxed)
        && !super::pad_last_active()
        && !crate::vehicle::frontend_active()
        && !crate::mapmouse::is_map_active()
        && !wheel_open
        && !alt_chord;
    let dragging = drag_allowed
        && (pair_held(keys, mb, &cfg.extra.left_drag)
            || pair_held(keys, mb, &cfg.extra.right_drag));
    // Right-Stick mouse / puzzle drag yield to Windows Alt system chords
    // (`Alt+Enter`, `Alt+Tab`, `Alt+F4`) so those keys do not steer the pad (#4568).
    let rs_mouse_held =
        direct_active && drag_allowed && pair_held(keys, mb, &cfg.right_stick_mouse_vk);
    let was_rs_mouse = RIGHT_STICK_MOUSE_ACTIVE.swap(rs_mouse_held || dragging, Ordering::Relaxed);
    if (rs_mouse_held || dragging) != was_rs_mouse {
        crate::mousehook::clear_motion();
    }

    let seat = active_seat();
    let frontend = crate::vehicle::frontend_active();
    let mut pad = keyboard_pad_for_camera(
        &cfg,
        keys,
        mb,
        seat,
        frontend,
        wheel_open,
        crate::vehicle::is_cinematic_camera_active(),
    );
    let left_handed = active_bindings(&cfg, seat, frontend).movement_on_right;

    // The world map's clicks (`crate::mapmouse`): short presses of A, B, X,
    // LB, RB and the triggers.
    let map = crate::mapmouse::pad();
    for (pressed, bit) in [
        (map.a, A),
        (map.b, B),
        (map.x, X),
        (map.left_shoulder, LEFT_SHOULDER),
        (map.right_shoulder, RIGHT_SHOULDER),
    ] {
        if pressed {
            pad.buttons |= bit;
        }
    }
    if map.left_trigger {
        pad.left_trigger = 1.0;
    }
    if map.right_trigger {
        pad.right_trigger = 1.0;
    }

    let dx = RAW_DX.swap(0, Ordering::Relaxed) as f32;
    let dy = RAW_DY.swap(0, Ordering::Relaxed) as f32;
    let sens = extended::aim_sensitivity(&cfg, keys, mb, seat, frontend);
    // With the direct camera (LARP_MOUSE_CAMERA=direct) live, the mouse turns the camera
    // itself (`mousehook`), not the stick; in menus, the map, the weapon wheel, and while
    // holding `right_stick_mouse` (Alt) for minigames it stays here.
    let (rx, ry) = if dragging
        || was_rs_mouse && !rs_mouse_held
        || !rs_mouse_held && crate::mousehook::camera_live()
    {
        (0.0, 0.0)
    } else if crate::mapmouse::wheel_only() && MAP_OPEN_HINT.load(Ordering::Relaxed) {
        // On the map with `LARP_MAP_MOUSE=wheel` the mouse moves nothing.
        (0.0, 0.0)
    } else {
        smooth_mouse_stick(dx, dy, sens, INVERT_Y.load(Ordering::Relaxed))
    };

    // Mouse motion takes priority over the configured camera keys for this sample.
    // With no mouse motion, keyboard_pad already supplies the camera directions.
    if rx != 0.0 || ry != 0.0 {
        if left_handed {
            pad.left_x = rx;
            pad.left_y = ry;
        } else {
            pad.right_x = rx;
            pad.right_y = ry;
        }
    }
    extended::apply_drag(
        &mut pad,
        &cfg,
        keys,
        mb,
        if dragging { dx } else { 0.0 },
        if dragging { dy } else { 0.0 },
        drag_allowed,
        seat as u8,
    );
    pad
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse_up_for_test(bit: u32) {
        MOUSE_BUTTONS.fetch_and(!bit, Ordering::Relaxed);
    }

    #[test]
    fn right_stick_aliases_configure_look_bindings() {
        let entries = parse_ini_text(
            "right_stick_up=U\nright_stick_down=N\nright_stick_left=H\nright_stick_right=K\n",
        );
        assert_eq!(
            control_keys(&entries, "look_up", ControllerLayout::Default),
            vec![b'U']
        );
        assert_eq!(
            control_keys(&entries, "look_down", ControllerLayout::Default),
            vec![b'N']
        );
        assert_eq!(
            control_keys(&entries, "look_left", ControllerLayout::Default),
            vec![b'H']
        );
        assert_eq!(
            control_keys(&entries, "look_right", ControllerLayout::Default),
            vec![b'K']
        );
    }

    #[test]
    fn one_click_is_one_press_to_the_polls_in_every_order() {
        let _guard = MOUSE_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let saved = MOUSE_BUTTONS.swap(0, Ordering::Relaxed);
        let poll = || polled_mouse_buttons(true) & MB_LEFT != 0;
        // Poll, down, poll (held), poll (held), up, poll.
        let mut polls = vec![poll()];
        mouse_down(MB_LEFT);
        polls.push(poll());
        polls.push(poll());
        mouse_up_for_test(MB_LEFT);
        polls.push(poll());
        assert_eq!(polls, [false, true, true, false]);
        // Down and up both between two polls (a burst after a hitch).
        mouse_down(MB_LEFT);
        mouse_up_for_test(MB_LEFT);
        assert_eq!([poll(), poll()], [true, false]);
        // Not captured: the press is dropped, not kept for a later poll.
        mouse_down(MB_LEFT);
        mouse_up_for_test(MB_LEFT);
        assert_eq!(polled_mouse_buttons(false), 0);
        assert!(!poll());
        MOUSE_BUTTONS.store(saved, Ordering::Relaxed);
    }

    #[test]
    fn a_down_racing_a_poll_is_one_press() {
        let _guard = MOUSE_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let saved = MOUSE_BUTTONS.swap(0, Ordering::Relaxed);
        // Interleave downs and polls on one word so a down cannot sit
        // unseen between a load of held and a clear of presses.
        for _ in 0..64 {
            mouse_down(MB_LEFT);
            assert_eq!(polled_mouse_buttons(true) & MB_LEFT, MB_LEFT);
            mouse_up_for_test(MB_LEFT);
            assert_eq!(polled_mouse_buttons(true) & MB_LEFT, 0);
        }
        MOUSE_BUTTONS.store(saved, Ordering::Relaxed);
    }

    #[test]
    fn regression_vehicle_fire_has_no_hidden_on_foot_cover_key() {
        let cfg = build_bindings(&parse_ini_text("cover=G, H\nvehicle_fire=Mouse1, Mouse4\n"));
        assert_eq!(
            eval_buttons(
                &cfg,
                &[ks(b'G')],
                0,
                crate::vehicle::Seat::Driver,
                false,
                false,
                false
            ) & RIGHT_SHOULDER,
            0
        );
        assert_ne!(
            eval_buttons(
                &cfg,
                &[],
                MB_LEFT,
                crate::vehicle::Seat::Driver,
                false,
                false,
                false
            ) & RIGHT_SHOULDER,
            0
        );
    }

    /// A controls.ini in UTF-16 (PowerShell 5's `>` and `Out-File`, Notepad's
    /// "Unicode") or in a code page (an accented comment saved as ANSI) is
    /// read, not skipped as if there were none.
    #[test]
    fn a_controls_ini_that_is_not_utf8_is_read() {
        let dir = std::env::temp_dir().join(format!("larp-controls-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let text = "jump = E\r\nsensitivity = 2\r\n";
        let mut le = vec![0xFF, 0xFE];
        le.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        let mut be = vec![0xFE, 0xFF];
        be.extend(text.encode_utf16().flat_map(u16::to_be_bytes));
        let ansi = b"; touche \xE9\r\njump = E\r\nsensitivity = 2\r\n".to_vec();
        for (name, bytes) in [("le.ini", le), ("be.ini", be), ("ansi.ini", ansi)] {
            let path = dir.join(name);
            std::fs::write(&path, bytes).expect("the file written");
            let map = parse_ini_text(&read_controls(&path).unwrap_or_default());
            let value = |key: &str| map.get(key).cloned();
            assert_eq!(value("jump").as_deref(), Some("E"), "{name}");
            assert_eq!(value("sensitivity").as_deref(), Some("2"), "{name}");
        }
        assert_eq!(read_controls(&dir.join("missing.ini")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn editing_utf16_controls_preserves_other_bindings_and_comments() {
        let dir = std::env::temp_dir().join(format!("zlarp-controls-edit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("controls.ini");
        let text =
            "; custom bindings\r\njump = E\r\nsensitivity = 2\r\nunknown_custom_key = keep\r\n";
        let mut bytes = vec![0xff, 0xfe];
        bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&path, bytes).unwrap();
        let original = editable_controls(&path).unwrap().unwrap();
        let edited = upsert_ini_key(&original, "sensitivity", &["mouse_sensitivity"], "3");
        save_atomic(&path, &edited).unwrap();
        let saved = editable_controls(&path).unwrap().unwrap();
        let entries = parse_ini_text(&saved);
        assert_eq!(entries["jump"], "E");
        assert_eq!(entries["sensitivity"], "3");
        assert_eq!(entries["unknown_custom_key"], "keep");
        assert!(saved.contains("; custom bindings"));
        // A path that exists but cannot be read as a file is never treated as missing.
        assert!(editable_controls(&dir).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn regression_behavior_has_at_most_two_distinct_keys() {
        let cfg = build_bindings(&parse_ini_text("jump = G, G, H, J\n"));
        let keys: Vec<_> = cfg
            .buttons
            .iter()
            .filter(|(_, bit)| *bit == A)
            .map(|(vk, _)| *vk)
            .collect();
        assert_eq!(keys, vec![b'G', b'H']);
    }

    #[test]
    fn regression_clearing_dpad_and_mouse_actions_removes_hidden_keys() {
        let cfg = build_bindings(&parse_ini_text("dpad_up = none\nweapon_wheel = none\n"));
        assert_eq!(
            eval_buttons(
                &cfg,
                &[ks(b'1')],
                MB_X1,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            0
        );
    }

    #[test]
    fn semantic_actions_follow_the_selected_native_layout() {
        for (layout, sprint, jump, crouch) in [
            ("default", LEFT_STICK, A, B),
            ("classic", A, X, LEFT_STICK),
            ("left_handed", RIGHT_STICK, A, B),
        ] {
            let cfg = build_bindings(&HashMap::from([(
                "controller_layout".into(),
                layout.into(),
            )]));
            for (vk, expected) in [(0x10, sprint), (0x20, jump), (0x11, crouch)] {
                let pressed = eval_buttons(
                    &cfg,
                    &[KeyState {
                        virtual_key: vk,
                        ..Default::default()
                    }],
                    0,
                    crate::vehicle::Seat::None,
                    false,
                    false,
                    false,
                );
                assert_eq!(pressed, expected, "{layout}: {vk:#x}");
            }
        }
    }

    #[test]
    fn prompts_follow_layout_rebind_unbind_and_frontend_confirmation() {
        use larp_core::pad::PadControl as C;
        let icon = |control| {
            (0..100)
                .find(|&n| larp_game::prompts::keycap_controls(n) == Some(&[control][..]))
                .unwrap()
        };
        let cap = |vk| larp_game::prompts::palette_icon_for_vk(vk);
        for (name, sprint, jump, crouch) in [
            ("default", C::LeftStick, C::A, C::B),
            ("classic", C::A, C::X, C::LeftStick),
            ("left_handed", C::RightStick, C::A, C::B),
        ] {
            let mut entries = parse_ini_text(&format!("controller_layout={name}\n"));
            let cfg = build_bindings(&entries);
            assert_eq!(icon_for_bindings(&cfg, icon(sprint)), cap(0x10));
            assert_eq!(icon_for_bindings(&cfg, icon(jump)), cap(0x20));
            assert_eq!(icon_for_bindings(&cfg, icon(crouch)), cap(0x11));
            assert_eq!(
                icon_for_bindings_in_context(&cfg, icon(C::A), true),
                cap(0x0D)
            );
            assert_eq!(
                icon_for_bindings_in_context(&cfg, icon(C::B), true),
                cap(0x08)
            );
            assert_eq!(
                icon_for_bindings_in_context(&cfg, icon(C::LeftStickUp), true),
                cap(b'W')
            );
            assert_eq!(
                eval_buttons(
                    &cfg,
                    &[],
                    MB_MIDDLE,
                    crate::vehicle::Seat::None,
                    false,
                    false,
                    false
                ),
                cfg.layout.action("look_behind")
            );
            assert_eq!(
                eval_buttons(
                    &cfg,
                    &[],
                    MB_X1,
                    crate::vehicle::Seat::None,
                    false,
                    false,
                    false
                ),
                cfg.layout.action("weapon_wheel")
            );
            assert_eq!(
                eval_buttons(
                    &cfg,
                    &[],
                    MB_X2,
                    crate::vehicle::Seat::None,
                    false,
                    false,
                    false
                ),
                cfg.layout.action("cover")
            );
            entries.insert("jump".into(), "Mouse4".into());
            assert_eq!(
                icon_for_bindings(&build_bindings(&entries), icon(jump)),
                cap(0x05)
            );
        }
        let cfg = build_bindings(&parse_ini_text("jump=none\nconfirm=none\naim_key=none\n"));
        assert_eq!(icon_for_bindings(&cfg, icon(C::A)), None);
        assert_eq!(icon_for_bindings(&cfg, icon(C::LeftTrigger)), None);
    }

    #[test]
    fn inward_sticks_use_two_independent_directions_and_follow_rebinding() {
        use crate::vehicle::Seat;
        let cap = |vk| larp_game::prompts::palette_icon_for_vk(vk);
        // The lock-opening gesture is LS right + RS left, not L3 + R3.
        for layout in ["default", "classic"] {
            let cfg = build_bindings(&parse_ini_text(&format!("controller_layout={layout}\n")));
            let pad = keyboard_pad(&cfg, &[ks(b'D'), ks(b'J')], 0, Seat::None, false, false);
            assert_eq!(
                (pad.left_x, pad.right_x, pad.left_y, pad.right_y),
                (1.0, -1.0, 0.0, 0.0)
            );
            assert_eq!(pad.buttons & (LEFT_STICK | RIGHT_STICK), 0);
            assert_eq!(icon_for_bindings(&cfg, 15), cap(b'D'));
            assert_eq!(icon_for_bindings(&cfg, 23), cap(b'J'));
        }
        let cfg = build_bindings(&parse_ini_text("move_right=G,H\nlook_left=U,O\n"));
        assert_eq!(icon_for_bindings(&cfg, 15), cap(b'G'));
        assert_eq!(icon_for_bindings(&cfg, 23), cap(b'U'));
        for keys in [[b'G', b'U'], [b'H', b'O']] {
            let pad = keyboard_pad(&cfg, &keys.map(ks), 0, Seat::None, false, false);
            assert_eq!((pad.left_x, pad.right_x), (1.0, -1.0));
        }
        let pad = keyboard_pad(&cfg, &[ks(b'D'), ks(b'J')], 0, Seat::None, false, false);
        assert_eq!((pad.left_x, pad.right_x), (0.0, 0.0));
        let cfg = build_bindings(&parse_ini_text("move_right=G\nlook_left=G\n"));
        let pad = keyboard_pad(&cfg, &[ks(b'G')], 0, Seat::None, false, false);
        assert_eq!((pad.left_x, pad.right_x), (1.0, -1.0));
        assert_eq!(icon_for_bindings(&cfg, 15), cap(b'G'));
        assert_eq!(icon_for_bindings(&cfg, 23), cap(b'G'));
        let cfg = build_bindings(&parse_ini_text("controller_layout=left_handed\n"));
        let pad = keyboard_pad(&cfg, &[ks(b'L'), ks(b'A')], 0, Seat::None, false, false);
        assert_eq!((pad.left_x, pad.right_x), (1.0, -1.0));
        assert_eq!(icon_for_bindings(&cfg, 15), cap(b'L'));
        assert_eq!(icon_for_bindings(&cfg, 23), cap(b'A'));
    }

    #[test]
    fn menu_capture_requires_observed_open_and_respects_local_routing() {
        let ready = |state| restore_menu_capture(state, false, true, false, false);
        assert!(!ready(MENU_CAP_IDLE)); // F6/manual release before opening
        assert!(!ready(MENU_CAP_PENDING)); // mouse packet before the poll opens F10
        let opened = observed_menu_capture(MENU_CAP_PENDING, false, true);
        assert!(!restore_menu_capture(opened, true, true, false, false));
        assert!(ready(opened)); // closed by keyboard, mouse or controller
        assert_eq!(
            observed_menu_capture(MENU_CAP_IDLE, true, true),
            MENU_CAP_OPEN
        );
        assert_eq!(
            observed_menu_capture(MENU_CAP_IDLE, false, true),
            MENU_CAP_IDLE
        );
        assert!(!restore_menu_capture(opened, false, false, false, false));
        assert!(!restore_menu_capture(opened, false, true, true, false));
        assert!(!restore_menu_capture(opened, false, true, false, true));
        assert!(!ready(MENU_CAP_IDLE)); // focus loss or F6 cancels the handoff
    }

    #[test]
    fn helper_windows_cannot_replace_or_release_the_input_owner() {
        assert!(accepts_window_message(0, 1, 1, false));
        assert!(!accepts_window_message(1, 2, 1, false));
        assert!(!accepts_window_message(1, 2, 2, true));
        // The owner still receives focus-loss/destruction after foreground changes.
        assert!(accepts_window_message(1, 1, 2, true));
        assert!(accepts_window_message(1, 2, 2, false));
        assert!(!accepts_window_message(0, 0, 0, false));
    }

    #[cfg(windows)]
    #[test]
    fn releasing_an_already_released_cursor_discards_unread_input() {
        assert!(!mouse_captured());
        MOUSE_BUTTONS.store(MB_LEFT | MB_RIGHT, Ordering::Relaxed);
        RAW_DX.store(200, Ordering::Relaxed);
        RAW_DY.store(-100, Ordering::Relaxed);
        RIGHT_STICK_MOUSE_ACTIVE.store(true, Ordering::Relaxed);
        WHEEL_QUEUE.lock().unwrap().scroll(120);
        set_capture(std::ptr::null_mut(), false);
        assert_eq!(MOUSE_BUTTONS.load(Ordering::Relaxed), 0);
        assert_eq!(RAW_DX.load(Ordering::Relaxed), 0);
        assert_eq!(RAW_DY.load(Ordering::Relaxed), 0);
        assert!(!right_stick_mouse_active());
        assert_eq!(WHEEL_QUEUE.lock().unwrap().poll(Instant::now()), None);
    }

    #[test]
    fn controls_search_deduplicates_windows_paths_and_finds_title_settings_sibling() {
        let paths = controls_candidates(
            [
                PathBuf::from("E:/Larp/controls.ini"),
                PathBuf::from("e:\\larp\\CONTROLS.ini"),
            ],
            Path::new("data/title/settings.ini"),
        );
        assert_eq!(
            paths,
            vec![
                PathBuf::from("E:/Larp/controls.ini"),
                PathBuf::from("data/title/controls.ini")
            ]
        );
    }

    #[test]
    fn effective_controls_skip_empty_duplicates_and_keep_bom_when_edited() {
        let text = "\u{FEFF}sensitivity=2\ninvert_y=1\nINVERT_Y=0\nwheel_invert=1\nwheel_invert=\n";
        let entries = parse_ini_text(text);
        assert_eq!(entries["sensitivity"], "2");
        assert_eq!(entries["invert_y"], "0");
        assert_eq!(entries["wheel_invert"], "1");
        let after = upsert_ini_key(text, "sensitivity", &["mouse_sensitivity"], "3");
        assert!(after.starts_with("\u{FEFF}sensitivity = 3\n"));
        assert_eq!(after.matches("sensitivity").count(), 1);
        assert_eq!(parse_ini_text(&after)["sensitivity"], "3");
    }

    #[test]
    fn alternative_movement_and_flight_claims_match_runtime_and_prompts() {
        use crate::vehicle::Seat;
        use larp_core::pad::PadControl as C;
        let cfg = build_bindings(&parse_ini_text(
            "move_up=W,Up\naircraft_pitch_forward=I,Num8\nlook_up=I,Up\n",
        ));
        assert_eq!(
            keyboard_pad(&cfg, &[ks(0x26)], 0, Seat::None, false, false).left_y,
            1.0
        );
        let on_foot = bound_keys_in_context(&cfg, Seat::None, false);
        assert_eq!(keys_of(&on_foot, C::LeftStickUp), vec![b'W', 0x26]);
        let flying = keyboard_pad(
            &cfg,
            &[ks(b'I')],
            MB_LEFT,
            Seat::AircraftPilot,
            false,
            false,
        );
        assert_eq!(flying.left_y, 1.0);
        assert_eq!(flying.right_y, 0.0);
        assert_eq!(
            flying.right_trigger, 0.0,
            "aircraft fire must not accelerate"
        );
        assert_ne!(flying.buttons & RIGHT_SHOULDER, 0);
        let prompts = bound_keys_in_context(&cfg, Seat::AircraftPilot, false);
        assert_eq!(keys_of(&prompts, C::RightStickUp), vec![0x26]);
        assert_eq!(
            keyboard_pad(&cfg, &[ks(b'I')], 0, Seat::None, false, false).right_y,
            1.0
        );
        assert_eq!(
            keyboard_pad(&cfg, &[], 0, Seat::AircraftPilot, false, false).left_y,
            0.0
        );
    }

    fn ks(vk: u8) -> KeyState {
        KeyState {
            virtual_key: vk,
            ..Default::default()
        }
    }

    #[test]
    fn ini_parses_with_utf8_bom_comments_and_sections() {
        let raw = "\u{FEFF}sensitivity = 2.5 ; fast\r\n[Controls]\r\njump = E # remap jump\r\nsprint = LSHIFT\r\n";
        let map = parse_ini_text(raw);
        assert_eq!(map.get("sensitivity").map(String::as_str), Some("2.5"));
        assert_eq!(map.get("jump").map(String::as_str), Some("E"));
        assert_eq!(map.get("sprint").map(String::as_str), Some("LSHIFT"));
    }

    #[test]
    fn modifier_vks_match_left_and_right_host_keys() {
        // Host reports VK_LSHIFT (0xA0), VK_RCONTROL (0xA3), VK_LMENU (0xA4)
        let keys = [ks(0xA0), ks(0xA3), ks(0xA4)];
        assert!(key_held(&keys, 0x10), "generic SHIFT must match VK_LSHIFT");
        assert!(
            key_held(&keys, 0xA0),
            "explicit LSHIFT must match VK_LSHIFT"
        );
        assert!(
            !key_held(&keys, 0xA1),
            "explicit RSHIFT must not match VK_LSHIFT"
        );
        assert!(key_held(&keys, 0x11), "generic CTRL must match VK_RCONTROL");
        assert!(key_held(&keys, 0x12), "generic ALT must match VK_LMENU");
    }

    fn default_bindings() -> Bindings {
        build_bindings(&parse_ini_text(
            "controller_layout=classic\nfocus=CapsLock\ndpad_right=E,Right\n",
        ))
    }

    fn keys_of(
        bound: &[(larp_core::pad::PadControl, Vec<u8>)],
        control: larp_core::pad::PadControl,
    ) -> Vec<u8> {
        bound
            .iter()
            .find(|(c, _)| *c == control)
            .map(|(_, keys)| keys.clone())
            .unwrap_or_default()
    }

    #[test]
    fn prompts_get_the_keys_that_drive_each_control() {
        use larp_core::pad::PadControl as C;
        let bound = bound_keys_of(&default_bindings());
        // Issue #62: the prompts named the stand-in pad's keys (Y, X, C, F, ...)
        // while mouse & keyboard reads these.
        assert_eq!(keys_of(&bound, C::Y), vec![b'F']);
        assert_eq!(keys_of(&bound, C::X), vec![0x20]);
        assert_eq!(keys_of(&bound, C::A), vec![0x10]);
        assert_eq!(keys_of(&bound, C::Right), vec![b'E', 0x27]);
        assert_eq!(keys_of(&bound, C::LeftStick), vec![0x11]);
        assert_eq!(keys_of(&bound, C::RightStick), vec![b'C', 0x04]);
        assert_eq!(keys_of(&bound, C::LeftShoulder), vec![0x09, 0x05]);
        assert_eq!(keys_of(&bound, C::RightTrigger), vec![0x01, b'X']);
        assert_eq!(keys_of(&bound, C::LeftTrigger), vec![0x02, b'Z']);
        assert_eq!(keys_of(&bound, C::LeftStickUp), vec![b'W']);
        // Camera directions include the explicitly configured keyboard alternative.
        assert_eq!(keys_of(&bound, C::RightStickUp), vec![b'I']);
    }

    #[test]
    fn a_key_bound_twice_to_one_control_is_listed_once() {
        use larp_core::pad::PadControl as C;
        let mut cfg = default_bindings();
        cfg.buttons.push((b'F', Y));
        cfg.right_trigger_vk = vec![0x01];
        let bound = bound_keys_of(&cfg);
        assert_eq!(keys_of(&bound, C::Y), vec![b'F']);
        assert_eq!(keys_of(&bound, C::RightTrigger), vec![0x01]);
    }

    #[test]
    fn parse_vk_supports_extended_keys() {
        assert_eq!(parse_vk("SHIFT"), Some(0x10));
        assert_eq!(parse_vk("LSHIFT"), Some(0xA0));
        assert_eq!(parse_vk("RCTRL"), Some(0xA3));
        assert_eq!(parse_vk("F5"), Some(0x74));
        assert_eq!(parse_vk("NUM0"), Some(0x60));
        assert_eq!(parse_vk("0x45"), Some(0x45));
    }

    #[test]
    fn vk_name_round_trips_with_parse_vk() {
        for vk in [
            b'W', b'E', b'0', b'9', 0x20, 0x10, 0x11, 0x12, 0x09, 0x0D, 0x1B, 0x08, 0x25, 0x26,
            0x27, 0x28, 0x14, 0x2D, 0x2E, 0x24, 0x23, 0x21, 0x22, 0x70, 0x7B, 0x60, 0x69, 0xBD,
            0xBB, 0xBC, 0xBE, 0xBF, 0xBA, 0xDB, 0xDD, 0xDC, 0xC0, 0xDE,
        ] {
            let name = vk_name(vk);
            assert_eq!(
                parse_vk(&name),
                Some(vk),
                "round-trip failed for {vk:#x} ({name})"
            );
        }
    }

    #[test]
    fn upsert_ini_key_preserves_comments_and_deduplicates_aliases() {
        let raw = "# User comment\n[Controls]\na = Shift\nsensitivity = 1.5\njump = Space\n";
        let updated = upsert_ini_key(raw, "sprint", &["a"], "Ctrl");
        assert!(updated.contains("# User comment"));
        assert!(updated.contains("[Controls]"));
        assert!(updated.contains("sprint = Ctrl"));
        assert!(!updated.contains("a = Shift"));
        assert!(updated.contains("sensitivity = 1.5"));
        let parsed = parse_ini_text(&updated);
        assert_eq!(parsed.get("sprint").map(String::as_str), Some("Ctrl"));
        assert!(!parsed.contains_key("a"));
    }

    #[test]
    fn unbound_value_clears_control_binding() {
        let map = parse_ini_text("jump = none\nsprint = unbound\nshoot_key = none\n");
        let b = build_bindings(&map);
        assert!(!b.buttons.contains(&(0x20, A)));
        assert!(
            !b.buttons
                .iter()
                .any(|&(vk, bit)| bit == LEFT_STICK && vk == 0x10)
        );
        assert!(b.right_trigger_vk.is_empty());
    }

    #[test]
    fn legacy_combined_focus_does_not_add_hidden_stick_clicks() {
        let cfg = build_bindings(&parse_ini_text("focus=CapsLock\n"));
        assert_eq!(
            keyboard_pad(
                &cfg,
                &[ks(0x14)],
                0,
                crate::vehicle::Seat::None,
                false,
                false
            ),
            PadState::default()
        );
    }

    #[test]
    fn melee_alias_and_mouse_button_trigger_binds() {
        assert_eq!(parse_vk("Mouse1"), Some(0x01));
        assert_eq!(parse_vk("LMB"), Some(0x01));
        assert_eq!(parse_vk("Mouse2"), Some(0x02));
        assert_eq!(vk_name(0x01), "Mouse1");
        assert_eq!(vk_name(0x02), "Mouse2");
        // `melee = Mouse4`: Mouse4 presses X (melee), not the LB fallback.
        let map = parse_ini_text("melee = Mouse4\nweapon_wheel=none\n");
        let b = build_bindings(&map);
        assert_eq!(
            eval_buttons(
                &b,
                &[],
                MB_X1,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            X
        );
        // `rt = Mouse4`: Mouse4 is claimed by the trigger, no LB fallback.
        let map = parse_ini_text("rt = Mouse4\nweapon_wheel=none\n");
        let b = build_bindings(&map);
        assert_eq!(b.right_trigger_vk, vec![0x05]);
        assert_eq!(
            eval_buttons(
                &b,
                &[],
                MB_X1,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            0
        );
    }

    #[test]
    fn melee_binds_alongside_jump_as_in_the_example_and_f10_files() {
        // docs/controls.example.ini and F10's own file both have `jump = SPACE`;
        // uncommenting `melee = Mouse4` there must still bind Mouse4 to X.
        let map = parse_ini_text("jump = SPACE\nmelee = Mouse4\nweapon_wheel=none\n");
        let b = build_bindings(&map);
        assert_eq!(
            eval_buttons(
                &b,
                &[],
                MB_X1,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            X,
            "Mouse4 presses X, not LB"
        );
        assert_eq!(
            eval_buttons(
                &b,
                &[ks(0x20)],
                0,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            A,
            "Space still jumps"
        );
        // An unbound jump leaves melee's own key working.
        let b = build_bindings(&parse_ini_text(
            "jump = none\nmelee = Mouse4\nweapon_wheel=none\n",
        ));
        assert_eq!(
            eval_buttons(
                &b,
                &[],
                MB_X1,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            X
        );
        assert_eq!(
            eval_buttons(
                &b,
                &[ks(0x20)],
                0,
                crate::vehicle::Seat::None,
                false,
                false,
                false
            ),
            0
        );
    }

    #[test]
    fn keyboard_driving_reads_triggers_bound_to_mouse_buttons() {
        let cfg = build_bindings(&parse_ini_text(
            "accelerate=Mouse4\nbrake=Mouse5\nvehicle_equipment=none\n",
        ));
        for (mb, expected) in [
            (MB_X1, (0.0, 1.0)),
            (MB_X2, (1.0, 0.0)),
            (MB_X1 | MB_X2, (1.0, 1.0)),
        ] {
            let pad = keyboard_pad(&cfg, &[], mb, crate::vehicle::Seat::Driver, false, false);
            assert_eq!((pad.left_trigger, pad.right_trigger), expected);
            assert_eq!(pad.buttons, 0);
        }
    }

    #[test]
    fn mouse_button_bound_as_movement_does_not_emit_its_default_button() {
        use crate::vehicle::Seat;
        use larp_core::pad::PadControl as C;

        let cfg = build_bindings(&parse_ini_text("move_up=Mouse4\nenter_vehicle=Mouse4\n"));
        let pad = keyboard_pad(&cfg, &[], MB_X1, Seat::None, false, false);
        assert_eq!(pad.left_y, 1.0);
        assert_eq!(pad.buttons & Y, 0);

        let bound = bound_keys_in_context(&cfg, Seat::None, false);
        assert!(!keys_of(&bound, C::Y).contains(&0x05));
        assert!(keys_of(&bound, C::LeftStickUp).contains(&0x05));
    }

    #[test]
    fn vehicle_maps_replace_every_on_foot_channel() {
        use crate::vehicle::Seat;
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=classic\nvehicle_melee=G\n",
        ));
        assert_eq!(
            keyboard_pad(&cfg, &[ks(0x20)], 0, Seat::None, false, false).buttons,
            X
        );
        for seat in [Seat::Driver, Seat::BoatDriver] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(0x20)], 0, seat, false, false).buttons,
                A
            );
            assert_eq!(
                keyboard_pad(&cfg, &[ks(b'G')], 0, seat, false, false).buttons,
                X
            );
            let pad = keyboard_pad(
                &cfg,
                &[ks(b'W'), ks(0xA0)],
                MB_LEFT | MB_RIGHT,
                seat,
                false,
                false,
            );
            assert_eq!(
                (pad.buttons, pad.left_trigger, pad.right_trigger, pad.left_y),
                (RIGHT_SHOULDER, 0.0, 1.0, 1.0)
            );
        }
        let cfg = build_bindings(&parse_ini_text(
            "aircraft_yaw_left=none\naircraft_yaw_right=none\n",
        ));
        for vk in [b'Q', b'E', 0x20] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, Seat::AircraftPilot, false, false).buttons,
                0
            );
        }
        let pad = keyboard_pad(
            &cfg,
            &[ks(0x10), ks(b'W'), ks(b'A'), ks(b'Q'), ks(b'G')],
            MB_LEFT,
            Seat::AircraftPilot,
            false,
            false,
        );
        assert_eq!(
            (pad.buttons, pad.right_trigger, pad.left_x, pad.left_y),
            (RIGHT_SHOULDER | LEFT_STICK, 1.0, -1.0, 1.0)
        );
    }

    #[test]
    fn paused_control_diagram_uses_gameplay_keys_while_footer_uses_menu_keys() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{context::PromptContext, palette_icon_for_vk};
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=default\ncrouch=Ctrl\njump=Space\nsprint=Shift\ncancel=Backspace\nconfirm=Enter\n",
        ));
        // These are the physical IDs in the shipped control diagram. The
        // verified preview model (not the number alone) scopes them OnFoot.
        for (icon, token, vk) in [
            (31, b"~INPUT_31~".as_slice(), 0x11),
            (30, b"~INPUT_30~", 0x20),
            (16, b"~INPUT_16|PromptStyle=1~", 0x10),
        ] {
            assert_eq!(PromptContext::for_token(token), PromptContext::Automatic);
            assert_eq!(
                icon_for_prompt(&cfg, icon, Seat::None, PromptContext::OnFoot, true),
                palette_icon_for_vk(vk)
            );
        }
        assert_eq!(
            icon_for_prompt(&cfg, 17, Seat::None, PromptContext::OnFoot, true),
            Some(larp_game::prompts::PALETTE_ICON_WASD)
        );
        // Default preset B is rest/crouch and A is jump. A control diagram
        // describes these actions even while paused, including inside a car.
        for seat in [Seat::None, Seat::Driver] {
            for (icon, token, vk) in [
                (31, b"INPUT_DUCK".as_slice(), 0x11),
                (30, b"INPUT_JUMP", 0x20),
                (16, b"INPUT_SPRINT", 0x10),
                (31, b"INPUT_FRONTEND_CANCEL", 0x08),
                (30, b"INPUT_FRONTEND_ACCEPT", 0x0d),
            ] {
                assert_eq!(
                    icon_for_prompt(&cfg, icon, seat, PromptContext::for_token(token), true),
                    palette_icon_for_vk(vk)
                );
            }
        }
    }

    #[test]
    fn unowned_cached_icons_stay_stable_through_repeated_pause_transitions() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{
            context::{self, PromptContext},
            palette_icon_for_vk,
        };
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=default\ncrouch=Ctrl\njump=Space\ncancel=Backspace\nconfirm=Enter\n",
        ));
        assert_eq!(context::current(), PromptContext::Automatic);
        // Phone icons can be rebuilt while the pause menu is open. A physical
        // A/B number carries no menu ownership; pause state must not change it.
        for _ in 0..3 {
            for frontend in [false, true, false] {
                for (id, world) in [(30, 0x20), (31, 0x11)] {
                    assert_eq!(
                        scoped_prompt_icon(&cfg, id, Seat::None, frontend),
                        palette_icon_for_vk(world),
                        "icon {id}, frontend {frontend}"
                    );
                }
            }
        }
    }

    #[test]
    fn numeric_tokens_do_not_acquire_menu_ownership_from_pause_state() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{context, palette_icon_for_vk};
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=default\nconfirm=Enter\ncancel=Backspace\n",
        ));
        for (token, id, vk) in [
            (b"~INPUT_30~".as_slice(), 30, 0x20),
            (b"~INPUT_31|PromptStyle=1~", 31, 0x11),
        ] {
            context::push_token(token);
            let icon = scoped_prompt_icon(&cfg, id, Seat::None, true);
            context::pop();
            assert_eq!(icon, palette_icon_for_vk(vk));
        }
    }

    #[test]
    fn retained_world_prompt_does_not_inherit_pause_menu_keys() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{
            context::{self, PromptContext},
            palette_icon_for_vk,
        };
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=default\ncrouch=Ctrl\njump=Space\ncancel=Backspace\nconfirm=Enter\n",
        ));
        // Explicit gameplay/preview ownership remains valid while paused.
        // Unscoped calls retain gameplay semantics, tested separately above.
        for _ in 0..3 {
            for (id, world, menu) in [(30, 0x20, 0x0d), (31, 0x11, 0x08)] {
                assert_eq!(
                    icon_for_prompt(&cfg, id, Seat::None, PromptContext::Automatic, false),
                    palette_icon_for_vk(world)
                );
                assert_eq!(
                    icon_for_prompt(&cfg, id, Seat::None, PromptContext::Frontend, false),
                    palette_icon_for_vk(menu)
                );
                assert_eq!(
                    icon_for_prompt(&cfg, id, Seat::None, PromptContext::Gameplay, true),
                    palette_icon_for_vk(world)
                );
                assert_eq!(
                    icon_for_prompt(&cfg, id, Seat::None, PromptContext::OnFoot, true),
                    palette_icon_for_vk(world)
                );
                // Use the same TLS resolver as both native UI builder hooks.
                assert_eq!(
                    scoped_prompt_icon(&cfg, id, Seat::None, false),
                    palette_icon_for_vk(world)
                );
                let token = if id == 30 {
                    b"INPUT_FRONTEND_ACCEPT".as_slice()
                } else {
                    b"INPUT_FRONTEND_CANCEL"
                };
                context::push_token(token);
                let menu_icon = scoped_prompt_icon(&cfg, id, Seat::None, false);
                context::pop();
                assert_eq!(menu_icon, palette_icon_for_vk(menu));
                assert_eq!(
                    scoped_prompt_icon(&cfg, id, Seat::None, false),
                    palette_icon_for_vk(world)
                );
            }
        }
    }

    #[test]
    fn scoped_semantic_prompt_restores_world_binding_after_nested_frontend() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{
            context::{self, PromptContext},
            palette_icon_for_vk,
        };
        let cfg = build_bindings(&parse_ini_text(
            "crouch=G\ncancel=Backspace\ninteraction_cancel=Y\n",
        ));
        // The native diagram overrides token identity with OnFoot. A nested
        // menu token must not influence the outer action or a later icon.
        context::push_token(b"INPUT_DUCK");
        let before = scoped_prompt_icon(&cfg, 31, Seat::Driver, true);
        context::push_token(b"INPUT_FRONTEND_CANCEL");
        let menu = scoped_prompt_icon(&cfg, 31, Seat::Driver, true);
        context::pop();
        let after = scoped_prompt_icon(&cfg, 31, Seat::Driver, true);
        context::pop();
        assert_eq!(
            (before, after),
            (palette_icon_for_vk(b'G'), palette_icon_for_vk(b'G'))
        );
        assert_eq!(menu, palette_icon_for_vk(0x08));
        assert_eq!(context::current(), PromptContext::Automatic);
    }

    #[test]
    fn cached_confirmation_hash_keeps_current_binding_across_pause_and_nested_world_tokens() {
        use crate::vehicle::Seat;
        use larp_game::prompts::{context, palette_icon_for_vk};
        // The native footer bridge serializes these exact tokens before its
        // string cache. Replaying a cached token must use the current binding
        // without borrowing the pause bit or changing the world A/B buttons.
        for confirm in ["Enter", "F"] {
            let cfg = build_bindings(&parse_ini_text(&format!(
                "controller_layout=default\nconfirm={confirm}\njump=Space\ncrouch=Ctrl\n"
            )));
            let vk = if confirm == "Enter" { 0x0d } else { b'F' };
            for token in [b"~INPUTHC_0xC7B5340A~".as_slice(), b"~INPUTHC_0x171910DC~"] {
                for paused in [false, true, false, true, false] {
                    context::push_token(token);
                    assert_eq!(
                        scoped_prompt_icon(&cfg, 30, Seat::None, paused),
                        palette_icon_for_vk(vk)
                    );
                    context::push_token(b"INPUT_JUMP");
                    assert_eq!(
                        scoped_prompt_icon(&cfg, 30, Seat::None, paused),
                        palette_icon_for_vk(0x20)
                    );
                    context::pop();
                    assert_eq!(
                        scoped_prompt_icon(&cfg, 30, Seat::None, paused),
                        palette_icon_for_vk(vk)
                    );
                    context::pop();
                    assert_eq!(
                        scoped_prompt_icon(&cfg, 30, Seat::None, paused),
                        palette_icon_for_vk(0x20)
                    );
                    assert_eq!(
                        scoped_prompt_icon(&cfg, 31, Seat::None, paused),
                        palette_icon_for_vk(0x11)
                    );
                }
            }
        }
    }

    #[test]
    fn serialized_keycaps_are_not_reinterpreted_in_another_action_scope() {
        use crate::vehicle::Seat;
        use larp_game::prompts::context;
        let cfg = build_bindings(&parse_ini_text("crouch=G\ncancel=Backspace\n"));
        for token in [b"INPUT_DUCK".as_slice(), b"INPUT_FRONTEND_CANCEL"] {
            context::push_token(token);
            let results: Vec<_> = (100..=158)
                .map(|id| scoped_prompt_icon(&cfg, id, Seat::None, true))
                .collect();
            context::pop();
            assert!(results.iter().all(Option::is_none));
        }
    }

    #[test]
    fn frontend_has_priority_over_vehicle_and_on_foot_bindings() {
        use crate::vehicle::Seat;
        let cfg = build_bindings(&parse_ini_text("jump=G,H\nconfirm=J,K\n"));
        for seat in [
            Seat::None,
            Seat::Driver,
            Seat::BoatDriver,
            Seat::BicycleRider,
            Seat::AircraftPilot,
        ] {
            for vk in [b'G', b'H', 0x20] {
                assert_eq!(
                    keyboard_pad(&cfg, &[ks(vk)], 0, seat, true, false).buttons,
                    0
                );
            }
            assert_eq!(
                keyboard_pad(&cfg, &[ks(b'J')], 0, seat, true, false).buttons,
                A
            );
            assert_eq!(
                keyboard_pad(&cfg, &[ks(b'K')], 0, seat, true, false).buttons,
                A
            );
            let bound = bound_keys_in_context(&cfg, seat, true);
            assert_eq!(
                keys_of(&bound, larp_core::pad::PadControl::A),
                vec![b'J', b'K']
            );
        }
    }

    #[test]
    fn shared_keys_activate_both_actions_without_stealing_or_fallbacks() {
        let cfg = build_bindings(&parse_ini_text("jump=G,H\nmelee=G,H\na=A\nx=B\n"));
        for vk in [b'G', b'H'] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, crate::vehicle::Seat::None, false, false).buttons,
                A | X
            );
        }
        for vk in [0x20, b'R', b'A', b'B', 0x0D] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, crate::vehicle::Seat::None, false, false).buttons,
                0
            );
        }
    }

    #[test]
    fn native_prompts_follow_vehicle_context_and_left_handed_axes() {
        use crate::vehicle::Seat;
        use larp_core::pad::PadControl as C;
        let cfg = build_bindings(&parse_ini_text(
            "controller_layout=left_handed\nvehicle_fire=G,H\naircraft_fire=J,K\n",
        ));
        assert_eq!(
            keys_of(
                &bound_keys_in_context(&cfg, Seat::Driver, false),
                C::RightShoulder
            ),
            vec![b'G', b'H']
        );
        assert_eq!(
            keys_of(
                &bound_keys_in_context(&cfg, Seat::AircraftPilot, false),
                C::RightShoulder
            ),
            vec![b'J', b'K']
        );
        let bound = bound_keys_in_context(&cfg, Seat::None, false);
        assert_eq!(keys_of(&bound, C::RightStickUp), vec![b'W']);
        assert_eq!(keys_of(&bound, C::LeftStickUp), vec![b'I']);
        let pad = keyboard_pad(
            &cfg,
            &[ks(b'W'), ks(b'I')],
            MB_LEFT,
            Seat::None,
            false,
            false,
        );
        assert_eq!(
            (pad.left_y, pad.right_y, pad.left_trigger, pad.right_trigger),
            (1.0, 1.0, 1.0, 0.0)
        );
    }

    #[test]
    fn auto_center_mode_parses_all_aliases_and_normalizes_right_stick() {
        assert_eq!(AutoCenterMode::parse("auto"), Some(AutoCenterMode::Auto));
        assert_eq!(AutoCenterMode::parse("pc"), Some(AutoCenterMode::Auto));
        assert_eq!(AutoCenterMode::parse("0"), Some(AutoCenterMode::Off));
        assert_eq!(AutoCenterMode::parse("off"), Some(AutoCenterMode::Off));
        assert_eq!(AutoCenterMode::parse("1"), Some(AutoCenterMode::On));
        assert_eq!(AutoCenterMode::parse("true"), Some(AutoCenterMode::On));
        assert_eq!(AutoCenterMode::parse("invalid"), None);

        assert_eq!(normalize_unit_circle(1.0, 0.0), (1.0, 0.0));
        let (dx, dy) = normalize_unit_circle(1.0, 1.0);
        assert!((dx.hypot(dy) - 1.0).abs() < 1e-5);
    }
    #[test]
    fn regression_input_jump_and_melee_coexist() {
        let cfg = build_bindings(&parse_ini_text(
            "jump = SPACE\nmelee = Mouse4\nweapon_wheel=none\n",
        ));
        assert!(cfg.buttons.contains(&(0x20, A)));
        assert!(cfg.buttons.contains(&(0x05, X)));
    }

    #[test]
    fn regression_input_wheel_neutralizes_vehicle_lean() {
        let cfg = build_bindings(&HashMap::new());
        let pad = keyboard_pad(
            &cfg,
            &[ks(0x10), ks(b'W')],
            0,
            crate::vehicle::Seat::Driver,
            false,
            true,
        );
        assert_eq!((pad.left_y, pad.right_trigger), (0.0, 1.0));
    }

    #[test]
    fn regression_input_driving_preference_and_reset_persistence() {
        assert!(driving_preference(None, None));
        assert!(!driving_preference(Some("OFF"), None));
        assert!(driving_preference(Some("0"), Some("on")));
        assert!(!driving_preference(Some("1"), Some("false")));
        assert!(driving_preference(Some("invalid"), Some("invalid")));
        let reset = upsert_ini_key(&default_controls_ini_text(), "keyboard_driving", &[], "0");
        assert!(!driving_preference(
            None,
            parse_ini_text(&reset)
                .get("keyboard_driving")
                .map(String::as_str)
        ));
    }

    #[test]
    fn regression_input_wheel_notches_have_separate_presses_and_releases() {
        let mut q = WheelQueue::new();
        let now = Instant::now();
        q.scroll(60);
        assert_eq!(q.poll(now), None);
        q.scroll(180); // accumulated half-notch plus 1.5 notches = two steps.
        assert_eq!(q.poll(now), Some(1));
        assert_eq!(q.poll(now + Duration::from_millis(44)), Some(1));
        assert_eq!(q.poll(now + Duration::from_millis(45)), None);
        assert_eq!(q.poll(now + Duration::from_millis(69)), None);
        assert_eq!(q.poll(now + Duration::from_millis(70)), Some(1));
        assert_eq!(q.poll(now + Duration::from_millis(115)), None);
        assert_eq!(q.poll(now + Duration::from_millis(140)), None);
    }

    #[test]
    fn regression_input_wheel_direction_and_extreme_delta_are_bounded() {
        let mut q = WheelQueue::new();
        q.scroll(i32::MAX);
        assert_eq!(q.events.len(), WHEEL_QUEUE_CAP);
        q.scroll(-60);
        assert!(q.events.is_empty());
        q.scroll(-60);
        assert_eq!(q.poll(Instant::now()), Some(-1));
        q = WheelQueue::new(); // focus loss/reset discards both held and pending steps.
        assert_eq!(q.poll(Instant::now()), None);
    }

    #[test]
    fn regression_input_wheel_preserves_context_bindings_without_hidden_keys() {
        use crate::vehicle::Seat;
        let cfg = build_bindings(&parse_ini_text(
            "cover=G,H\nvehicle_fire=Mouse1,Mouse5\naircraft_fire=Mouse1,Mouse5\n",
        ));
        for seat in [
            Seat::Driver,
            Seat::BoatDriver,
            Seat::BicycleRider,
            Seat::AircraftPilot,
        ] {
            for radial in [false, true] {
                for vk in [b'G', b'H', b'Q', 0x20] {
                    assert_eq!(
                        keyboard_pad(&cfg, &[ks(vk)], 0, seat, false, radial).buttons
                            & RIGHT_SHOULDER,
                        if radial && [b'G', b'H'].contains(&vk) {
                            RIGHT_SHOULDER
                        } else {
                            0
                        }
                    );
                }
                for mb in [MB_LEFT, MB_X2] {
                    assert_ne!(
                        keyboard_pad(&cfg, &[], mb, seat, false, radial).buttons & RIGHT_SHOULDER,
                        0
                    );
                }
            }
        }
    }

    #[test]
    fn every_context_limits_all_24_native_channels_to_two_alternatives() {
        use crate::vehicle::Seat;
        for layout in ["default", "classic", "left_handed"] {
            let mut entries =
                parse_ini_text(&format!("controller_layout={layout}\nfocus=K\na=K\nlt=K\n"));
            for control in CONTROLS {
                if !["walk", "left_stick_drag", "right_stick_drag"].contains(&control.key) {
                    entries.insert(control.key.to_owned(), "G,G,H,J".to_owned());
                }
            }
            let cfg = build_bindings(&entries);
            for seat in [
                Seat::None,
                Seat::Passenger,
                Seat::Driver,
                Seat::BoatDriver,
                Seat::BicycleRider,
                Seat::AircraftPilot,
            ] {
                for frontend in [false, true] {
                    let bound = bound_keys_in_context(&cfg, seat, frontend);
                    assert_eq!(bound.len(), 24);
                    let mut seen = Vec::new();
                    for (channel, keys) in bound {
                        assert!(
                            !seen.contains(&channel),
                            "duplicate native channel: {channel:?}"
                        );
                        seen.push(channel);
                        use larp_core::pad::PadControl as C;
                        let aircraft_camera = seat == Seat::AircraftPilot
                            && !frontend
                            && matches!(
                                channel,
                                C::RightStickUp
                                    | C::RightStickDown
                                    | C::RightStickLeft
                                    | C::RightStickRight
                            );
                        // All aircraft actions claim G/H in this fixture, so camera
                        // prompts must omit them exactly as keyboard_pad does.
                        let expected = if aircraft_camera {
                            vec![]
                        } else {
                            vec![b'G', b'H']
                        };
                        assert_eq!(
                            keys, expected,
                            "{layout}, {seat:?}, {frontend}, {channel:?}"
                        );
                    }
                    // Neither the third alternative nor a legacy alias may produce input.
                    for radial in [false, true] {
                        assert_eq!(
                            keyboard_pad(&cfg, &[ks(b'J'), ks(b'K')], 0, seat, frontend, radial),
                            PadState::default()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn clearing_all_actions_is_neutral_even_with_legacy_keys_and_all_buttons_held() {
        use crate::vehicle::Seat;
        for layout in ["default", "classic", "left_handed"] {
            // Empty and invalid canonical values must also suppress aliases/defaults.
            for value in ["none", "", "not-a-key"] {
                let mut text = format!(
                    "controller_layout={layout}\nfocus=CapsLock\na=G\nb=G\nx=G\ny=G\nlt=G\nrt=G\nlb=G\nrb=G\nls=G\nrs=G\nreload=G\npause=G\nmap=G\ninteract=G\n"
                );
                for control in CONTROLS {
                    text.push_str(&format!("{}={value}\n", control.key));
                }
                let cfg = build_bindings(&parse_ini_text(&text));
                let held: Vec<_> = (1..=255).map(ks).collect();
                for seat in [
                    Seat::None,
                    Seat::Passenger,
                    Seat::Driver,
                    Seat::BoatDriver,
                    Seat::BicycleRider,
                    Seat::AircraftPilot,
                ] {
                    for frontend in [false, true] {
                        assert!(
                            bound_keys_in_context(&cfg, seat, frontend)
                                .iter()
                                .all(|(_, keys)| keys.is_empty())
                        );
                        for radial in [false, true] {
                            assert_eq!(
                                keyboard_pad(
                                    &cfg,
                                    &held,
                                    MB_LEFT | MB_RIGHT | MB_MIDDLE | MB_X1 | MB_X2,
                                    seat,
                                    frontend,
                                    radial
                                ),
                                PadState::default(),
                                "{layout}, {seat:?}, {value}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn binding_slots_replace_clear_and_coalesce_without_a_third_binding() {
        assert_eq!(
            replace_binding_slot([Some(b'G'), Some(b'H')], 0, Some(b'J')),
            vec![b'J', b'H']
        );
        assert_eq!(
            replace_binding_slot([Some(b'G'), Some(b'H')], 1, Some(b'G')),
            vec![b'G']
        );
        assert_eq!(
            replace_binding_slot([Some(b'G'), Some(b'H')], 0, None),
            vec![b'H']
        );
        assert!(replace_binding_slot([Some(b'G'), None], 0, None).is_empty());
        assert_eq!(
            replace_binding_slot([Some(0x10), None], 1, Some(0xA1)),
            vec![0x10]
        );
    }

    #[test]
    fn documented_example_matches_reset_defaults_and_contains_every_action_once() {
        let example = include_str!("../../../../../docs/controls.example.ini");
        let parsed = parse_ini_text(example);
        assert_eq!(parsed, parse_ini_text(&default_controls_ini_text()));
        for control in CONTROLS {
            assert_eq!(
                example
                    .lines()
                    .filter(|line| line
                        .split_once('=')
                        .is_some_and(|(k, _)| k.trim() == control.key))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn bicycle_actions_replace_motor_vehicle_actions_and_prompts_together() {
        use crate::vehicle::Seat;
        use larp_core::pad::PadControl as C;
        let cfg = build_bindings(&parse_ini_text(
            "handbrake=G,H\nbike_sprint=J,J,K,L\nvehicle_lights=U\nbike_jump=O\nvehicle_horn=V\nbike_bell=N\naccelerate=Mouse2\nbike_pedal=Mouse1\n",
        ));
        let bike = Seat::BicycleRider;
        for vk in [b'J', b'K'] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, bike, false, false).buttons,
                A
            );
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, Seat::Driver, false, false).buttons,
                0
            );
        }
        for vk in [b'G', b'H', b'L', 0x20] {
            assert_eq!(
                keyboard_pad(&cfg, &[ks(vk)], 0, bike, false, false).buttons,
                0
            );
        }
        assert_eq!(
            keyboard_pad(&cfg, &[ks(b'O'), ks(b'N')], 0, bike, false, false).buttons,
            B | LEFT_STICK
        );
        // V also opens the shared map. Replacing the motor vehicle horn must
        // remove its stick click while preserving that intentional shared key.
        assert_eq!(
            keyboard_pad(&cfg, &[ks(b'U'), ks(b'V')], 0, bike, false, false).buttons,
            VIEW
        );
        let bound = bound_keys_in_context(&cfg, bike, false);
        assert_eq!(keys_of(&bound, C::A), vec![b'J', b'K']);
        assert_eq!(keys_of(&bound, C::B), vec![b'O']);
        assert_eq!(keys_of(&bound, C::LeftStick), vec![b'N']);
        assert_eq!(keys_of(&bound, C::RightTrigger), vec![1]);
        assert_eq!(
            keyboard_pad(&cfg, &[], MB_LEFT, bike, false, false).right_trigger,
            1.0
        );
        assert_eq!(
            keyboard_pad(&cfg, &[], MB_RIGHT, bike, false, false).right_trigger,
            0.0
        );
    }

    #[test]
    fn bicycle_unspecified_actions_inherit_old_keys_and_explicit_clear_stays_clear() {
        use crate::vehicle::Seat;
        use larp_core::pad::PadControl as C;
        for profile in ["local", "classic", "custom"] {
            let entries = parse_ini_text(&format!(
                "profile={profile}\nhandbrake=G,H,J\nvehicle_lights=O\nvehicle_horn=N\naccelerate=Mouse2\n"
            ));
            let cfg = build_bindings(&entries);
            let bound = bound_keys_in_context(&cfg, Seat::BicycleRider, false);
            assert_eq!(keys_of(&bound, C::A), vec![b'G', b'H']);
            assert_eq!(keys_of(&bound, C::B), vec![b'O']);
            assert_eq!(keys_of(&bound, C::LeftStick), vec![b'N']);
            assert_eq!(keys_of(&bound, C::RightTrigger), vec![2]);
            let mut cleared = entries;
            for key in ["bike_sprint", "bike_jump", "bike_bell", "bike_pedal"] {
                cleared.insert(key.into(), "none".into());
            }
            let cfg = build_bindings(&cleared);
            let bound = bound_keys_in_context(&cfg, Seat::BicycleRider, false);
            for channel in [C::A, C::B, C::LeftStick, C::RightTrigger] {
                assert!(keys_of(&bound, channel).is_empty());
            }
        }
    }
}

#[cfg(test)]
mod community_key_name_tests {
    use super::*;
    #[test]
    fn title_names_preserve_local_semantic_bindings_without_axis_truncation() {
        assert_eq!(parse_binding("KEY_W, MOUSE_LEFT"), vec![0x57, 0x01]);
        assert_eq!(parse_binding("KEY_PRIOR, KEY_PAGEUP"), vec![0x21]);
        assert_eq!(parse_binding("MOUSE_WHEEL_UP, WheelDown"), vec![0x0A, 0x0B]);
        for name in [
            "MOUSE_X",
            "CURSOR_X",
            "PAD_LY",
            "PAD_RDOWN",
            "INVALID_SOURCE",
        ] {
            assert_eq!(parse_vk(name), None, "{name}");
        }
        assert_eq!(parse_binding("Mouse2, Z"), vec![0x02, 0x5A]);
    }
}

#[cfg(test)]
mod raw_input_registration_tests {
    use super::retarget_raw_mouse;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, Mutex};

    #[test]
    fn failed_retarget_preserves_owner_and_can_retry() {
        let target = Mutex::new(11);
        assert!(!retarget_raw_mouse(&target, 0, || panic!(
            "null target reached OS"
        )));
        assert!(retarget_raw_mouse(&target, 11, || panic!(
            "same target re-registered"
        )));
        assert!(!retarget_raw_mouse(&target, 22, || false));
        assert_eq!(*target.lock().unwrap(), 11);
        assert!(retarget_raw_mouse(&target, 22, || true));
        assert_eq!(*target.lock().unwrap(), 22);
    }

    #[test]
    fn concurrent_retargets_serialize_os_and_bookkeeping() {
        let target = Arc::new(Mutex::new(0));
        let os_target = AtomicUsize::new(0);
        let inside = AtomicUsize::new(0);
        let barrier = Barrier::new(4);
        std::thread::scope(|scope| {
            for thread in 1..=4 {
                let target = Arc::clone(&target);
                let (os_target, inside, barrier) = (&os_target, &inside, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    for step in 0..64 {
                        let hwnd = thread * 100 + step;
                        let success = step % 3 != 0;
                        assert_eq!(
                            retarget_raw_mouse(&target, hwnd, || {
                                assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                                std::thread::yield_now();
                                if success {
                                    os_target.store(hwnd, Ordering::SeqCst);
                                }
                                assert_eq!(inside.fetch_sub(1, Ordering::SeqCst), 1);
                                success
                            }),
                            success
                        );
                    }
                });
            }
        });
        assert_eq!(*target.lock().unwrap(), os_target.load(Ordering::SeqCst));
        assert_eq!(inside.load(Ordering::SeqCst), 0);
    }
}

#[cfg(test)]
mod community_context_tests {
    use super::*;

    fn ks(virtual_key: u8) -> KeyState {
        KeyState {
            virtual_key,
            ..Default::default()
        }
    }

    #[test]
    fn wheel_panel_switch_uses_rebound_keys_and_releases_to_vehicle_map() {
        use crate::vehicle::Seat;
        let cfg = build_bindings(&parse_ini_text(
            "cover=Q
vehicle_equipment=Tab
lean_back=Q
",
        ));
        for seat in [Seat::Driver, Seat::BoatDriver, Seat::BicycleRider] {
            let wheel = keyboard_pad(&cfg, &[ks(0x09), ks(b'Q')], 0, seat, false, false);
            assert_eq!(
                wheel.buttons & (LEFT_SHOULDER | RIGHT_SHOULDER),
                LEFT_SHOULDER | RIGHT_SHOULDER
            );
            assert_eq!(
                (wheel.left_y, wheel.left_trigger, wheel.right_trigger),
                (0.0, 0.0, 0.0)
            );
            let released = keyboard_pad(&cfg, &[ks(b'Q')], 0, seat, false, false);
            assert_eq!(released.buttons & RIGHT_SHOULDER, 0);
            assert_eq!(keyboard_pad(&cfg, &[], 0, seat, false, false).buttons, 0);
        }
        assert_eq!(
            keyboard_pad(&cfg, &[ks(0x09), ks(b'Q')], 0, Seat::Driver, true, true).buttons
                & RIGHT_SHOULDER,
            0
        );
    }
    #[test]
    fn classic_ctrl_is_back_in_non_gameplay_vehicle_camera_only() {
        use crate::vehicle::Seat;
        let cfg = build_bindings(&parse_ini_text(
            "profile=classic
lean_back=Ctrl
",
        ));
        let regular =
            keyboard_pad_for_camera(&cfg, &[ks(0x11)], 0, Seat::Driver, false, false, false);
        assert_eq!(regular.buttons & B, 0);
        let menu = keyboard_pad_for_camera(&cfg, &[ks(0x11)], 0, Seat::Driver, false, false, true);
        assert_eq!(menu.buttons & B, B);
        assert_eq!(menu.left_y, 0.0);
        assert_eq!(
            keyboard_pad_for_camera(&cfg, &[], 0, Seat::Driver, false, false, true).buttons,
            0
        );
        assert_eq!(
            keyboard_pad_for_camera(&cfg, &[ks(0x11)], 0, Seat::Driver, true, false, true).buttons
                & B,
            0
        );
        let custom = build_bindings(&parse_ini_text(
            "profile=classic
crouch=H
lean_back=H
",
        ));
        assert_eq!(
            keyboard_pad_for_camera(&custom, &[ks(b'H')], 0, Seat::Driver, false, false, true)
                .buttons
                & B,
            B
        );
        assert_eq!(
            keyboard_pad_for_camera(&custom, &[ks(0x11)], 0, Seat::Driver, false, false, true)
                .buttons
                & B,
            0
        );
    }
}
