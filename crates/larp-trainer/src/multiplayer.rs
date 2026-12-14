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
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const GET_ENTITY_COORDS: u64 = crate::scriptthread::GET_ENTITY_COORDS;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const GET_SEAT_PED_IS_USING: u64 = 0xDDD5_FF1A_B189_34A8;
/// GET_ENTITY_VELOCITY, **not** SET_ENTITY_VELOCITY. This line used to carry the setter's hash
/// (`0x9169_2E90_E366_4484`) — the two natives share nothing but the name — so `sample_local` below called
/// SET_ENTITY_VELOCITY with only the two-word handle and no vector: the game read (0,0,0) from the empty argument
/// slots and zeroed the car's velocity every time the local vehicle was sampled. That was the "the car stops dead
/// by itself" bug: no module wrote a velocity, the stop watch saw no write (a call with no vector slots had
/// nothing to test), and the ring showed this hash on the car at every stop.
const GET_ENTITY_VELOCITY: u64 = 0x4805_D2B1_D8CF_94A9;
const GET_ENTITY_ROTATION: u64 = 0x3CD3_4B70_1F63_5079;
const GET_VEHICLE_DOOR_ANGLE_RATIO: u64 = 0x098A_5D55_219F_EBD4;
const SET_VEHICLE_DOORS_SHUT: u64 = 0xA4EE_0DA5_5B00_329B;
const SET_VEHICLE_DOOR_OPEN: u64 = 0x5B98_DBED_AAF3_1C6D;
const SET_ENTITY_ROTATION: u64 = 0x0121_BBE1_6337_CEB2;
const SET_ENTITY_VELOCITY: u64 = 0x9169_2E90_E366_4484;
const DELETE_VEHICLE: u64 = 0x73B5_8F07_1DF5_6F62;
const TASK_ENTER_VEHICLE: u64 = 0xB92F_6357_3DF1_AF55;
const TASK_LEAVE_VEHICLE: u64 = 0x5B6F_41FD_2C24_319E;
const IS_PED_IN_VEHICLE: u64 = 0xD864_4624_5C11_B5F8;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedVehicle {
    pub id: u16,
    pub model: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub velocity: [f32; 3],
    pub flags: u16,
}

#[derive(Clone, Copy)]
struct RemoteVehicle {
    handle: [u64; 2],
    position: [f32; 3],
    last_applied: Instant,
}

fn shared_vehicles() -> &'static Mutex<Vec<SharedVehicle>> {
    static VEHICLES: OnceLock<Mutex<Vec<SharedVehicle>>> = OnceLock::new();
    VEHICLES.get_or_init(|| Mutex::new(Vec::new()))
}

fn remote_vehicles() -> &'static Mutex<HashMap<u16, RemoteVehicle>> {
    static VEHICLES: OnceLock<Mutex<HashMap<u16, RemoteVehicle>>> = OnceLock::new();
    VEHICLES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn pending_vehicle_spawns() -> &'static Mutex<std::collections::HashSet<u16>> {
    static PENDING: OnceLock<Mutex<std::collections::HashSet<u16>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

fn queue_remote_vehicle_spawn(g: &Game, id: u16, model: u64, position: [f32; 3], heading: f32) {
    {
        let mut pending = pending_vehicle_spawns()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if pending.contains(&id) || pending.len() >= 8 || model == 0 {
            return;
        }
        pending.insert(id);
    }
    let game = *g;
    std::thread::spawn(move || {
        let handle = crate::scriptspawn::vehicle(&game, model, position, heading);
        if let Some(handle) = handle.filter(|handle| handle[0] != 0) {
            let still_live = ONLINE.load(Ordering::Acquire)
                && shared_vehicles()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .iter()
                    .any(|vehicle| vehicle.id == id);
            if still_live {
                remote_vehicles()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(
                        id,
                        RemoteVehicle {
                            handle,
                            position,
                            last_applied: Instant::now(),
                        },
                    );
            } else {
                crate::scriptthread::call(move || {
                    native(DELETE_VEHICLE, &[handle[0], handle[1]]);
                });
            }
        }
        pending_vehicle_spawns()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id);
    });
}

