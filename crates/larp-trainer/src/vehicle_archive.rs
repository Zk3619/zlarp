//! Exact runtime vehicle captures, with Kerosene captured-file import support.
use crate::{vehmods::{self,Entity},scriptthread::{self as st,native},locate::Game,lang::tr};
use serde::{Serialize,Deserialize};use std::sync::{Mutex,OnceLock};
#[derive(Clone,Serialize,Deserialize,Default)]pub struct Saved{pub name:String,pub model:u64,#[serde(default)]pub kit:u32,#[serde(default)]pub preset:u32,#[serde(default)]pub presets:Vec<u32>,#[serde(default)]pub items:Vec<u32>,#[serde(default)]pub slots:Vec<(u32,u32)>}
fn file()->Option<std::path::PathBuf>{crate::log::beside("vehicles_saved.json")}
fn parse_hash(s:&str)->Option<u64>{let s=s.trim();if let Some(s)=s.strip_prefix("0x"){u64::from_str_radix(s,16).ok()}else{s.parse().ok()}}
fn state()->&'static Mutex<Vec<Saved>>{static S:OnceLock<Mutex<Vec<Saved>>>=OnceLock::new();S.get_or_init(||{let mut rows:Vec<Saved>=file().and_then(|p|std::fs::read_to_string(p).ok()).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();if rows.is_empty(){for path in [crate::log::beside("vehicles_captured.txt"),crate::log::beside("features/vehicles_captured.txt")].into_iter().flatten(){if let Ok(t)=std::fs::read_to_string(path){for l in t.lines(){let c:Vec<_>=l.splitn(4,'|').collect();if c.len()<4{continue}let Some(model)=parse_hash(c[2])else{continue};let mut row=Saved{model,name:c[1].into(),..Default::default()};for p in c[3].split(';'){if let Some((k,v))=p.split_once('='){match k{"name"=>row.name=v.into(),"preset"=>row.preset=parse_hash(v).unwrap_or(0) as u32,"kit"=>row.kit=parse_hash(v).unwrap_or(0) as u32,"presets"|"items"=>{let ids=v.split(',').filter_map(parse_hash).map(|h|h as u32).collect();if k=="items"{row.items=ids}else{row.presets=ids}},_=>{}}}}rows.push(row);}}}}Mutex::new(rows)})}
pub fn list()->Vec<Saved>{state().lock().unwrap().clone()}
fn persist(rows:&[Saved])->bool{file().is_some_and(|p|serde_json::to_string_pretty(rows).ok().is_some_and(|t|std::fs::write(p,t).is_ok()))}
pub fn capture(h:Entity)->Option<Saved>{st::call(move||{let model=native(0x6def2c9a2589560c,&h)?[0];let info=vehmods::inspect(h)?;let parts=vehmods::parts(info)?;let mut items:Vec<_>=parts.into_iter().map(|p|p.hash).collect();items.sort_unstable();items.dedup();let slots=vehmods::slot_list(info).unwrap_or_default().into_iter().filter_map(|s|vehmods::slot(h,s).map(|v|(s,v))).collect();Some(Saved{name:String::new(),model,kit:info.kit,preset:vehmods::remembered(h),presets:vehmods::array(h,0xc16c62d9131b10a7),items,slots})}).flatten()}
pub fn save(name:&str,index:Option<usize>)->String{let h=st::call(||{let p=native(0x6471f11ff69d8a77,&[])?;let v=native(0xe5d157829f6b52fe,&[p[0],p[1],0])?;Some([v[0],v[1]])}).flatten();let Some(mut row)=h.and_then(capture)else{return tr("Could not read this vehicle's complete appearance").into()};row.name=if name.trim().is_empty(){format!("{:016X}",row.model)}else{name.trim().to_owned()};let mut rows=state().lock().unwrap();if let Some(i)=index{if let Some(old)=rows.get_mut(i){*old=row}else{return tr("Trainer action failed").into()}}else{rows.push(row)}tr(if persist(&rows){"Saved"}else{"Failed to save settings"}).into()}
pub fn rename(i:usize,name:&str)->String{let mut rows=state().lock().unwrap();if let Some(row)=rows.get_mut(i){if !name.trim().is_empty(){row.name=name.trim().into()}}tr(if persist(&rows){"Saved"}else{"Failed to save settings"}).into()}
pub fn delete(i:usize)->String{let mut rows=state().lock().unwrap();if i<rows.len(){rows.remove(i);}tr(if persist(&rows){"Deleted"}else{"Failed to save settings"}).into()}
/// Reconcile all runtime parts, rather than adding a preset over the old car's parts.
pub fn apply(h:Entity,row:Saved)->bool{
    if row.kit!=0{let kit=row.kit;st::call(move||{native(0x3a33f4f946fa55ee,&[h[0],h[1],kit as u64]);});}
    if row.preset!=0{vehmods::apply_preset(h,row.preset);}else if !row.presets.is_empty(){for preset in &row.presets{if !vehmods::apply_preset(h,*preset){continue}let now=st::call(move||vehmods::array(h,0xa94b764bc661fd57)).unwrap_or_default();let mut now=now;now.sort_unstable();let mut want=row.items.clone();want.sort_unstable();if now==want{break}}}
    if !row.slots.is_empty(){
        let Some(catalog)=vehmods::catalog()else{return false};
        for _ in 0..3 {
            let pairs=row.slots.clone();
            let catalog=catalog.clone();
            let applied=st::call(move||{
                let Some(info)=vehmods::inspect(h)else{return false};
                for (slot,item) in pairs {
                    if item!=0 {let Some(part)=catalog.iter().find(|p|p.hash==item)else{return false};if !vehmods::add(info,part.def){return false}}
                    if !vehmods::put(h,slot,item){return false}
                }
                true
            }).unwrap_or(false);
            if !applied{return false}
            crate::nap(std::time::Duration::from_millis(80));
            let wanted=row.slots.clone();
            if st::call(move||wanted.iter().all(|(s,v)|vehmods::slot(h,*s)==Some(*v))).unwrap_or(false){return true}
        }
        return false
    }
    // An empty, successfully-read parts list is a valid factory appearance. Only
    // `inspect`/`parts` failure means we could not capture or apply the snapshot.
    if row.items.is_empty(){return true}
    let Some(catalog)=vehmods::catalog()else{return false};let want=row.items.clone();
    for _ in 0..3{crate::nap(std::time::Duration::from_millis(50));let Some(parts)=st::call(move||vehmods::inspect(h).and_then(vehmods::parts)).flatten()else{return false};
        let missing:Vec<_>=want.iter().filter(|id|!parts.iter().any(|p|p.hash==**id)).filter_map(|id|catalog.iter().find(|i|i.hash==*id).map(|i|(i.hash,i.def))).collect();let extras:Vec<_>=parts.iter().filter(|p|!want.contains(&p.hash)).map(|p|p.hash).collect();if missing.is_empty()&&extras.is_empty(){return parts.len()==want.len()}
        for chunk in extras.chunks(8){let ids=chunk.to_vec();st::call(move||{if vehmods::inspect(h).is_some(){for id in ids{vehmods::remove(h,id)}}});}
        for chunk in missing.chunks(8){let ids=chunk.to_vec();st::call(move||{if let Some(i)=vehmods::inspect(h){for(hash,def)in ids{if crate::mem::read::<u32>(def+0x20)==Some(hash){vehmods::add(i,def);}}}});}
    }
    st::call(move||vehmods::inspect(h).and_then(vehmods::parts).is_some_and(|p|p.len()==want.len()&&p.iter().all(|p|want.contains(&p.hash)))).unwrap_or(false)
}
pub fn spawn(g:Game,i:usize)->String{let Some(row)=list().get(i).cloned()else{return tr("Trainer action failed").into()};let before=crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);let msg=crate::vehicle_spawn::spawn_mode(&g,row.model,&row.name,true);let v=crate::spawn::LAST_VEHICLE.load(std::sync::atomic::Ordering::Relaxed);if v==0||v==before{return msg}let h=st::call(move||st::handle_of(g.base,v)).unwrap_or([0;2]);if apply(h,row){crate::vehicle_tracker::watch_spawn_mode(&g,v,true);msg}else{format!("{msg}; {}",tr("Appearance partially applied"))}}
