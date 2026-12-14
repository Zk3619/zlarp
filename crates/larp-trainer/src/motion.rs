//! Catches the car you are driving the moment it stops dead, and prints what was true around it.
//!
//! "The car suddenly freezes" has three possible authors, and they are told apart by what else is true at that moment:
//!
//! * the trainer holding the entity still (the spawner does, while it picks a spot: `vehicle_spawn::FROZEN`),
//! * the trainer zeroing a speed or a throttle (it does not, in a default profile: `vehicle_custom` writes nothing
//!   while Power and Top Speed are stock),
//! * the game's own simulation dropping a step on a long frame (`scriptthread::TICK_LAST_MS`).
//!
//! So one line per stop, quoting all three, at most one every two seconds. This is a diagnostic, not a feature: it
//! costs three native calls a tick and it is what turns "it still stops" into a name.

use crate::scriptthread::{GET_FRAME_COUNT, native, to_v3};
use std::sync::{Mutex, atomic::{AtomicBool, AtomicU64, Ordering}};
use std::time::{Duration, Instant};

const GET_VEHICLE_PED_IS_IN: u64 = 0xE5D1_5782_9F6B_52FE;
const GET_ENTITY_SPEED: u64 = 0x5ACC_207E_0494_5AEF;
const IS_VEHICLE_ENGINE_ON: u64 = 0xD336_13CF_E552_CF8A;
const GET_VEHICLE_DOOR_LOCK_STATUS: u64 = 0xB0DB_962C_3798_02EB;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const SET_ENTITY_COLLISION: u64 = 0xF6BA_C473_0990_7DF6;
const GET_ENTITY_COLLISION_DISABLED: u64 = 0xF0BA_5625_55D0_522C;
const IS_ENTITY_WAITING_FOR_WORLD_COLLISION: u64 = 0x23CE_EE22_A1E3_3D17;
const HAS_COLLISION_LOADED_AROUND_ENTITY: u64 = 0xAD46_30A3_414E_9FF6;
const REQUEST_COLLISION_AT_COORD: u64 = 0x9D5F_CC36_F5C8_DF0E;
const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
const GET_VELOCITY: u64 = 0x95BE_623A_0D24_F67E;
const GET_BODY_HEALTH: u64 = 0x81CC_3E91_BDEE_C47A;
const IS_VEHICLE_ON_ALL_WHEELS: u64 = 0xD69A_B11F_F2A2_EE6A;
const GET_VEHICLE_ENGINE_HEALTH: u64 = 0xBC4D_DF7E_6F24_0053;
const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
const GET_FRAME_TIME: u64 = 0xEB31_C3C7_A18D_FDD6;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
/// Whether the game has collision streamed at a point. The car is stopped dead every couple of hundred metres on
/// the same stretch of road, which is what "the collision under the next 50 m has not arrived yet" looks like from
/// inside the car. This is the only question that separates that from somebody writing a zero velocity.
const HAS_COLLISION_LOADED_AROUND_POSITION: u64 = 0xEC63_BA54_9404_23B9;
const REQUEST_ADDITIONAL_COLLISION_AT_COORD: u64 = 0xAF2E_76B0_7C57_28E9;

/// The speed a tick ago, in cm/s (an integer, so the tick needs no lock).
static WAS_CM: AtomicU64 = AtomicU64::new(0);
/// The vehicle the last tick looked at, so getting into another car is not read as a stop. Shared with the native
/// dispatcher so a zero-velocity write to this car can be attributed to the module that made it.
///
/// It holds the **second** word of the handle: an entity handle is two words, and the first is the same for every
/// entity in the game (the log showed the player's ped and the car carrying the same first word), so comparing
/// the first word said "yes" to a call on any entity — the ring tagged the ped's calls as the car's, and the
/// "another car" check below never fired. The second word is what names the entity.
pub(crate) static CAR: AtomicU64 = AtomicU64::new(0);
/// The player ped of the last tick, for the same dispatcher: a driving task is given to the **ped**, so the ring of
/// natives called on the player has to include it ([`crate::scriptthread::note_touched`]). Second handle word too.
pub(crate) static PED: AtomicU64 = AtomicU64::new(0);
/// Which module last asked to write a (near-)zero velocity to a vehicle. Set just before the native call, consumed
/// by `native()` when it sees the write land on the player's car. 0 = nobody, 1 = multiplayer replica sync,
/// 2 = autodrive, 3 = vehicle brake, 4 = teleport, 5 = other trainer code.
pub(crate) static WRITER_TAG: AtomicU64 = AtomicU64::new(0);
/// The tag `native()` consumed on the last zero-velocity write to the player's car, for the stop log to print.
pub(crate) static LAST_ZERO_WRITER: AtomicU64 = AtomicU64::new(0);
/// When the last line was written, in ticks since the watch started — a plain counter, so no clock is read.
static TICKS: AtomicU64 = AtomicU64::new(0);