pub fn sync_vehicles(vehicles: Vec<SharedVehicle>) {
    let live = vehicles
        .iter()
        .map(|vehicle| vehicle.id)
        .collect::<std::collections::HashSet<_>>();
    let removed = {
        let mut replicas = remote_vehicles().lock().unwrap_or_else(|e| e.into_inner());
        let stale = replicas
            .keys()
            .copied()
            .filter(|id| !live.contains(id))
            .collect::<Vec<_>>();
        stale
            .into_iter()
            .filter_map(|id| replicas.remove(&id))
            .collect::<Vec<_>>()
    };
    for vehicle in removed {
        let handle = vehicle.handle;
        crate::scriptthread::call(move || {
            native(DELETE_VEHICLE, &[handle[0], handle[1]]);
        });
    }
    *shared_vehicles().lock().unwrap_or_else(|e| e.into_inner()) = vehicles;
}

pub fn shared_vehicle_id(handle: [u64; 2]) -> Option<u16> {
    remote_vehicles()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find_map(|(&id, vehicle)| (vehicle.handle == handle).then_some(id))
}

pub(crate) fn set_online(online: bool) {
    ONLINE.store(online, Ordering::Release);
    if !online {
        *requested_model().lock().unwrap_or_else(|e| e.into_inner()) = None;
        *requested_look().lock().unwrap_or_else(|e| e.into_inner()) = None;
        publish(Vec::new());
        clear_remotes();
        for vehicle in remote_vehicles()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain()
            .map(|(_, vehicle)| vehicle)
        {
            let handle = vehicle.handle;
            crate::scriptthread::call(move || {
                native(DELETE_VEHICLE, &[handle[0], handle[1]]);
            });
        }
        shared_vehicles()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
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
    /// Server entity id and seat (seat zero is the driver).
    pub vehicle: u16,
    pub seat: u8,
    pub vehicle_model: u64,
    pub vehicle_position: Option<[f32; 3]>,
    pub vehicle_flags: u16,
    pub received_at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalVehicle {
    pub handle: [u64; 2],
    pub model: u64,
    pub position: [f32; 3],
    pub heading: f32,
    pub rotation: [f32; 3],
    pub velocity: [f32; 3],
    pub door_flags: u16,
    /// Protocol seat index: driver is zero, passenger seats follow.
    pub seat: u8,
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
    seated: Option<(u16, u8)>,
    seated_vehicle: Option<[u64; 2]>,
    door_state: Option<(u16, u16, [u64; 2])>,
    seat_task_at: Option<Instant>,
}

fn local_slot() -> &'static Mutex<Option<Player>> {
    static LOCAL: OnceLock<Mutex<Option<Player>>> = OnceLock::new();
    LOCAL.get_or_init(|| Mutex::new(None))
}

fn local_vehicle_slot() -> &'static Mutex<Option<LocalVehicle>> {
    static SLOT: OnceLock<Mutex<Option<LocalVehicle>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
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

/// A look request is queued for the game thread like a model request, but it
/// dresses a protagonist in the selected model's outfit instead of borrowing
/// that ped. Kept separate from `requested_model` because the latter drives
/// `swap::play_as`; a look may also switch the protagonist (Match Body) and
/// must then still report the *selected* model to the server.
/// (model, last attempt, attempts so far). Retrying is bounded like Kerosene's
/// one-shot notice: only a transient look-table read is worth a few retries.
fn requested_look() -> &'static Mutex<Option<(u64, Instant, u32)>> {
    static REQUESTED: OnceLock<Mutex<Option<(u64, Instant, u32)>>> = OnceLock::new();
    REQUESTED.get_or_init(|| Mutex::new(None))
}

pub(crate) fn request_local_look(model: u64) {
    // A F12 look replaces any pending Become: otherwise the profile request
    // fires first after 1.5 s and `wearlook::start`'s back_to_me undoes it.
    *requested_model().lock().unwrap_or_else(|e| e.into_inner()) = None;
    *requested_look().lock().unwrap_or_else(|e| e.into_inner()) = Some((model, Instant::now(), 0));
}

