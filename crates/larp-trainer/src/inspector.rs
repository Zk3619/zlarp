//! Selected-ped operations. Handles are revalidated on every worker action.
use crate::{
    appearance,
    lang::tr,
    locate::Game,
    mem::read,
    scriptthread::{self as st, native},
};
use std::{sync::{Mutex, Once, atomic::{AtomicBool, AtomicI32, Ordering}}, time::{Duration, Instant}};
static WEAPON_SET: AtomicI32=AtomicI32::new(0);
pub fn weapon_set()->String{tr(["Basic Weapons","Gunslinger Weapons","Heavy Weapons","Stealth Weapons"][WEAPON_SET.load(Ordering::Relaxed) as usize]).into()}
static AUTO: AtomicBool=AtomicBool::new(false);
static RADIUS: AtomicI32=AtomicI32::new(50);
static MARKER: AtomicBool=AtomicBool::new(true);
static LOCK: AtomicBool=AtomicBool::new(false);
static AIM: Mutex<Option<([u64;2],Instant)>>=Mutex::new(None);
static MARK: Mutex<Vec<([f32;3],String)>>=Mutex::new(Vec::new());
fn load(){static ONCE:Once=Once::new();ONCE.call_once(||{if let Some(d)=crate::log::beside("inspector.ini"){let s=crate::remember::read_to_string(d).unwrap_or_default();for l in s.lines(){if let Some((k,v))=l.split_once('='){match k {"weapons"=>{WEAPON_SET.store(v.parse::<i32>().unwrap_or(0).clamp(0,3),Ordering::Relaxed);},"scan"=>{AUTO.store(v=="1",Ordering::Relaxed);},"radius"=>{RADIUS.store(v.parse::<i32>().unwrap_or(50).clamp(5,150),Ordering::Relaxed);},"marker"=>{MARKER.store(v=="1",Ordering::Relaxed);},"lock_tasks"=>{LOCK.store(v=="1",Ordering::Relaxed);},_=>{}}}}}})}
pub fn options()->(bool,i32,bool,bool){load();(AUTO.load(Ordering::Relaxed),RADIUS.load(Ordering::Relaxed),MARKER.load(Ordering::Relaxed),LOCK.load(Ordering::Relaxed))}
pub fn option(i:usize,step:i32)->String {load();match i {4=>{WEAPON_SET.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|v|Some((v+step).rem_euclid(4))).ok();},0=>{AUTO.fetch_xor(true,Ordering::Relaxed);},1=>{RADIUS.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|r|Some((r+step*5).clamp(5,150))).ok();},2=>{MARKER.fetch_xor(true,Ordering::Relaxed);},3=>{LOCK.fetch_xor(true,Ordering::Relaxed);},_=>{}}let(a,r,m,l)=options();if let Some(d)=crate::log::beside("inspector.ini"){if crate::remember::write(d,format!("scan={}\nradius={r}\nmarker={}\nlock_tasks={}\nweapons={}\n",a as u8,m as u8,l as u8,WEAPON_SET.load(Ordering::Relaxed))).is_err(){return tr("Couldn't save settings").into()}}tr("Applied").into()}
fn f(v:f32)->u64{u64::from(v.to_bits())}
fn exists(h:[u64;2])->bool{native(0xd1f0e9882bd42914,&h).is_some_and(|r|r[0]&255!=0)}
fn coords(h:[u64;2])->Option<[f32;3]>{let r=native(0x6c660bb25792a0f9,&[h[0],h[1],1])?;Some([f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),f32::from_bits(r[1] as u32)])}
fn hold(h:[u64;2]){if LOCK.load(Ordering::Relaxed){native(0x9268240b607556b2,&[h[0],h[1],1]);native(0xf043fd1068e2c789,&[h[0],h[1],1]);}}
pub fn markers()->Vec<([f32;3],String)>{if crate::cpp_backend::enabled()||!MARKER.load(Ordering::Relaxed){Vec::new()}else{MARK.lock().unwrap().clone()}}
pub fn has_marker()->bool{!crate::cpp_backend::enabled()&&MARKER.load(Ordering::Relaxed)&&!MARK.lock().unwrap().is_empty()}

