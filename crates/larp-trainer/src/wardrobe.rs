//! Live wardrobe for every ped, using the 0.11 audited catalog and MetaPed keys.
use crate::{
    appearance::{self, Look},
    lang::tr,
    locate::Game,
    metaped::{self, Key, Piece},
};
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
pub struct Item {
    pub id: u32,
    pub pack: u32,
    pub category: usize,
    pub name: &'static str,
    pub variant: &'static str,
    pub gender: u8,
    pub flags: u8,
    pub parts: i32,
    pub kind: u8,
}
pub fn items() -> &'static [Item] {
    static ALL: OnceLock<Vec<Item>> = OnceLock::new();
    ALL.get_or_init(|| {
        include_str!("../data/wardrobe-items.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let v: Vec<_> = l.split('\t').collect();
                Some(Item {
                    id: u32::from_str_radix(v.first()?, 16).ok()?,
                    pack: u32::from_str_radix(v.get(1)?, 16).ok()?,
                    category: v.get(2)?.parse().ok()?,
                    name: v.get(3)?,
                    variant: v.get(4)?,
                    gender: v.get(5)?.parse().ok()?,
                    flags: v.get(6)?.parse().ok()?,
                    parts: v.get(7)?.parse().ok()?,
                    kind: v.get(8)?.parse().ok()?,
                })
            })
            .collect()
    })
}
pub fn categories() -> Vec<&'static str> {
    include_str!("../data/wardrobe-categories.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .chain(["Story Pieces", "Extra Kit Pieces", "Phone Cases"])
        .collect()
}
pub fn label(item: &Item) -> String {
    if item.variant.is_empty() {
        tr(item.name).into()
    } else {
        format!("{} — {}", tr(item.name), tr(item.variant))
    }
}
pub fn item_label(id: u32) -> String {
    items()
        .iter()
        .find(|i| i.id == id)
        .map_or_else(|| format!("{id:08X}"), label)
}
#[derive(Default)]
struct State {
    original: Option<Look>,
    keep: bool,
    last: Option<Instant>,
}
static STATES: Mutex<BTreeMap<[u64; 2], State>> = Mutex::new(BTreeMap::new());
static FILTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(3);
/// The body the "Current Body" filter means, per target: `1` male, `2` female, `0` not read yet. Two of them, because
/// the page can be open on the player and on an inspected NPC in turn, and one number for both filtered one by the
/// other's body.
static GENDER_PLAYER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static GENDER_NPC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WANT_GENDER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WORN: Mutex<Vec<Piece>> = Mutex::new(Vec::new());
pub fn worn() -> Vec<Piece> {
    WORN.lock().unwrap().clone()
}
pub fn target(g: Game, npc: bool) -> Option<(u64, [u64; 2])> {
    if npc {
        appearance::selected(g)
    } else {
        appearance::player(g)
    }
}
pub fn filter_label()->&'static str { tr(["Any", "Male", "Female", "Current Body"][FILTER.load(std::sync::atomic::Ordering::Relaxed)]) }
pub fn cycle_filter(back:bool) { FILTER.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|v|Some((v+if back{3}else{1})%4)).ok(); }

/// Asks for the two bodies the filter needs. A page can't read them itself: the gender is a game read, and a page that
/// waited for the game's thread is the freeze this module's siblings just lost.
pub fn want_gender() {
    WANT_GENDER.store(true, std::sync::atomic::Ordering::Release);
}

/// Fills in the bodies the pages asked for (the worker's tick).
pub fn sync(g: Game) {
    if !WANT_GENDER.swap(false, std::sync::atomic::Ordering::AcqRel) {
        return;
    }
    let mut moved = false;
    for npc in [false, true] {
        let Some((_, h)) = target(g, npc) else { continue };
        let Some(gender) = metaped::gender(g, h) else { continue };
        let value = if gender == 1 { 1 } else { 2 };
        let slot = if npc { &GENDER_NPC } else { &GENDER_PLAYER };
        moved |= slot.swap(value, std::sync::atomic::Ordering::Relaxed) != value;
    }
    if moved {
        crate::feature_menu::refresh_soon();
    }
}