/// The tick the watch is in, for the ring of natives the modules called on the car (`scriptthread::note_touched`).
pub(crate) fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

/// Whether this module is inside its own tick: the five natives it reads the car with every tick are not what the
/// ring is for, and they would fill it on their own.
static WATCHING: AtomicBool = AtomicBool::new(false);

pub(crate) fn watching() -> bool {
    WATCHING.load(Ordering::Relaxed)
}

/// [`tick`], with [`WATCHING`] set for as long as it runs — so the natives it reads the car with are left out of
/// the ring the modules' own calls go into. Cleared on the way out even if the tick unwinds.
pub fn tick_watched() {
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            WATCHING.store(false, Ordering::Relaxed);
        }
    }
    WATCHING.store(true, Ordering::Relaxed);
    let _done = Done;
    tick();
}

static SAID_AT: AtomicU64 = AtomicU64::new(0);
/// A tick is a game frame now, so this is about a second and a half at the twenty-five to thirty frames this runs
/// at: long enough that one stop cannot be logged twice, short enough that two stops a second apart both appear.
const QUIET_TICKS: u64 = 40;

/// Entities whose collision we switched off because the game neither draws them nor has their model loaded. They get
/// it back after three seconds, or at once when they are gone (a handle can be recycled).
static GHOSTED: Mutex<Vec<([u64; 2], Instant, bool)>> = Mutex::new(Vec::new());

/// One tick of history, for the question the collision flags cannot answer: did the car actually hit anything?
/// A collision costs body health and leaves the car where it is; a script that writes a zero velocity does neither.
struct Past {
    at: [f32; 3],
    velocity: [f32; 3],
    body: f32,
    /// The heading a tick ago. The other half of the question the user asked beside the stop — the car being
    /// steered while he drives it — is answered by the difference between this and the heading now: a jump of more
    /// than a degree or two in one frame is a heading write or a task, not physics.
    heading: f32,
    /// The game frame the sample came from. One tick is one frame now, so a gap other than one means frames went
    /// by that this module never saw — which is the difference between "the car lost its speed" and "we looked
    /// away while it did".
    frame: u64,
}
static PAST: Mutex<Option<Past>> = Mutex::new(None);

/// After a confirmed stop, watch the next few ticks: a physics acceleration climbs gradually, while a frozen entity
/// that gets released snaps back or stays at zero for a whole block of frames — the signature of a script freeze.
static WATCH: Mutex<Option<([u64; 2], u32)>> = Mutex::new(None);
/// Armed once, by `tick`, the moment a stop is confirmed; then logs exactly eight ticks and disarms. It must never
/// re-arm on its own: a car that stays stopped (parked, at a light) would log forever.
fn arm_watch(v: [u64; 2]) {
    *WATCH.lock().unwrap() = Some((v, 8));
}
fn watch_after(v: [u64; 2], speed: f32, tick_no: u64, at: Option<[f32; 3]>) {
    let mut w = WATCH.lock().unwrap();
    let Some((h, left)) = *w else { return };
    if h != v {
        *w = None;
        return;
    }
    let left = left.saturating_sub(1);
    let gt = native(GET_GAME_TIMER, &[]).map_or(0, |r| r[0] as u32);
    let xyz = at.unwrap_or([0.; 3]);
    crate::log::action(&format!(
        "car stop follow +{tick_no}: speed {speed:.2} game_ms {gt} xyz {:.2},{:.2},{:.2}",
        xyz[0], xyz[1], xyz[2]
    ));
    *w = (left > 0).then_some((v, left));
}

