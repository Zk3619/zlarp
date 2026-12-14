//! Frame-driven collision streaming; never waits inside the game script tick.
use crate::{
    locate::Game,
    scriptthread::{native, v3},
};
use std::{
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};
const FREEZE: u64 = 0x294E68AB82610485;
#[derive(Clone)]
struct Watch {
    h: [u64; 2],
    at: [f32; 3],
    floor: f32,
    home: [f32; 3],
    heading: f32,
    until: Instant,
    rescues: u8,
    car: bool,
    frozen: bool,
}
struct Flight {
    w: Watch,
    to: [f32; 3],
    heading: Option<f32>,
    start: Instant,
    phase: Instant,
    same: Instant,
    ground: bool,
    found: bool,
    step: usize,
    probe: Option<Instant>,
    answer: Option<mpsc::Sender<bool>>,
    rollback: bool,
}
static FLIGHT: Mutex<Option<Flight>> = Mutex::new(None);
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);
fn ent(id: u64, h: [u64; 2], args: &[u64]) -> Option<[u64; 4]> {
    native(id, &[&h[..], args].concat())
}
fn place(h: [u64; 2], p: [f32; 3]) {
    let v = v3(p);
    ent(
        0x53E25C7ADC65CCAE,
        h,
        &[v[0], v[1], 0, 1, 1, u64::from((-1f32).to_bits())],
    );
}
fn request(p: [f32; 3]) {
    native(0x9D5FCC36F5C8DF0E, &v3(p));
}
fn ground(p: [f32; 3]) -> Option<f32> {
    let mut z = [0f32; 4];
    let mut n = [0f32; 4];
    let v = v3([p[0], p[1], 1000.]);
    let r = native(
        0x9CE61954D5D63565,
        &[v[0], v[1], z.as_mut_ptr() as u64, n.as_mut_ptr() as u64],
    )?;
    (r[0] & 255 != 0 && z[0].is_finite()).then_some(z[0])
}
fn water(p: [f32; 3], floor: f32) -> Option<f32> {
    #[repr(C, align(16))]
    struct V([f32; 4]);
    for z in [floor + 3., floor.max(0.) + 40.] {
        let mut out = V([0.; 4]);
        let v = v3([p[0], p[1], z]);
        if native(0x5D9D3FC0230C96F5, &[v[0], v[1], out.0.as_mut_ptr() as u64])
            .is_some_and(|r| r[0] & 255 != 0)
            && out.0[0].is_finite()
            && out.0[0] > floor + 0.3
            && out.0[0] < floor + 80.
            && (-20.0..300.).contains(&out.0[0])
        {
            return Some(out.0[0]);
        }
    }
    None
}
fn release(w: &Watch) {
    if !crate::toggles::is_on(crate::toggles::NOCLIP) {
        crate::motion::WRITER_TAG.store(4, std::sync::atomic::Ordering::Relaxed);
        ent(FREEZE, w.h, &[u64::from(w.frozen)]);
    }
    crate::motion::WRITER_TAG.store(4, std::sync::atomic::Ordering::Relaxed);
    ent(0x91692E90E3664484, w.h, &v3([0.; 3]));
}
pub fn busy() -> bool {
    FLIGHT.lock().unwrap().is_some()
}
pub fn go(g: Game, to: [f32; 3], heading: Option<f32>, ground: bool, remember: bool) -> bool {
    if busy() || crate::toggles::camera_position().is_some() || !to.iter().all(|v| v.is_finite()) {
        return false;
    }
    let Ok(ped) = crate::game::player_ped(&g) else {
        return false;
    };
    let (e, car) = crate::menu::carried(&g, ped);
    let Some(home) = crate::game::world_position(e) else {
        return false;
    };
    let old_heading = crate::scriptthread::entity_cmd(g.base, e, 0x91D0AAF83DCF226A, &[])
        .map_or(0., |r| f32::from_bits(r[0] as u32));
    let (tx, rx) = mpsc::channel();
    let started = crate::scriptthread::call(move || {
        let mut f = FLIGHT.lock().unwrap();
        if f.is_some() {
            return false;
        }
        let h = crate::scriptthread::handle_of(g.base, e);
        if h[0] == 0 {
            return false;
        }
        if remember {
            crate::bookmarks::remember(home, old_heading);
        }
        let now = Instant::now();
        let w = Watch {
            h,
            at: to,
            floor: to[2] - 8.,
            home,
            heading: old_heading,
            until: now,
            rescues: 0,
            car,
            frozen: ent(0xA848BFF0F7C2B682, h, &[]).is_some_and(|r| r[0] & 255 != 0),
        };
        *WATCH.lock().unwrap() = None;
        ent(FREEZE, h, &[1]);
        *f = Some(Flight {
            w,
            to,
            heading,
            start: now,
            phase: now,
            same: now,
            ground,
            found: !ground,
            step: 0,
            probe: None,
            answer: Some(tx),
            rollback: false,
        });
        true
    });
    if started != Some(true) {
        return false;
    }
    let ok = rx.recv_timeout(Duration::from_secs(15)).unwrap_or(false);
    if !ok && remember {
        crate::bookmarks::forget();
    }
    ok
}
pub fn tick() {
    let now = Instant::now();
    let Ok(mut slot) = FLIGHT.try_lock() else {
        return;
    };
    if slot.is_none() {
        let Ok(mut watch) = WATCH.try_lock() else {
            return;
        };
        if let Some(w) = watch.as_mut() {
            if now > w.until || crate::toggles::is_on(crate::toggles::NOCLIP) {
                *watch = None;
                return;
            }
            if let Some(p) =
                ent(0x6C660BB25792A0F9, w.h, &[0]).map(|r| crate::scriptthread::to_v3(&r))
            {
                if p[2] < w.floor {
                    let mut w = w.clone();
                    w.rescues += 1;
                    let rollback = w.rescues > 2;
                    let to = if rollback { w.home } else { w.at };
                    ent(FREEZE, w.h, &[1]);
                    *slot = Some(Flight {
                        w,
                        to,
                        heading: None,
                        start: now,
                        phase: now,
                        same: now,
                        ground: false,
                        found: true,
                        step: 0,
                        probe: None,
                        answer: None,
                        rollback,
                    });
                    *watch = None;
                }
            }
        }
        return;
    }
    let f = slot.as_mut().unwrap();
    if ent(0xD1F0E9882BD42914, f.w.h, &[]).is_some_and(|r| r[0] & 255 == 0) {
        release(&f.w);
        if let Some(tx) = f.answer.take() {
            let _ = tx.send(false);
        }
        *slot = None;
        return;
    }
    let mut at = f.to;
    if f.ground && !f.found {
        const STEPS: [(f32, u64); 7] = [
            (40., 1400),
            (140., 700),
            (8., 700),
            (280., 600),
            (450., 600),
            (650., 600),
            (850., 600),
        ];
        let k = f.step % STEPS.len();
        at[2] = STEPS[k].0;
        place(f.w.h, at);
        request(at);
        if let Some(z) = ground(at) {
            f.to[2] = z;
            f.found = true;
            f.phase = now;
            f.same = now;
        } else if f.start.elapsed() >= Duration::from_secs(10) {
            if let Some(w) = water(at, -30.) {
                f.to[2] = w + if f.w.car { 1.3 } else { 0.5 };
                f.found = true;
                f.ground = false;
                f.phase = now;
            } else {
                f.to = f.w.home;
                f.heading = Some(f.w.heading);
                f.ground = false;
                f.found = true;
                f.rollback = true;
                f.phase = now;
            }
        } else if f.phase.elapsed() >= Duration::from_millis(STEPS[k].1) {
            f.step += 1;
            f.phase = now;
        }
        return;
    }
    let mut water_level = None;
    if f.ground {
        if let Some(z) = ground(at) {
            if (z - f.to[2]).abs() > 0.3 {
                f.to[2] = z;
                f.same = now;
            }
        }
        water_level = water(f.to, f.to[2]);
        if water_level.is_none() && f.to[2] < -0.5 {
            water_level = Some(0.);
        }
        at[2] = water_level.unwrap_or(f.to[2])
            + if f.w.car {
                1.3
            } else if water_level.is_some() {
                0.5
            } else {
                1.
            };
    }
    place(f.w.h, at);
    request(at);
    if let Some(h) = f.heading {
        ent(0xBA3B9AE430D463F9, f.w.h, &[u64::from(h.to_bits())]);
    }
    let loaded = ent(0xAD4630A3414E9FF6, f.w.h, &[]).is_some_and(|r| r[0] & 255 != 0);
    let elapsed = f.phase.elapsed();
    let ready = if f.ground {
        f.same.elapsed() >= Duration::from_millis(200)
            && (loaded || elapsed >= Duration::from_millis(600))
            || elapsed >= Duration::from_millis(1500)
    } else {
        if ground(at).is_some() {
            f.probe.get_or_insert(now);
        } else {
            f.probe = None;
        }
        elapsed >= Duration::from_millis(250)
            && (loaded
                || f.probe
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(600)))
            || elapsed >= Duration::from_secs(3)
    };
    if ready {
        let mut f = slot.take().unwrap();
        release(&f.w);
        if !f.rollback {
            crate::addons::teleported(at, water_level.is_some());
            f.w.at = at;
            f.w.floor = if f.ground {
                water_level.map_or(f.to[2] - 4., |w| w.min(f.to[2]) - 10.)
            } else {
                at[2] - 8.
            };
            f.w.until = now + Duration::from_millis(2500);
            *WATCH.lock().unwrap() = Some(f.w);
        }
        if let Some(tx) = f.answer.take() {
            let _ = tx.send(!f.rollback);
        }
    }
}
pub fn shutdown() {
    if let Some(mut f) = FLIGHT.lock().unwrap().take() {
        release(&f.w);
        if let Some(tx) = f.answer.take() {
            let _ = tx.send(false);
        }
    }
    *WATCH.lock().unwrap() = None;
}
