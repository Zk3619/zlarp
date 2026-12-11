//! Independently bound script actions, sampled before keyboard-to-pad merging.
use super::*;
use larp_game::controls::{
    ACTION_COUNT, ACTIONS, FRONTEND_ACCEPT, FRONTEND_SELECT, INTERACTION_CANCEL, Sample,
};

const SAMPLE_COUNT: usize = ACTION_COUNT + 2;
const FRONTEND_INDEX: usize = ACTION_COUNT;
const CONFIRM_INDEX: usize = ACTION_COUNT + 1;

#[derive(Default)]
struct Samples {
    enabled: bool,
    host_until: u64,
    held: [bool; SAMPLE_COUNT],
    pending: [bool; SAMPLE_COUNT],
    frame: Option<(u32, u64)>,
    values: [Sample; SAMPLE_COUNT],
}
static SAMPLES: Mutex<Samples> = Mutex::new(Samples {
    enabled: false,
    host_until: 0,
    held: [false; SAMPLE_COUNT],
    pending: [false; SAMPLE_COUNT],
    frame: None,
    values: [Sample {
        current: 0.0,
        previous: 0.0,
    }; SAMPLE_COUNT],
});

pub(super) fn bindings(
    entries: &HashMap<String, String>,
    layout: ControllerLayout,
) -> [Vec<u8>; ACTION_COUNT] {
    ACTIONS.map(|action| control_keys(entries, action.key, layout))
}

pub(in crate::modules::gameinput) fn ownership(mapped: bool, real_pad_active: bool) {
    let mut state = SAMPLES.lock().unwrap_or_else(|e| e.into_inner());
    let now = super::super::now();
    if real_pad_active {
        state.host_until = now.saturating_add(300_000);
    }
    let enabled = mapped && now >= state.host_until;
    if state.enabled != enabled {
        state.held = [false; SAMPLE_COUNT];
        state.pending = [false; SAMPLE_COUNT];
        state.values = [Sample::default(); SAMPLE_COUNT];
        state.frame = None;
    }
    state.enabled = enabled;
}

pub(super) fn publish(cfg: &Bindings, keys: &[KeyState], mb: u32) {
    let mut held = [false; SAMPLE_COUNT];
    for (i, binding) in cfg.semantic.iter().enumerate() {
        held[i] = pair_held(keys, mb, binding);
    }
    held[FRONTEND_INDEX] = cfg
        .frontend
        .buttons
        .iter()
        .any(|&(vk, bit)| bit == B && pair_held(keys, mb, &[vk]));
    held[CONFIRM_INDEX] = cfg
        .frontend
        .buttons
        .iter()
        .any(|&(vk, bit)| bit == A && pair_held(keys, mb, &[vk]));
    let mut state = SAMPLES.lock().unwrap_or_else(|e| e.into_inner());
    if !state.enabled {
        return;
    }
    for (i, down) in held.into_iter().enumerate() {
        if down && !state.held[i] {
            state.pending[i] = true;
        }
        state.held[i] = down;
    }
}

impl Samples {
    fn query(&mut self, hash: u32, epoch: (u32, u64), frontend: bool) -> Option<Sample> {
        let index = action_index(hash, frontend)?;
        if !self.enabled {
            return None;
        }
        if self.frame != Some(epoch) {
            for i in 0..self.values.len() {
                self.values[i] = Sample {
                    current: f32::from(self.held[i] || self.pending[i]),
                    previous: self.values[i].current,
                };
                self.pending[i] = false;
            }
            self.frame = Some(epoch);
        }
        Some(self.values[index])
    }
}

pub(in crate::modules::gameinput) fn query(hash: u32, native_frame: u32) -> Option<Sample> {
    // The title's gameplay counter can stop in the paused frontend. Its frame
    // wait counter continues there; it is deliberately not a wall-clock timer.
    let frontend = crate::vehicle::frontend_active();
    let frontend_frame = if frontend {
        larp_gpu::frame::current()
    } else {
        0
    };
    SAMPLES.lock().unwrap_or_else(|e| e.into_inner()).query(
        hash,
        (native_frame, frontend_frame),
        frontend,
    )
}

