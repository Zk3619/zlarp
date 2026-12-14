//! World options with frame-only density calls and incremental worker sweeps.
use crate::{lang::tr,locate::Game,scriptthread::{native,handle_of}};
use std::{sync::{Mutex,OnceLock},time::{Duration,Instant}};
type Entity=[u64;2];
fn f(v:f32)->u64{v.to_bits() as u64}
const SET_RANDOM_TRAINS:u64=0x817d5675eea93911;
const SET_RANDOM_BOATS:u64=0xb1c924780bb2bb92;
const AMBIENT_VEHICLE_RANGE:u64=0xfa3ff61b2cbda50c;
fn yes(id:u64,h:Entity)->bool{native(id,&h).is_some_and(|r|r[0]&255!=0)}
fn exists(h:Entity)->bool{h!=[0;2]&&yes(0xd1f0e9882bd42914,h)}
fn ent(id:u64,h:Entity,a:&[u64]){native(id,&[h.as_slice(),a].concat());}
#[derive(Clone,Copy)]
struct Options{radius:usize,what:usize,keep:bool,spare:bool,freeze:bool,traffic:usize,peds:usize,flee:bool,cops:bool,riot_player:bool,gravity:usize,speed:f32,debris:bool}
impl Default for Options{fn default()->Self{Self{radius:1,what:0,keep:false,spare:true,freeze:false,traffic:4,peds:4,flee:false,cops:false,riot_player:false,gravity:0,speed:1.,debris:false}}}
const RADIUS:[f32;4]=[25.,50.,100.,250.];
const DENSITY:[f32;7]=[0.,0.25,0.5,0.75,1.,1.5,2.];
const DN:[&str;7]=["None","x0.25","x0.5","x0.75","Normal","x1.5","x2"];
fn options()->&'static Mutex<Options>{static O:OnceLock<Mutex<Options>>=OnceLock::new();O.get_or_init(||{let mut o=Options::default();if let Some(t)=crate::log::beside("world.ini").and_then(|p|crate::remember::read_to_string(p).ok()){for l in t.lines(){if let Some((k,v))=l.split_once('='){let n=v.trim().parse::<usize>().unwrap_or(0);match k.trim(){"radius"=>o.radius=n.min(3),"what"=>o.what=n.min(2),"spare"=>o.spare=n!=0,"traffic"=>o.traffic=n.min(6),"peds"=>o.peds=n.min(6),"flee"=>o.flee=n!=0,"cops"=>o.cops=n!=0,"riot_player"=>o.riot_player=n!=0,"gravity"=>o.gravity=n.min(3),"speed"=>o.speed=v.parse::<f32>().ok().filter(|v|v.is_finite()).unwrap_or(1.).clamp(0.05,1.),"debris"=>o.debris=n!=0,_=>{}}}}}Mutex::new(o)})}
fn save(o:Options)->bool{let t=format!("radius={}\nwhat={}\nspare={}\ntraffic={}\npeds={}\nflee={}\ncops={}\nriot_player={}\ngravity={}\nspeed={}\ndebris={}\n",o.radius,o.what,u8::from(o.spare),o.traffic,o.peds,u8::from(o.flee),u8::from(o.cops),u8::from(o.riot_player),o.gravity,o.speed,u8::from(o.debris));crate::log::beside("world.ini").is_some_and(|p|crate::remember::write(p,t).is_ok())}
pub fn rows()->Vec<(&'static str,String)>{let o=*options().lock().unwrap();let on=|b|tr(if b{"On"}else{"Off"}).to_string();vec![("Clear Area",String::new()),("Clear Radius",format!("{} m",RADIUS[o.radius])),("Clear What",tr(["Everything","Peds","Vehicles"][o.what]).into()),("Keep Area Clear",on(o.keep)),("Spare Story Missions",on(o.spare)),("Freeze Traffic & Peds",on(o.freeze)),("Traffic Density",tr(DN[o.traffic]).into()),("Pedestrian Density",tr(DN[o.peds]).into()),("Peds Flee From You",on(o.flee)),("No Random Police",on(o.cops)),("Riot Includes You",on(o.riot_player)),("Gravity",tr(["Normal","Low","Very Low","None"][o.gravity]).into()),("Time Scale",format!("{:.2}x",o.speed)),("Clear Fires & Debris (EXP)",on(o.debris)),("Force Mission Fail (Wasted)",String::new())]}
pub fn change(g:Game,i:usize,step:i32)->String{
    if i==0{return clear(g)}if i==14{return fail()}
    let mut o=options().lock().unwrap();let shift=|n:usize,max| (n as i32+step).rem_euclid(max) as usize;
    match i{1=>o.radius=shift(o.radius,4),2=>o.what=shift(o.what,3),3=>o.keep=!o.keep,4=>o.spare=!o.spare,5=>o.freeze=!o.freeze,6=>o.traffic=shift(o.traffic,7),7=>o.peds=shift(o.peds,7),8=>o.flee=!o.flee,9=>o.cops=!o.cops,10=>o.riot_player=!o.riot_player,11=>o.gravity=shift(o.gravity,4),12=>o.speed=((o.speed+step as f32*0.05)*20.).round().clamp(1.,20.)/20.,13=>o.debris=!o.debris,_=>return String::new()}
    tr(if save(*o){"Applied"}else{"Failed to save settings"}).into()
}
pub fn riot_player()->bool{options().lock().unwrap().riot_player}
static CREATED:Mutex<Vec<Entity>>=Mutex::new(Vec::new());
pub fn remember(h:Entity){let mut v=CREATED.lock().unwrap();if !v.contains(&h){v.push(h);}}
struct Area { peds: Vec<Entity>, cars: Vec<(Entity, Vec<Entity>)>, keep_peds: Vec<Entity>, keep_cars: Vec<Entity> }
/// Density None (Kerosene 0.11.1, #52/#111): a sweep that also spares what Kerosene made, and — when only people are
/// swept — every car and its occupants, so a car is never left standing in the road without its driver.
#[derive(Clone,Copy)]struct Sweep{sweep:bool,peds_only:bool}
impl Sweep{const fn none()->Self{Self{sweep:false,peds_only:false}}}
fn gather(g:Game,radius:f32,spare:bool,sweep:Sweep)->Option<Area>{
    let me=crate::game::player_ped(&g).ok()?;let at=crate::game::world_position(me)?;
    let within=|p:&u64|crate::game::world_position(*p).is_some_and(|b|((b[0]-at[0]).powi(2)+(b[1]-at[1]).powi(2)+(b[2]-at[2]).powi(2)).sqrt()<=radius);
    let peds:Vec<_>=crate::world::pool(&g,3).into_iter().filter(within).take(400).collect();
    let cars:Vec<_>=crate::world::pool(&g,2).into_iter().filter(within).take(400).collect();
    let mut protected=crate::people::guards();if let Some(p)=crate::swap::base_ped(){protected.push(p);}
    let created=CREATED.lock().unwrap().clone();let spawned=crate::spawn::SPAWNED_VEHICLES.lock().unwrap().clone();
    let (mine,last)=crate::scriptthread::call(move||{
        let me=handle_of(g.base,me);let mine=native(0xe5d157829f6b52fe,&[me[0],me[1],0]).map_or([0;2],|r|[r[0],r[1]]);
        let last=native(0xf4f4e615d069188d,&[]).map_or([0;2],|r|[r[0],r[1]]);(mine,last)
    })?;
    let mut a=Area{peds:Vec::new(),cars:Vec::new(),keep_peds:Vec::new(),keep_cars:vec![mine,last]};
    let is_protected=move|h:Entity| yes(0x73934974edacb3cb,h)||protected.contains(&h)
        ||(spare&&!created.contains(&h)&&native(0x492847a4521d779d,&h).is_some_and(|r|r[0]==7))
        ||(sweep.sweep&&created.contains(&h));
    for chunk in peds.chunks(16){let list=chunk.to_vec();let protect=is_protected.clone();
        let rows=crate::scriptthread::call(move||list.into_iter().filter_map(|p|{let h=handle_of(g.base,p);exists(h).then(||(h,protect(h)))}).collect::<Vec<_>>())?;
        for(h,keep)in rows{a.peds.push(h);if keep{a.keep_peds.push(h)}}
        if !crate::nap(Duration::from_millis(1)){return None}
    }
    for chunk in cars.chunks(4){let list=chunk.to_vec();let protect=is_protected.clone();let spawned=spawned.clone();
        let rows=crate::scriptthread::call(move||list.into_iter().filter_map(|p|{
            let h=handle_of(g.base,p);if !exists(h){return None}
            let seats=native(0xea19d1f9563aa0e3,&h).map_or(3,|r|r[0] as i32).clamp(0,32);
            let occupants:Vec<_>=(-1..seats).filter_map(|seat|native(0x8f49ac9944bf22dd,&[h[0],h[1],seat as u32 as u64]).map(|r|[r[0],r[1]]).filter(|h|exists(*h))).collect();
            let keep=h==mine||h==last||occupants.iter().any(|h|protect(*h))
                ||(spare&&!spawned.contains(&p)&&native(0x492847a4521d779d,&h).is_some_and(|r|r[0]==7))
                ||(sweep.sweep&&(spawned.contains(&p)||sweep.peds_only));
            Some((h,occupants,keep))
        }).collect::<Vec<_>>())?;
        for(h,occupants,keep)in rows{if keep{a.keep_cars.push(h);a.keep_peds.extend(occupants.iter().copied());}a.cars.push((h,occupants));}
        if !crate::nap(Duration::from_millis(1)){return None}
    }
    Some(a)
}
fn delete(h:Entity,ped:bool)->bool{
    if !exists(h){return true}
    if ped&&yes(0x73934974edacb3cb,h){return false}
    ent(0xf7d1a79123e63d77,h,&[1,1]);let mut e=h;
    native(if ped{0x066c9a3a33f10ebf}else{0x73b58f071df56f62},&[e.as_mut_ptr() as u64]);
    if exists(h){e=h;native(0x42e65b68b32c7387,&[e.as_mut_ptr() as u64]);}!exists(h)
}
pub fn clear(g:Game)->String{
    let o=*options().lock().unwrap();clear_kind(g,o.what,RADIUS[o.radius],o.spare,o.debris,Sweep::none())
}
fn clear_kind(g:Game,what:usize,radius:f32,spare:bool,debris:bool,sweep:Sweep)->String{
    let Some(a)=gather(g,radius,spare,sweep)else{return tr("No player character right now").into()};
    let mut removed=[0usize;2];let kept=a.keep_peds.len()+a.keep_cars.iter().filter(|h|**h!=[0;2]).count();
    if what!=2 {for chunk in a.peds.iter().filter(|h|!a.keep_peds.contains(h)).copied().collect::<Vec<_>>().chunks(8){let list=chunk.to_vec();removed[0]+=crate::scriptthread::call(move||list.into_iter().filter(|h|delete(*h,true)).count()).unwrap_or(0);if !crate::nap(Duration::from_millis(1)){break}}}
    if what!=1 {for (h,occupants)in a.cars.into_iter().filter(|(h,_)|!a.keep_cars.contains(h)){
        let keep=a.keep_peds.clone();let count=crate::scriptthread::call(move||{
            // Recheck occupants at execution: a player can enter after the scan.
            let seats=native(0xea19d1f9563aa0e3,&h).map_or(3,|r|r[0] as i32).clamp(0,32);
            let live:Vec<_>=(-1..seats).filter_map(|seat|native(0x8f49ac9944bf22dd,&[h[0],h[1],seat as u32 as u64]).map(|r|[r[0],r[1]]).filter(|p|exists(*p))).collect();
            if live.iter().any(|p|yes(0x73934974edacb3cb,*p)||keep.contains(p)){return [0,0]}
            let n=occupants.into_iter().chain(live).collect::<std::collections::HashSet<_>>().into_iter().filter(|p|exists(*p)&&!keep.contains(p)&&delete(*p,true)).count();
            [n,usize::from(delete(h,false))]
        }).unwrap_or([0;2]);removed[0]+=count[0];removed[1]+=count[1];if !crate::nap(Duration::from_millis(1)){break}
    }}
    if debris{if let Some(at)=crate::game::player_ped(&g).ok().and_then(crate::game::world_position){crate::scriptthread::call(move||{let v=crate::scriptthread::v3(at);for id in [0x42bde8f724c70db8,0xfd6fd4bf7921a605]{native(id,&[v[0],v[1],f(radius)]);}native(0x15882a4ec477d569,&[v[0],v[1],f(radius),0x0b5c0583]);});}}
    format!("{}: {} {}, {} {}; {} {}",tr("Cleared"),removed[0],tr("Peds"),removed[1],tr("Vehicles"),tr("Kept"),kept)
}
struct Runtime{frozen:Vec<Entity>,next:Option<Instant>,clear:Option<Instant>,sweep:Option<Instant>}
static RUN:Mutex<Runtime>=Mutex::new(Runtime{frozen:Vec::new(),next:None,clear:None,sweep:None});
fn unfreeze(list:Vec<Entity>){for chunk in list.chunks(16){let list=chunk.to_vec();crate::scriptthread::call(move||for h in list{if exists(h){ent(0x294e68ab82610485,h,&[0]);}});}}
pub fn worker(g:Game){
    let o=*options().lock().unwrap();let now=Instant::now();
    let clear_due={let mut r=RUN.lock().unwrap();if o.keep&&r.clear.is_none_or(|at|now>=at){r.clear=Some(now+Duration::from_millis(1500));true}else{false}};
    if clear_due&&!crate::menu::action_busy(){clear(g);}
    // Density None (0.11.1, #52/#111): the multipliers only hold for the frame they're called in and plugin scripts run on
    // about a third of the game's frames, so the game kept creating traffic and people on the others. Every second the
    // traffic or the people that still appeared within 100 m are removed; never yours, your cars, bodyguards, story
    // characters or anything Kerosene spawned. None while Keep Area Clear already sweeps.
    let sweep_due={let mut r=RUN.lock().unwrap();if (o.traffic==0||o.peds==0)&&!o.keep&&r.sweep.is_none_or(|at|now>=at){r.sweep=Some(now+Duration::from_secs(1));true}else{false}};
    if sweep_due&&!crate::menu::action_busy(){
        let (what,peds_only)=match(o.traffic==0,o.peds==0){(true,true)=>(0,false),(true,false)=>(2,false),_=>(1,true)};
        clear_kind(g,what,100.,false,false,Sweep{sweep:true,peds_only});
    }
    let (due,release)={let mut r=RUN.lock().unwrap();if !o.freeze{(false,std::mem::take(&mut r.frozen))}else if r.next.is_none_or(|at|now>=at){r.next=Some(now+Duration::from_secs(1));(true,Vec::new())}else{(false,Vec::new())}};
    unfreeze(release);
    if due {if let Some(a)=gather(g,80.,false,Sweep::none()){
        let mut list:Vec<_>=a.peds.into_iter().filter(|h|!a.keep_peds.contains(h)).map(|h|(h,true)).chain(a.cars.into_iter().map(|v|v.0).filter(|h|!a.keep_cars.contains(h)).map(|h|(h,false))).collect();
        let old=RUN.lock().unwrap().frozen.clone();list.retain(|(h,_)|!old.contains(h));let mut added=Vec::new();
        for chunk in list.chunks(8){let chunk=chunk.to_vec();added.extend(crate::scriptthread::call(move||chunk.into_iter().filter(|(h,ped)|exists(*h)&&(!ped||!native(0xe2da35f466854298,&[h[0],h[1],0,0,0]).is_some_and(|r|r[0]&255!=0))).map(|(h,_)|h).inspect(|h|ent(0x294e68ab82610485,*h,&[1])).collect::<Vec<_>>()).unwrap_or_default());}
        RUN.lock().unwrap().frozen.extend(added);
    }}
}
struct Frame{gravity:usize,cops:bool,slowed:bool,no_trains:bool,next:Option<Instant>}
static FRAME:Mutex<Frame>=Mutex::new(Frame{gravity:0,cops:false,slowed:false,no_trains:false,next:None});
pub fn tick(){let o=*options().lock().unwrap();let mut s=FRAME.lock().unwrap();let now=Instant::now();
    if o.traffic!=4&&!crate::toggles::is_on(6){for id in [0x03d84ecc9f9c8b14,0x6f1e15f3e06e2bbb,0xc729e2b501205689]{native(id,&[f(DENSITY[o.traffic])]);}}
    // Density None also switches the game's random trains and boats off and shrinks the range ambient cars are made in.
    let no_trains=o.traffic==0&&!crate::toggles::is_on(6);
    if no_trains!=s.no_trains{s.no_trains=no_trains;native(SET_RANDOM_TRAINS,&[u64::from(!no_trains)]);native(SET_RANDOM_BOATS,&[u64::from(!no_trains)]);}
    if no_trains{native(AMBIENT_VEHICLE_RANGE,&[f(0.)]);}
    if o.peds!=4&&!crate::toggles::is_on(5){for id in [0x20e10293d13add21,0x5e3fc76785aa9ebc,0x1df591da54f2aac0]{native(id,&[f(DENSITY[o.peds])]);}}
    if o.flee{if let Some(p)=native(0x6471f11ff69d8a77,&[]){native(0xd0e214f52a3e6759,&[p[0],p[1]]);}}
    if o.cops!=s.cops||(o.cops&&s.next.is_none_or(|at|now>=at)){s.cops=o.cops;s.next=Some(now+Duration::from_millis(750));native(0xfdb2ac92efd1974d,&[u64::from(!o.cops)]);}
    if o.gravity!=s.gravity{s.gravity=o.gravity;native(0x469b4d7149a5cd26,&[o.gravity as u64]);}
    if o.speed<0.999{native(0xaf7ab7a9697d509f,&[f(o.speed)]);s.slowed=true;}else if s.slowed{s.slowed=false;native(0xaf7ab7a9697d509f,&[f(if crate::toggles::is_on(14){0.2}else{1.})]);}
}
fn fail()->String{static ARMED:Mutex<Option<Instant>>=Mutex::new(None);let mut armed=ARMED.lock().unwrap();let now=Instant::now();if armed.is_none_or(|at|now>=at){*armed=Some(now+Duration::from_secs(3));return tr("Press Force Mission Fail again within 3 s to confirm").into()}*armed=None;
    crate::player::GOD.store(false,std::sync::atomic::Ordering::Relaxed);
    crate::scriptthread::call(||if let Some(p)=native(0x6471f11ff69d8a77,&[]){let h=[p[0],p[1]];ent(0x3bd903475a3c78c9,h,&[0]);ent(0x46f179e0f2f92add,h,&[1]);ent(0x742054ea53d89812,h,&[0,0,0,0,0]);});tr("Applied").into()
}
pub fn shutdown(){let mut o=options().lock().unwrap();o.keep=false;o.freeze=false;o.cops=false;o.gravity=0;o.speed=1.;drop(o);let list=std::mem::take(&mut RUN.lock().unwrap().frozen);unfreeze(list);
    {let mut s=FRAME.lock().unwrap();if s.no_trains{s.no_trains=false;crate::scriptthread::call(||{native(SET_RANDOM_TRAINS,&[1]);native(SET_RANDOM_BOATS,&[1]);});}}
    crate::scriptthread::call(move||{native(0xfdb2ac92efd1974d,&[1]);native(0x469b4d7149a5cd26,&[0]);native(0xaf7ab7a9697d509f,&[f(1.)]);});}
