//! Semantic script controls. These replace a selected action query, rather
//! than adding another key to its shared physical controller button.

use std::sync::OnceLock;

pub const PHONE_CANCEL: u32 = 0xdd83_3287;
pub const INTERACTION_CANCEL: u32 = 0x156f_7119;
pub const FRONTEND_ACCEPT: u32 = 0xc7b5_340a;
pub const FRONTEND_SELECT: u32 = 0x1719_10dc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub current: f32,
    pub previous: f32,
}

/// `None` retains the title's original input, including real controller input.
pub type Resolver = fn(action: u32, native_frame: u32) -> Option<Sample>;
static RESOLVER: OnceLock<Resolver> = OnceLock::new();
pub fn set_resolver(resolver: Resolver) {
    let _ = RESOLVER.set(resolver);
}

/// A verified canonical action. Different actions may share either key slot.
#[derive(Clone, Copy, Debug)]
pub struct Action {
    pub hash: u32,
    pub id: u32,
    pub token: &'static str,
    pub key: &'static str,
    pub inherit: Option<&'static str>,
}

pub const ACTION_COUNT: usize = 21;
pub const ACTIONS: [Action; ACTION_COUNT] = [
    Action {
        hash: PHONE_CANCEL,
        id: 375,
        token: "CELLPHONE_CANCEL",
        key: "phone_cancel",
        inherit: Some("cancel"),
    },
    Action {
        hash: INTERACTION_CANCEL,
        id: 397,
        token: "FRONTEND_CANCEL",
        key: "interaction_cancel",
        inherit: Some("cancel"),
    },
    Action {
        hash: 0xb5eeefb7,
        id: 315,
        token: "MELEE_BLOCK",
        key: "melee_block",
        inherit: Some("jump"),
    },
    Action {
        hash: 0x2277fae9,
        id: 317,
        token: "MELEE_GRAPPLE",
        key: "melee_grab",
        inherit: Some("shoot_key"),
    },
    Action {
        hash: 0x06052d11,
        id: 105,
        token: "DIVE",
        key: "swim_dive",
        inherit: Some("cover"),
    },
    Action {
        hash: 0x1a0d4342,
        id: 724,
        token: "DIVE_ASCEND",
        key: "swim_surface",
        inherit: Some("jump"),
    },
    Action {
        hash: 0xebf53058,
        id: 335,
        token: "PARACHUTE_DEPLOY",
        key: "parachute_deploy",
        inherit: Some("jump"),
    },
    Action {
        hash: 0xffbff139,
        id: 336,
        token: "PARACHUTE_DETACH",
        key: "parachute_detach",
        inherit: Some("enter_vehicle"),
    },
    Action {
        hash: 0x272bd8ba,
        id: 343,
        token: "PARACHUTE_BRAKE_LEFT",
        key: "parachute_left",
        inherit: Some("aim_key"),
    },
    Action {
        hash: 0x948b3ea7,
        id: 344,
        token: "PARACHUTE_BRAKE_RIGHT",
        key: "parachute_right",
        inherit: Some("shoot_key"),
    },
    Action {
        hash: 0x55b98c7d,
        id: 76,
        token: "QUICK_SWAP_WEAPON",
        key: "quick_swap_weapon",
        inherit: Some("enter_vehicle"),
    },
    Action {
        hash: 0xb238fe0b,
        id: 72,
        token: "TOGGLE_HOLSTER",
        key: "holster",
        inherit: Some("weapon_wheel"),
    },
    Action {
        hash: 0x07b8beaf,
        id: 152,
        token: "CONTEXT_RT",
        key: "context_interact",
        inherit: Some("aim_key"),
    },
    Action {
        hash: 0x8ffc75d6,
        id: 48,
        token: "SPRINT",
        key: "sprint",
        inherit: None,
    },
    Action {
        hash: 0xd9d0e1c0,
        id: 49,
        token: "JUMP",
        key: "jump",
        inherit: None,
    },
    Action {
        hash: 0xcefd9220,
        id: 50,
        token: "ENTER",
        key: "enter_vehicle",
        inherit: None,
    },
    Action {
        hash: 0xf84fa74f,
        id: 52,
        token: "AIM",
        key: "aim_key",
        inherit: None,
    },
    Action {
        hash: 0x07ce1e61,
        id: 51,
        token: "ATTACK",
        key: "shoot_key",
        inherit: None,
    },
    Action {
        hash: 0xdb096b85,
        id: 71,
        token: "DUCK",
        key: "crouch",
        inherit: None,
    },
    Action {
        hash: 0xde794e3e,
        id: 86,
        token: "COVER",
        key: "cover",
        inherit: None,
    },
    Action {
        hash: 0xac4bd4f1,
        id: 74,
        token: "OPEN_WHEEL_MENU",
        key: "weapon_wheel",
        inherit: None,
    },
];

