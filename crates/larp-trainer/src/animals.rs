//! Kerosene-compatible controls for animal player models.
//!
//! The game owns the actual animal tasks.  We only queue the native calls on
//! the elected script thread so menu input never waits on a game tick.

use crate::lang::tr;
use crate::locate::Game;
use crate::scriptthread::native;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};

pub const GET_IS_ANIMAL: u64 = 0x0BAB_99D6_65EF_F0E3;
pub const GET_IS_BIRD: u64 = 0x9ED3_B656_3CB9_5AB9;
pub const TASK_COMBAT_ANIMAL_CHARGE_PED: u64 = 0x3066_0C97_11C5_5BEB;
pub const TASK_COMBAT_ANIMAL_WARN: u64 = 0x8499_F169_069F_0C2A;
pub const TASK_FLY_TO_COORD: u64 = 0x6258_DFBD_2930_3D2A;
pub const TASK_JUMP: u64 = 0xFB1F_984E_F51B_F79E;
pub const TASK_BARK: u64 = 0xC94D_0C0D_7C40_3E07;
pub const PLAY_PAIN: u64 = 0xFC75_A313_4365_1E99;

/// Whether the Animal Controls actions are available from the trainer menu.
pub static ENABLED: AtomicBool = AtomicBool::new(true);
static IS_ANIMAL: AtomicBool = AtomicBool::new(false);
static IS_BIRD: AtomicBool = AtomicBool::new(false);
type ClassificationReceiver = Mutex<Option<mpsc::Receiver<(bool, bool)>>>;
static CLASSIFICATION: OnceLock<ClassificationReceiver> = OnceLock::new();

fn classification() -> &'static ClassificationReceiver {
    CLASSIFICATION.get_or_init(|| Mutex::new(None))
}

pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn toggle() -> bool {
    let next = !ENABLED.load(Ordering::Relaxed);
    ENABLED.store(next, Ordering::Relaxed);
    next
}

pub fn is_animal() -> bool {
    IS_ANIMAL.load(Ordering::Relaxed)
}

pub fn is_bird() -> bool {
    IS_BIRD.load(Ordering::Relaxed)
}

pub fn label() -> String {
    format!(
        "{}: {}{}",
        tr("Animal Controls"),
        tr(if ENABLED.load(Ordering::Relaxed) {
            "on"
        } else {
            "off"
        }),
        if is_animal() {
            if is_bird() {
                format!(" ({})", tr("bird"))
            } else {
                format!(" ({})", tr("animal"))
            }
        } else {
            String::new()
        }
    )
}

fn queue(g: &Game, action: usize) -> String {
    if !ENABLED.load(Ordering::Relaxed) {
        return tr("Animal Controls are off").into();
    }
    let Ok(me) = crate::game::player_ped(g) else {
        return tr("no player").into();
    };
    let Some(position) = crate::game::world_position(me) else {
        return tr("no player").into();
    };
    let base = g.base;
    let target = crate::people::peds_near(g, me, position, 12.0)
        .into_iter()
        .next();
    let bird = is_bird();
    let Some(_) = crate::scriptthread::try_call_async(move || {
        let me_handle = crate::scriptthread::handle_of(base, me);
        match action {
            0 => {
                if let Some(target) = target {
                    let target_handle = crate::scriptthread::handle_of(base, target);
                    native(
                        TASK_COMBAT_ANIMAL_CHARGE_PED,
                        &[
                            me_handle[0],
                            me_handle[1],
                            target_handle[0],
                            target_handle[1],
                            0,
                            1,
                        ],
                    );
                }
            }
            1 => {
                native(TASK_JUMP, &[me_handle[0], me_handle[1], 1]);
                if bird {
                    // Kerosene gives birds an explicit upward flight task.  The
                    // position is intentionally small and relative to the
                    // current player so this remains safe in confined spaces.
                    if let Some(p) = crate::game::world_position(me) {
                        let destination = [p[0], p[1], p[2] + 8.0];
                        let v = crate::scriptthread::v3(destination);
                        native(
                            TASK_FLY_TO_COORD,
                            &[
                                me_handle[0],
                                me_handle[1],
                                u64::from(2.0f32.to_bits()),
                                v[0],
                                v[1],
                                0,
                                0,
                            ],
                        );
                    }
                }
            }
            _ => {
                if let Some(target) = target {
                    let target_handle = crate::scriptthread::handle_of(base, target);
                    if bird {
                        native(
                            TASK_BARK,
                            &[
                                me_handle[0],
                                me_handle[1],
                                target_handle[0],
                                target_handle[1],
                                0,
                            ],
                        );
                    } else {
                        native(
                            TASK_COMBAT_ANIMAL_WARN,
                            &[
                                me_handle[0],
                                me_handle[1],
                                target_handle[0],
                                target_handle[1],
                                1500,
                            ],
                        );
                    }
                } else {
                    native(PLAY_PAIN, &[me_handle[0], me_handle[1], 1, 0, 0]);
                }
            }
        }
    }) else {
        return tr("Animal action could not be queued").into();
    };
    tr("Animal action queued").into()
}

pub fn attack(g: &Game) -> String {
    queue(g, 0)
}

pub fn jump(g: &Game) -> String {
    queue(g, 1)
}

pub fn call(g: &Game) -> String {
    queue(g, 2)
}

/// Polls the current player classification without blocking the worker.
pub fn tick(g: &Game) {
    let slot = classification();
    {
        let mut pending = slot.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(rx) = pending.as_ref() {
            match rx.try_recv() {
                Ok((animal, bird)) => {
                    IS_ANIMAL.store(animal, Ordering::Relaxed);
                    IS_BIRD.store(animal && bird, Ordering::Relaxed);
                    *pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => *pending = None,
                Err(mpsc::TryRecvError::Empty) => return,
            }
        }
    }
    let Ok(me) = crate::game::player_ped(g) else {
        return;
    };
    let base = g.base;
    let Some(rx) = crate::scriptthread::try_call_async(move || {
        let h = crate::scriptthread::handle_of(base, me);
        (
            native(GET_IS_ANIMAL, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0),
            native(GET_IS_BIRD, &[h[0], h[1]]).is_some_and(|r| r[0] & 0xff != 0),
        )
    }) else {
        return;
    };
    *slot.lock().unwrap_or_else(|error| error.into_inner()) = Some(rx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kerosene_animal_native_contract_is_stable() {
        assert_eq!(GET_IS_ANIMAL, 0x0BAB_99D6_65EF_F0E3);
        assert_eq!(GET_IS_BIRD, 0x9ED3_B656_3CB9_5AB9);
        assert_eq!(TASK_COMBAT_ANIMAL_CHARGE_PED, 0x3066_0C97_11C5_5BEB);
        assert_eq!(TASK_COMBAT_ANIMAL_WARN, 0x8499_F169_069F_0C2A);
        assert_eq!(TASK_FLY_TO_COORD, 0x6258_DFBD_2930_3D2A);
        assert_eq!(TASK_JUMP, 0xFB1F_984E_F51B_F79E);
        assert_eq!(TASK_BARK, 0xC94D_0C0D_7C40_3E07);
        assert_eq!(PLAY_PAIN, 0xFC75_A313_4365_1E99);
    }
}
