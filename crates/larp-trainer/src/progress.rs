//! Rust implementation of Kerosene's criminal-profile and relationship rules.
//! Native calls and temporary story-bound changes run only on the script thread.
use crate::{
    locate::Game,
    mem::read,
    scriptthread::{self as st, native},
};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

const GET_SCORE: u64 = 0xDBC5FD94E329B1B7;
const SET_SCORE: u64 = 0x4FA3A918D3A62600;
const GET_PROFILE: u64 = 0x6FD083FFCF8D1155;
const GET_CONDITION: u64 = 0x8E7E5529D775CC9F;
const SET_CONDITION: u64 = 0xB99BA0E3611EFFBB;
const GET_RELATION: u64 = 0x90E741FD01D39097;
const SET_RELATION: u64 = 0xE511D254B392363D;
const SET_GRADE: u64 = 0x3F29BC097139E9E0;
pub const NAMES: [&str; 5] = [
    "Professional",
    "Hardened",
    "Violent",
    "Psycho",
    "Irredeemable",
];

#[derive(Clone, Copy, Default)]
pub struct Character {
    pub score: f32,
    pub profile: usize,
    pub condition: i32,
    pub locked: bool,
}
#[derive(Clone, Default)]
pub struct Snapshot {
    pub characters: [Character; 2],
    pub relationship: f32,
    pub relation_locked: bool,
    pub bounds: Option<(i32, i32)>,
}
struct Pending {
    points: i32,
    object: u64,
    due: Instant,
}
struct State {
    snapshot: Snapshot,
    locks: [Option<(f32, i32)>; 2],
    relation: Option<i32>,
    pending: Option<Pending>,
    next: Option<Instant>,
    next_relation: Option<Instant>,
    refresh: Option<Instant>,
}
static STATE: Mutex<State> = Mutex::new(State {
    snapshot: Snapshot {
        characters: [Character {
            score: 0.,
            profile: 0,
            condition: 0,
            locked: false,
        }; 2],
        relationship: 0.,
        relation_locked: false,
        bounds: None,
    },
    locks: [None; 2],
    relation: None,
    pending: None,
    next: None,
    next_relation: None,
    refresh: None,
});

static RESTORE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn settings() -> String {
    let s = snapshot();
    format!(
        "profile_lock_jason={}\nprofile_lock_lucia={}\nrelationship_lock={}\n",
        u8::from(s.characters[0].locked),
        u8::from(s.characters[1].locked),
        u8::from(s.relation_locked)
    )
}
pub fn restore_locks(jason: bool, lucia: bool, relation: bool) {
    RESTORE.store(
        usize::from(jason) | (usize::from(lucia) << 1) | (usize::from(relation) << 2),
        std::sync::atomic::Ordering::Release,
    );
}
pub fn release_profile(who: usize) {
    let mut s = STATE.lock().unwrap();
    s.locks[who] = None;
    s.snapshot.characters[who].locked = false;
}
pub fn release_relation() {
    let mut s = STATE.lock().unwrap();
    s.relation = None;
    s.snapshot.relation_locked = false;
}
pub fn reset() {
    RESTORE.store(0, std::sync::atomic::Ordering::Release);
    let mut s = STATE.lock().unwrap();
    s.locks = [None; 2];
    s.relation = None;
    s.pending = None;
    for c in &mut s.snapshot.characters {
        c.locked = false;
    }
    s.snapshot.relation_locked = false;
}

