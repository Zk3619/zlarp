use crate::locate::Game;
use crate::scriptthread::{SET_ENTITY_COORDS, native};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const SET_ENTITY_HEADING: u64 = 0xBA3B_9AE4_30D4_63F9;
const IS_PED_SHOOTING: u64 = 0x32F8_0E5E_CB9E_97D7;
const IS_PED_DEAD_OR_DYING: u64 = 0x7736_AFC7_CCE8_2124;
const GET_PED_MAX_HEALTH: u64 = 0x17CD_B10C_B8FF_5BE9;
const SET_ENTITY_HEALTH: u64 = 0x7420_54EA_53D8_9812;
const TASK_GO_STRAIGHT_TO_COORD: u64 = 0xB0E1_9074_2894_A84B;
const TASK_STAND_STILL: u64 = 0x126C_E6A6_6E64_1EC1;
const CLEAR_PED_TASKS: u64 = 0xE950_0D32_1E10_C3ED;
const MAX_WORLD_COORD: f32 = 200_000.0;
const MAX_REMOTE_SPEED: f32 = 250.0;
const PED_STREAM_DISTANCE: f32 = 400.0;
const MAX_PREDICTION: Duration = Duration::from_millis(120);
const STALE_AFTER: Duration = Duration::from_secs(2);
const SMOOTHING_SECONDS: f32 = 0.09;
const WALK_SPEED: f32 = 1.6;
const RUN_SPEED: f32 = 3.0;
const MOVING_SPEED_THRESHOLD: f32 = 0.65;
const STOP_DISTANCE: f32 = 1.25;
const SNAP_DISTANCE: f32 = 12.0;
const TASK_GOAL_REFRESH_DISTANCE: f32 = 1.0;
const TASK_REFRESH_INTERVAL: Duration = Duration::from_millis(900);
const FLAG_SHOOTING: u16 = 1 << 2;
const FLAG_DEAD: u16 = 1 << 3;

