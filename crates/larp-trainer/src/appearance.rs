//! Complete saved NPC/outfit state, compatible Kerosene 0.11 item tokens.
use crate::{
    lang::tr,
    locate::Game,
    mem::read,
    metaped::{self, Key, Piece},
};
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
};
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Archive {
    Npcs,
    Outfits,
}
impl Archive {
    fn index(self) -> usize {
        if self == Self::Npcs { 0 } else { 1 }
    }
    fn file(self) -> &'static str {
        if self == Self::Npcs {
            "saved_npcs.ini"
        } else {
            "outfits.ini"
        }
    }
    fn prefix(self) -> &'static str {
        if self == Self::Npcs { "npc." } else { "slot." }
    }
    pub fn title(self) -> &'static str {
        if self == Self::Npcs {
            "Saved NPCs"
        } else {
            "Saved Outfits"
        }
    }
}
#[derive(Clone, Default)]
pub struct Look {
    pub model: u64,
    pub name: String,
    pub index: Option<usize>,
    pub outfit: u32,
    pub pieces: Vec<Piece>,
    pub keys: Vec<Key>,
    pub minus: Vec<u32>,
    pub kits: Vec<(u32, u32)>,
}
struct Storage {
    records: [BTreeMap<usize, Look>; 2],
    counts: [usize; 2],
    stars: Vec<(u64, usize)>,
}
static STORAGE: OnceLock<Mutex<Storage>> = OnceLock::new();
fn model_id(s: &str) -> u64 {
    let s = s.trim();
    s.strip_prefix("0x")
        .and_then(|s| u64::from_str_radix(s, 16).ok())
        .unwrap_or_else(|| {
            crate::people::models()
                .iter()
                .find(|(_, n)| n == s)
                .map_or(0, |x| x.0)
        })
}
fn values(name: &str) -> BTreeMap<String, String> {
    crate::log::beside(name)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim_start().starts_with(['#', ';', '[']))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().into(), v.trim().into()))
        .collect()
}
fn read_look(s: &str) -> Option<Look> {
    let (model, s) = s.split_once('|').unwrap_or((s, ""));
    let model = model_id(model);
    if model == 0 {
        return None;
    }
    let mut l = Look {
        model,
        pieces: metaped::decode(s),
        ..Look::default()
    };
    for t in s.split(',') {
        if let Some(k) = t.strip_prefix("kit:").and_then(|t| t.split_once(':'))
            && let (Ok(a), Ok(b)) = (u32::from_str_radix(k.0, 16), u32::from_str_radix(k.1, 16))
        {
            l.kits.push((a, b));
            continue;
        }

        if let Some(i) = t.strip_prefix("look:") {
            l.index = i.parse().ok();
        } else if let Some(i) = t.strip_prefix("outfit:") {
            l.outfit = u32::from_str_radix(i, 16).unwrap_or(0);
        } else if let Some(i) = t.strip_prefix('-') {
            if let Ok(i) = u32::from_str_radix(i, 16) {
                l.minus.push(i)
            }
        } else if !t.starts_with(['=', '?'])
            && let Some((lo, hi)) = t.split_once(':')
            && let (Ok(lo), Ok(hi)) = (u64::from_str_radix(lo, 16), u32::from_str_radix(hi, 16))
        {
            l.keys.push(Key {
                lo,
                hi,
                gender: (hi & 0xf0) >> 4,
            });
        }
    }
    Some(l)
}
fn storage() -> &'static Mutex<Storage> {
    STORAGE.get_or_init(|| {
        let mut s = Storage {
            records: Default::default(),
            counts: [20, 15],
            stars: Vec::new(),
        };
        for a in [Archive::Npcs, Archive::Outfits] {
            let kv = values(a.file());
            let n = a.index();
            s.counts[n] = kv
                .get(if n == 0 { "count" } else { "count.slots" })
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(s.counts[n])
                .clamp(s.counts[n], 200);
            for (k, v) in &kv {
                if let Some(i) = k
                    .strip_prefix(a.prefix())
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|i| (1..=200).contains(i))
                    && let Some(mut l) = read_look(v)
                {
                    l.name = kv.get(&format!("name.{i}")).cloned().unwrap_or_default();
                    s.records[n].insert(i - 1, l);
                    s.counts[n] = s.counts[n].max(i);
                }
            }
        }
        for (k, v) in values("saved_character_looks.ini") {
            if v == "1"
                && let Some((m, i)) = k.split_once('.')
                && let (Ok(m), Ok(i)) = (u64::from_str_radix(m, 16), i.parse::<usize>())
                && m != 0
                && i < 128
                && s.stars.len() < 150
                && !s.stars.contains(&(m, i))
            {
                s.stars.push((m, i));
            }
        }
        Mutex::new(s)
    })
}
fn encode(l: &Look) -> String {
    let mut t = Vec::new();
    if let Some(i) = l.index {
        t.push(format!("look:{i}"))
    }
    if l.outfit != 0 {
        t.push(format!("outfit:{:08X}", l.outfit))
    }
    for k in &l.keys {
        t.push(format!("{:016X}:{:08X}", k.lo, k.hi))
    }
    for i in &l.minus {
        t.push(format!("-{i:08X}"))
    }
    if !l.pieces.is_empty() {
        t.push(metaped::encode(&l.pieces))
    }
    for (a, b) in &l.kits {
        t.push(format!("kit:{a:08X}:{b:08X}"));
    }
    format!("0x{:016X}|{}", l.model, t.join(","))
}
fn save(s: &Storage, a: Archive) -> bool {
    let n = a.index();
    let mut kv = values(a.file());
    kv.insert(
        if n == 0 { "count" } else { "count.slots" }.into(),
        s.counts[n].to_string(),
    );
    kv.retain(|k, _| !k.starts_with(a.prefix()) && !k.starts_with("name."));
    for (i, l) in &s.records[n] {
        kv.insert(format!("{}{}", a.prefix(), i + 1), encode(l));
        if !l.name.is_empty() {
            kv.insert(format!("name.{}", i + 1), l.name.clone());
        }
    }
    crate::log::beside(a.file()).is_some_and(|p| {
        std::fs::write(
            p,
            kv.into_iter()
                .map(|(k, v)| format!("{k}={v}\n"))
                .collect::<String>(),
        )
        .is_ok()
    })
}
pub fn list(a: Archive) -> Vec<Option<Look>> {
    let s = storage().lock().unwrap();
    (0..s.counts[a.index()])
        .map(|i| s.records[a.index()].get(&i).cloned())
        .collect()
}
pub fn label(l: &Look) -> String {
    if l.name.is_empty() {
        crate::people::models()
            .iter()
            .find(|x| x.0 == l.model)
            .map_or_else(|| format!("{:016X}", l.model), |x| x.1.clone())
    } else {
        l.name.clone()
    }
}
pub fn add_slots(a: Archive) -> String {
    let mut s = storage().lock().unwrap();
    s.counts[a.index()] = (s.counts[a.index()] + if a == Archive::Outfits { 5 } else { 10 }).min(200);
    if save(&s, a) {
        tr("Saved").into()
    } else {
        tr("Couldn't save settings").into()
    }
}
pub fn player_handle_is(h:[u64;2])->bool {crate::scriptthread::call(move||crate::scriptthread::native(crate::scriptthread::PLAYER_PED_ID,&[]).is_some_and(|r|[r[0],r[1]]==h)).unwrap_or(false)}
pub fn player(g: Game) -> Option<(u64, [u64; 2])> {
    let p = crate::game::player_ped(&g).ok()?;
    let model = read::<u64>(p + 0x20).and_then(|p| read::<u64>(p + 0x60))?;
    let h = crate::scriptthread::call(move || crate::scriptthread::handle_of(g.base, p))?;
    Some((model, h))
}
pub fn capture(g: Game, model: u64, h: [u64; 2]) -> Look {
    let pieces = metaped::pieces(g, h);
    let keys = pieces.iter().filter_map(|p| p.key).collect();
    let mut look = Look {
        model,
        outfit: crate::outfit::equipped(h),
        pieces,
        keys,
        kits: crate::outfit::saved_kits(&g, h),
        ..Look::default()
    };
    infer(&mut look);
    look
}
/// source 0: player, 1: person facing/nearest, 2: Inspector selection.
pub fn store(g: Game, a: Archive, index: Option<usize>, source: u8, name: &str) -> String {
    let who = match source {
        0 => player(g),
        2 => selected(g),
        _ => crate::people::nearest_person(&g),
    };
    let Some((model, h)) = who else {
        return tr("That ped is gone").into();
    };
    learn(g, model);
    let mut l = capture(g, model, h);
    infer(&mut l);
    if l.pieces.is_empty() && l.outfit == 0 {
        return tr("No outfit to save").into();
    }
    l.name = clean(name);
    let mut s = storage().lock().unwrap();
    let n = a.index();
    let Some(i) = index.or_else(|| (0..s.counts[n]).find(|i| !s.records[n].contains_key(i))) else {
        return tr("No free slots").into();
    };
    if i >= 200 {
        return tr("No such slot").into();
    }
    if l.name.is_empty() {
        l.name = s.records[n]
            .get(&i)
            .map_or(String::new(), |l| l.name.clone());
    }
    s.records[n].insert(i, l);
    if save(&s, a) {
        tr("Saved").into()
    } else {
        tr("Couldn't save settings").into()
    }
}
pub fn rename(a: Archive, i: usize, name: &str) -> String {
    let mut s = storage().lock().unwrap();
    let Some(l) = s.records[a.index()].get_mut(&i) else {
        return tr("Empty").into();
    };
    l.name = clean(name);
    if save(&s, a) {
        tr("Saved").into()
    } else {
        tr("Couldn't save settings").into()
    }
}
pub fn delete(a: Archive, i: usize) -> String {
    let mut s = storage().lock().unwrap();
    s.records[a.index()].remove(&i);
    if save(&s, a) {
        tr("Deleted").into()
    } else {
        tr("Couldn't save settings").into()
    }
}
fn clean(s: &str) -> String {
    s.trim()
        .replace(['|', '\n', '\r', '='], " ")
        .chars()
        .take(64)
        .collect()
}
/// mode 0 spawn, 1 become, 2 dress player, 3 dress Inspector's selected ped.
pub fn apply(g: Game, a: Archive, i: usize, mode: u8) -> String {
    let Some(l) = storage().lock().unwrap().records[a.index()]
        .get(&i)
        .cloned()
    else {
        return tr("Empty").into();
    };
    let mut note = String::new();
    let target = match mode {
        0 => {
            note = crate::people::spawn_copy(&g, l.model, l.outfit);
            crate::people::last_spawned().map(|h| (l.model, h))
        }
        1 => {
            note = crate::swap::play_as(&g, l.model, &label(&l));
            player(g).filter(|(m, _)| *m == l.model)
        }
        3 => selected(g),
        _ => player(g),
    };
    let Some((model, h)) = target else {
        return note;
    };
    let result=crate::wardrobe::dress(g,model,h,&l);
    if note.is_empty(){result}else{format!("{note}; {result}")}
}
pub fn restore(g: Game, h: [u64; 2], l: &Look) -> usize {
    if let Some(i) = l.index {
        let _ = metaped::wear_look(g, h, l.model, i);
    } else if l.outfit != 0 {
        crate::outfit::wear_hash(&g, h, l.outfit);
    }
    for k in &l.keys {
        if !l.pieces.iter().any(|p| p.key == Some(*k)) {
            metaped::wear(g, h, *k);
        }
    }
    for i in &l.minus {
        metaped::remove(g, h, *i);
    }
    if !l.pieces.is_empty() {
        metaped::restore(g, h, &l.pieces)
    } else {
        crate::outfit::restore_kits(&g, h, &l.kits)
    }
}
static SELECTED: Mutex<Option<(u64, [u64; 2])>> = Mutex::new(None);
pub fn select(model: u64, h: [u64; 2]) {
    *SELECTED.lock().unwrap() = Some((model, h));
}
pub fn selected(_g: Game) -> Option<(u64, [u64; 2])> {
    let stored = *SELECTED.lock().unwrap();
    if let Some(v) = stored {
        // `None` here is "the game couldn't be asked" (the script thread's queue was full, or the tick didn't take it
        // in five seconds) — not "the ped is gone". Treating the two the same is what made the inspector answer
        // "that ped is gone" to every action while the ped was standing right there.
        if alive(v.1) != Some(false) {
            return Some(v);
        }
    }
    // The ped the inspector was pointed at has gone (it walked off, despawned, or its handle was recycled): take the
    // one being aimed at instead, which is the one the next action was meant for anyway.
    let h = crate::inspector::aimed()?;
    if alive(h) != Some(true) {
        return None;
    }
    let model = crate::scriptthread::call(move || {
        crate::scriptthread::native(0x6def2c9a2589560c, &h).map(|r| r[0])
    })
    .flatten()?;
    if model == 0 {
        return None;
    }
    *SELECTED.lock().unwrap() = Some((model, h));
    Some((model, h))
}

