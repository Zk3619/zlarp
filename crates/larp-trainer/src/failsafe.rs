//! Restore Character (Failsafe), ported from Kerosene 0.12.0 `failsafe.cpp`.
//!
//! A restore point for Jason and Lucia: every piece they wear, their wardrobe's worn flags, their model and when it
//! was kept. Points are taken only from a whole look (head and body), never from a look of Wear Their Look, a fade,
//! a switch, a model or an NPC. Two copies: the latest and the first good one, both in `restore_point.ini` beside the
//! trainer. Restoration puts the lead in their own body, rebuilds them from the story record, repairs the head and
//! body by key if the save lost them, and then dresses them 1:1 from the point.
use crate::{
    lang::{format_text, text, tr},
    locate::Game,
    menu,
    metaped::{self, Key, Piece},
    scriptthread::{self, PLAYER_PED_ID},
    swap,
    wearlook,
    wardrobe,
};
use std::{
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Ped = [u64; 2];
const JASON: u32 = 0x072b_3ff4;
const LUCIA: u32 = 0xd058_819f;
const EVERY: f64 = 3.0;
const EVERY_SLOW: f64 = 15.0;
const AFTER_CONTROL: f64 = 4.0;
const MOST_PIECES: usize = 96;
const MOST_WARDROBE: usize = 64;
const FADE: u64 = 0x20d0_07b8_0ab8_d37f;
const SWITCHING: u64 = 0xad68_86e2_12df_34e0;

#[derive(Clone, Default, PartialEq, Eq)]
struct Snap {
    model: u64,
    at: i64,
    session: String,
    why: String,
    pieces: Vec<Piece>,
    wardrobe: Vec<u32>,
    sig: u64,
}

impl Snap {
    fn empty(&self) -> bool {
        self.pieces.is_empty()
    }
}

#[derive(Default)]
struct Data {
    loaded: bool,
    latest: [Snap; 2],
    golden: [Snap; 2],
    taken: [bool; 2],
    changed: [bool; 2],
    said_bad: [bool; 2],
    bad_tries: [i32; 2],
    last_sig: [u64; 2],
    next: f64,
    since: f64,
    last_me: Ped,
    written: String,
}

fn data() -> &'static Mutex<Data> {
    static DATA: OnceLock<Mutex<Data>> = OnceLock::new();
    DATA.get_or_init(|| Mutex::new(Data::default()))
}

static RESTORING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn path() -> Option<std::path::PathBuf> {
    crate::log::beside("restore_point.ini")
}

fn who_name(w: usize) -> &'static str {
    // zlarp's lead index is 0 Jason, 1 Lucia (see `swap::LEADS`).
    if w == 0 { "Jason" } else { "Lucia" }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Health {
    read: bool,
    head: bool,
    layers: i32,
    parts: i32,
}

fn is_head(cat: u32) -> bool {
    cat == 0x378a_d10c || cat == 0xc43c_d230 || cat == 0x6132_6bc9
}

fn measure(v: &[Piece]) -> Health {
    let mut h = Health {
        read: !v.is_empty(),
        ..Health::default()
    };
    for x in v {
        if is_head(x.cat) {
            h.head = true;
        } else if metaped::build_part(x.cat) {
            h.layers += 1;
        } else if metaped::body_part(x.cat) {
            h.parts += 1;
        }
    }
    h
}

fn reference(d: &Data, w: usize) -> Option<&Snap> {
    if !d.latest[w].empty() {
        Some(&d.latest[w])
    } else if !d.golden[w].empty() {
        Some(&d.golden[w])
    } else {
        None
    }
}

fn body_ok(h: &Health, d: &Data, w: usize, strict: bool) -> bool {
    if h.layers > 0 {
        return true;
    }
    if let Some(r) = reference(d, w) {
        let m = measure(&r.pieces);
        return m.layers == 0 && h.parts * 2 >= m.parts;
    }
    !strict || h.parts >= 4
}

fn missing_text(h: &Health, d: &Data, w: usize, strict: bool) -> String {
    let body = body_ok(h, d, w, strict);
    if !h.head && !body {
        "no head and no body"
    } else if !h.head {
        "no head"
    } else if !body {
        "no body"
    } else {
        "head, body ok"
    }
    .to_string()
}

fn sig_of(v: &[Piece], model: u64) -> u64 {
    let mut items: Vec<u32> = v.iter().filter(|x| x.item != 0).map(|x| x.item).collect();
    items.sort_unstable();
    let mut h = 1_469_598_103_934_665_603u64 ^ model;
    for i in items {
        h ^= u64::from(i);
        h = h.wrapping_mul(1_099_511_628_211);
    }
    if h == 0 { 1 } else { h }
}