fn restore_ghosts() {
    let now = Instant::now();
    let mut held = GHOSTED.lock().unwrap();
    let (live, back): (Vec<_>, Vec<_>) = held
        .drain(..)
        .partition(|(h, until, _)| *until > now && native(DOES_ENTITY_EXIST, h).is_some_and(|r| r[0] & 255 != 0));
    for (h, _, was_disabled) in back {
        if native(DOES_ENTITY_EXIST, &h).is_some_and(|r| r[0] & 255 != 0) {
            native(SET_ENTITY_COLLISION, &[h[0], h[1], u64::from(!was_disabled), 0, 0]);
        }
    }
    *held = live;
}

/// The other half of "the car stopped for no reason": what was within reach of it at that instant. A vehicle whose
/// model has not streamed in can be solid while being invisible — the game registers collision before the drawable.
/// Naming it in the log is the only way to tell that from a trainer freeze; one that is *both* invisible and unloaded
/// gets its collision lifted briefly, because nothing that cannot be seen should stop a car.
fn suspects() {
    // The car the player is in is the nearest vehicle to the player by definition — it is at 0.0 m, visible and
    // loaded, in every stop — so it is left out: three runs logged it as the one thing "within reach", which said
    // nothing and hid whatever else was there.
    let mine = CAR.load(Ordering::Relaxed);
    let close: Vec<_> = crate::car_reach::nearby(4.0)
        .into_iter()
        .filter(|r| r.shell <= 3.0 && r.handle[1] != mine)
        .take(6)
        .collect();
    if close.is_empty() {
        return;
    }
    let list = close
        .iter()
        .map(|r| format!("{:08x}@{:.1}m vis{} load{}", r.model as u32, r.shell, u8::from(r.visible), u8::from(r.loaded)))
        .collect::<Vec<_>>()
        .join(", ");
    crate::log::action(&format!("car stop: within reach [{list}]"));
    // A ped can stop a car without costing it body health, and a ped whose model has not streamed in — or one a
    // trainer hid — is solid while being invisible. That is the user's "hit something that isn't on screen".
    let peds: Vec<_> = crate::car_reach::nearby_peds(4.0)
        .into_iter()
        .take(8)
        .map(|p| {
            format!(
                "{:08x}@{:.1}m vis{} load{} col{}",
                p.model as u32,
                p.distance,
                u8::from(p.visible),
                u8::from(p.loaded),
                u8::from(!p.collision_off)
            )
        })
        .collect();
    if !peds.is_empty() {
        crate::log::action(&format!("car stop: peds around [{}]", peds.join(", ")));
    }
    let mut hidden = 0;
    for r in close {
        if !r.visible && !r.loaded {
            let was_disabled = native(GET_ENTITY_COLLISION_DISABLED, &r.handle)
                .is_some_and(|x| x[0] & 255 != 0);
            native(SET_ENTITY_COLLISION, &[r.handle[0], r.handle[1], 0, 0, 0]);
            GHOSTED.lock().unwrap().push((r.handle, Instant::now() + Duration::from_secs(3), was_disabled));
            hidden += 1;
        }
    }
    if hidden > 0 {
        crate::log::action(&format!("car stop: lifted collision from {hidden} entity(s) the game neither draws nor has loaded"));
    }
}

/// Whether the game has collision streamed `ahead` metres along `vel` from `at`. The car stops dead every couple of
/// hundred metres on the same road, which is what a missing 50 m of collision under the next second of driving
/// looks like from the driver's seat. `true` means the ground is there and the stop came from somewhere else.
fn collision_ahead(at: [f32; 3], vel: [f32; 3], ahead: f32) -> bool {
    let len = (vel[0] * vel[0] + vel[1] * vel[1]).sqrt();
    if len < 0.01 {
        return true;
    }
    let p = [at[0] + vel[0] / len * ahead, at[1] + vel[1] / len * ahead, at[2]];
    let at = crate::scriptthread::v3(p);
    native(HAS_COLLISION_LOADED_AROUND_POSITION, &at).is_some_and(|r| r[0] & 255 != 0)
}

/// The two distances the road is probed at: just ahead of the bonnet, and as far as a second of motorway speed.
const AHEAD: [f32; 2] = [20.0, 45.0];

/// When the road ahead was last reported missing, so a stretch that streams badly cannot fill the log.
static AHEAD_SAID: Mutex<Option<Instant>> = Mutex::new(None);