/// Whether a part of the wardrobe is offered under the current filter. `npc` picks whose body "Current Body" means.
pub fn visible(item:&Item,npc:bool)->bool {
    let mut f=FILTER.load(std::sync::atomic::Ordering::Relaxed);
    if f==3 {
        f=if npc {GENDER_NPC.load(std::sync::atomic::Ordering::Relaxed)} else {GENDER_PLAYER.load(std::sync::atomic::Ordering::Relaxed)};
    }
    f==0 || item.gender==0 || item.gender as usize==f
}
pub fn refresh(g: Game, npc: bool) {
    let Some((_,h))=target(g,npc) else{WORN.lock().unwrap().clear();return};
    let gender=metaped::gender(g,h).map_or(0,|m|if m==1{1}else{2});
    if npc {GENDER_NPC.store(gender,std::sync::atomic::Ordering::Relaxed)} else {GENDER_PLAYER.store(gender,std::sync::atomic::Ordering::Relaxed)};
    *WORN.lock().unwrap()=metaped::pieces(g,h);
}
fn remember(g: Game, model: u64, h: [u64; 2]) {
    if STATES
        .lock()
        .unwrap()
        .get(&h)
        .is_none_or(|s| s.original.is_none())
    {
        let original = appearance::capture(g, model, h);
        STATES.lock().unwrap().entry(h).or_default().original = Some(original);
    }
}
fn places(parts: i32) -> (u32, u32) {
    match parts {
        0..=3 => (1, 1),
        4 => (4, 4),
        5 => (8, 8),
        6 => (16, 17),
        7 => (19, 19),
        8 | 9 => (3, 3),
        10..=14 => (2, 2),
        15 => (32, 32),
        16 => (64, 64),
        17 | 18 => (128, 128),
        29 => (15, 15),
        _ => (0, 0),
    }
}
fn replaces(new: &Item, old: u32) -> bool {
    items().iter().find(|i| i.id == old).is_some_and(|o| {
        new.parts >= 0 && (new.parts == o.parts || places(new.parts).1 & places(o.parts).0 != 0)
    })
}
pub fn wear(g: Game, npc: bool, index: usize) -> String {
    let Some(item)=items().get(index) else{return tr("Trainer action failed").into()};
    if [0x28b9713f,0xf31883a7].contains(&item.id){return tr("That's the body: it stays").into()}
    let Some((model,h))=target(g,npc) else{return tr("That ped is gone").into()};
    if item.kind==3 {return tr(if crate::inventory::phone_case(g,h,item.id){"Applied"}else{"The game wouldn't put this case on the phone"}).into()}
    if crate::wearlook::on(h){return tr("Restore Original Character before changing clothes").into()}
    remember(g,model,h);let was_undressed={let mut states=STATES.lock().unwrap();let state=states.entry(h).or_default();let keep=state.keep;state.keep=false;keep};
    let before=metaped::pieces(g,h);
    let mut owned=crate::inventory::wardrobe(h);
    if item.kind==0 {
        if let Some((inv,list))=&mut owned {
            if !list.iter().any(|i|i.item==item.id) {
                crate::inventory::give(g,h,item.id);
                // Reload once after the inventory transaction finishes, not every frame.
                crate::nap(Duration::from_millis(100));
                if let Some(next)=crate::inventory::wardrobe(h){*inv=next.0;*list=next.1;}
            }
            for old in list.iter().filter(|i|i.worn&&i.item!=item.id&&replaces(item,i.item)) {crate::inventory::equip(*inv,old.guid,false);}
            if let Some(new)=list.iter().find(|i|i.item==item.id){crate::inventory::equip(*inv,new.guid,true);}
        }
    }
    // Build pants, dresses and skin occlusion together. Do not discard a scene's
    // unkeyed outfit just because a catalog piece was selected over it.
    let rebuildable=!was_undressed && !crate::swap::is_borrowed() && appearance::player(g).is_some_and(|(_,p)|p==h) && before.iter().all(|p|metaped::body(p.cat)||items().iter().any(|i|i.id==p.item)||replaces(item,p.item));
    if rebuildable {
        clear_story_outfit(h);
        let mut ids:Vec<_>=before.iter().filter(|p|!replaces(item,p.item)&&items().iter().any(|i|i.id==p.item)).map(|p|p.item).collect();ids.push(item.id);
        if metaped::compose(g,h,&ids){crate::nap(Duration::from_millis(400));if metaped::pieces(g,h).iter().any(|p|p.item==item.id){crate::wearlook::chose(g,h);refresh(g,npc);return tr("Applied").into()}}
    }
    let key=if item.pack!=0 {metaped::gender(g,h).map(|gender|Key{lo:u64::from(item.id)|(u64::from(item.pack)<<32),hi:0xff0f0001|(gender<<4),gender})}else{metaped::key(g,h,item.id,0)};
    let Some(key)=key else{return tr("The game has no such piece for this body").into()};
    if !metaped::wear(g,h,key){return tr("The piece did not load. Try again").into()}
    crate::nap(Duration::from_millis(150));
    let after=metaped::pieces(g,h);let cats:Vec<_>=after.iter().filter(|p|p.item==item.id).map(|p|p.cat).collect();
    for old in before {if old.item!=item.id&&!metaped::body(old.cat)&&(cats.contains(&old.cat)||replaces(item,old.item)){metaped::remove(g,h,old.item);}}
    crate::wearlook::chose(g,h);refresh(g,npc);tr("Applied").into()
}
/// Wears a piece by its item hash. A piece outside the catalog still goes on: the game decides per body, as
/// Kerosene's `wardrobe::wearItem` does for Spawn by Hash's "Wear It".
pub fn wear_id(g: Game, npc: bool, id: u32) -> String {
    if let Some(index) = items().iter().position(|i| i.id == id) {
        return wear(g, npc, index);
    }
    let Some((model, h)) = target(g, npc) else {
        return tr("That ped is gone").into();
    };
    if crate::wearlook::on(h) {
        return tr("Restore Original Character before changing clothes").into();
    }
    remember(g, model, h);
    let was_undressed = {
        let mut states = STATES.lock().unwrap();
        let state = states.entry(h).or_default();
        let keep = state.keep;
        state.keep = false;
        keep
    };
    let _ = was_undressed;
    let before = metaped::pieces(g, h);
    let Some(key) = metaped::key(g, h, id, 0) else {
        return tr("The game has no such piece for this body").into();
    };
    if !metaped::wear(g, h, key) {
        return tr("The piece did not load. Try again").into();
    }
    crate::nap(Duration::from_millis(150));
    let after = metaped::pieces(g, h);
    let cats: Vec<_> = after.iter().filter(|p| p.item == id).map(|p| p.cat).collect();
    for old in before {
        if old.item != id && !metaped::body(old.cat) && cats.contains(&old.cat) {
            metaped::remove(g, h, old.item);
        }
    }
    crate::wearlook::chose(g, h);
    refresh(g, npc);
    tr("Applied").into()
}