fn clean(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '|' | ',' | '\n' | '\r' | '=' => '_',
            other => other,
        })
        .collect()
}

fn encode(s: &Snap) -> String {
    if s.empty() {
        return String::new();
    }
    let mut out = format!(
        "{:016X}|{}|{}|{}|",
        s.model,
        s.at,
        clean(&s.session),
        clean(&s.why)
    );
    out.push_str(
        &s.wardrobe
            .iter()
            .map(|i| format!("{i:08X}"))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('|');
    out.push_str(
        &s.pieces
            .iter()
            .map(|x| match x.key {
                Some(k) => format!(
                    "={:08X}:{:08X}:{:016X}:{:08X}:{}",
                    x.item, x.cat, k.lo, k.hi, k.gender
                ),
                None => format!("={:08X}:{:08X}", x.item, x.cat),
            })
            .collect::<Vec<_>>()
            .join(","),
    );
    out
}

fn token(e: &str, out: &mut Vec<Piece>) -> bool {
    let Some(e) = e.strip_prefix('=') else { return false };
    let f: Vec<&str> = e.split(':').collect();
    if f.len() < 2 {
        return false;
    }
    let item = u32::from_str_radix(f[0], 16).unwrap_or(0);
    let cat = u32::from_str_radix(f[1], 16).unwrap_or(0);
    let key = if f.len() >= 5 {
        let lo = u64::from_str_radix(f[2], 16).unwrap_or(0);
        if lo != 0 {
            Some(Key {
                lo,
                hi: u32::from_str_radix(f[3], 16).unwrap_or(0),
                gender: f[4].parse().unwrap_or(0),
            })
        } else {
            None
        }
    } else {
        None
    };
    if item != 0 && out.len() < MOST_PIECES {
        out.push(Piece { item, cat, key });
    }
    true
}

fn decode(v: &str) -> Snap {
    let f: Vec<&str> = v.split('|').collect();
    if f.len() < 6 {
        return Snap::default();
    }
    let mut s = Snap {
        model: u64::from_str_radix(f[0], 16).unwrap_or(0),
        at: f[1].parse().unwrap_or(0),
        session: f[2].into(),
        why: f[3].into(),
        ..Snap::default()
    };
    for x in f[4].split(',') {
        if let Ok(i) = u32::from_str_radix(x.trim(), 16) {
            if i != 0 && s.wardrobe.len() < MOST_WARDROBE {
                s.wardrobe.push(i);
            }
        }
    }
    for x in f[5].split(',') {
        token(x.trim(), &mut s.pieces);
    }
    s.sig = sig_of(&s.pieces, s.model);
    let h = measure(&s.pieces);
    if !h.head || (h.layers == 0 && h.parts < 4) {
        return Snap::default();
    }
    s
}

fn file_text(d: &Data) -> String {
    let mut out = String::from(concat!(
        "# Kerosene: restore points for Jason and Lucia (Player > Model Changer > Restore Character (Failsafe)).\n",
        "# latest: the last whole look kept; golden: the first good one, kept until Save Current As Restore Point.\n"
    ));
    for (w, k) in [(0, "jason"), (1, "lucia")] {
        out.push_str(&format!("{k}_latest={}\n", encode(&d.latest[w])));
        let same = !d.golden[w].empty()
            && d.golden[w].sig == d.latest[w].sig
            && d.golden[w].at == d.latest[w].at;
        let gold = if same {
            "@latest".into()
        } else {
            encode(&d.golden[w])
        };
        out.push_str(&format!("{k}_golden={gold}\n"));
    }
    out
}

fn write() {
    let mut d = data().lock().unwrap();
    let t = file_text(&d);
    if t == d.written {
        return;
    }
    d.written = t.clone();
    drop(d);
    if let Some(p) = path() {
        if let Err(e) = std::fs::write(p, t) {
            crate::log!("failsafe: could not write the restore points: {e}");
        }
    }
}

fn seed(w: usize) {
    let needs = data().lock().unwrap().golden[w].empty();
    if !needs {
        return;
    }
    let Some(p) = crate::log::beside("outfits.ini") else { return };
    let Ok(ini) = crate::remember::read_to_string(p) else { return };
    let key = if w == 0 { "jason_original" } else { "lucia_original" };
    let Some(value) = ini
        .lines()
        .find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v))
    else {
        return;
    };
    if value.contains("wear:") {
        return;
    }
    let mut s = Snap::default();
    for x in value.split(',') {
        token(x.trim(), &mut s.pieces);
    }
    let h = measure(&s.pieces);
    if !h.head || (h.layers == 0 && h.parts < 4) {
        return;
    }
    s.why = "original outfit".into();
    s.sig = sig_of(&s.pieces, 0);
    let mut d = data().lock().unwrap();
    d.golden[w] = s.clone();
    crate::log!(
        "failsafe: {}'s first good point taken from their Original Outfit (outfits.ini): {} pieces",
        who_name(w),
        s.pieces.len()
    );
}