/// Keeps the ground under the next second of driving streamed.
///
/// The stop that brought us here is not one the trainer writes: no module asks for a zero velocity, the engine
/// stays on, nothing is damaged, and the car pulls away from zero as if it had been set down. What is left is the
/// ground. A car doing 115 km/h covers 32 m a second, and where the collision for the next stretch has not arrived
/// the game holds the car at the edge of what it has — the "wall that is not on screen". Asking the game for that
/// collision is its own remedy; asking only when the probe says it is missing keeps a road that is keeping up at
/// two native calls and nothing else.
fn keep_ground_ahead(at: [f32; 3], vel: [f32; 3], speed: f32) {
    // Under 54 km/h the streaming system has all the time it needs, and asking would only add pressure.
    if speed < 15.0 {
        return;
    }
    let missing: Vec<f32> = AHEAD
        .into_iter()
        .filter(|&ahead| !collision_ahead(at, vel, ahead))
        .collect();
    if missing.is_empty() {
        return;
    }
    for ahead in &missing {
        let len = (vel[0] * vel[0] + vel[1] * vel[1]).sqrt();
        let p = [
            at[0] + vel[0] / len * ahead,
            at[1] + vel[1] / len * ahead,
            at[2],
        ];
        let c = crate::scriptthread::v3(p);
        native(REQUEST_COLLISION_AT_COORD, &c);
        native(REQUEST_ADDITIONAL_COLLISION_AT_COORD, &c);
    }
    let mut said = AHEAD_SAID.lock().unwrap();
    if said.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
        return;
    }
    *said = Some(Instant::now());
    crate::log::action(&format!(
        "car ground ahead: no collision streamed at {} (asked the game for it) at {speed:.0} m/s",
        missing
            .iter()
            .map(|a| format!("{a:.0}m"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
}

/// The last eight frame times, in milliseconds. A frame that ran far too long is the one way the game itself can
/// take a car's speed away with no collision at all: the physics step is skipped and the velocity reads zero next
/// frame. Printed at a stop so the frames *before* it are visible, not only the one it was noticed in.
static RECENT: Mutex<([u16; 8], usize)> = Mutex::new(([0; 8], 0));

fn note_frame(ms: f32) {
    let mut r = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    let i = r.1;
    r.0[i % 8] = ms.clamp(0.0, 65_000.0) as u16;
    r.1 = (i + 1) % 8;
}

fn recent_frames() -> String {
    let r = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    (0..8)
        .map(|k| r.0[(r.1 + k) % 8].to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn tick() {
    restore_ghosts();
    let ticks = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    let Some(p) = native(crate::scriptthread::PLAYER_PED_ID, &[]) else {
        return;
    };
    let ped = [p[0], p[1]];
    PED.store(ped[1], Ordering::Relaxed);
    let Some(v) = native(GET_VEHICLE_PED_IS_IN, &[ped[0], ped[1], 0])
        .map(|r| [r[0], r[1]])
        .filter(|v| v[0] != 0)
    else {
        WAS_CM.store(0, Ordering::Relaxed);
        CAR.store(0, Ordering::Relaxed);
        *PAST.lock().unwrap() = None;
        return;
    };
    if CAR.swap(v[1], Ordering::Relaxed) != v[1] {
        // Another car: whatever the speed was, it was not this one stopping.
        WAS_CM.store(0, Ordering::Relaxed);
        *PAST.lock().unwrap() = None;
        return;
    }
    let len = |r: Option<[u64; 4]>| r.map_or(0.0, |r| f32::from_bits(r[0] as u32));
    let at = native(GET_ENTITY_COORDS, &[v[0], v[1], 0]).map(|r| to_v3(&r));
    let velocity = native(GET_VELOCITY, &[v[0], v[1], 0]).map(|r| to_v3(&r));
    let body = len(native(GET_BODY_HEALTH, &v));
    let frame = native(GET_FRAME_COUNT, &[]).map_or(0, |r| r[0]);
    let heading = native(GET_ENTITY_HEADING, &v).map_or(0.0, |r| f32::from_bits(r[0] as u32));
    let past = {
        let mut p = PAST.lock().unwrap();
        p.replace(Past {
            at: at.unwrap_or([0.; 3]),
            velocity: velocity.unwrap_or([0.; 3]),
            body,
            heading,
            frame,
        })
    };
    let speed = len(native(GET_ENTITY_SPEED, &v));
    let was = WAS_CM.swap((speed * 100.0) as u64, Ordering::Relaxed);
    // Before the stop is judged: keep the ground under the next second of driving streamed, so that the stop this
    // module exists to explain has one fewer way to happen.
    if let (Some(at), Some(velocity)) = (at, velocity) {
        keep_ground_ahead(at, velocity, speed);
    }
    let ft = native(GET_FRAME_TIME, &[]).map_or(0.0, |r| f32::from_bits(r[0] as u32));
    note_frame(ft * 1000.0);
    // Start/feed the short follow-up window every tick; it decides itself whether we are in one.
    watch_after(v, speed, ticks, at);
    // 4 m/s (14 km/h) to a standstill: slower than that is stopping at a light, not stopping dead.
    if speed > 0.4 || was < 400 {
        return;
    }
    if ticks.saturating_sub(SAID_AT.load(Ordering::Relaxed)) < QUIET_TICKS {
        return;
    }
    SAID_AT.store(ticks, Ordering::Relaxed);
    arm_watch(v);
    let engine = native(IS_VEHICLE_ENGINE_ON, &v).is_some_and(|r| r[0] & 255 != 0);
    let doors = native(GET_VEHICLE_DOOR_LOCK_STATUS, &v).map_or(0, |r| r[0] as u32);
    let frozen = crate::vehicle_spawn::frozen_by_spawner(v);
    let (power, top) = crate::vehicle_custom::power_top();
    let waiting = native(IS_ENTITY_WAITING_FOR_WORLD_COLLISION, &v)
        .is_some_and(|r| r[0] & 255 != 0);
    let around = native(HAS_COLLISION_LOADED_AROUND_ENTITY, &v)
        .is_some_and(|r| r[0] & 255 != 0);
    // Nothing hits a car for free: a real impact costs body health. A zero velocity with no damage and no jump is
    // somebody writing the velocity, not a wall — even if the game says its collision is streamed in.
    let damage = past.as_ref().map_or(0.0, |p| p.body - body);
    let jump = past
        .as_ref()
        .zip(at)
        .map_or(0.0, |(p, now)| ((p.at[0] - now[0]).powi(2) + (p.at[1] - now[1]).powi(2)).sqrt());
    let braking = crate::vehicle_brake::braking();
    let teleporting = crate::teleport::busy();
    // The decisive contradiction in the last log: `was` 13.8 m/s but `moved 0.00m`. A car doing 13.8 m/s must cover
    // ~0.3 m in one tick. If it did not, either the car was never moving (a bogus speed read) or the handle changed
    // underneath us. Print both ticks' coordinates, the velocity vector and the ground/air state to settle it.
    let prev_at = past.as_ref().map(|p| p.at).unwrap_or([0.; 3]);
    let prev_vel = past.as_ref().map(|p| p.velocity).unwrap_or([0.; 3]);
    let now_at = at.unwrap_or([0.; 3]);
    let now_vel = velocity.unwrap_or([0.; 3]);
    let airborne = native(IS_ENTITY_IN_AIR, &v).is_some_and(|r| r[0] & 255 != 0);
    let wheels = native(IS_VEHICLE_ON_ALL_WHEELS, &v).is_some_and(|r| r[0] & 255 != 0);
    // Game clock decides whether the 10.1 s beat belongs to the game's own simulation (aligned to game time) or to
    // wall-clock host work. Heading + engine health tell a reset/teleport from an impact: a reset snaps the heading
    // and leaves the engine untouched, an impact costs health. Frame time catches a physics step that never ran.
    let gt = native(GET_GAME_TIMER, &[]).map_or(0, |r| r[0] as u32);
    let eng = native(GET_VEHICLE_ENGINE_HEALTH, &v).map_or(0.0, |r| f32::from_bits(r[0] as u32));
    // The heading a tick ago, wrapped to the shortest arc: a jump of more than a degree or two in one frame is a
    // write or a task, not the car turning.
    let turn = past
        .as_ref()
        .map_or(0.0, |p| (heading - p.heading + 540.0).rem_euclid(360.0) - 180.0);
    // One tick is one frame, so this is normally 1. Anything larger means frames passed without a look, and the
    // "in one frame" claim below would be a lie.
    let gap = past.as_ref().map_or(0, |p| frame.saturating_sub(p.frame));
    // The road ahead: the one thing that separates "the car hit a wall the game has not drawn" from "the game
    // re-seated the car". Asked along the direction it was travelling, at the two distances `AHEAD` names.
    let near = collision_ahead(now_at, prev_vel, AHEAD[0]);
    let far = collision_ahead(now_at, prev_vel, AHEAD[1]);
    crate::log::action(&format!(
        "car stop detail: car {:#x} prev xyz {:.2},{:.2},{:.2} vel {:.1},{:.1},{:.1} -> now xyz {:.2},{:.2},{:.2} vel {:.1},{:.1},{:.1}; air {airborne} wheels {wheels}; game_ms {gt} frames {gap} frame {ft:.3}s heading {heading:.1} turned {turn:.2}° engine {eng:.0}; collision ahead {:.0}m {near} {:.0}m {far}; last frames ms {}; modules called on the car or ped {}",
        CAR.load(Ordering::Relaxed),
        prev_at[0], prev_at[1], prev_at[2], prev_vel[0], prev_vel[1], prev_vel[2],
        now_at[0], now_at[1], now_at[2], now_vel[0], now_vel[1], now_vel[2],
        AHEAD[0], AHEAD[1],
        recent_frames(),
        crate::scriptthread::touched_recent(3),
    ));
    let writer = match LAST_ZERO_WRITER.swap(0, Ordering::Relaxed) {
        0 => "none in trainer",
        1 => "MULTIPLAYER replica sync",
        2 => "AUTODRIVE stop",
        3 => "VEHICLE BRAKE",
        4 => "TELEPORT release",
        9 => "a native write with no module tag (see 'zero write caught' above)",
        10 => "the C++ Kerosene bridge (see 'zero write caught in C++ bridge' above)",
        11 => "SET_VEHICLE_ON_GROUND_PROPERLY, which re-seats the car and drops its velocity",
        12 => "SET_VEHICLE_HANDBRAKE(true)",
        13 => "SET_ENTITY_DYNAMIC(false)",
        14 => "SET_VEHICLE_UNDRIVEABLE(true)",
        15 => "SET_VEHICLE_OUT_OF_CONTROL(true)",
        16 => "SET_ENTITY_MAX_SPEED, set to a standstill",
        17 => "SET_VEHICLE_ENGINE_ON(false)",
        18 => "SET_ENTITY_COORDS, which places the car again and drops the velocity it had",
        19 => "SET_ENTITY_COORDS_NO_OFFSET, which places the car again and drops the velocity it had",
        20 => "SET_ENTITY_ROTATION, which turns the body and drops the velocity it had",
        21 => "SET_ENTITY_HEADING, which turns the body and drops the velocity it had",
        n => {
            crate::log::action(&format!("car stop: unexpected zero-writer tag {n}"));
            "unknown"
        }
    };
    crate::log::action(&format!(
        "car stop: {:.1} m/s to {:.1} in one frame; engine {}, doors {doors}, nitro {}, power x{}, top {top}%, waiting for collision {waiting}, collision around {around}, body -{damage:.0}, moved {jump:.2}m, braking {braking}, teleport {teleporting}, zero written by {writer}, last tick {} ms, held still by the spawner {frozen}",
        was as f32 / 100.0,
        speed,
        if engine { "on" } else { "off" },
        if crate::toggles::is_on(7) { "on" } else { "off" },
        crate::vehicle_custom::power_multiplier(power),
        crate::scriptthread::TICK_LAST_MS.load(Ordering::Relaxed),
    ));
    // A car whose collision has not streamed in is held by the game until it has, which looks exactly like driving
    // into something that is not there. Asking for it at the car's position is the game's own remedy.
    if waiting || !around {
        if let Some(at) = native(GET_ENTITY_COORDS, &[v[0], v[1], 0])
            .map(|r| crate::scriptthread::to_v3(&r))
        {
            let xyz = crate::scriptthread::v3(at);
            native(REQUEST_COLLISION_AT_COORD, &xyz);
            crate::log::action("car stop: requested collision at the car (the game had not streamed it)");
        }
    }
    suspects();
}