/// Whether a handle still names a live entity; `None` when the game couldn't be asked, which is not an answer.
fn alive(h: [u64; 2]) -> Option<bool> {
    crate::scriptthread::call(move || {
        crate::scriptthread::native(0xd1f0e9882bd42914, &h).map(|r| r[0] & 255 != 0)
    })
    .flatten()
}
pub fn stars() -> Vec<(u64, usize)> {
    storage().lock().unwrap().stars.clone()
}
pub fn star(model: u64, index: usize) -> String {
    let mut s = storage().lock().unwrap();
    if let Some(i) = s.stars.iter().position(|p| *p == (model, index)) {
        s.stars.remove(i);
    } else if s.stars.len() < 150 {
        s.stars.push((model, index));
    } else {
        return tr("No free slots").into();
    }
    let text = s
        .stars
        .iter()
        .map(|(m, i)| format!("{m:016X}.{i}=1\n"))
        .collect::<String>();
    if crate::log::beside("saved_character_looks.ini")
        .is_some_and(|p| std::fs::write(p, text).is_ok())
    {
        tr("Saved").into()
    } else {
        tr("Couldn't save settings").into()
    }
}
pub fn apply_look(g: Game, model: u64, i: usize, mode: u8) -> String {
    crate::failsafe::before_change(g, "a Character Look");
    if mode == 2 {
        return crate::wearlook::start(g, model, i);
    }
    let target = match mode {
        0 => {
            crate::people::spawn_copy(&g, model, 0);
            crate::people::last_spawned().map(|h| (model, h))
        }
        1 => {
            let name = label(&Look {
                model,
                ..Look::default()
            });
            crate::swap::play_as(&g, model, &name);
            player(g).filter(|(m, _)| *m == model)
        }
        3 => selected(g),
        _ => player(g),
    };
    let Some((_, h)) = target else {
        return tr("That ped is gone").into();
    };
    match metaped::wear_look(g, h, model, i) {
        Ok(()) => {
            crate::nap(std::time::Duration::from_millis(250));
            remember_look(g, model, h, i);
            tr("Applied").into()
        }
        Err(why) => tr(why).into(),
    }
}