fn load() {
    let loaded = data().lock().unwrap().loaded;
    if loaded {
        return;
    }
    let mut d = data().lock().unwrap();
    d.loaded = true;
    let ini = path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let mut values = std::collections::BTreeMap::new();
    for line in ini.lines() {
        if let Some((k, v)) = line.split_once('=') {
            values.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    for (w, k) in [(0, "jason"), (1, "lucia")] {
        let l = values.get(&format!("{k}_latest")).map_or_else(Snap::default, |v| decode(v));
        let g = values.get(&format!("{k}_golden")).map_or_else(Snap::default, |v| {
            if v == "@latest" { l.clone() } else { decode(v) }
        });
        d.latest[w] = l;
        d.golden[w] = g;
    }
    drop(d);
    seed(0);
    seed(1);
    let mut d = data().lock().unwrap();
    d.written = file_text(&d);
    if path().is_none_or(|p| !p.exists()) {
        d.written.clear();
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn now_seconds() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn me() -> Option<Ped> {
    scriptthread::call(move || {
        scriptthread::native(PLAYER_PED_ID, &[]).map(|r| [r[0], r[1]]).filter(|p| p[0] != 0)
    })
    .flatten()
}

fn read_raw(g: Game, p: Ped) -> Vec<Piece> {
    if !swap::exists(p) {
        return Vec::new();
    }
    metaped::worn(g, p).filter(|v| !v.is_empty()).unwrap_or_default()
}

fn health_now(g: Game, p: Ped, w: usize, d: &Data) -> Health {
    let raw = read_raw(g, p);
    let h = measure(&raw);
    if h.read && !body_ok(&h, d, w, false) {
        return h;
    }
    h
}

fn whole(h: &Health, d: &Data, w: usize) -> bool {
    h.read && h.head && body_ok(h, d, w, false)
}

fn keepable(raw: &[Piece]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for x in raw {
        if x.item != 0 && out.len() < MOST_PIECES && !out.iter().any(|y| y.item == x.item) {
            out.push(*x);
        }
    }
    out
}

// ---- the file and the point -----------------------------------------------------------------------------------

fn eligible(g: Game, me: Ped, why: &mut String) -> bool {
    let bad = if !swap::exists(me) || swap::dead(me) {
        Some("not in control")
    } else {
        let faded = scriptthread::call(move || {
            scriptthread::native(FADE, &[]).is_some_and(|r| r[0] & 255 != 0)
                || scriptthread::native(SWITCHING, &[]).is_some_and(|r| r[0] & 255 != 0)
        })
        .unwrap_or(false);
        if faded {
            Some("a fade or a switch")
        } else if swap::is_borrowed() || swap::swapped_from().is_some() {
            Some("not in their own body")
        } else if wearlook::active() {
            Some("wearing a character's look")
        } else {
            None
        }
    };
    let _ = g;
    if let Some(b) = bad {
        *why = b.into();
        false
    } else {
        true
    }
}

fn read_snap(g: Game, w: usize, p: Ped, s: &mut Snap, why: &mut String) -> bool {
    let raw = read_raw(g, p);
    let h = measure(&raw);
    s.pieces = keepable(&raw);
    if !h.read || s.pieces.is_empty() {
        *why = "the look can't be read now".into();
        return false;
    }
    let strict = {
        let d = data().lock().unwrap();
        !h.head || !body_ok(&h, &d, w, true)
    };
    if strict {
        *why = {
            let d = data().lock().unwrap();
            missing_text(&h, &d, w, true)
        };
        return false;
    }
    s.model = metaped::model_of(p);
    s.sig = sig_of(&s.pieces, s.model);
    true
}

fn complete(g: Game, s: &mut Snap, p: Ped, why: &str) {
    for x in &mut s.pieces {
        if x.key.is_none() && !metaped::body_part(x.cat) {
            x.key = wardrobe::build_key(g, p, x.item);
        }
    }
    let (ok, items) = wardrobe::worn_items(p);
    if ok {
        s.wardrobe = items.into_iter().take(MOST_WARDROBE).collect();
    }
    s.at = now_unix();
    s.session = swap::session();
    s.why = why.into();
}

fn keep(w: usize, s: &Snap, user: bool) {
    let mut d = data().lock().unwrap();
    let same = !d.latest[w].empty() && d.latest[w].sig == s.sig;
    if !same || user {
        d.latest[w] = s.clone();
    }
    let golden = d.golden[w].empty() || user;
    if golden {
        d.golden[w] = d.latest[w].clone();
    }
    d.taken[w] = true;
    let h = measure(&s.pieces);
    crate::log!(
        "failsafe: {}'s restore point {}: {} pieces ({}){}",
        who_name(w),
        if same && !user { "unchanged" } else { "saved" },
        s.pieces.len(),
        if h.layers > 0 { "head, body ok" } else { "head, body parts ok" },
        if golden {
            if user { ", and as the first good point" } else { ", kept as the first good point" }
        } else {
            ""
        }
    );
    drop(d);
    write();
}

fn date_of(s: &Snap) -> String {
    if s.at == 0 {
        return tr("Original Outfit").into();
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
        let mut t = SYSTEMTIME {
            wYear: 0,
            wMonth: 0,
            wDayOfWeek: 0,
            wDay: 0,
            wHour: 0,
            wMinute: 0,
            wSecond: 0,
            wMilliseconds: 0,
        };
        // SAFETY: out parameter is a valid, writable SYSTEMTIME.
        unsafe { GetLocalTime(&mut t) };
        return format!("{:04}-{:02}-{:02} {:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute);
    }
    #[cfg(not(windows))]
    {
        let _ = s;
        String::new()
    }
}

fn when(s: &Snap) -> String {
    if s.empty() {
        return tr("none yet").into();
    }
    format_text(
        "%s, %d pieces",
        &[&date_of(s), &s.pieces.len()],
    )
}

// ---- restoring ------------------------------------------------------------------------------------------------

fn wardrobe_back(_g: Game, w: usize, s: &Snap) {
    if s.wardrobe.is_empty() {
        return;
    }
    let Some(me) = me() else { return };
    let (ok, now) = wardrobe::worn_items(me);
    let Some((inv, list)) = crate::inventory::wardrobe(me) else {
        crate::log!("failsafe: {}'s wardrobe can't be read now: left as it is", who_name(w));
        return;
    };
    if !ok {
        crate::log!("failsafe: {}'s wardrobe can't be read now: left as it is", who_name(w));
        return;
    }
    let mut off = 0;
    let mut on = 0;
    for o in &list {
        if o.worn && now.contains(&o.item) && !s.wardrobe.contains(&o.item) {
            off += usize::from(crate::inventory::equip(inv, o.guid, false));
        }
    }
    for i in &s.wardrobe {
        if now.contains(i) {
            continue;
        }
        if let Some(o) = list.iter().find(|o| o.item == *i && !o.worn) {
            on += usize::from(crate::inventory::equip(inv, o.guid, true));
        }
    }
    if off + on > 0 {
        crate::log!(
            "failsafe: {}'s wardrobe as at the restore point: {} off, {} on",
            who_name(w),
            off,
            on
        );
    }
}

fn repair_body(g: Game, w: usize, p: Ped, s: Option<&Snap>) -> bool {
    let mut h = {
        let d = data().lock().unwrap();
        health_now(g, p, w, &d)
    };
    if !h.read {
        return false;
    }
    let done = {
        let d = data().lock().unwrap();
        whole(&h, &d, w)
    };
    if done {
        return true;
    }
    let why = {
        let d = data().lock().unwrap();
        missing_text(&h, &d, w, false)
    };
    crate::log!("failsafe: {} has {}: repairing", who_name(w), why);
    if let Some(s) = s.filter(|s| !s.empty()) {
        let raw = read_raw(g, p);
        let mut put = 0;
        for x in &s.pieces {
            if !metaped::body_part(x.cat) || raw.iter().any(|y| y.item == x.item) {
                continue;
            }
            let Some(k) = x.key.or_else(|| metaped::key(g, p, x.item, 0)) else { continue };
            if k.lo == 0 {
                continue;
            }
            for i in 0..40 {
                if metaped::piece_loaded(g, k) != 0 {
                    break;
                }
                if i % 10 == 0 {
                    metaped::request_piece(g, k);
                }
                crate::nap(Duration::from_millis(50));
            }
            put += usize::from(metaped::wear_piece(g, p, k));
        }
        crate::nap(Duration::from_millis(300));
        h = {
            let d = data().lock().unwrap();
            health_now(g, p, w, &d)
        };
        let why = {
            let d = data().lock().unwrap();
            missing_text(&h, &d, w, false)
        };
        crate::log!(
            "failsafe: {}: {} head and body pieces put back by key: {}",
            who_name(w),
            put,
            why
        );
        let done = {
            let d = data().lock().unwrap();
            whole(&h, &d, w)
        };
        if done {
            return true;
        }
    }
    let own = s.filter(|s| s.model != 0).map_or_else(|| metaped::model_of(p), |s| s.model);
    let r = metaped::wear_look(g, p, own, 0);
    crate::nap(Duration::from_millis(500));
    h = {
        let d = data().lock().unwrap();
        health_now(g, p, w, &d)
    };
    crate::log!(
        "failsafe: {} in their own model's look 0: {}; {}",
        who_name(w),
        if r.is_ok() { "ok" } else { "FAILED" },
        {
            let d = data().lock().unwrap();
            missing_text(&h, &d, w, false)
        }
    );
    let d = data().lock().unwrap();
    whole(&h, &d, w)
}

fn pick<'a>(d: &'a Data, w: usize, golden: bool) -> Option<&'a Snap> {
    let a = if golden { &d.golden[w] } else { &d.latest[w] };
    let b = if golden { &d.latest[w] } else { &d.golden[w] };
    if !a.empty() { Some(a) } else if !b.empty() { Some(b) } else { None }
}

fn fade_wait(g: Game) {
    for _ in 0..100 {
        let busy = scriptthread::call(move || {
            scriptthread::native(FADE, &[]).is_some_and(|r| r[0] & 255 != 0)
                || scriptthread::native(SWITCHING, &[]).is_some_and(|r| r[0] & 255 != 0)
        })
        .unwrap_or(false);
        if !busy {
            return;
        }
        if !crate::nap(Duration::from_millis(100)) {
            return;
        }
    }
    let _ = g;
}

fn restore_here(g: Game, w: usize, golden: bool) -> bool {
    load();
    let was_restoring = RESTORING.swap(true, std::sync::atomic::Ordering::AcqRel);
    let s = {
        let d = data().lock().unwrap();
        pick(&d, w, golden).cloned().unwrap_or_default()
    };
    fade_wait(g);
    if let Some(p) = me() {
        if swap::exists(p) && swap::dead(p) {
            menu::notify(tr(
                "Restore Character: not while you're down. Try again once you're back on your feet",
            )
            .into());
            RESTORING.store(was_restoring, std::sync::atomic::Ordering::Release);
            return false;
        }
    }
    let source = if s.empty() {
        "no restore point (their own look only)"
    } else if golden {
        "the first good point"
    } else {
        "the latest point"
    };
    crate::log!(
        "failsafe: restoring {} from {} ({})",
        who_name(w),
        source,
        if s.empty() { "-".into() } else { when(&s) }
    );
    wardrobe::stay_undressed_off("you restored your character");
    wearlook::stand_down();
    wardrobe::record_held(false);
    // 1. Back into the lead, in their own body.
    if swap::is_borrowed() {
        swap::back_to_me();
    }
    if swap::lead_now() != Some(w as i32) {
        swap::switch_lead();
    }
    if swap::lead_now() != Some(w as i32) {
        menu::notify(format_text(
            "Restore Character: couldn't get back to %s: %s",
            &[
                &tr(if w == 0 { "Jason" } else { "Lucia" }),
                &tr("try again on foot, outside a mission"),
            ],
        ));
        wardrobe::record_held(true);
        RESTORING.store(was_restoring, std::sync::atomic::Ordering::Release);
        return false;
    }
    // 2. Their wardrobe as at the point, the held outfit cleared, one fresh build from the story record.
    if !s.empty() {
        wardrobe_back(g, w, &s);
    }
    wardrobe::clear_held_outfit(me().unwrap_or([0, 0]));
    let built = swap::rebuild_story(g, if w == 0 { JASON } else { LUCIA }).is_some();
    crate::log!(
        "failsafe: {} built afresh from their story record: {}",
        who_name(w),
        if built { "ok" } else { "FAILED" }
    );
    crate::nap(Duration::from_millis(300));
    // 3. Head and body, if the record didn't bring them (a save that baked the damage in).
    let mut p = me().unwrap_or([0, 0]);
    repair_body(g, w, p, (!s.empty()).then_some(&s));
    // 4. Every saved piece, 1:1.
    p = me().unwrap_or([0, 0]);
    let left = if s.empty() {
        Vec::new()
    } else {
        wardrobe::wear_exactly(g, p, &s.pieces, &text(who_name(w)))
    };
    // 5. Checked: a second chance for the head and body, then kept as them.
    let d = data().lock().unwrap();
    let mut h = health_now(g, p, w, &d);
    drop(d);
    if !{
        let d = data().lock().unwrap();
        whole(&h, &d, w)
    } {
        repair_body(g, w, p, (!s.empty()).then_some(&s));
        let d = data().lock().unwrap();
        h = health_now(g, p, w, &d);
    }
    let ok = {
        let d = data().lock().unwrap();
        whole(&h, &d, w)
    };
    if swap::exists(p) {
        scriptthread::native(0x37b2_7ed0_e86b_4b03, &[p[0], p[1], 1]);
    }
    if ok {
        wearlook::adopt(w, &keepable(&read_raw(g, p)));
    }
    let missing = {
        let d = data().lock().unwrap();
        missing_text(&h, &d, w, false)
    };
    crate::log!(
        "failsafe: {} restored: {}; {} piece{} differ from the point",
        who_name(w),
        missing,
        left.len(),
        if left.len() == 1 { "" } else { "s" }
    );
    wardrobe::record_held(true);
    RESTORING.store(was_restoring, std::sync::atomic::Ordering::Release);
    if !ok {
        menu::notify(format_text(
            "Restore Character: %s still has %s. The save's record of them is damaged: load an earlier save (ViceHook.log, \"failsafe\")",
            &[&text(who_name(w)), &text(&missing)],
        ));
        return false;
    }
    if s.empty() {
        menu::notify(format_text(
            "%s's head and body are back (their own look). Save the game now so it stays in your save",
            &[&text(who_name(w))],
        ));
    } else if !left.is_empty() {
        menu::notify(format_text(
            "%s is restored from the restore point of %s, except %d piece%s the game wouldn't put back. Save the game now so it stays in your save",
            &[
                &text(who_name(w)),
                &date_of(&s),
                &left.len(),
                &tr(if left.len() == 1 { "" } else { "s" }),
            ],
        ));
    } else {
        menu::notify(format_text(
            "%s is restored from the restore point of %s. Save the game now so it stays in your save",
            &[&text(who_name(w)), &date_of(&s)],
        ));
    }
    true
}

/// The job used by the menu pages: a worker with a toast while it runs, no overlapping restores.
fn post(f: impl FnOnce() + Send + 'static) -> crate::feature_menu::Job {
    if RESTORING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        menu::notify(tr("Restoring your character...").into());
        return Box::new(String::new);
    }
    menu::notify(tr("Restoring your character...").into());
    Box::new(move || {
        f();
        RESTORING.store(false, std::sync::atomic::Ordering::Release);
        crate::feature_menu::refresh();
        String::new()
    })
}

fn now_text() -> String {
    static AT: std::sync::Mutex<f64> = std::sync::Mutex::new(-1.0);
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let t = now_seconds();
    {
        let at = *AT.lock().unwrap();
        if t - at < 1.0 && at >= 0.0 {
            return LAST.lock().unwrap().clone();
        }
        *AT.lock().unwrap() = t;
    }
    let out = match swap::lead_now() {
        None => tr("not Jason or Lucia").to_string(),
        Some(w) => match crate::host_game() {
            None => format!("{}: -", tr(who_name(w as usize))),
            Some(g) => {
                let p = me().unwrap_or([0, 0]);
                let d = data().lock().unwrap();
                let h = health_now(g, p, w as usize, &d);
                if !h.read {
                    format!("{}: -", tr(who_name(w as usize)))
                } else {
                    format!(
                        "{}: {}",
                        tr(who_name(w as usize)),
                        text(&missing_text(&h, &d, w as usize, false))
                    )
                }
            }
        },
    };
    *LAST.lock().unwrap() = out.clone();
    out
}

/// 1 whole, 0 missing head or body, -1 unreadable or an out-of-range lead (Kerosene `failsafe::health`).
pub fn health(g: Game, p: Ped, w: i32) -> i32 {
    if !(0..=1).contains(&w) {
        return -1;
    }
    load();
    let raw = read_raw(g, p);
    if raw.is_empty() {
        return -1;
    }
    let h = measure(&raw);
    let d = data().lock().unwrap();
    i32::from(h.head && body_ok(&h, &d, w as usize, false))
}

pub fn broken(g: Game) -> bool {
    swap::lead_now().is_some_and(|w| {
        me().is_some_and(|p| health(g, p, w) == 0)
    })
}

/// The per-session capture. Called from the worker; reads at most every 3 s and then stops for the session.
pub fn tick(g: Game) {
    let now = now_seconds();
    {
        let d = data().lock().unwrap();
        if (d.taken[0] || d.changed[0]) && (d.taken[1] || d.changed[1]) {
            return;
        }
        if now < d.next {
            return;
        }
    }
    load();
    let p = me().unwrap_or([0, 0]);
    {
        let mut d = data().lock().unwrap();
        if p != d.last_me {
            d.last_me = p;
            d.since = now;
            d.last_sig = [0, 0];
        }
        let w = swap::lead_now();
        d.next = now + if w.is_some_and(|w| d.bad_tries[w as usize] > 20) {
            EVERY_SLOW
        } else {
            EVERY
        };
        let Some(w) = w else { return };
        let w = w as usize;
        if d.taken[w] || d.changed[w] || RESTORING.load(std::sync::atomic::Ordering::Acquire)
            || menu::action_busy() || now - d.since < AFTER_CONTROL
        {
            return;
        }
    }
    let Some(w) = swap::lead_now().map(|w| w as usize) else { return };
    let mut why = String::new();
    if !eligible(g, p, &mut why) {
        return;
    }
    let mut s = Snap::default();
    if !read_snap(g, w, p, &mut s, &mut why) {
        let mut d = data().lock().unwrap();
        d.last_sig[w] = 0;
        d.bad_tries[w] += 1;
        if d.bad_tries[w] >= 3 && !d.said_bad[w] && why != "the look can't be read now" {
            d.said_bad[w] = true;
            crate::log!(
                "failsafe: {}'s look has {}: no restore point taken from it (Restore Character uses the one kept before)",
                who_name(w), why
            );
        }
        return;
    }
    let sig = s.sig;
    {
        let mut d = data().lock().unwrap();
        d.bad_tries[w] = 0;
        if sig != d.last_sig[w] {
            d.last_sig[w] = sig;
            return;
        }
    }
    if wearlook::look_left(g, p) > 0 {
        return;
    }
    let s = {
        let mut s = s;
        complete(g, &mut s, p, "session start");
        s
    };
    keep(w, &s, false);
}

/// Called before a change that can alter a lead: a wardrobe piece, a look, a model, Body Shape.
pub fn before_change(g: Game, what: &'static str) {
    if RESTORING.load(std::sync::atomic::Ordering::Acquire) {
        return;
    }
    load();
    let Some(w) = swap::lead_now().map(|w| w as usize) else { return };
    {
        let mut d = data().lock().unwrap();
        if d.changed[w] && d.taken[w] {
            return;
        }
        d.changed[w] = true;
    }
    let Some(p) = me() else { return };
    let mut why = String::new();
    let mut s = Snap::default();
    if !eligible(g, p, &mut why) || !read_snap(g, w, p, &mut s, &mut why) {
        return;
    }
    {
        let d = data().lock().unwrap();
        if d.taken[w] && s.sig == d.latest[w].sig {
            return;
        }
    }
    if wearlook::look_left(g, p) > 0 {
        return;
    }
    complete(g, &mut s, p, what);
    keep(w, &s, false);
}

pub fn repair(g: Game, p: Ped, w: i32) {
    if !(0..=1).contains(&w) {
        return;
    }
    load();
    let s = {
        let d = data().lock().unwrap();
        pick(&d, w as usize, false).cloned()
    };
    repair_body(g, w as usize, p, s.as_ref());
}

fn restore_lead(g: Game, w: i32, golden: bool) -> bool {
    load();
    let w = if w < 0 {
        swap::lead_now().unwrap_or(if swap::original_character() == LUCIA { 1 } else { 0 })
    } else {
        w
    } as usize;
    restore_here(g, w, golden)
}

pub fn restore(g: Game, w: i32, golden: bool) -> crate::feature_menu::Job {
    load();
    post(move || { restore_lead(g, w, golden); })
}

pub fn have_point(w: i32) -> bool {
    load();
    if !(0..=1).contains(&w) {
        return false;
    }
    let d = data().lock().unwrap();
    pick(&d, w as usize, false).is_some()
}

pub fn restore_both_now(g: Game, golden: bool) -> usize {
    load();
    let home = swap::home_lead();
    let start = home.unwrap_or(if swap::original_character() == LUCIA { 1 } else { 0 }) as usize;
    let mut done = 0;
    for w in [1 - start, start] {
        let has = { data().lock().unwrap().latest[w].clone() };
        let has_golden = { data().lock().unwrap().golden[w].clone() };
        if !has.empty() || !has_golden.empty() {
            done += usize::from(restore_here(g, w, golden));
        }
    }
    done
}

pub fn restore_both(g: Game) -> crate::feature_menu::Job {
    load();
    post(move || {
        if restore_both_now(g, false) == 0 {
            menu::notify(tr(
                "Restore Character: no restore point kept yet. Play Jason or Lucia for a few seconds first",
            )
            .into());
        }
    })
}

pub fn save_current(g: Game) -> String {
    load();
    let Some(w) = swap::lead_now().map(|w| w as usize) else {
        menu::notify(tr("Save Current As Restore Point works as Jason or Lucia in their own body").into());
        return String::new();
    };
    let Some(p) = me() else {
        return String::new();
    };
    let mut why = String::new();
    let mut s = Snap::default();
    let left = wearlook::look_left(g, p);
    if !eligible(g, p, &mut why) || !read_snap(g, w, p, &mut s, &mut why) || left > 0 {
        if why.is_empty() {
            why = "wearing a character's look".into();
        }
        menu::notify(format_text(
            "Not saved: %s's look has %s. Restore them first",
            &[&text(who_name(w)), &text(&why)],
        ));
        return String::new();
    }
    complete(g, &mut s, p, "saved by you");
    keep(w, &s, true);
    menu::notify(format_text(
        "%s's restore point saved: %d pieces",
        &[&text(who_name(w)), &s.pieces.len()],
    ));
    crate::feature_menu::refresh();
    String::new()
}

/// The value shown beside each restore row on the Failsafe page.
pub fn point_text(w: usize, golden: bool) -> String {
    load();
    let d = data().lock().unwrap();
    let s = if golden { &d.golden[w] } else { &d.latest[w] };
    when(s)
}

pub fn health_text() -> String {
    now_text()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(item: u32, cat: u32) -> Piece {
        Piece { item, cat, key: None }
    }

    #[test]
    fn a_round_trip_keeps_the_points_pieces_and_wardrobe() {
        let s = Snap {
            model: 0x072b_3ff4,
            at: 1_700_000_000,
            session: "1234:0000000000000001".into(),
            why: "session start".into(),
            pieces: vec![
                piece(0x1122_3344, 0x378a_d10c),
                piece(0x2233_4455, 0xea24_b45e),
                piece(0x3344_5566, 0x96ed_ae5c),
                piece(0x4455_6677, 0xde72_533b),
                piece(0x6677_8899, 0x2b7f_9bc8),
                Piece {
                    item: 0x5566_7788,
                    cat: 0x1b3e_549c,
                    key: Some(Key { lo: 0xaabb, hi: 0xccdd, gender: 1 }),
                },
            ],
            wardrobe: vec![0xabcd_ef01],
            sig: 0,
        };
        let t = encode(&s);
        let d = decode(&t);
        assert_eq!(d.pieces, s.pieces);
        assert_eq!(d.wardrobe, s.wardrobe);
        assert_eq!(d.at, s.at);
        assert_eq!(d.session, s.session);
        assert_eq!(d.sig, sig_of(&s.pieces, s.model));
    }

    #[test]
    fn a_damaged_point_is_dropped_and_sig_is_stable() {
        let head = piece(1, 0x378a_d10c);
        let s = Snap {
            pieces: vec![head, piece(2, 0xea24_b45e), piece(0, 0), piece(2, 0)],
            ..Snap::default()
        };
        assert_eq!(sig_of(&s.pieces, 7), sig_of(&s.pieces, 7));
        assert_eq!(keepable(&s.pieces).len(), 2);
        assert!(decode(&encode(&s)).empty()); // a point with no body is never trusted
    }

    #[test]
    fn body_ok_uses_the_points_body_parts_when_no_layers_are_listed() {
        let body = |n: u32| Vec::from_iter((0..n).map(|i| piece(100 + i, 0xea24_b45e)));
        let mut many = vec![piece(1, 0x378a_d10c)];
        many.extend(body(5));
        let d = Data {
            latest: [Snap { pieces: many, ..Snap::default() }, Snap::default()],
            ..Data::default()
        };
        let few = measure(&[piece(1, 0x378a_d10c), piece(2, 0xea24_b45e)]);
        assert!(!body_ok(&few, &d, 0, true));
        let mut enough_pieces = vec![piece(1, 0x378a_d10c)];
        enough_pieces.extend(body(3));
        let enough = measure(&enough_pieces);
        assert!(body_ok(&enough, &d, 0, true));
        assert!(!body_ok(&few, &d, 0, false)); // with a point to compare, strictness makes no difference
        let empty = Data::default();
        assert!(body_ok(&few, &empty, 0, false));
    }

    #[test]
    fn text_marks_a_golden_that_is_the_latest_point() {
        let mut d = Data::default();
        let s = Snap {
            model: 1,
            at: 2,
            pieces: vec![piece(1, 0x378a_d10c), piece(2, 0xea24_b45e), piece(3, 0x96ed_ae5c), piece(4, 0xde72_533b)],
            ..Snap::default()
        };
        d.latest[0] = s.clone();
        d.golden[0] = s;
        let t = file_text(&d);
        assert!(t.contains("jason_latest="));
        assert!(t.contains("jason_golden=@latest"));
        assert!(t.contains("lucia_latest=\nlucia_golden=\n"));
    }
}