static ONLINE: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_online(online: bool) {
    ONLINE.store(online, Ordering::Release);
    if !online {
        *requested_model().lock().unwrap_or_else(|e| e.into_inner()) = None;
        publish(Vec::new());
        clear_remotes();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub id: u16,
    pub model: u64,
    pub position: [f32; 3],
    pub heading: f32,
    pub velocity: [f32; 3],
    pub flags: u16,
    pub received_at: Instant,
}

struct RemotePed {
    model: u64,
    handle: [u64; 2],
    position: [f32; 3],
    heading: f32,
    flags: u16,
    updated_at: Instant,
    task_target: [f32; 3],
    task_updated_at: Instant,
    moving: bool,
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

fn requested_model() -> &'static Mutex<Option<(u64, Instant)>> {
    static REQUESTED: OnceLock<Mutex<Option<(u64, Instant)>>> = OnceLock::new();
    REQUESTED.get_or_init(|| Mutex::new(None))
}

pub(crate) fn request_local_model(model: u64) {
    *requested_model().lock().unwrap_or_else(|e| e.into_inner()) = Some((model, Instant::now()));
}

pub(crate) fn publish(players: Vec<Player>) {
    *incoming().lock().unwrap_or_else(|e| e.into_inner()) = players;
}

pub(crate) fn local_player() -> Option<Player> {
    *local_slot().lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn tick(g: &Game) {
    sample_local(g);
    if !ONLINE.load(Ordering::Acquire) {
        return;
    }
    apply_requested_model(g);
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
        if !safe_position(player.position)
            || !player.heading.is_finite()
            || !safe_velocity(player.velocity)
            || player.received_at.elapsed() > STALE_AFTER
        {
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
        let target = predicted_position(player, Instant::now());
        if let Some(ped) = active.get_mut(&id) {
            sync_life_state(ped.handle, ped.flags, player.flags);
            ped.flags = player.flags;
            let now = Instant::now();
            let elapsed = now.duration_since(ped.updated_at).as_secs_f32();
            let alpha = (elapsed / (SMOOTHING_SECONDS + elapsed)).clamp(0.0, 1.0);
            for (position, target) in ped.position.iter_mut().zip(target) {
                *position += (target - *position) * alpha;
            }
            ped.heading = blend_heading(ped.heading, player.heading, alpha);
            ped.updated_at = now;
            sync_remote_motion(ped, player, target, now);
            continue;
        }
        if !crate::people::is_valid_remote_model(player.model) {
            continue;
        }
        if let Some((handle, _)) =
            crate::people::create(g, player.model, player.position, player.heading, |_, _| {})
        {
            sync_life_state(handle, 0, player.flags);
            let now = Instant::now();
            let mut ped = RemotePed {
                model: player.model,
                handle,
                position: target,
                heading: player.heading,
                flags: player.flags,
                updated_at: now,
                task_target: player.position,
                task_updated_at: now,
                moving: false,
            };
            sync_remote_motion(&mut ped, player, target, now);
            active.insert(id, ped);
        }
    }
}

fn apply_requested_model(g: &Game) {
    let Some((model, requested_at)) = *requested_model().lock().unwrap_or_else(|e| e.into_inner())
    else {
        return;
    };
    if local_player().is_some_and(|player| player.model == model) {
        *requested_model().lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    if requested_at.elapsed() < Duration::from_millis(1500)
        || !crate::people::is_valid_remote_model(model)
        || crate::swap::is_borrowed()
    {
        return;
    }
    let name = crate::people::name_of(g, model);
    let result = crate::swap::play_as(g, model, &name);
    if result.starts_with("experimental:") {
        *requested_model().lock().unwrap_or_else(|e| e.into_inner()) =
            Some((model, Instant::now()));
    } else {
        *requested_model().lock().unwrap_or_else(|e| e.into_inner()) =
            Some((model, Instant::now()));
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
        let handle = crate::scriptthread::handle_of(g.base, ped);
        if handle[0] == 0 {
            return None;
        }
        let heading = crate::scriptthread::call(move || {
            native(GET_ENTITY_HEADING, &handle).map(|result| f32::from_bits(result[0] as u32))
        })??;
        let flags = crate::scriptthread::call(move || {
            let mut flags = 0;
            if native(IS_PED_SHOOTING, &handle).is_some_and(|result| result[0] & 0xff != 0) {
                flags |= FLAG_SHOOTING;
            }
            if native(IS_PED_DEAD_OR_DYING, &[handle[0], handle[1], 1])
                .is_some_and(|result| result[0] & 0xff != 0)
            {
                flags |= FLAG_DEAD;
            }
            flags
        })?;
        Some(Player {
            id: 0,
            model,
            position,
            heading,
            velocity: [0.0; 3],
            flags,
            received_at: Instant::now(),
        })
    });
    *local_slot().lock().unwrap_or_else(|e| e.into_inner()) = current;
}

fn safe_position(position: [f32; 3]) -> bool {
    position
        .iter()
        .all(|value| value.is_finite() && value.abs() <= MAX_WORLD_COORD)
}

fn safe_velocity(velocity: [f32; 3]) -> bool {
    velocity.iter().all(|value| value.is_finite())
        && velocity.iter().map(|value| value * value).sum::<f32>()
            <= MAX_REMOTE_SPEED * MAX_REMOTE_SPEED
}

fn predicted_position(player: Player, now: Instant) -> [f32; 3] {
    let dt = now
        .saturating_duration_since(player.received_at)
        .min(MAX_PREDICTION)
        .as_secs_f32();
    std::array::from_fn(|axis| player.position[axis] + player.velocity[axis] * dt)
}

fn blend_heading(current: f32, target: f32, alpha: f32) -> f32 {
    let delta = (target - current + 540.0).rem_euclid(360.0) - 180.0;
    (current + delta * alpha).rem_euclid(360.0)
}

fn sync_life_state(handle: [u64; 2], previous: u16, next: u16) {
    let Some(is_dead) = life_state_change(previous, next) else {
        return;
    };
    crate::scriptthread::call(move || {
        let health = if is_dead {
            Some(0)
        } else {
            native(GET_PED_MAX_HEALTH, &[handle[0], handle[1]]).map(|result| result[0] as u32)
        };
        if let Some(health) = health {
            native(
                SET_ENTITY_HEALTH,
                &[handle[0], handle[1], u64::from(health), 0, 0, 1, 1],
            );
        }
    });
}

fn life_state_change(previous: u16, next: u16) -> Option<bool> {
    let was_dead = previous & FLAG_DEAD != 0;
    let is_dead = next & FLAG_DEAD != 0;
    (was_dead != is_dead).then_some(is_dead)
}

fn sync_remote_motion(ped: &mut RemotePed, player: Player, target: [f32; 3], now: Instant) {
    let error = distance_squared(ped.position, target).sqrt();
    if error > SNAP_DISTANCE {
        move_ped(ped.handle, target, player.heading);
        ped.position = target;
        ped.heading = player.heading;
        ped.task_target = target;
        ped.task_updated_at = now;
        ped.moving = false;
        return;
    }

    let speed = player
        .velocity
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    let dead = player.flags & FLAG_DEAD != 0;
    if dead {
        if ped.moving {
            clear_ped_tasks(ped.handle);
        }
        ped.moving = false;
        return;
    }
    let should_move = remote_should_move(speed, error, dead);
    if !should_move {
        if ped.moving || angular_difference(ped.heading, player.heading).abs() > 8.0 {
            stop_ped(ped.handle, player.heading);
        }
        ped.heading = player.heading;
        ped.moving = false;
        return;
    }

    let refresh = !ped.moving
        || distance_squared(ped.task_target, target)
            >= TASK_GOAL_REFRESH_DISTANCE * TASK_GOAL_REFRESH_DISTANCE
        || now.saturating_duration_since(ped.task_updated_at) >= TASK_REFRESH_INTERVAL;
    if refresh {
        task_walk_to(
            ped.handle,
            target,
            if speed >= 2.2 { RUN_SPEED } else { WALK_SPEED },
        );
        ped.task_target = target;
        ped.task_updated_at = now;
    }
    ped.moving = true;
}

fn task_walk_to(handle: [u64; 2], target: [f32; 3], speed: f32) {
    let args = [
        handle[0],
        handle[1],
        u64::from(target[0].to_bits()),
        u64::from(target[1].to_bits()),
        u64::from(target[2].to_bits()),
        u64::from(speed.to_bits()),
        20_000,
        0,
        0,
        u64::from(0.5f32.to_bits()),
        u64::from(0.0f32.to_bits()),
        0,
    ];
    crate::scriptthread::call(move || {
        native(TASK_GO_STRAIGHT_TO_COORD, &args);
    });
}

fn stop_ped(handle: [u64; 2], heading: f32) {
    crate::scriptthread::call(move || {
        native(TASK_STAND_STILL, &[handle[0], handle[1], u64::MAX]);
        native(
            SET_ENTITY_HEADING,
            &[handle[0], handle[1], u64::from(heading.to_bits())],
        );
    });
}

fn clear_ped_tasks(handle: [u64; 2]) {
    crate::scriptthread::call(move || {
        native(CLEAR_PED_TASKS, &[handle[0], handle[1], 0, 0]);
    });
}

fn remote_should_move(speed: f32, error: f32, dead: bool) -> bool {
    !dead && (speed >= MOVING_SPEED_THRESHOLD || error >= STOP_DISTANCE)
}

fn distance_squared(left: [f32; 3], right: [f32; 3]) -> f32 {
    (0..3).map(|axis| (left[axis] - right[axis]).powi(2)).sum()
}

fn angular_difference(left: f32, right: f32) -> f32 {
    (right - left + 540.0).rem_euclid(360.0) - 180.0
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
        assert!(!safe_velocity([MAX_REMOTE_SPEED + 1.0, 0.0, 0.0]));
    }

    #[test]
    fn prediction_is_bounded_and_heading_uses_shortest_arc() {
        let player = Player {
            id: 1,
            model: 1,
            position: [10.0, 0.0, 0.0],
            heading: 1.0,
            velocity: [100.0, 0.0, 0.0],
            flags: 0,
            received_at: Instant::now() - Duration::from_secs(1),
        };
        assert!((predicted_position(player, Instant::now())[0] - 22.0).abs() < 0.2);
        assert!((blend_heading(359.0, 1.0, 0.5) - 0.0).abs() < 0.01);
    }

    #[test]
    fn life_state_changes_only_on_death_and_respawn_edges() {
        assert_eq!(life_state_change(0, 0), None);
        assert_eq!(life_state_change(0, FLAG_DEAD), Some(true));
        assert_eq!(life_state_change(FLAG_DEAD, FLAG_DEAD), None);
        assert_eq!(life_state_change(FLAG_DEAD, 0), Some(false));
    }

    #[test]
    fn remote_motion_uses_distance_and_speed_to_choose_walk_or_stop() {
        assert!(remote_should_move(0.0, 2.0, false));
        assert!(remote_should_move(1.0, 0.0, false));
        assert!(!remote_should_move(0.0, 0.0, false));
        assert!(!remote_should_move(5.0, 3.0, true));
    }
}