type Known = BTreeMap<(u64, usize), Vec<u32>>;
static KNOWN: OnceLock<Mutex<Known>> = OnceLock::new();
fn known() -> &'static Mutex<Known> {
    KNOWN.get_or_init(|| {
        Mutex::new(
            values("look_items.ini")
                .into_iter()
                .filter_map(|(k, v)| {
                    let (m, i) = k.split_once('.')?;
                    let mut ids = v
                        .split(',')
                        .filter_map(|s| u32::from_str_radix(s.trim(), 16).ok())
                        .collect::<Vec<_>>();
                    ids.sort_unstable();
                    ids.dedup();
                    Some(((u64::from_str_radix(m, 16).ok()?, i.parse().ok()?), ids))
                })
                .collect(),
        )
    })
}
fn signature(p: &[Piece]) -> Vec<u32> {
    let mut s: Vec<_> = p
        .iter()
        .filter(|p| !metaped::body(p.cat))
        .map(|p| p.item)
        .collect();
    s.sort_unstable();
    s.dedup();
    s
}
pub fn remember_look(g: Game, model: u64, h: [u64; 2], index: usize) {
    let ids = signature(&metaped::pieces(g, h));
    if ids.is_empty() {
        return;
    }
    let mut all = known().lock().unwrap();
    all.insert((model, index), ids);
    let text = all
        .iter()
        .map(|((m, i), v)| {
            format!(
                "{m:016X}.{i}={}\n",
                v.iter()
                    .map(|id| format!("{id:08X}"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect::<String>();
    if let Some(p) = crate::log::beside("look_items.ini") {
        let _ = std::fs::write(p, text);
    }
}
fn infer(l: &mut Look) {
    let on = signature(&l.pieces);
    let loose: Vec<_> = l
        .pieces
        .iter()
        .filter(|p| {
            !metaped::body(p.cat)
                && p.key.is_none()
                && !crate::wardrobe::items().iter().any(|i| i.id == p.item)
        })
        .map(|p| p.item)
        .collect();
    if loose.is_empty() {
        return;
    }
    let all = known().lock().unwrap();
    if let Some(((.., i), ids)) = all
        .iter()
        .filter(|((m, _), ids)| {
            *m == l.model && loose.iter().all(|id| ids.binary_search(id).is_ok())
        })
        .max_by_key(|(_, ids)| on.iter().filter(|id| ids.binary_search(id).is_ok()).count())
    {
        l.index = Some(*i);
        l.minus = ids
            .iter()
            .copied()
            .filter(|id| on.binary_search(id).is_err())
            .collect();
    }
}
static LEARNED: Mutex<Vec<u64>> = Mutex::new(Vec::new());
pub fn learn(g: Game, model: u64) {
    if LEARNED.lock().unwrap().contains(&model) {
        return;
    }
    let todo: Vec<_> = metaped::looks(g, model)
        .into_iter()
        .enumerate()
        .filter(|(i, k)| {
            !known().lock().unwrap().contains_key(&(model, *i)) && metaped::resident(g, *k)
        })
        .map(|(i, _)| i)
        .collect();
    if todo.is_empty() {
        return;
    }
    let Ok(me) = crate::game::player_ped(&g) else {
        return;
    };
    let Some(mut at) = crate::game::world_position(me) else {
        return;
    };
    at[2] -= 25.;
    let Some((h, _)) = crate::people::create(&g, model, at, 0., |h, _| {
        use crate::scriptthread::native;
        native(0xf7d1a79123e63d77, &[h[0], h[1], 1, 1]);
        native(0x37b27ed0e86b4b03, &[h[0], h[1], 0]);
        native(0xf6bac47309907df6, &[h[0], h[1], 0, 0, 0]);
        native(0x3bd903475a3c78c9, &[h[0], h[1], 1]);
        native(0x294e68ab82610485, &[h[0], h[1], 1]);
    }) else {
        return;
    };
    let start = std::time::Instant::now();
    let mut previous = signature(&metaped::pieces(g, h));
    let mut learned = false;
    for i in todo {
        if start.elapsed().as_secs() >= 30 || crate::STOP.load(std::sync::atomic::Ordering::Relaxed)
        {
            break;
        }
        if metaped::wear_look(g, h, model, i).is_err() {
            continue;
        }
        let t = std::time::Instant::now();
        let mut now = previous.clone();
        while now == previous && t.elapsed().as_millis() < 500 {
            if !crate::nap(std::time::Duration::from_millis(16)) {
                break;
            }
            now = signature(&metaped::pieces(g, h));
        }
        if now != previous {
            crate::nap(std::time::Duration::from_millis(50));
            remember_look(g, model, h, i);
            previous = now;
            learned = true;
        }
    }
    crate::people::delete(h);
    if learned {
        LEARNED.lock().unwrap().push(model);
    }
}