pub fn action(hash: u32) -> Option<&'static Action> {
    ACTIONS.iter().find(|a| a.hash == hash)
}
pub fn binding_key(hash: u32) -> Option<&'static str> {
    match hash {
        FRONTEND_ACCEPT | FRONTEND_SELECT => Some("confirm"),
        _ => action(hash).map(|a| a.key),
    }
}
pub fn token_hash(token: &str) -> Option<u32> {
    match token {
        "FRONTEND_ACCEPT" => Some(FRONTEND_ACCEPT),
        "FRONTEND_SELECT" => Some(FRONTEND_SELECT),
        _ => ACTIONS.iter().find(|a| a.token == token).map(|a| a.hash),
    }
}

pub fn id_hash(id: u32) -> Option<u32> {
    match id {
        396 => Some(FRONTEND_ACCEPT),
        412 => Some(FRONTEND_SELECT),
        _ => ACTIONS.iter().find(|a| a.id == id).map(|a| a.hash),
    }
}

// The evaluator's action identity belongs to this call only. Clearing unknown
// nested scopes is essential: a nested native query must not borrow its parent.
thread_local! { static SCOPED_SAMPLE: std::cell::Cell<Option<Sample>> = const { std::cell::Cell::new(None) }; }
struct Scope(Option<Sample>);
impl Scope {
    fn enter(value: Option<Sample>) -> Self {
        Self(SCOPED_SAMPLE.with(|s| s.replace(value)))
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        SCOPED_SAMPLE.with(|s| s.set(self.0));
    }
}
fn scoped_sample() -> Option<Sample> {
    SCOPED_SAMPLE.with(std::cell::Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_scope_restores_nested_unknown_actions_and_unwinding() {
        let value = Sample {
            current: 1.0,
            previous: 0.0,
        };
        let _outer = Scope::enter(Some(value));
        {
            let _unknown = Scope::enter(None);
            assert_eq!(scoped_sample(), None);
        }
        assert_eq!(scoped_sample(), Some(value));
        let _ = std::panic::catch_unwind(|| {
            let _inner = Scope::enter(None);
            panic!("test unwind");
        });
        assert_eq!(scoped_sample(), Some(value));
    }
    #[test]
    fn catalog_has_unique_verified_ids_hashes_and_keys() {
        for (i, a) in ACTIONS.iter().enumerate() {
            assert_eq!(token_hash(a.token), Some(a.hash));
            assert!(
                ACTIONS[..i]
                    .iter()
                    .all(|b| b.hash != a.hash && b.id != a.id && b.key != a.key)
            );
            assert_ne!(a.inherit, Some(a.key));
        }
    }
    #[test]
    fn native_ui_ids_keep_confirm_phone_and_interaction_semantics_separate() {
        assert_eq!(id_hash(375), Some(PHONE_CANCEL));
        assert_eq!(id_hash(397), Some(INTERACTION_CANCEL));
        for (id, hash, token) in [
            (396, FRONTEND_ACCEPT, "FRONTEND_ACCEPT"),
            (412, FRONTEND_SELECT, "FRONTEND_SELECT"),
        ] {
            assert_eq!(id_hash(id), Some(hash));
            assert_eq!(token_hash(token), Some(hash));
            assert_eq!(binding_key(hash), Some("confirm"));
        }
        assert_eq!(token_hash("CELLPHONE_SELECT"), None);
        assert_eq!(id_hash(858), None);
    }
}

#[cfg(windows)]
mod native;
#[cfg(windows)]
pub use native::install;