pub fn snapshot() -> Snapshot {
    STATE.lock().unwrap().snapshot.clone()
}
fn float(id: u64, args: &[u64]) -> Option<f32> {
    native(id, args)
        .map(|r| f32::from_bits(r[0] as u32))
        .filter(|f| f.is_finite())
}
fn character(who: usize) -> Option<Character> {
    let key = [u64::from(crate::character::LEADS[who])];
    let score = float(GET_SCORE, &key)?;
    let condition = native(GET_CONDITION, &key)?[0] as u32 as i32;
    let value = native(GET_PROFILE, &key)?[0] as i32;
    let profile = if condition == 3 {
        4
    } else {
        [7, 5, 4, 2]
            .iter()
            .position(|v| *v == value)
            .unwrap_or(if score > -11. {
                0
            } else if score > -41. {
                1
            } else if score > -71. {
                2
            } else {
                3
            })
    };
    Some(Character {
        score,
        profile,
        condition,
        locked: false,
    })
}
fn refresh(s: &mut State, g: &Game) {
    for who in 0..2 {
        if let Some(mut c) = character(who) {
            c.locked = s.locks[who].is_some();
            s.snapshot.characters[who] = c;
        }
    }
    if let Some(v) = float(GET_RELATION, &[]) {
        s.snapshot.relationship = v;
    }
    s.snapshot.relation_locked = s.relation.is_some();
    s.snapshot.bounds = object(g).map(|(_, h, l, _)| (l, h));
}
pub fn read_now(g: &Game) {
    let g = *g;
    st::call(move || refresh(&mut STATE.lock().unwrap(), &g));
}
pub fn profile(who: usize, pick: usize) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap();
        let key = u64::from(crate::character::LEADS[who]);
        crate::character::TEMPER[who].store(0, std::sync::atomic::Ordering::Relaxed);
        if pick == 4 {
            native(SET_CONDITION, &[key, 3]);
        } else {
            if native(GET_CONDITION, &[key]).is_some_and(|r| r[0] as i32 != 0) {
                native(SET_CONDITION, &[key, 0]);
            }
            native(
                SET_SCORE,
                &[key, u64::from([0f32, -26., -56., -85.][pick].to_bits())],
            );
        }
        let Some(c) = character(who) else {
            return crate::lang::tr("Trainer action failed").into();
        };
        if s.locks[who].is_some() {
            s.locks[who] = Some((c.score, c.condition));
        }
        s.snapshot.characters[who] = Character {
            locked: s.locks[who].is_some(),
            ..c
        };
        crate::lang::tr(NAMES[c.profile]).into()
    })
    .unwrap_or_else(|| crate::lang::tr("Trainer action failed").into())
}
pub fn score(who: usize, value: f32) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap();
        let key = u64::from(crate::character::LEADS[who]);
        crate::character::TEMPER[who].store(0, std::sync::atomic::Ordering::Relaxed);
        if native(GET_CONDITION, &[key]).is_some_and(|r| r[0] as i32 == 3) {
            native(SET_CONDITION, &[key, 0]);
        }
        native(
            SET_SCORE,
            &[key, u64::from(value.clamp(-100., 10.).to_bits())],
        );
        if let Some(c) = character(who) {
            if s.locks[who].is_some() {
                s.locks[who] = Some((c.score, c.condition));
            }
            s.snapshot.characters[who] = Character {
                locked: s.locks[who].is_some(),
                ..c
            };
            format!("{}: {:.0}", crate::lang::tr(NAMES[c.profile]), c.score)
        } else {
            crate::lang::tr("Trainer action failed").into()
        }
    })
    .unwrap_or_else(|| crate::lang::tr("Trainer action failed").into())
}
pub fn toggle_profile_lock(who: usize) -> String {
    st::call(move || {
        let mut s = STATE.lock().unwrap();
        if s.locks[who].take().is_none()
            && let Some(c) = character(who)
        {
            crate::character::TEMPER[who].store(0, std::sync::atomic::Ordering::Relaxed);
            s.locks[who] = Some((c.score, c.condition));
        }
        s.snapshot.characters[who].locked = s.locks[who].is_some();
        crate::lang::tr(if s.locks[who].is_some() { "on" } else { "off" }).into()
    })
    .unwrap_or_else(|| crate::lang::tr("Trainer action failed").into())
}