fn apply_requested_look(g: &Game) {
    let requested = *requested_look().lock().unwrap_or_else(|e| e.into_inner());
    let Some((model, at, attempts)) = requested else {
        return;
    };
    // Same settle window as a model request: let the server welcome/profile
    // settle before changing the ped under it.
    if at.elapsed() < Duration::from_millis(1500) {
        return;
    }
    let started = Instant::now();
    let result = crate::wearlook::start(*g, model, 0);
    if crate::wearlook::applied_since(model, started) {
        *requested_look().lock().unwrap_or_else(|e| e.into_inner()) = None;
        crate::log::line(&format!("online look request for model {model:#x}: {result}"));
        return;
    }
    if crate::wearlook::has_no_look(*g, model) {
        // Kerosene's Wear Their Look falls back to Become for animals and
        // models with no outfit of their own, and says so in the notice.
        *requested_look().lock().unwrap_or_else(|e| e.into_inner()) = None;
        request_local_model(model);
        crate::log::line(&format!(
            "online look request for model {model:#x}: {result}; no look of its own, becoming it instead"
        ));
        return;
    }
    // Keep a small, bounded retry for a transient look-table read or a mission
    // that ends shortly. Hard refusals are logged on each attempt but stop
    // after four; Kerosene reports them once and leaves the retry to the user.
    let next = (attempts + 1 < 4).then(|| (model, Instant::now(), attempts + 1));
    *requested_look().lock().unwrap_or_else(|e| e.into_inner()) = next;
    crate::log::line(&format!("online look request for model {model:#x}: {result}"));
}

pub(crate) fn publish(players: Vec<Player>) {
    *incoming().lock().unwrap_or_else(|e| e.into_inner()) = players;
}

