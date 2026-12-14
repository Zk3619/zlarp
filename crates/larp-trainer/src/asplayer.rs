//! Kerosene 0.11: carry player combat behaviour across a body switch.
use crate::{log, locate::Game, scriptthread::{self as st, native}};
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};

pub static ENABLED: AtomicBool = AtomicBool::new(true);
pub static COPY_FLAGS: AtomicBool = AtomicBool::new(false);
const RANKS: [u64;16] = [0,1,2,3,19,20,24,25,26,27,29,30,31,32,33,35];
const BLOCKERS: [u64;4] = [25,131,197,724];
#[derive(Clone, Default)]
struct Own { group:u64, home:u64, personality:u64, brawl:u64, max:u64, ranks:[u64;16], blocked:[bool;4] }
pub struct Snapshot { from:[u64;2], own:Own, health:u64, weapons:Vec<u32>, flags:Vec<bool>, combat:Vec<bool> }
static BORROWED: Mutex<Vec<([u64;2], Own, Vec<bool>, Vec<bool>)>> = Mutex::new(Vec::new());
fn get(p:[u64;2], id:u64, tail:&[u64])->u64 {native(id,&[&p[..],tail].concat()).map_or(0,|r|r[0])}
fn set(p:[u64;2],id:u64,tail:&[u64]) {native(id,&[&p[..],tail].concat());}
fn read(p:[u64;2])->Own {
    Own {group:get(p,0x9D26A0FB82422FB7,&[]),home:get(p,0xE84E1C71BD022F0F,&[]),personality:get(p,0x4507736D2852C381,&[]),brawl:get(p,0xBBA013AE1394A641,&[]),max:get(p,0x92E8F3C3EA28A89F,&[0]),ranks:RANKS.map(|i|get(p,0xD6FBF21F5B371DC1,&[i])),blocked:BLOCKERS.map(|i|get(p,0x376D4AEC811ACEE7,&[i])&255!=0)}
}
pub fn capture(p:[u64;2])->Option<Snapshot> {
    if !ENABLED.load(Ordering::Relaxed){return None}
    let mut s=st::call(move||Snapshot{from:p,own:read(p),health:get(p,0x158C3F087DC97878,&[]),weapons:crate::weapons::carried_by(p),flags:Vec::new(),combat:Vec::new()})?;
    if COPY_FLAGS.load(Ordering::Relaxed) {
        // Spread the optional full flag comparison over ticks instead of 1,279 calls in one frame.
        for start in (0..1116).step_by(64) {s.flags.extend(st::call(move||(start..(start+64).min(1116)).map(|i|get(p,0x376D4AEC811ACEE7,&[i])&255!=0).collect::<Vec<_>>()).unwrap_or_default());}
        for start in (0..163).step_by(64) {s.combat.extend(st::call(move||(start..(start+64).min(163)).map(|i|get(p,0x91D61B1C33D4DFA6,&[i])&255!=0).collect::<Vec<_>>()).unwrap_or_default());}
    }
    Some(s)
}
pub fn keep(p:[u64;2]) {
    if BORROWED.lock().unwrap().iter().any(|e|e.0==p){return}
    if let Some(own)=st::call(move||read(p)){BORROWED.lock().unwrap().push((p,own,Vec::new(),Vec::new()));}
}
fn attributes(p:[u64;2],o:&Own,animal:bool) {
    for (id,v) in [(0x7D62226D37F58B53,o.group),(0xAE786617524C0DF9,o.home),(0xF8EFA055DB37D109,o.personality)] {if v!=0 {set(p,id,&[v]);}}
    if !animal&&o.brawl!=0{set(p,0xD7732A927457C33B,&[o.brawl]);}
    for (i,v) in RANKS.into_iter().zip(o.ranks){if v as u32 as i32>0{set(p,0xA2B82B1AA25ED1FD,&[i,v]);}}
}
pub fn apply(g:Game,p:[u64;2],s:Option<Snapshot>,borrowed:bool) {
    let Some(s)=s else{return};
    let Some(animal)=st::call(move||get(p,0x566D8862467FF9E2,&[])&255==0) else{return};
    let own=s.own.clone();let hp=s.health;
    st::call(move||{
        attributes(p,&own,animal);
        if !animal{set(p,0xFC4BC5C80947D031,&[0xBACA8EF9]);}
        for i in BLOCKERS {if get(p,0x376D4AEC811ACEE7,&[i])&255!=0{set(p,0x40BE3B9CE6EC01B3,&[i,0]);}}
        let max=own.max.max(get(p,0x92E8F3C3EA28A89F,&[0]));
        if max>0 {set(p,0x7A68274AE9918309,&[max]);if hp>0{set(p,0x742054EA53D89812,&[hp.max(get(p,0x158C3F087DC97878,&[])).min(max),0,0,0,0]);}}
    });
    for (values,getter,setter) in [(&s.flags,0x376D4AEC811ACEE7,0x40BE3B9CE6EC01B3),(&s.combat,0x91D61B1C33D4DFA6,0xF86A1FE660886B8C)] {
        let mut before=Vec::new();
        for (chunk,vs) in values.chunks(64).enumerate(){let vs=vs.to_vec();let prior=st::call(move||vs.iter().enumerate().map(|(j,v)|{let i=(chunk*64+j) as u64;let old=get(p,getter,&[i])&255!=0;if old!=*v{set(p,setter,&[i,u64::from(*v)]);}old}).collect::<Vec<_>>()).unwrap_or_default();before.extend(prior);}
        if borrowed && let Some(e)=BORROWED.lock().unwrap().iter_mut().find(|e|e.0==p){if setter==0x40BE3B9CE6EC01B3{e.2=before}else{e.3=before}}
    }
    if !animal {for w in s.weapons{crate::weapons::carry_to(&g,p,w);}st::call(move||{let fists=get(p,0x12D191DEF700EF66,&[]);if fists!=0{set(p,0xAB6883F352096D4D,&[fists,1,0,0,0,0]);}});}
    log!("as player: combat traits transferred from {:x?} to {p:x?}, animal={animal}, borrowed={borrowed}",s.from);
}
pub fn release(p:[u64;2]) {
    let entry={let mut kept=BORROWED.lock().unwrap();kept.iter().position(|e|e.0==p).map(|i|kept.remove(i))};
    let Some((_,o,flags,combat))=entry else{return};
    st::call(move||{if get(p,0xD1F0E9882BD42914,&[])&255==0{return}attributes(p,&o,false);for(i,v) in BLOCKERS.into_iter().zip(o.blocked){set(p,0x40BE3B9CE6EC01B3,&[i,v.into()]);}if o.max>0{set(p,0x7A68274AE9918309,&[o.max]);let hp=get(p,0x158C3F087DC97878,&[]);if hp>o.max{set(p,0x742054EA53D89812,&[o.max,0,0,0,0]);}}});
    for(v,id) in [(flags,0x40BE3B9CE6EC01B3),(combat,0xF86A1FE660886B8C)] {for(chunk,values) in v.chunks(64).enumerate(){let values=values.to_vec();st::call(move||{for(j,v)in values.into_iter().enumerate(){set(p,id,&[(chunk*64+j)as u64,v.into()]);}});}}
}