fn object(g: &Game) -> Option<(u64, i32, i32, u8)> {
    if g.build.name != "1.0.2.1" {
        return None;
    }
    let obj: u64 = read(g.base + 0x0A94B7A8)?;
    if !crate::mem::ptr_ok(obj) {
        return None;
    }
    let (high, low, blocked) = (
        read::<i32>(obj + 0x188)?,
        read::<i32>(obj + 0x18c)?,
        read::<u8>(obj + 0x191)?,
    );
    (low >= 0 && high <= 100 && low <= high && blocked <= 1).then_some((obj, high, low, blocked))
}
fn write<T: Copy>(at: u64, value: T) -> bool {
    use windows_sys::Win32::System::{
        Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess,
    };
    let mut written = 0;
    unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            at as *mut _,
            (&value as *const T).cast(),
            size_of::<T>(),
            &mut written,
        ) != 0
            && written == size_of::<T>()
    }
}
struct Bounds {
    obj: u64,
    high: i32,
    low: i32,
    blocked: u8,
}
impl Drop for Bounds {
    fn drop(&mut self) {
        write(self.obj + 0x188, self.high);
        write(self.obj + 0x18c, self.low);
        write(self.obj + 0x191, self.blocked);
    }
}
fn submit(g: &Game, s: &mut State, points: i32) -> bool {
    if ![SET_RELATION, SET_GRADE, GET_RELATION]
        .into_iter()
        .all(st::has_native)
    {
        return false;
    }
    let Some((obj, high, low, blocked)) = object(g) else {
        return false;
    };
    let _restore = Bounds {
        obj,
        high,
        low,
        blocked,
    };
    if !write(obj + 0x188, high.max(points))
        || !write(obj + 0x18c, low.min(points))
        || !write(obj + 0x191, 0u8)
    {
        return false;
    }
    if native(SET_RELATION, &[points as u64, 0]).is_none() {
        return false;
    }
    s.pending = Some(Pending {
        points,
        object: obj,
        due: Instant::now() + Duration::from_millis(250),
    });
    true
}
pub fn relationship(g: &Game, points: i32) -> String {
    let g = *g;
    let points = points.clamp(0, 100);
    let ok = st::call(move || {
        let mut s = STATE.lock().unwrap();
        crate::character::BOND.store(0, std::sync::atomic::Ordering::Relaxed);
        let ok = submit(&g, &mut s, points);
        if ok && s.relation.is_some() {
            s.relation = Some(points);
        }
        ok
    }) == Some(true);
    if !ok {
        return crate::lang::tr("Trainer action failed").into();
    }
    // Wait on the menu worker; the delayed grade runs on regular script ticks.
    for _ in 0..40 {
        if !STATE.lock().unwrap().pending.is_some() {
            break;
        }
        if !crate::nap(Duration::from_millis(16)) {
            break;
        }
    }
    let actual = snapshot().relationship;
    larp_core::i18n::format(
        if (actual - points as f32).abs() < 0.5 {
            "trainer.progress.relation_set"
        } else {
            "trainer.progress.relation_failed"
        },
        &[&actual.round()],
    )
}
pub fn toggle_relation_lock(g: &Game) -> String {
    let g = *g;
    st::call(move || {
        let mut s = STATE.lock().unwrap();
        if s.relation.take().is_none() && object(&g).is_some() {
            s.relation = s
                .pending
                .as_ref()
                .map(|p| p.points)
                .or_else(|| float(GET_RELATION, &[]).map(|v| v.round() as i32));
            crate::character::BOND.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        s.snapshot.relation_locked = s.relation.is_some();
        crate::lang::tr(if s.relation.is_some() { "on" } else { "off" }).into()
    })
    .unwrap_or_else(|| crate::lang::tr("Trainer action failed").into())
}
static GAME: std::sync::OnceLock<Game> = std::sync::OnceLock::new();
pub fn init(g: &Game) {
    let _ = GAME.set(*g);
}
pub fn tick() {
    let Some(g) = GAME.get() else {
        return;
    };
    let now = Instant::now();
    let Ok(mut s) = STATE.try_lock() else {
        return;
    };
    let restored = RESTORE.swap(0, std::sync::atomic::Ordering::AcqRel);
    for who in 0..2 {
        if restored & (1 << who) != 0
            && let Some(c) = character(who)
        {
            s.locks[who] = Some((c.score, c.condition));
            crate::character::TEMPER[who].store(0, std::sync::atomic::Ordering::Relaxed);
        }
    }
    if restored & 4 != 0 {
        s.relation = float(GET_RELATION, &[]).map(|v| v.round() as i32);
        crate::character::BOND.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    if s.pending.as_ref().is_some_and(|p| now >= p.due) {
        let p = s.pending.take().unwrap();
        if let Some((obj, _, _, blocked)) = object(g).filter(|o| o.0 == p.object) {
            let grade = if p.points < 21 {
                0
            } else if p.points < 61 {
                1
            } else if p.points < 86 {
                2
            } else {
                3
            };
            if write(obj + 0x191, 0u8) {
                native(SET_GRADE, &[grade]);
                write(obj + 0x191, blocked);
            }
        }
        refresh(&mut s, g);
    }
    if s.next.is_none_or(|t| now >= t) {
        s.next = Some(now + Duration::from_secs(1));
        for who in 0..2 {
            if let Some((score, condition)) = s.locks[who]
                && let Some(c) = character(who)
            {
                let key = u64::from(crate::character::LEADS[who]);
                if c.condition != condition {
                    native(SET_CONDITION, &[key, condition as u32 as u64]);
                }
                if (c.score - score).abs() >= 0.5 {
                    native(SET_SCORE, &[key, u64::from(score.to_bits())]);
                }
            }
        }
    }
    if s.pending.is_none() && s.next_relation.is_none_or(|t| now >= t) {
        s.next_relation = Some(now + Duration::from_secs(2));
        if let Some(points) = s.relation
            && float(GET_RELATION, &[]).is_some_and(|v| (v - points as f32).abs() >= 0.5)
        {
            submit(g, &mut s, points);
        }
    }
    if s.refresh.is_none_or(|t| now >= t) {
        s.refresh = Some(now + Duration::from_millis(500));
        refresh(&mut s, g);
    }
}
