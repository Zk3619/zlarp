//! Semantic scope of one native rich-text input token.
//!
//! A paused control diagram still describes gameplay actions. Its icons must
//! not inherit the menu's confirm/cancel map simply because the frontend is
//! open. Physical IDs and unknown tokens have no action ownership of their
//! own: pause state cannot turn them into menu actions. Resolve menu actions
//! before their identity is discarded into a shared physical A/B icon.

use std::cell::RefCell;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PromptContext {
    #[default]
    Automatic,
    Gameplay,
    OnFoot,
    Frontend,
}

impl PromptContext {
    /// Classifies the token text consumed by the native INPUT/ACTION parser.
    /// Only known action families select a specific context. Suffix options
    /// (`|...`) and the surrounding rich-text tildes do not change the action.
    pub fn for_token(token: &[u8]) -> Self {
        let Some(action) = token_action(token).map(str::as_bytes) else {
            return Self::Automatic;
        };
        if action.starts_with(b"FRONTEND_") || action.starts_with(b"CURSOR_") {
            return Self::Frontend;
        }
        // A physical number identifies a button, not its owning action/menu.
        // The verified on-foot diagram is scoped by the token hook's model
        // check; other numeric tokens cannot acquire menu ownership from pause.
        if !action.is_empty() && action.iter().all(u8::is_ascii_digit) {
            return Self::Automatic;
        }
        if action.starts_with(b"VEH_") {
            return Self::Gameplay;
        }
        if [
            b"MOVE_".as_slice(),
            b"LOOK_",
            b"MELEE_",
            b"PARACHUTE_",
            b"SWIM_",
        ]
        .iter()
        .any(|prefix| action.starts_with(prefix))
            || [
                b"DUCK".as_slice(),
                b"SPRINT",
                b"JUMP",
                b"AIM",
                b"ATTACK",
                b"ATTACK2",
                b"ENTER",
                b"CONTEXT",
                b"CONTEXT_SECONDARY",
                b"RELOAD",
                b"COVER",
                b"SELECT_WEAPON",
                b"NEXT_WEAPON",
                b"PREV_WEAPON",
                b"LOOK_BEHIND",
                b"SPECIAL_ABILITY",
            ]
            .contains(&action)
        {
            Self::OnFoot
        } else {
            Self::Automatic
        }
    }

    /// Only explicit ownership selects the menu map. The global pause bit also
    /// changes while retained world prompts are rebuilt, so it is not evidence.
    pub fn uses_frontend(self, _frontend_active: bool) -> bool {
        self == Self::Frontend
    }
}

struct Scope {
    context: PromptContext,
    action: Option<String>,
}

fn token_action(token: &[u8]) -> Option<&str> {
    let token = token.strip_prefix(b"~").unwrap_or(token);
    let token = token.split(|b| matches!(b, b'~' | b'|')).next()?;
    // BB7810 emits INPUTHC_0x%08x; 1AC58B0 decodes that hash before
    // native icon lookup. Retain only catalogued actions: arbitrary hashes
    // can name input groups and do not establish frontend ownership.
    if let Some(hex) = token.strip_prefix(b"INPUTHC_0x") {
        if hex.len() != 8 || !hex.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let hash = u32::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?;
        return match hash {
            crate::controls::FRONTEND_ACCEPT => Some("FRONTEND_ACCEPT"),
            crate::controls::FRONTEND_SELECT => Some("FRONTEND_SELECT"),
            // This hash is also used for world interaction cancellation.
            // A hash alone cannot choose the menu's cancel binding.
            crate::controls::INTERACTION_CANCEL => None,
            _ => crate::controls::action(hash).map(|action| action.token),
        };
    }
    let action = token
        .strip_prefix(b"INPUT_")
        .or_else(|| token.strip_prefix(b"ACTION_"))?;
    if action.is_empty() || action.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(action).ok()
}

thread_local! {
    static SCOPES: RefCell<Vec<Scope>> = const { RefCell::new(Vec::new()) };
}

/// Called by the native token-render hook before forwarding its original call.
pub fn push(context: PromptContext) {
    SCOPES.with(|scopes| {
        scopes.borrow_mut().push(Scope {
            context,
            action: None,
        })
    });
}

/// Preserve the actual semantic name: physical icon numbers alone cannot
/// distinguish actions that happen to share the same controller button.
pub fn push_token(token: &[u8]) {
    let scope = Scope {
        context: PromptContext::for_token(token),
        action: token_action(token).map(str::to_owned),
    };
    SCOPES.with(|scopes| scopes.borrow_mut().push(scope));
}

/// Called by its return hook, including when no icon was generated.
pub fn pop() {
    SCOPES.with(|scopes| {
        scopes.borrow_mut().pop();
    });
}

pub fn current() -> PromptContext {
    SCOPES.with(|scopes| {
        scopes
            .borrow()
            .last()
            .map(|scope| scope.context)
            .unwrap_or_default()
    })
}

