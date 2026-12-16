//! Keep the persistent protagonist identity while dressing in a donor's look.
use crate::{
    appearance,
    lang::tr,
    locate::Game,
    metaped::{self, Piece},
    scriptthread::{self as st, native},
};
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
#[derive(Default, Clone)]
struct Lead {
    model: u64,
    index: usize,
    on: bool,
    before: Vec<Piece>,
    expected: Vec<Piece>,
    donor: Vec<Piece>,
    chosen: Vec<Piece>,
    /// 0.11.1 (#116, #119, #123): pieces the guard fixed and the game put straight back — the lead's own record has
    /// them, or a scripted outfit does. Never acted on by the guard again; Restore Original Character still takes them
    /// off. Cleared when a new look goes on.
    settled: Vec<u32>,
    /// The pieces the guard's last fix was for, and how many times in a row those same pieces came back soon after.
    last_fixed: Vec<u32>,
    same_again: u8,
    last_fix_at: Option<Instant>,
    paused: bool,
    fixes: u8,
    window: Option<Instant>,
    last: Option<Instant>,
    bad: u8,
}
struct State {
    leads: [Lead; 2],
    keep: bool,
    matching: bool,
    next: Option<Instant>,
    controlled: Option<([u64; 2], Instant)>,
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        let kv: BTreeMap<String, String> = crate::log::beside("wear_look.ini")
            .and_then(|p| crate::remember::read_to_string(p).ok())
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.starts_with(['#', ';', '[']))
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.trim().into(), v.trim().into()))
            .collect();
        let mut s = State {
            leads: Default::default(),
            keep: kv.get("keep").is_none_or(|v| v != "0"),
            matching: kv.get("match").is_none_or(|v| v != "0"),
            next: None,
            controlled: None,
        };
        for (w, n) in ["jason", "lucia"].iter().enumerate() {
            let l = &mut s.leads[w];
            l.model = kv
                .get(&format!("{n}_model"))
                .and_then(|v| u64::from_str_radix(v, 16).ok())
                .unwrap_or(0);
            l.index = kv
                .get(&format!("{n}_look"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            l.on = l.model != 0 && kv.get(&format!("{n}_on")).is_some_and(|v| v == "1");
            for (key, out) in [
                ("before", &mut l.before),
                ("expected", &mut l.expected),
                ("donor_exact", &mut l.donor),
                ("chosen", &mut l.chosen),
            ] {
                if let Some(v) = kv.get(&format!("{n}_{key}")) {
                    *out = metaped::decode(v);
                }
            }
            l.settled = kv
                .get(&format!("{n}_settled"))
                .map(|v| {
                    v.split(',')
                        .filter_map(|h| u32::from_str_radix(h.trim(), 16).ok())
                        .collect()
                })
                .unwrap_or_default();
        }
        Mutex::new(s)
    })
}
fn save(s: &State) {
    let mut text = format!(
        "keep={}\nmatch={}\n",
        u8::from(s.keep),
        u8::from(s.matching)
    );
    for (w, n) in ["jason", "lucia"].iter().enumerate() {
        let l = &s.leads[w];
        text += &format!(
            "{n}_model={:016X}\n{n}_look={}\n{n}_on={}\n{n}_before={}\n{n}_expected={}\n{n}_donor_exact={}\n{n}_chosen={}\n{n}_settled={}\n",
            l.model,
            l.index,
            u8::from(l.on),
            metaped::encode(&l.before),
            metaped::encode(&l.expected),
            metaped::encode(&l.donor),
            metaped::encode(&l.chosen),
            l.settled.iter().map(|h| format!("{h:08X}")).collect::<Vec<_>>().join(",")
        );
    }
    if let Some(p) = crate::log::beside("wear_look.ini") {
        let _ = crate::remember::write(p, text);
    }
}
fn lead() -> Option<usize> {
    st::call(|| {
        let r = native(st::PLAYER_PED_ID, &[])?;
        let p = [r[0], r[1]];
        for (w, hash) in [0x072b3ff4u64, 0xd058819f].iter().enumerate() {
            let pc = native(0xcff4391aeed220a9, &[*hash])?;
            let h = native(0x9351e011ce38f58e, &[pc[0], pc[1]])?;
            if [h[0], h[1]] == p {
                return Some(w);
            }
        }
        None
    })
    .flatten()
}
fn body_lead(g: Game, model: u64) -> Option<usize> {
    let name = crate::people::name_of(&g, model);
    let hash = crate::garage::joaat(&name);
    include_str!("../data/ped-bodies.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let mut p = l.split('\t');
            if u32::from_str_radix(p.next()?, 16).ok()? != hash {
                return None;
            }
            match p.next()? {
                "m" | "M" | "b" => Some(0),
                "f" | "F" => Some(1),
                _ => None,
            }
        })
}
pub fn on(h:[u64;2])->bool {
    if !appearance::player_handle_is(h) { return false; }
    lead().is_some_and(|w|state().lock().unwrap().leads[w].on)
}
/// Explicitly selected clothes belong to the player; the late-return guard may
/// not remove them even when the donor happened to wear the same item.
pub fn chose(g:Game,h:[u64;2]) {
    if !appearance::player_handle_is(h){return}
    let Some(w)=lead() else{return};
    if state().lock().unwrap().leads[w].on{return}
    let on=metaped::pieces(g,h);let mut s=state().lock().unwrap();let l=&mut s.leads[w];
    for p in on.into_iter().filter(|p|metaped::clothing(p.cat)||metaped::hair(p.cat)){if !l.chosen.iter().any(|q|q.item==p.item){l.chosen.push(p)}}
    if l.chosen.len()>400 {l.chosen.drain(..l.chosen.len()-400);}
    save(&s);
}
pub fn options() -> (bool, bool) {
    let s = state().lock().unwrap();
    (s.keep, s.matching)
}
pub fn toggle(matching: bool) -> String {
    let mut s = state().lock().unwrap();
    if matching {
        s.matching = !s.matching
    } else {
        s.keep = !s.keep
    }
    save(&s);
    tr("Saved").into()
}
/// Whether `start` actually took effect at or after `since`. `start` reports
/// failures through a translated string, so callers that need to decide whether
/// to retry cannot reliably parse its message; the saved look is authoritative.
pub(crate) fn applied_since(model: u64, since: Instant) -> bool {
    let s = state().lock().unwrap_or_else(|e| e.into_inner());
    s.leads
        .iter()
        .any(|l| l.on && l.model == model && l.last.is_some_and(|at| at >= since))
}
/// Whether a protagonist is currently wearing this model's look. Unlike
/// `applied_since` this survives later guard fixes and is what the online panel
/// uses to know it may publish its state again after Match Body switched leads.
pub fn wearing(model: u64) -> bool {
    let s = state().lock().unwrap_or_else(|e| e.into_inner());
    s.leads.iter().any(|l| l.on && l.model == model)
}
/// Kerosene's distinction between a model with no looks (fall back to becoming
/// it) and a look table that could not be read just now (retry). `looks_of`
/// returns `Some(empty)` only for the former, `None` for a transient read fault.
pub fn has_no_look(g: Game, model: u64) -> bool {
    crate::metaped::looks_of(g, model).is_some_and(|looks| looks.is_empty())
}