pub(crate) fn local_player() -> Option<Player> {
    *local_slot().lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn local_vehicle() -> Option<LocalVehicle> {
    *local_vehicle_slot()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn tick(g: &Game) {
    sample_local(g);
    if !ONLINE.load(Ordering::Acquire) {
        return;
    }
    apply_requested_model(g);
    apply_requested_look(g);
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
            if sync_remote_seat(g, ped, player, now) {
                continue;
            }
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
                seated: None,
                seated_vehicle: None,
                door_state: None,
                seat_task_at: None,
            };
            if sync_remote_seat(g, &mut ped, player, now) {
                active.insert(id, ped);
                continue;
            }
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
    // A pending look owns the ped: play_as here would be undone by the look's
    // back_to_me on the same tick, and the two slots would fight every 1.5 s.
    if requested_look().lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return;
    }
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
    *local_vehicle_slot()
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    let current = crate::game::player_ped(g).ok().and_then(|ped| {
        let position = crate::game::world_position(ped)?;
        let model = crate::game::model_hash(ped)?;
        let handle = crate::scriptthread::handle_of(g.base, ped);
        if handle[0] == 0 {
            return None;
        }
        // One round trip for everything the sample needs: three separate `call`s queued three jobs per worker
        // pass and, when the job queue was backed up, each could wait out its own five-second timeout — which
        // is what held the whole sample to about once every ten seconds.
        let (heading, flags, vehicle) = crate::scriptthread::call(move || {
            let heading = native(GET_ENTITY_HEADING, &handle)
                .map(|result| f32::from_bits(result[0] as u32))?;
            let mut flags = 0;
            if native(IS_PED_SHOOTING, &handle).is_some_and(|result| result[0] & 0xff != 0) {
                flags |= FLAG_SHOOTING;
            }
            if native(IS_PED_DEAD_OR_DYING, &[handle[0], handle[1], 1])
                .is_some_and(|result| result[0] & 0xff != 0)
            {
                flags |= FLAG_DEAD;
            }
            let vehicle = (|| {
                let v = native(GET_VEHICLE_PED_IS_USING, &[handle[0], handle[1], 0])?;
                let vehicle_handle = [v[0], v[1]];
                if vehicle_handle[0] == 0 {
                    return None;
                }
                let model = native(GET_ENTITY_MODEL, &vehicle_handle)?[0];
                let position = crate::scriptthread::to_v3(&native(
                    GET_ENTITY_COORDS,
                    &[vehicle_handle[0], vehicle_handle[1], 0],
                )?);
                let heading = f32::from_bits(native(GET_ENTITY_HEADING, &vehicle_handle)?[0] as u32);
                let rotation = crate::scriptthread::to_v3(&native(
                    GET_ENTITY_ROTATION,
                    &[vehicle_handle[0], vehicle_handle[1], 2],
                )?);
                // (entity, p1): the getter takes a trailing int, and returns the packed Vector3 `to_v3` decodes.
                let velocity = crate::scriptthread::to_v3(&native(
                    GET_ENTITY_VELOCITY,
                    &[vehicle_handle[0], vehicle_handle[1], 0],
                )?);
                let mut door_flags = 0u16;
                for door in 0..6u64 {
                    if native(
                        GET_VEHICLE_DOOR_ANGLE_RATIO,
                        &[vehicle_handle[0], vehicle_handle[1], door],
                    )
                    .is_some_and(|result| f32::from_bits(result[0] as u32).abs() > 0.05)
                    {
                        door_flags |= 1 << door;
                    }
                }
                let native_seat = native(GET_SEAT_PED_IS_USING, &handle)?[0] as u32 as i32;
                let seat = if native_seat < 0 {
                    0
                } else {
                    (native_seat as u8).saturating_add(1)
                };
                Some(LocalVehicle {
                    handle: vehicle_handle,
                    model,
                    position,
                    heading,
                    rotation,
                    velocity,
                    door_flags,
                    seat,
                })
            })();
            Some((heading, flags, vehicle))
        })??;
        *local_vehicle_slot()
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = vehicle;
        Some(Player {
            id: 0,
            model,
            position,
            heading,
            velocity: [0.0; 3],
            flags,
            vehicle: 0,
            seat: 0,
            vehicle_model: 0,
            vehicle_position: None,
            vehicle_flags: 0,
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

/// Keep the remote ped in the locally streamed copy of its shared vehicle.
/// The task uses the game's own entry animation, so doors and seat transitions
/// are visible to nearby players.
fn sync_remote_seat(g: &Game, ped: &mut RemotePed, player: Player, now: Instant) -> bool {
    if player.vehicle == 0 {
        if let Some(vehicle) = ped.seated_vehicle.take() {
            let handle = ped.handle;
            crate::scriptthread::call(move || {
                native(
                    TASK_LEAVE_VEHICLE,
                    &[handle[0], handle[1], vehicle[0], vehicle[1], 0, 0, 0, 0],
                );
            });
        }
        ped.seated = None;
        ped.seat_task_at = None;
        return false;
    }
    let Some(position) = player.vehicle_position else {
        ped.seated = Some((player.vehicle, player.seat));
        return true;
    };
    let candidate = remote_vehicles()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&player.vehicle)
        .map(|replica| replica.handle)
        .or_else(|| {
            crate::spawn::vehicles_near(g, [position[0], position[1]], 24.0)
                .into_iter()
                .filter(|entity| {
                    crate::spawn::vehicle_model_hash(*entity) == Some(player.vehicle_model)
                })
                .filter_map(|entity| {
                    let at = crate::game::world_position(entity)?;
                    let dx = at[0] - position[0];
                    let dy = at[1] - position[1];
                    let dz = at[2] - position[2];
                    Some((entity, dx * dx + dy * dy + dz * dz))
                })
                .filter(|(_, distance)| distance.is_finite() && *distance <= 24.0 * 24.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(entity, _)| crate::scriptthread::handle_of(g.base, entity))
        });
    let vehicle = candidate.filter(|handle| handle[0] != 0);
    let Some(vehicle) = vehicle else {
        queue_remote_vehicle_spawn(
            g,
            player.vehicle,
            player.vehicle_model,
            position,
            player.heading,
        );
        ped.seated = Some((player.vehicle, player.seat));
        return true;
    };
    if let Some(state) = shared_vehicles()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|state| state.id == player.vehicle)
        .copied()
    {
        let mut replicas = remote_vehicles().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(replica) = replicas.get_mut(&player.vehicle)
            && replica.handle == vehicle
            && now.duration_since(replica.last_applied) >= Duration::from_millis(120)
        {
            let dx = state.position[0] - replica.position[0];
            let dy = state.position[1] - replica.position[1];
            let dz = state.position[2] - replica.position[2];
            if dx * dx + dy * dy + dz * dz > 0.04 {
                let handle = vehicle;
                let pos = state.position;
                let rot = state.rotation;
                let vel = state.velocity;
                crate::scriptthread::call(move || {
                    native(
                        SET_ENTITY_COORDS,
                        &[
                            handle[0],
                            handle[1],
                            u64::from(pos[0].to_bits()),
                            u64::from(pos[1].to_bits()),
                            u64::from(pos[2].to_bits()),
                            0,
                            1,
                            1,
                            0,
                            u64::from((-1.0f32).to_bits()),
                        ],
                    );
                    native(
                        SET_ENTITY_ROTATION,
                        &[
                            handle[0],
                            handle[1],
                            u64::from(rot[0].to_bits()),
                            u64::from(rot[1].to_bits()),
                            u64::from(rot[2].to_bits()),
                            2,
                            0,
                        ],
                    );
                    crate::motion::WRITER_TAG.store(1, std::sync::atomic::Ordering::Relaxed);
                    native(
                        SET_ENTITY_VELOCITY,
                        &[
                            handle[0],
                            handle[1],
                            u64::from(vel[0].to_bits()),
                            u64::from(vel[1].to_bits()),
                            u64::from(vel[2].to_bits()),
                        ],
                    );
                });
                replica.position = state.position;
            }
            replica.last_applied = now;
        }
    }
    if ped.door_state != Some((player.vehicle, player.vehicle_flags, vehicle)) {
        let flags = player.vehicle_flags;
        crate::scriptthread::call(move || {
            native(SET_VEHICLE_DOORS_SHUT, &[vehicle[0], vehicle[1], 0]);
            for door in 0..6u64 {
                if flags & (1 << door) != 0 {
                    native(SET_VEHICLE_DOOR_OPEN, &[vehicle[0], vehicle[1], door, 0, 0]);
                }
            }
        });
        ped.door_state = Some((player.vehicle, player.vehicle_flags, vehicle));
    }
    let seat = (i32::from(player.seat) - 1) as u64;
    let changed =
        ped.seated != Some((player.vehicle, player.seat)) || ped.seated_vehicle != Some(vehicle);
    if changed {
        if let Some(old) = ped.seated_vehicle.replace(vehicle) {
            let handle = ped.handle;
            crate::scriptthread::call(move || {
                native(
                    TASK_LEAVE_VEHICLE,
                    &[handle[0], handle[1], old[0], old[1], 0, 0, 0, 0],
                );
            });
        }
        ped.seated = Some((player.vehicle, player.seat));
        ped.seat_task_at = None;
    }
    let already_inside = crate::scriptthread::call({
        let ped_handle = ped.handle;
        move || {
            native(
                IS_PED_IN_VEHICLE,
                &[
                    ped_handle[0],
                    ped_handle[1],
                    vehicle[0],
                    vehicle[1],
                    0,
                    0,
                    1,
                ],
            )
            .is_some_and(|result| result[0] & 0xff != 0)
        }
    })
    .unwrap_or(false);
    if !already_inside
        && ped
            .seat_task_at
            .is_none_or(|at| at.elapsed() >= Duration::from_secs(2))
    {
        let ped_handle = ped.handle;
        let args = [
            ped_handle[0],
            ped_handle[1],
            vehicle[0],
            vehicle[1],
            20_000,
            seat,
            2.0f32.to_bits() as u64,
            0,
        ];
        crate::scriptthread::call(move || {
            native(TASK_ENTER_VEHICLE, &args);
        });
        ped.seat_task_at = Some(now);
    }
    ped.moving = false;
    true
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
            vehicle: 0,
            seat: 0,
            vehicle_model: 0,
            vehicle_position: None,
            vehicle_flags: 0,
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

    #[test]
    fn a_look_request_replaces_a_pending_become_and_is_cleared_offline() {
        request_local_model(0x1111);
        request_local_look(0x2222);
        assert!(requested_model().lock().unwrap_or_else(|e| e.into_inner()).is_none());
        let look = *requested_look().lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(look.map(|(model, _, attempts)| (model, attempts)), Some((0x2222, 0)));
        set_online(false);
        assert!(requested_look().lock().unwrap_or_else(|e| e.into_inner()).is_none());
    }
}