fn action_index(hash: u32, frontend: bool) -> Option<usize> {
    // FRONTEND_CANCEL is used by both world interaction menus and the actual
    // paused frontend. The title's frontend flag distinguishes those consumers.
    if matches!(hash, FRONTEND_ACCEPT | FRONTEND_SELECT) {
        Some(CONFIRM_INDEX)
    } else if hash == INTERACTION_CANCEL && frontend {
        Some(FRONTEND_INDEX)
    } else {
        ACTIONS.iter().position(|a| a.hash == hash)
    }
}

pub(super) fn icon_for(cfg: &Bindings, hash: u32, frontend: bool) -> Option<u32> {
    let index = action_index(hash, frontend)?;
    let vk = if matches!(index, FRONTEND_INDEX | CONFIRM_INDEX) {
        let button = if index == CONFIRM_INDEX { A } else { B };
        cfg.frontend
            .buttons
            .iter()
            .find_map(|&(vk, bit)| (bit == button).then_some(vk))
    } else {
        cfg.semantic[index].first().copied()
    };
    vk.and_then(larp_game::prompts::palette_icon_for_vk)
}

pub(super) fn icon(hash: u32) -> Option<u32> {
    icon_for(&load_config(), hash, crate::vehicle::frontend_active())
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_game::controls::PHONE_CANCEL;

    #[test]
    fn native_ui_accept_and_select_use_confirm_without_the_world_jump_alias() {
        let cfg = build_bindings(&parse_ini_text("jump=Space\nconfirm=Enter,U,U,O\n"));
        let mut state = Samples {
            enabled: true,
            ..Samples::default()
        };
        let jump = ACTIONS.iter().position(|a| a.key == "jump").unwrap();
        let poll = |state: &mut Samples, key| {
            let keys = [KeyState {
                virtual_key: key,
                ..KeyState::default()
            }];
            state.held[jump] = pair_held(&keys, 0, &cfg.semantic[jump]);
            state.held[CONFIRM_INDEX] = cfg
                .frontend
                .buttons
                .iter()
                .any(|&(vk, bit)| bit == A && pair_held(&keys, 0, &[vk]));
        };
        poll(&mut state, 0x20);
        assert_eq!(
            state.query(FRONTEND_ACCEPT, (1, 0), false),
            Some(Sample::default())
        );
        assert_eq!(
            state.query(FRONTEND_SELECT, (1, 0), false),
            Some(Sample::default())
        );
        assert_eq!(
            state
                .query(ACTIONS[jump].hash, (1, 0), false)
                .unwrap()
                .current,
            1.0
        );
        poll(&mut state, 0x0d);
        let press = Sample {
            current: 1.0,
            previous: 0.0,
        };
        assert_eq!(state.query(FRONTEND_ACCEPT, (2, 0), false), Some(press));
        assert_eq!(state.query(FRONTEND_SELECT, (2, 0), true), Some(press));
        assert_eq!(
            state
                .query(ACTIONS[jump].hash, (2, 0), false)
                .unwrap()
                .current,
            0.0
        );
        assert_eq!(
            icon_for(&cfg, FRONTEND_ACCEPT, false),
            larp_game::prompts::palette_icon_for_vk(0x0d)
        );
        assert_eq!(
            icon_for(&cfg, FRONTEND_SELECT, true),
            larp_game::prompts::palette_icon_for_vk(0x0d)
        );
        poll(&mut state, b'O'); // third unique key is discarded
        assert_eq!(
            state.query(FRONTEND_ACCEPT, (3, 0), false).unwrap().current,
            0.0
        );
    }

    #[test]
    fn semantic_edges_are_frame_stable_and_short_taps_survive_polling() {
        let mut state = Samples {
            enabled: true,
            ..Samples::default()
        };
        state.pending[0] = true;
        let down = Sample {
            current: 1.0,
            previous: 0.0,
        };
        assert_eq!(state.query(PHONE_CANCEL, (1, 0), false), Some(down));
        assert_eq!(state.query(PHONE_CANCEL, (1, 0), false), Some(down));
        assert_eq!(
            state.query(INTERACTION_CANCEL, (1, 0), false),
            Some(Sample::default())
        );
        assert_eq!(
            state.query(PHONE_CANCEL, (2, 0), false),
            Some(Sample {
                current: 0.0,
                previous: 1.0
            })
        );
        assert_eq!(
            state.query(PHONE_CANCEL, (3, 0), false),
            Some(Sample::default())
        );
        state.enabled = false;
        assert_eq!(state.query(PHONE_CANCEL, (4, 0), false), None);
        assert_eq!(state.query(0, (4, 0), false), None);
    }

    #[test]
    fn frontend_back_and_world_interaction_back_keep_independent_keys_and_edges() {
        let cfg = build_bindings(&parse_ini_text(
            "cancel=U\ninteraction_cancel=Y\nphone_cancel=O\n",
        ));
        let mut state = Samples {
            enabled: true,
            ..Samples::default()
        };
        state.held[1] = true;
        assert_eq!(
            state.query(INTERACTION_CANCEL, (1, 0), false),
            Some(Sample {
                current: 1.0,
                previous: 0.0
            })
        );
        assert_eq!(
            state.query(INTERACTION_CANCEL, (1, 0), true),
            Some(Sample::default())
        );
        assert_eq!(
            icon_for(&cfg, INTERACTION_CANCEL, false),
            larp_game::prompts::palette_icon_for_vk(b'Y')
        );
        assert_eq!(
            icon_for(&cfg, INTERACTION_CANCEL, true),
            larp_game::prompts::palette_icon_for_vk(b'U')
        );
        assert_eq!(
            icon_for(&cfg, PHONE_CANCEL, true),
            larp_game::prompts::palette_icon_for_vk(b'O')
        );
    }

    #[test]
    fn menu_round_trip_restores_action_bindings_without_crouch_or_jump_aliases() {
        let cfg = build_bindings(&parse_ini_text(
            "crouch=Ctrl\njump=Space\nconfirm=Enter\ncancel=Backspace\nphone_cancel=O\ninteraction_cancel=Y\n",
        ));
        let mut state = Samples {
            enabled: true,
            ..Samples::default()
        };
        let crouch = ACTIONS.iter().position(|a| a.key == "crouch").unwrap();
        let jump = ACTIONS.iter().position(|a| a.key == "jump").unwrap();
        for (frame, frontend) in [false, true, false].into_iter().enumerate() {
            let epoch = (frame as u32 + 1, if frontend { 10 } else { 0 });
            state.held = [false; SAMPLE_COUNT];
            state.held[crouch] = true;
            state.held[jump] = true;
            for hash in [
                PHONE_CANCEL,
                INTERACTION_CANCEL,
                FRONTEND_ACCEPT,
                FRONTEND_SELECT,
            ] {
                assert_eq!(state.query(hash, epoch, frontend).unwrap().current, 0.0);
            }
            assert_eq!(
                icon_for(&cfg, PHONE_CANCEL, frontend),
                larp_game::prompts::palette_icon_for_vk(b'O')
            );
            assert_eq!(
                icon_for(&cfg, INTERACTION_CANCEL, frontend),
                larp_game::prompts::palette_icon_for_vk(if frontend { 0x08 } else { b'Y' })
            );
            assert_eq!(
                icon_for(&cfg, FRONTEND_ACCEPT, frontend),
                larp_game::prompts::palette_icon_for_vk(0x0d)
            );
        }
        state.held = [false; SAMPLE_COUNT];
        state.held[0] = true;
        state.held[1] = true;
        state.held[CONFIRM_INDEX] = true;
        for hash in [
            PHONE_CANCEL,
            INTERACTION_CANCEL,
            FRONTEND_ACCEPT,
            FRONTEND_SELECT,
        ] {
            assert_eq!(state.query(hash, (4, 0), false).unwrap().current, 1.0);
        }
        assert_eq!(
            state
                .query(ACTIONS[crouch].hash, (4, 0), false)
                .unwrap()
                .current,
            0.0
        );
        assert_eq!(
            state
                .query(ACTIONS[jump].hash, (4, 0), false)
                .unwrap()
                .current,
            0.0
        );
    }

    #[test]
    fn remapped_melee_block_replaces_shared_jump_instead_of_adding_an_alias() {
        let cfg = build_bindings(&parse_ini_text("jump=Space\nmelee_block=B\n"));
        let block = ACTIONS.iter().position(|a| a.key == "melee_block").unwrap();
        let jump = ACTIONS.iter().position(|a| a.key == "jump").unwrap();
        let keys = [KeyState {
            virtual_key: 0x20,
            ..KeyState::default()
        }];
        let mut state = Samples {
            enabled: true,
            ..Samples::default()
        };
        state.held[jump] = pair_held(&keys, 0, &cfg.semantic[jump]);
        state.held[block] = pair_held(&keys, 0, &cfg.semantic[block]);
        assert_eq!(
            state
                .query(ACTIONS[jump].hash, (1, 0), false)
                .unwrap()
                .current,
            1.0
        );
        assert_eq!(
            state.query(ACTIONS[block].hash, (1, 0), false),
            Some(Sample::default())
        );
        let keys = [KeyState {
            virtual_key: b'B',
            ..KeyState::default()
        }];
        state.held[jump] = pair_held(&keys, 0, &cfg.semantic[jump]);
        state.held[block] = pair_held(&keys, 0, &cfg.semantic[block]);
        assert_eq!(
            state.query(ACTIONS[block].hash, (2, 0), false),
            Some(Sample {
                current: 1.0,
                previous: 0.0
            })
        );
        assert_eq!(
            state
                .query(ACTIONS[jump].hash, (2, 0), false)
                .unwrap()
                .current,
            0.0
        );
        assert_eq!(
            icon_for(&cfg, ACTIONS[block].hash, false),
            larp_game::prompts::palette_icon_for_vk(b'B')
        );
    }

    #[test]
    fn every_semantic_action_inherits_two_unique_keys_and_explicit_none_wins() {
        for (index, action) in ACTIONS.iter().enumerate() {
            let parent = action.inherit.unwrap_or(action.key);
            let text = format!("{parent}=U,U,O,P\n");
            let cfg = build_bindings(&parse_ini_text(&text));
            assert_eq!(cfg.semantic[index], [b'U', b'O'], "{}", action.key);
            let text = format!("{text}{}=none\n", action.key);
            let cfg = build_bindings(&parse_ini_text(&text));
            assert!(cfg.semantic[index].is_empty(), "{}", action.key);
        }
    }

    #[test]
    fn semantic_cancel_bindings_are_independent_and_never_add_a_pad_button() {
        let cfg = build_bindings(&parse_ini_text(
            "crouch=Ctrl\ncancel=Backspace\nphone_cancel=U,U,O,P\ninteraction_cancel=Y\n",
        ));
        assert_eq!(&cfg.semantic[..2], &[vec![b'U', b'O'], vec![b'Y']]);
        assert_eq!(
            keyboard_pad(
                &cfg,
                &[KeyState {
                    virtual_key: b'U',
                    ..KeyState::default()
                }],
                0,
                crate::vehicle::Seat::None,
                false,
                false
            ),
            PadState::default()
        );
        let inherited = build_bindings(&parse_ini_text("cancel=U,O,P\n"));
        assert_eq!(
            &inherited.semantic[..2],
            &[vec![b'U', b'O'], vec![b'U', b'O']]
        );
        let unbound = build_bindings(&parse_ini_text("phone_cancel=none\n"));
        assert!(unbound.semantic[0].is_empty());
    }
}
