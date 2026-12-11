use crate::locate::Game;
use crate::scriptthread::{SET_ENTITY_COORDS, native};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const SET_ENTITY_HEADING: u64 = 0xBA3B_9AE4_30D4_63F9;
const MAX_WORLD_COORD: f32 = 200_000.0;
const PED_STREAM_DISTANCE: f32 = 400.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub id: u16,
    pub model: u64,
    pub position: [f32; 3],
    pub heading: f32,
}

struct RemotePed {
    model: u64,
    handle: [u64; 2],
}

fn local_slot() -> &'static Mutex<Option<Player>> {
    static LOCAL: OnceLock<Mutex<Option<Player>>> = OnceLock::new();
    LOCAL.get_or_init(|| Mutex::new(None))
}

fn incoming() -> &'static Mutex<Vec<Player>> {
    static INCOMING: OnceLock<Mutex<Vec<Player>>> = OnceLock::new();
    INCOMING.get_or_init(|| Mutex::new(Vec::new()))
}

fn remotes() -> &'static Mutex<HashMap<u16, RemotePed>> {
    static REMOTES: OnceLock<Mutex<HashMap<u16, RemotePed>>> = OnceLock::new();
    REMOTES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn publish(players: Vec<Player>) {
    *incoming().lock().unwrap_or_else(|e| e.into_inner()) = players;
}

pub(crate) fn local_player() -> Option<Player> {
    *local_slot().lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn tick(g: &Game) {
    sample_local(g);
    let Some(local) = local_player() else {
        clear_remotes();
        return;
    };
    let mut desired = HashMap::new();
    for player in incoming()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .copied()
    {
        if !safe_position(player.position) || !player.heading.is_finite() {
            continue;
        }
        let dx = player.position[0] - local.position[0];
        let dy = player.position[1] - local.position[1];
        let dz = player.position[2] - local.position[2];
        if dx * dx + dy * dy + dz * dz > PED_STREAM_DISTANCE * PED_STREAM_DISTANCE {
            continue;
        }
        if crate::people::models()
            .iter()
            .any(|(hash, name)| *hash == player.model && name != "?")
        {
            desired.insert(player.id, player);
        }
    }

    let mut active = remotes().lock().unwrap_or_else(|e| e.into_inner());
    let remove: Vec<_> = active
        .iter()
        .filter_map(|(&id, ped)| match desired.get(&id) {
            Some(player) if player.model == ped.model => None,
            _ => Some(id),
        })
        .collect();
    for id in remove {
        if let Some(ped) = active.remove(&id) {
            delete_ped(ped.handle);
        }
    }

    for (id, player) in desired {
        if let Some(ped) = active.get(&id) {
            move_ped(ped.handle, player.position, player.heading);
            continue;
        }
        if !crate::people::is_valid_remote_model(player.model) {
            continue;
        }
        if let Some((handle, _)) =
            crate::people::create(g, player.model, player.position, player.heading, |_, _| {})
        {
            active.insert(
                id,
                RemotePed {
                    model: player.model,
                    handle,
                },
            );
        }
    }
}

pub(crate) fn shutdown(_g: &Game) {
    clear_remotes();
    *local_slot().lock().unwrap_or_else(|e| e.into_inner()) = None;
    incoming().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn clear_remotes() {
    let mut active = remotes().lock().unwrap_or_else(|e| e.into_inner());
    for (_, ped) in active.drain() {
        delete_ped(ped.handle);
    }
}

fn sample_local(g: &Game) {
    let current = crate::game::player_ped(g).ok().and_then(|ped| {
        let position = crate::game::world_position(ped)?;
        let model = crate::game::model_hash(ped)?;
        let heading = crate::scriptthread::call(move || {
            native(GET_ENTITY_HEADING, &[ped]).map(|result| f32::from_bits(result[0] as u32))
        })??;
        Some(Player {
            id: 0,
            model,
            position,
            heading,
        })
    });
    *local_slot().lock().unwrap_or_else(|e| e.into_inner()) = current;
}

fn safe_position(position: [f32; 3]) -> bool {
    position
        .iter()
        .all(|value| value.is_finite() && value.abs() <= MAX_WORLD_COORD)
}

fn move_ped(handle: [u64; 2], position: [f32; 3], heading: f32) {
    let args = [
        handle[0],
        handle[1],
        u64::from(position[0].to_bits()),
        u64::from(position[1].to_bits()),
        u64::from(position[2].to_bits()),
        0,
        1,
        1,
        0,
        u64::from((-1.0f32).to_bits()),
    ];
    crate::scriptthread::call(move || {
        native(SET_ENTITY_COORDS, &args);
        native(
            SET_ENTITY_HEADING,
            &[handle[0], handle[1], u64::from(heading.to_bits())],
        );
    });
}

fn delete_ped(handle: [u64; 2]) {
    crate::scriptthread::call(move || {
        native(crate::people::DELETE_PED, &[handle[0], handle[1]]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_coordinates_must_be_finite_and_bounded() {
        assert!(safe_position([0.0, -12.0, 40.0]));
        assert!(!safe_position([f32::NAN, 0.0, 0.0]));
        assert!(!safe_position([MAX_WORLD_COORD + 1.0, 0.0, 0.0]));
    }
}