/// Clear the persistent outfit override so it cannot overwrite an explicit
/// wardrobe build; the captured Look retains the original outfit for restoration.
pub fn clear_story_outfit(h:[u64;2]) {
    let ch=crate::scriptthread::call(move||crate::swap::character(h));
    let Some(ch)=ch.filter(|c|[0x072b3ff4,0xd058819f].contains(c)) else{return};
    crate::scriptthread::call(move||{
        let old=crate::scriptthread::native(0x8213fcac2369aa2b,&[ch as u64]).map_or(0,|r|r[0] as u32);
        if old!=0 {crate::scriptthread::native(0x12e2f421d207632d,&[ch as u64,0]);}
        old
    });
}
pub fn remove(g: Game, npc: bool, item: u32) -> String {
    let Some((model, h)) = target(g, npc) else {
        return tr("That ped is gone").into();
    };
    let Some(p) = metaped::pieces(g, h).into_iter().find(|p| p.item == item) else {
        return tr("That piece is no longer worn").into();
    };
    if metaped::body(p.cat) || (!metaped::clothing(p.cat) && !metaped::hair(p.cat)) {
        return tr("That's the body: it stays").into();
    }
    if metaped::hair(p.cat) && !metaped::clothing(p.cat) {return tr("Put another one on instead").into()}
    if crate::wearlook::on(h){return tr("Restore Original Character before changing clothes").into()}
    remember(g, model, h);
    if let Some((inv,list))=crate::inventory::wardrobe(h) {if let Some(it)=list.iter().find(|i|i.item==item&&i.worn){crate::inventory::equip(inv,it.guid,false);}}
    metaped::remove(g, h, item);
    refresh(g, npc);
    tr("Applied").into()
}
fn strip(g: Game, h: [u64; 2]) {
    let on=metaped::pieces(g,h);
    let story=crate::scriptthread::call(move||crate::swap::character(h)).is_some_and(|c|[0x072b3ff4,0xd058819f].contains(&c));
    let body=story||metaped::has_body(&on);
    for p in on {
        if metaped::clothing(p.cat) && !metaped::body(p.cat) && (body||!metaped::covers(p.cat)) {
            metaped::remove(g, h, p.item);
        }
    }
}
pub fn action(g: Game, npc: bool, action: u8) -> String {
    let Some((model, h)) = target(g, npc) else {
        return tr("That ped is gone").into();
    };
    if action == 2 {
        let look = {
            let mut all = STATES.lock().unwrap();
            let s = all.entry(h).or_default();
            s.keep = false;
            s.original.clone()
        };
        if let Some(look) = look {
            let result=dress(g,model,h,&look);refresh(g,npc);return result;
        } else {
            return tr("No original outfit saved").into();
        }
    } else {
        remember(g, model, h);
        if action == 1 {
            let mut all = STATES.lock().unwrap();
            let s = all.entry(h).or_default();
            s.keep = !s.keep;
            if !s.keep {
                return tr("Off").into();
            }
        }
        strip(g, h);
    }
    refresh(g, npc);
    tr("Applied").into()
}
/// Worker-only: bounded scan cadence, including while the menu is open.
pub fn tick(g: Game) {
    // The clothing pages ask for the bodies they filter by; this is the worker that can read them.
    sync(g);
    let targets: Vec<_> = {
        let mut all = STATES.lock().unwrap();
        all.iter_mut()
            .filter_map(|(h, s)| {
                if !s.keep
                    || s.last
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
                {
                    return None;
                }
                s.last = Some(Instant::now());
                Some(*h)
            })
            .collect()
    };
    for h in targets {
        if crate::scriptthread::call(move || {
            crate::scriptthread::native(0xd1f0e9882bd42914, &h).is_some_and(|r| r[0] & 255 != 0)
        })
        .unwrap_or(false)
        {
            strip(g, h);
        } else {
            STATES.lock().unwrap().remove(&h);
        }
    }
}