#[derive(Clone)]
pub struct Ped {
    pub model: u64,
    pub handle: [u64; 2],
    pub distance: f32,
    pub name: String,
}
static SCAN: Mutex<Vec<Ped>> = Mutex::new(Vec::new());
pub fn list() -> Vec<Ped> {
    SCAN.lock().unwrap().clone()
}
pub fn scan(g: Game) -> String {
    let Ok(me) = crate::game::player_ped(&g) else {
        return tr("no player").into();
    };
    let Some(at) = crate::game::world_position(me) else {
        return tr("no player").into();
    };
    load();
    let es = crate::people::peds_near(&g, me, at, RADIUS.load(Ordering::Relaxed) as f32);
    let mut found = st::call(move || {
        es.into_iter()
            .filter_map(|e| {
                let handle = st::handle_of(g.base, e);
                if !native(0xd1f0e9882bd42914, &handle).is_some_and(|r| r[0] & 255 != 0) {
                    return None;
                }
                let p = crate::game::world_position(e)?;
                let model = read::<u64>(e + 0x20).and_then(|m| read::<u64>(m + 0x60))?;
                Some(Ped {
                    model,
                    handle,
                    distance: (p[0] - at[0]).hypot(p[1] - at[1]).hypot(p[2] - at[2]),
                    name: crate::people::name_of(&g, model),
                })
            })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    found.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    found.truncate(128);
    *SCAN.lock().unwrap() = found;
    tr("Scan complete").into()
}
pub fn select(i: usize) -> bool {
    let Some(p) = list().get(i).cloned() else {
        return false;
    };
    appearance::select(p.model, p.handle);
    true
}
pub const ACTIONS: &[&str] = &[
    "Freeze",
    "Unfreeze",
    "Clone",
    "Arm",
    "Flee",
    "Attack Player",
    "Stop Tasks",
    "Play As Selected Ped",
    "Copy Their Outfit",
    "Dress Like Me",
    "Swap Outfits",
    "Invincible",
    "Vulnerable",
    "Delete", "Bring to Me", "Go to Ped", "Attack Nearest Ped",
    "Hands Up", "Cower", "Jump", "Wander", "Stand Still",
    "Next Outfit", "Previous Outfit",
];
pub fn act(g: Game, action: usize) -> String {
    let Some((model, h)) = appearance::selected(g) else {
        return tr("That ped is gone").into();
    };
    if action == 13 {
        crate::people::delete(h);
        return tr(if st::call(move||!exists(h)).unwrap_or(false){"Deleted"}else{"The game kept this ped"}).into();
    }
    if action == 15 {let at=st::call(move||{let v=st::v3([0.,-2.,0.]);let r=native(0x4f1ed7b7e7660cd7,&[h[0],h[1],v[0],v[1]])?;Some([f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),f32::from_bits(r[1] as u32)])}).flatten();return at.map_or_else(||tr("That ped is gone").into(),|p|tr(if crate::teleport::go(g,p,None,false,true){"Applied"}else{"Trainer action failed"}).into());}
    if action==22||action==23{return variant(g,model,h,if action==22{1}else{-1})}
    if action == 2 {
        let look = appearance::capture(g, model, h);
        let result = crate::people::spawn_copy(&g, model, look.outfit);
        if let Some(p) = crate::people::last_spawned() {
            appearance::restore(g, p, &look);
        }
        return result;
    }
    if action == 7 {
        return crate::swap::play_selected(g, h);
    }
    if (8..=10).contains(&action) {
        let Some((own, me)) = appearance::player(g) else {
            return tr("no player").into();
        };
        let a = appearance::capture(g, model, h);
        let b = appearance::capture(g, own, me);
        let mut reports=Vec::new();
        if action!=9 {reports.push(crate::wardrobe::dress(g,own,me,&a));}
        if action!=8 {reports.push(crate::wardrobe::dress(g,model,h,&b));}
        return reports.join("; ");
    }
    st::call(move || {
        if !native(0xd1f0e9882bd42914, &h).is_some_and(|r| r[0] & 255 != 0) {
            return false;
        }
        let c = |id, rest: &[u64]| native(id, &[&h[..], rest].concat());
        match action {
            0 | 1 => {
                c(0x294e68ab82610485, &[u64::from(action == 0)]);
            }
            3 => {let sets=["LOADOUT_CHEAT_BASIC_WEAPONS","LOADOUT_CHEAT_GUNSLINGER_WEAPONS","LOADOUT_CHEAT_HEAVY_WEAPONS","LOADOUT_CHEAT_STEALTH_WEAPONS"];if c(0x338da2fb7665fb50,&[crate::garage::joaat(sets[WEAPON_SET.load(Ordering::Relaxed) as usize]) as u64,crate::garage::joaat("loadout") as u64]).is_none(){return false}},
            4 | 5 => {
                let Some(me) = native(st::PLAYER_PED_ID, &[]) else {
                    return false;
                };
                c(0xe9500d321e10c3ed, &[1, 0]);
                hold(h);
                if action == 4 {
                    c(0x9202831602bae8a5, &[me[0], me[1], 0, 0]);
                } else {
                    c(0xf8453b7b0e991b7b, &[me[0], me[1], 0, 0, 0, 0]);
                }
            }
            6 => {
                c(0xe9500d321e10c3ed, &[1, 0]);
                c(0x9268240b607556b2, &[0]);
                c(0xf043fd1068e2c789, &[0]);
            }
            11 | 12 => {
                c(0x3bd903475a3c78c9, &[u64::from(action == 11)]);
            }
            14 => {let Some(me)=native(st::PLAYER_PED_ID,&[]) else{return false};let v=st::v3([0.,2.,0.]);let Some(at)=native(0x4f1ed7b7e7660cd7,&[me[0],me[1],v[0],v[1]]) else{return false};c(st::SET_ENTITY_COORDS,&[at[0],at[1],0,1,1,0,f(-1.)]);}
            16 => {let Some(at)=coords(h) else{return false};let Ok(me)=crate::game::player_ped(&g) else{return false};let target=crate::people::peds_near(&g,me,at,60.).into_iter().filter_map(|p|{let t=st::handle_of(g.base,p);let v=coords(t)?;(t!=h&&exists(t)&&!native(0x7736afc7cce82124,&[t[0],t[1],0]).is_some_and(|r|r[0]&255!=0)).then_some((t,(v[0]-at[0]).hypot(v[1]-at[1]).hypot(v[2]-at[2]))) }).min_by(|a,b|a.1.total_cmp(&b.1));let Some((t,_))=target else{return false};hold(h);c(0xf8453b7b0e991b7b,&[t[0],t[1],0,0,0,0]);}
            17|18=>{let Some(me)=native(st::PLAYER_PED_ID,&[]) else{return false};hold(h);if action==17 {c(0x865806ef0d154ce6,&[10000,me[0],me[1],u64::MAX,0]);}else{c(0x716f71eac14e0161,&[10000,me[0],me[1],0]);}}
            19=>{c(0xfb1f984ef51bf79e,&[1]);}
            20=>{c(0xd8b095e444631f88,&[f(10.),10]);}
            21=>{c(0x126ce6a66e641ec1,&[15000]);}
            _ => return false,
        }
        true
    })
    .filter(|v| *v)
    .map_or_else(
        || tr("Trainer action failed").into(),
        |_| tr("Applied").into(),
    )
}

/// Match the numbered siblings first, then the five-part character family.
fn variant(g:Game,model:u64,h:[u64;2],dir:i32)->String {
    let all=crate::people::models();let Some((_,name))=all.iter().find(|x|x.0==model) else{return tr("No other outfit variant is known").into()};
    let base=name.trim_end_matches(|c:char|c.is_ascii_digit());
    let mut family:Vec<_>=all.iter().filter(|(_,n)|n.len()>base.len()&&n.starts_with(base)&&n[base.len()..].bytes().all(|c|c.is_ascii_digit())).collect();
    if family.len()<2 {let prefix=name.match_indices('_').nth(4).map(|(i,_)|&name[..=i]);family=all.iter().filter(|(_,n)|prefix.is_some_and(|p|n.starts_with(p))).collect();}
    family.retain(|x|crate::people::valid_ped(x.0));
    family.sort_by(|a,b|a.1.cmp(&b.1));family.dedup_by_key(|x|x.0);if family.len()<2{return tr("No other outfit variant is known").into()}
    let i=family.iter().position(|x|x.0==model).unwrap_or(0);let pick=family[(i as i32+dir).rem_euclid(family.len() as i32) as usize].0;
    if !crate::people::valid_ped(pick){return tr("No other outfit variant is known").into()}
    let Some((at,heading))=st::call(move||Some((coords(h)?,f32::from_bits(native(0x91d0aaf83dcf226a,&h)?[0] as u32)))).flatten() else{return tr("That ped is gone").into()};
    let Some((p,_))=crate::people::create(&g,pick,at,heading,|_,_|{}) else{return tr("spawn failed").into()};
    crate::people::delete(h);appearance::select(pick,p);tr("Applied").into()
}
pub fn cycle(g:Game,dir:i32)->String {scan(g);let list=list();if list.is_empty(){return tr("No other ped nearby").into()}let selected=appearance::selected(g);let at=list.iter().position(|p|selected.is_some_and(|(_,h)|h==p.handle));let i=at.map_or(if dir>0{0}else{list.len()-1},|i|(i as i32+dir).rem_euclid(list.len() as i32) as usize);select(i);tr("Applied").into()}
pub fn select_aimed(_g:Game)->String {let h=AIM.lock().unwrap().filter(|(_,t)|t.elapsed()<Duration::from_secs(20)).map(|(h,_)|h);let Some(h)=h else{return tr("Aim at a ped first").into()};let model=st::call(move||{if !exists(h){return None}native(0x6def2c9a2589560c,&h).map(|r|r[0])}).flatten();if let Some(model)=model{appearance::select(model,h);tr("Applied").into()}else{tr("That ped is gone").into()}}
pub fn tick(g:Game){
    load();static LAST:Mutex<Option<Instant>>=Mutex::new(None);let now=Instant::now();let mut last=LAST.lock().unwrap();if last.is_some_and(|t|now.duration_since(t)<Duration::from_millis(250)){return}*last=Some(now);drop(last);
    if crate::menu::action_busy(){return}
    let aimed=st::call(move||{let player=native(0x26a8372bb81c7a4f,&[])?[0];let mut h=[0u64;2];if native(0xf47cf152597e83ee,&[player,h.as_mut_ptr() as u64])?[0]&255!=0&&native(0xd225b15a307e896e,&h)?[0]&255!=0&&native(0x73934974edacb3cb,&h)?[0]&255==0{Some(h)}else{None}}).flatten();if let Some(h)=aimed{*AIM.lock().unwrap()=Some((h,now));}
    static SCANNED:Mutex<Option<Instant>>=Mutex::new(None);let mut scanned=SCANNED.lock().unwrap();if AUTO.load(Ordering::Relaxed)&&scanned.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(1)){*scanned=Some(now);drop(scanned);scan(g);if crate::feature_menu::inspector_visible() {if appearance::selected(g).is_none(){select(0);}crate::feature_menu::refresh_soon();}}else{drop(scanned)}
    let selected=appearance::selected(g);let list=if AUTO.load(Ordering::Relaxed){list()}else{Vec::new()};let show=MARKER.load(Ordering::Relaxed);let markers=if show{st::call(move||{let mut out=Vec::new();let me=native(st::PLAYER_PED_ID,&[])?;let at=coords([me[0],me[1]])?;if let Some((model,h))=selected&&let Some(mut p)=coords(h){let d=(p[0]-at[0]).hypot(p[1]-at[1]).hypot(p[2]-at[2]);p[2]+=1.25;let hp=native(0x158c3f087dc97878,&h).map_or(0,|r|r[0] as i32);out.push((p,format!("{} {d:.0} m {} {hp}",crate::people::name_of(&g,model),tr("HP"))));}for q in list{if selected.is_some_and(|(_,h)|h==q.handle){continue}if let Some(mut p)=coords(q.handle){p[2]+=1.1;out.push((p,String::new()));}}Some(out)}).flatten().unwrap_or_default()}else{Vec::new()};*MARK.lock().unwrap()=markers;
}

pub(crate) fn aimed()->Option<[u64;2]>{AIM.lock().unwrap().filter(|(_,t)|t.elapsed()<Duration::from_secs(20)).map(|(h,_)|h)}