pub fn start(g: Game, model: u64, index: usize) -> String {
    crate::failsafe::before_change(g, "Wear Their Look");
    if crate::swap::is_borrowed() {
        crate::swap::back_to_me();
    }
    let Some(mut w) = lead() else {
        return tr("Return to Jason or Lucia first").into();
    };
    if state().lock().unwrap().matching
        && let Some(want) = body_lead(g, model)
        && want != w
    {
        let was = w; // 0.12.0: remember who Match Body swapped you away from, so Revert can swap back
        let result = crate::swap::switch_lead();
        let Some(now) = lead().filter(|v| *v == want) else {
            return result;
        };
        w = now;
        crate::swap::note_swap(was as i32);
    }
    let Some((_, h)) = appearance::player(g) else {
        return tr("no player").into();
    };
    if st::call(move || crate::swap::busy(h)).flatten().is_some() {
        return tr("not during a mission").into();
    }
    let before = metaped::pieces(g, h);
    if let Err(why) = metaped::wear_look(g, h, model, index) {
        return tr(why).into();
    }
    crate::nap(Duration::from_millis(250));
    let expected = metaped::pieces(g, h);
    let mut s = state().lock().unwrap();
    let l = &mut s.leads[w];
    if !l.on || l.before.is_empty() {
        l.before = before;
        l.chosen.clear();
    }
    l.model = model;
    l.index = index;
    l.on = true;
    l.expected = expected.clone();
    l.donor = expected;
    l.paused = false;
    l.fixes = 0;
    l.last = Some(Instant::now());
    l.settled.clear();
    l.last_fixed.clear();
    l.same_again = 0;
    l.last_fix_at = None;
    s.controlled = Some((h, Instant::now()));
    save(&s);
    tr("Applied").into()
}
fn put_back(g: Game, h: [u64; 2], l: &Lead) -> bool {
    if l.before.is_empty() {
        return false;
    }
    crate::wardrobe::clear_story_outfit(h);
    // User-selected replacements supersede the old piece of that category.
    let mut want:Vec<_>=l.before.iter().copied().filter(|p|metaped::body(p.cat)||!l.chosen.iter().any(|q|q.cat==p.cat&&q.item!=p.item)).collect();
    for p in &l.chosen{if !want.iter().any(|q|q.item==p.item){want.push(*p);}}
    let ids:Vec<_>=want.iter().map(|p|p.item).collect();
    metaped::compose(g,h,&ids);crate::nap(Duration::from_millis(500));
    metaped::restore(g,h,&want);
    let on=metaped::pieces(g,h);
    // Kerosene 0.11.1 (#116): a body part a build doesn't decide (nails, eyes, teeth, lashes, colouring) is put back by
    // its key like clothes, but a build never gives it back — it isn't in the story record. Left as built, it must not
    // fail the way back, or the guard rebuilt the lead every half second for a piece no build removes.
    let settled_body = |p: &Piece| metaped::body(p.cat) && !metaped::build_part(p.cat);
    let wanted: Vec<u32> = want.iter().filter(|p| !settled_body(p)).map(|p| p.item).collect();
    // A body part that is theirs and that the build gave them stays: never redressed for.
    let extra: Vec<u32> = on
        .iter()
        .filter(|p| !want.iter().any(|x| x.item == p.item))
        .filter(|p| metaped::listable(p.cat))
        .map(|p| p.item)
        .collect();
    wanted.iter().all(|item| on.iter().any(|x| x.item == *item)) && extra.is_empty()
}
pub fn restore(g: Game) -> String {
    let Some(w) = lead() else {
        return tr("Return to Jason or Lucia first").into();
    };
    let Some((_, h)) = appearance::player(g) else {
        return tr("no player").into();
    };
    let l = {
        let mut s = state().lock().unwrap();
        let l = &mut s.leads[w];
        l.on = false;
        l.paused = false;
        l.bad = 0;
        l.fixes = 0;
        let out = l.clone();
        save(&s);
        out
    };
    if l.before.is_empty(){return tr("No original outfit saved").into()}
    let mut restored=put_back(g,h,&l);
    if !restored && let Some(ch)=st::call(move||crate::swap::character(h)) && let Some(fresh)=crate::swap::rebuild_story(g,ch){restored=put_back(g,fresh,&l);}
    if restored {
        // 0.12.0: Match Body swapped you into the other lead for the look; Revert puts you back where you started.
        if let Some(was) = crate::swap::swapped_from()
            && lead() != Some(was as usize)
            && let Some(msg) = crate::swap::swap_back()
            && crate::swap::swapped_from().is_some()
        {
            // The swap back failed: the switch's own message says why (still translated).
            return msg;
        }
        tr("Original appearance restored").into()
    } else {
        tr("The game kept part of that look. Restore again outside a mission or cutscene").into()
    }
}
pub fn again(g: Game) -> String {
    let Some(w) = lead() else {
        return tr("Return to Jason or Lucia first").into();
    };
    let l = state().lock().unwrap().leads[w].clone();
    if l.model == 0 {
        return tr("Wear a character's look first").into();
    }
    start(g, l.model, l.index)
}
/// The character you are wears a look now (Kerosene `wearlook::active`).
pub fn active() -> bool {
    let Some(w) = lead() else { return false };
    state().lock().unwrap().leads[w].on
}
/// Both leads' looks off and the guard's pause and counts cleared, because a restore runs (Kerosene `standDown`).
pub fn stand_down() {
    let mut s = state().lock().unwrap();
    for (w, l) in s.leads.iter_mut().enumerate() {
        if l.on {
            crate::log!(
                "way back: {}'s saved look ({:#018x}) switched off by the restore failsafe",
                if w == 0 { "Jason" } else { "Lucia" },
                l.model
            );
        }
        l.on = false;
        l.paused = false;
        l.expected.clear();
        l.settled.clear();
        l.last_fixed.clear();
        l.same_again = 0;
        l.fixes = 0;
        l.bad = 0;
        l.last_fix_at = None;
        l.window = None;
    }
    save(&s);
}
/// 1: a look (or a piece of the last one) is on `h`, 0 none, -1 not Jason or Lucia (Kerosene `lookLeft`).
pub fn look_left(g: Game, h: [u64; 2]) -> i32 {
    let Some(w) = lead() else { return -1 };
    let l = state().lock().unwrap().leads[w].clone();
    if l.on {
        return 1;
    }
    if l.donor.is_empty() {
        return 0;
    }
    let on = metaped::pieces(g, h);
    let mine = crate::wardrobe::worn_items(h).1;
    let left = on.iter().any(|p| {
        l.donor.iter().any(|d| d.item == p.item)
            && !l.before.iter().any(|b| b.item == p.item)
            && !l.chosen.iter().any(|b| b.item == p.item)
            && !l.settled.contains(&p.item)
            && !mine.contains(&p.item)
    });
    i32::from(left)
}
/// Lead w (0 Jason, 1 Lucia) is this now: their clean state (Kerosene `wearlook::adopt`).
pub fn adopt(w: usize, pieces: &[Piece]) {
    if w > 1 || pieces.is_empty() {
        return;
    }
    let mut s = state().lock().unwrap();
    let l = &mut s.leads[w];
    l.on = false;
    l.paused = false;
    l.before = pieces.to_vec();
    l.settled.clear();
    l.last_fixed.clear();
    l.same_again = 0;
    l.chosen.clear();
    save(&s);
    crate::log!(
        "way back: {}'s clean look is the restore failsafe's now ({} pieces)",
        if w == 0 { "Jason" } else { "Lucia" },
        pieces.len()
    );
}
/// Worker only. A stable control window and retry budget prevent a mission outfit loop.
pub fn tick(g: Game) {
    {
        let mut s = state().lock().unwrap();
        // 0.11.1 (#116, #119, #123): once a second, not twice. Each look at the character is a read of every piece on
        // them, and the guard used to do it twice a second for as long as a look had ever been worn.
        if s.next
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        s.next = Some(Instant::now());
    }
    let Some(w) = lead() else { return };
    let Some((_, h)) = appearance::player(g) else {
        return;
    };
    let l = {
        let mut s = state().lock().unwrap();
        if s.controlled.is_none_or(|(p, _)| p != h) {
            s.controlled = Some((h, Instant::now()));
            return;
        }
        if s.controlled
            .is_some_and(|(_, t)| t.elapsed() < Duration::from_secs(4))
        {
            return;
        }
        if !s.keep && s.leads[w].on {
            return;
        }
        s.leads[w].clone()
    };
    if l.paused || l.model == 0 || l.last.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
        return;
    }
    if st::call(move || crate::swap::busy(h)).flatten().is_some() {
        return;
    }
    let on = metaped::pieces(g, h);
    if on.is_empty() {
        return;
    }
    let needs = if l.on {
        l.expected.is_empty()
            || l.expected
                .iter()
                .filter(|p| metaped::body(p.cat) || metaped::hair(p.cat))
                .any(|p| !on.iter().any(|x| x.item == p.item))
    } else {
        // Only what the way back can do something about: clothing, accessories, hair (off by item) and the body (a fresh
        // build). Tattoos, make-up and skin detail have no name the trainer knows and no build removes them; counted
        // here they sent the guard into rebuilding the lead for a piece nothing takes off (0.11.1, #116).
        on.iter()
            .filter(|p| metaped::listable(p.cat) || metaped::body(p.cat))
            .any(|p| {
                l.donor.iter().any(|d| d.item == p.item)
                    && !l.before.iter().any(|b| b.item == p.item)
                    && !l.chosen.iter().any(|b| b.item == p.item)
                    && !l.settled.contains(&p.item)
            })
    };
    if !needs {
        return;
    }
    {
        let mut s = state().lock().unwrap();
        let l = &mut s.leads[w];
        if !l.on {
            l.bad += 1;
            if l.bad < 2 {
                return;
            }
        }
        if l.window
            .is_none_or(|t| t.elapsed() > Duration::from_secs(60))
        {
            l.window = Some(Instant::now());
            l.fixes = 0;
        }
        l.fixes += 1;
        if l.fixes > if l.on { 5 } else { 4 } {
            l.paused = true;
            crate::log!("wear look: restore loop paused for protagonist {w}");
            return;
        }
        l.last = Some(Instant::now());
    }
    if l.on {
        if metaped::wear_look(g, h, l.model, l.index).is_ok() {
            crate::nap(Duration::from_millis(250));
            let expected = metaped::pieces(g, h);
            let mut s = state().lock().unwrap();
            s.leads[w].expected = expected;
            save(&s);
        }
    } else {
        put_back(g, h, &l);
        // A piece the game puts back after every fix is left alone for good (0.11.1): the lead's own record has it, or a
        // scripted outfit does, and no build or wardrobe call removes it — rebuilding them for it was a stall each time.
        let after = metaped::pieces(g, h);
        let back: Vec<u32> = after
            .iter()
            .filter(|p| metaped::listable(p.cat) || metaped::body(p.cat))
            .filter(|p| {
                l.donor.iter().any(|d| d.item == p.item)
                    && !l.before.iter().any(|b| b.item == p.item)
                    && !l.chosen.iter().any(|b| b.item == p.item)
                    && !l.settled.contains(&p.item)
            })
            .map(|p| p.item)
            .collect();
        let mut s = state().lock().unwrap();
        let l = &mut s.leads[w];
        let soon = l
            .last_fix_at
            .is_some_and(|t| t.elapsed() < Duration::from_secs(60));
        if !back.is_empty() && soon && back.len() == l.last_fixed.len() && back.iter().all(|i| l.last_fixed.contains(i)) {
            l.same_again = l.same_again.saturating_add(1);
        } else {
            l.same_again = 1;
        }
        l.last_fixed = back.clone();
        l.last_fix_at = Some(Instant::now());
        if l.same_again >= 3 && !back.is_empty() {
            for item in &back {
                if !l.settled.contains(item) {
                    l.settled.push(*item);
                }
            }
            crate::log!("wear look: {} pieces the game puts back are left alone from now on", back.len());
            l.same_again = 0;
        }
        save(&s);
    }
}