/// Convert each saved piece key to the recipient's body. Whole-model looks and
/// exact reconciliation apply only to the original model; cross-model copying
/// retains the recipient's skin/head and protects covering clothes and hair
/// until a compatible replacement is actually present.
pub fn dress(g:Game,model:u64,mut h:[u64;2],look:&Look)->String {
    if crate::wearlook::on(h) {
        crate::wearlook::restore(g);
        let Some((_,fresh))=appearance::player(g) else{return tr("no player").into()};h=fresh;
        if crate::wearlook::on(h){return tr("Restore Original Character before changing clothes").into()}
    }
    remember(g,model,h);
    {let mut all=STATES.lock().unwrap();all.entry(h).or_default().keep=false;}
    if model==look.model {
        appearance::restore(g,h,look);
        let on=metaped::pieces(g,h);
        crate::wearlook::chose(g,h);
        refresh(g,false);refresh(g,true);
        if look.pieces.is_empty(){return tr("Applied").into()}
        let missing=look.pieces.iter().filter(|p|!on.iter().any(|q|q.item==p.item)).count();
        let extra=on.iter().filter(|p|!look.pieces.iter().any(|q|q.item==p.item)).count();
        return if missing+extra==0{tr("Applied exactly as saved").into()}else{format!("{}: {} {missing}, {} {extra}",tr("Appearance partially applied"),tr("Missing pieces"),tr("Remaining pieces"))};
    }
    let before=metaped::pieces(g,h);if before.is_empty(){return tr("That ped is gone").into()}
    let Some(gender)=metaped::gender(g,h) else{return tr("That ped is gone").into()};
    let mut keys=look.keys.clone();for p in &look.pieces{if let Some(k)=p.key&&!keys.iter().any(|x|x.lo==k.lo){keys.push(k);}}
    let mut mine=Vec::new();let mut nofit=0;
    for k in keys {
        let id=k.lo as u32;
        if look.minus.contains(&id)||look.pieces.iter().any(|p|p.item==id&&metaped::body(p.cat)){continue}
        let own=if k.hi!=0&&(k.hi&255)>>4==gender{Some(k)}else{metaped::key(g,h,id,(k.lo>>32) as u32).or_else(||metaped::key(g,h,id,0))};
        if let Some(k)=own{mine.push(k)}else{nofit+=1}
    }
    if mine.is_empty(){return tr("The game has no such piece for this body").into()}
    let wanted=|id|mine.iter().any(|k|k.lo as u32==id)||look.pieces.iter().any(|p|p.item==id&&p.key.is_none());
    let story=crate::scriptthread::call(move||crate::swap::character(h)).is_some_and(|c|[0x072b3ff4,0xd058819f].contains(&c));
    let body=story||metaped::has_body(&before);let mut held=Vec::new();
    for p in &before {
        if wanted(p.item)||metaped::body(p.cat)||(!metaped::clothing(p.cat)&&!metaped::hair(p.cat)){continue}
        if metaped::hair(p.cat)||(!body&&metaped::covers(p.cat)){held.push(*p)}else{metaped::remove(g,h,p.item);}
    }
    let mut failed=0;for k in &mine{if !before.iter().any(|p|p.item==k.lo as u32)&&!metaped::wear(g,h,*k){failed+=1;}}
    crate::nap(Duration::from_millis(250));
    let on=metaped::pieces(g,h);
    for p in held{if on.iter().any(|q|q.cat==p.cat&&q.item!=p.item&&wanted(q.item)){metaped::remove(g,h,p.item);}}
    crate::wearlook::chose(g,h);
    let npc=!appearance::player_handle_is(h);refresh(g,npc);
    if nofit+failed==0{tr("Applied").into()}else{format!("{}: {} {nofit}, {} {failed}",tr("Appearance partially applied"),tr("Pieces that do not fit"),tr("Pieces that did not load"))}
}