/// Borrow the innermost token name without allocating on each icon lookup.
pub fn with_action<T>(f: impl FnOnce(Option<&str>) -> T) -> T {
    SCOPES.with(|scopes| {
        f(scopes
            .borrow()
            .last()
            .and_then(|scope| scope.action.as_deref()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_diagram_actions_and_menu_footer_have_distinct_scopes() {
        for token in [
            b"~INPUT_DUCK~".as_slice(),
            b"INPUT_JUMP",
            b"~INPUT_SPRINT|PromptId:run~",
            b"ACTION_MOVE_UP_ONLY",
        ] {
            assert_eq!(PromptContext::for_token(token), PromptContext::OnFoot);
            assert!(!PromptContext::for_token(token).uses_frontend(true));
        }
        assert_eq!(
            PromptContext::for_token(b"INPUT_VEH_EXIT"),
            PromptContext::Gameplay
        );
        for token in [
            b"~INPUT_31~".as_slice(),
            b"INPUT_30",
            b"~INPUT_16|PromptStyle=1~",
            b"INPUT_17",
        ] {
            assert_eq!(PromptContext::for_token(token), PromptContext::Automatic);
            assert!(!PromptContext::for_token(token).uses_frontend(false));
            assert!(!PromptContext::for_token(token).uses_frontend(true));
        }
        for token in [
            b"~INPUT_FRONTEND_CANCEL~".as_slice(),
            b"INPUT_FRONTEND_ACCEPT",
            b"ACTION_FRONTEND_X",
            b"INPUT_CURSOR_CANCEL",
        ] {
            assert_eq!(PromptContext::for_token(token), PromptContext::Frontend);
            assert!(PromptContext::for_token(token).uses_frontend(false));
        }
        for token in [
            b"BLIP_123".as_slice(),
            b"INPUT_UNKNOWN_ACTION",
            b"",
            b"Main_Button_30",
        ] {
            assert_eq!(PromptContext::for_token(token), PromptContext::Automatic);
            assert!(!PromptContext::for_token(token).uses_frontend(false));
            assert!(!PromptContext::for_token(token).uses_frontend(true));
        }
    }

    #[test]
    fn nested_native_token_calls_restore_the_outer_context() {
        assert_eq!(current(), PromptContext::Automatic);
        push(PromptContext::Frontend);
        push(PromptContext::Gameplay);
        assert_eq!(current(), PromptContext::Gameplay);
        pop();
        assert_eq!(current(), PromptContext::Frontend);
        push(PromptContext::Automatic);
        assert_eq!(current(), PromptContext::Automatic);
        pop();
        pop();
        assert_eq!(current(), PromptContext::Automatic);
    }

    #[test]
    fn nested_tokens_preserve_semantic_actions_without_leaking_into_numeric_icons() {
        push_token(b"~INPUT_CELLPHONE_CANCEL|PromptStyle=1~");
        with_action(|action| assert_eq!(action, Some("CELLPHONE_CANCEL")));
        push_token(b"INPUT_31");
        with_action(|action| assert_eq!(action, None));
        pop();
        with_action(|action| assert_eq!(action, Some("CELLPHONE_CANCEL")));
        push_token(b"ACTION_FRONTEND_CANCEL");
        assert_eq!(current(), PromptContext::Frontend);
        with_action(|action| assert_eq!(action, Some("FRONTEND_CANCEL")));
        pop();
        pop();
        with_action(|action| assert_eq!(action, None));
    }

    #[test]
    fn native_hash_tokens_keep_known_action_identity_and_reject_ambiguous_groups() {
        for (token, action, context) in [
            (
                "~INPUTHC_0xc7b5340a~",
                "FRONTEND_ACCEPT",
                PromptContext::Frontend,
            ),
            (
                "INPUTHC_0x171910DC|PromptStyle=1",
                "FRONTEND_SELECT",
                PromptContext::Frontend,
            ),
            (
                "INPUTHC_0xdd833287",
                "CELLPHONE_CANCEL",
                PromptContext::Automatic,
            ),
            ("INPUTHC_0xdb096b85", "DUCK", PromptContext::OnFoot),
        ] {
            push_token(token.as_bytes());
            assert_eq!(current(), context);
            with_action(|value| assert_eq!(value, Some(action)));
            for unknown in [
                "INPUTHC_0x156f7119",
                "INPUTHC_0xdeadbeef",
                "INPUTHC_0xc7b5340",
                "INPUTHC_0xc7b5340aa",
                "INPUTHC_0xzzzzzzzz",
                "INPUTHC_0xc7b5340aextra",
            ] {
                push_token(unknown.as_bytes());
                assert_eq!(current(), PromptContext::Automatic);
                with_action(|value| assert_eq!(value, None));
                pop();
            }
            with_action(|value| assert_eq!(value, Some(action)));
            pop();
        }
    }
}