/// Stay Undressed off: the character is left as they are (Kerosene `wardrobe::stayUndressedOff`).
pub fn stay_undressed_off(why: &str) {
    let mut any = false;
    {
        let mut all = STATES.lock().unwrap();
        for s in all.values_mut() {
            if s.keep {
                s.keep = false;
                any = true;
            }
        }
    }
    if !any {
        return;
    }
    crate::log!("wardrobe: stay undressed off: {why}");
    crate::menu::notify(crate::lang::format_text(
        "Stay Undressed off: %s",
        &[&crate::lang::text(why)],
    ));
}
/// Off while a look comes off: the outfit the game holds then isn't kept as a story outfit (Kerosene `recordHeld`).
pub fn record_held(_on: bool) {}
/// The outfit the game holds for `h` cleared, kept for Restore Story Outfit (Kerosene `clearHeldOutfit`).
pub fn clear_held_outfit(h: [u64; 2]) {
    clear_story_outfit(h);
}
pub fn catalog_item(id: u32) -> bool {
    items().iter().any(|i| i.id == id)
}
/// A key for a piece whose record holds none (Kerosene `wardrobe::buildKey`).
pub fn build_key(g: Game, h: [u64; 2], item: u32) -> Option<Key> {
    metaped::key(g, h, item, 0)
}
/// What the wardrobe of the lead you are says they wear (items, body item left out): `(ok, items)`.
pub fn worn_items(h: [u64; 2]) -> (bool, Vec<u32>) {
    if !appearance::player_handle_is(h) || crate::swap::lead_now().is_none() {
        return (false, Vec::new());
    }
    let Some((_inv, list)) = crate::inventory::wardrobe(h) else {
        return (false, Vec::new());
    };
    let items = list
        .iter()
        .filter(|o| o.worn && o.item != 0x28b9_713f && o.item != 0xf318_83a7)
        .map(|o| o.item)
        .collect();
    (true, items)
}
fn piece_list(v: &[Piece]) -> String {
    v.iter()
        .map(|x| format!("{:08X}:{:08X}", x.cat, x.item))
        .collect::<Vec<_>>()
        .join(", ")
}
/// Worker fiber: `h` made to wear exactly `want`, piece by piece (Kerosene `wardrobe::wearExactly`). Returns what
/// still differs from `want` (empty: exactly that).
pub fn wear_exactly(g: Game, h: [u64; 2], want: &[Piece], who: &str) -> Vec<Piece> {
    let mut tried: Vec<u32> = Vec::new();
    for pass in 1..=3 {
        let on = metaped::worn(g, h).unwrap_or_default();
        if on.is_empty() {
            break;
        }
        let mut extra: Vec<Piece> = Vec::new();
        let mut missing: Vec<Piece> = Vec::new();
        let mut fixed_not: Vec<Piece> = Vec::new();
        for x in want {
            if on.iter().any(|y| y.item == x.item) {
                continue;
            }
            let fresh = !tried.contains(&x.item);
            let mut y = *x;
            if fresh && (y.key.is_some() || {
                if let Some(k) = build_key(g, h, y.item) {
                    y.key = Some(k);
                }
                y.key.is_some()
            }) {
                missing.push(y);
            } else {
                fixed_not.push(*x);
            }
        }
        for x in &on {
            if want.iter().any(|y| y.item == x.item) {
                continue;
            }
            if metaped::body_part(x.cat) || !(metaped::listable(x.cat) || catalog_item(x.item)) {
                fixed_not.push(*x);
                continue;
            }
            if metaped::hair(x.cat) && fixed_not.iter().any(|y| y.cat == x.cat) {
                fixed_not.push(*x);
                continue;
            }
            extra.push(*x);
        }
        if extra.is_empty() && missing.is_empty() {
            break;
        }
        crate::log!(
            "wardrobe: {who}, 1:1 (pass {pass}): off {}; on {}",
            piece_list(&extra),
            piece_list(&missing)
        );
        let mut didnt: Vec<u32> = Vec::new();
        for x in &missing {
            tried.push(x.item);
            let Some(k) = x.key else { continue };
            if !metaped::wear(g, h, k) {
                didnt.push(k.lo as u32);
            }
        }
        for x in &extra {
            if metaped::hair(x.cat)
                && missing.iter().any(|y| {
                    y.cat == x.cat && y.key.is_some_and(|k| didnt.contains(&(k.lo as u32)))
                })
            {
                continue;
            }
            metaped::remove(g, h, x.item);
        }
        crate::nap(Duration::from_millis(250));
    }
    let on = metaped::worn(g, h).unwrap_or_default();
    let mut diff: Vec<Piece> = Vec::new();
    for x in want {
        if !on.iter().any(|y| y.item == x.item) {
            diff.push(*x);
        }
    }
    for x in &on {
        if !want.iter().any(|y| y.item == x.item) {
            diff.push(*x);
        }
    }
    if diff.is_empty() {
        crate::log!("wardrobe: {who} wears exactly the saved {} pieces", want.len());
    } else {
        crate::log!(
            "wardrobe: {who} differs from the saved outfit in {} piece{}: {}",
            diff.len(),
            if diff.len() == 1 { "" } else { "s" },
            piece_list(&diff)
        );
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    fn item(gender: u8) -> Item {
        Item { id: 1, pack: 0, category: 0, name: "x", variant: "", gender, flags: 0, parts: 0, kind: 0 }
    }

    /// "Current Body" was the broken one: it read a body nobody had filled in, so it offered every part to everyone.
    #[test]
    fn the_current_body_filter_uses_the_body_of_the_page_s_own_target() {
        FILTER.store(3, Ordering::Relaxed);
        GENDER_PLAYER.store(1, Ordering::Relaxed);
        GENDER_NPC.store(2, Ordering::Relaxed);
        assert!(visible(&item(1), false));
        assert!(!visible(&item(2), false));
        assert!(!visible(&item(1), true));
        assert!(visible(&item(2), true));
        // Unisex parts fit both.
        assert!(visible(&item(0), false) && visible(&item(0), true));
        FILTER.store(3, Ordering::Relaxed);
        GENDER_PLAYER.store(0, Ordering::Relaxed);
        GENDER_NPC.store(0, Ordering::Relaxed);
    }

    #[test]
    fn an_explicit_filter_ignores_the_body() {
        GENDER_PLAYER.store(1, Ordering::Relaxed);
        FILTER.store(2, Ordering::Relaxed);
        assert!(visible(&item(2), false));
        assert!(!visible(&item(1), false));
        FILTER.store(0, Ordering::Relaxed);
        assert!(visible(&item(1), false) && visible(&item(2), false));
        FILTER.store(3, Ordering::Relaxed);
        GENDER_PLAYER.store(0, Ordering::Relaxed);
    }
}
