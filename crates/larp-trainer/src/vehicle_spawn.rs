//! Clear-point vehicle spawning. No search/streaming loop runs inside a game-frame callback.
//!
//! The order of the work follows Kerosene's `vehicles.cpp` `spawnNow`, because doing it in another order is
//! what made spawned cars fight each other, fall through the ground or blow up (its issue #8):
//!
//! 1. room is made first, before the new car is created;
//! 2. the car you are in is held still while the new one is made, so it cannot roll into the new spot;
//! 3. the spot is chosen against everything there now, your car included;
//! 4. the new car's first second is watched, and one that sinks is put back.
//!
//! Every game call that is not a plain memory read goes through the script thread: `st::handle_of` and the
//! natives are only safe there, and a trainer worker calling them beside a live script tick is how a title
//! ends up aborting in a worker of its own.
use crate::{locate::Game,mem::read,game::{world_position,player_ped},scriptthread::{self as st,native},lang::tr,log};
use std::sync::{Mutex,OnceLock,atomic::{AtomicU64,Ordering}};

const GET_VEHICLE_PED_IS_IN:u64=0xe5d1_5782_9f6b_52fe;
const GET_ENTITY_SPEED:u64=0x5acc_207e_0494_5aef;
const GET_CLOSEST_VEHICLE_NODE:u64=0x34db_ccab_dc30_02b3;
const FREEZE_ENTITY_POSITION:u64=0x294e_68ab_8261_0485;
const SET_ENTITY_COORDS:u64=0xf9f5_fd94_f97b_c258;
const SET_VEHICLE_ON_GROUND_PROPERLY:u64=0xfe1f_80ad_8d9c_ccda;

#[derive(Clone,Copy)]struct Options{road:bool,gap:f32,limit:usize,previous:bool,inside:bool}
fn options()->&'static Mutex<Options>{static O:OnceLock<Mutex<Options>>=OnceLock::new();O.get_or_init(||{let mut o=Options{road:false,gap:1.,limit:8,previous:true,inside:false};if let Some(t)=crate::log::beside("vehicle_spawn.ini").and_then(|p|crate::remember::read_to_string(p).ok()){for l in t.lines(){if let Some((k,v))=l.split_once('='){match k{"road"=>o.road=v=="1","gap"=>o.gap=v.parse::<f32>().unwrap_or(1.).clamp(0.5,5.),"limit"=>o.limit=v.parse::<usize>().unwrap_or(8).clamp(1,50),"previous"=>o.previous=v=="1","inside"=>o.inside=v=="1",_=>{}}}}}Mutex::new(o)})}
pub fn rows()->Vec<(&'static str,String)>{
    let o=*options().lock().unwrap();
    let on=|f:&std::sync::atomic::AtomicBool|tr(if f.load(Ordering::Relaxed){"On"}else{"Off"}).into();
    // Kerosene's spawner page carries these two beside the placement options, not only on the trainer's first page:
    // they decide what a spawned vehicle comes with, which is a spawner setting.
    vec![
        ("Spawn Placement",tr(if o.road{"Road (experimental)"}else{"Beside"}).into()),
        ("Clear Point Gap",format!("{:.1} m",o.gap)),
        ("Spawn Limit",o.limit.to_string()),
        ("Despawn Previous",tr(if o.previous{"On"}else{"Off"}).into()),
        ("Spawn Inside Vehicle",tr(if o.inside{"On"}else{"Off"}).into()),
        ("No Trackers",on(&crate::vehicle_tracker::ENABLED)),
        ("No Key Needed",on(&crate::vehicle_key::ENABLED)),
    ]
}
pub fn change(i:usize,step:i32)->String{
    if i>=5 {
        let f=if i==5{&crate::vehicle_tracker::ENABLED}else if i==6{&crate::vehicle_key::ENABLED}else{return String::new()};
        let next=!f.load(Ordering::Relaxed);
        f.store(next,Ordering::Relaxed);
        crate::settings::save();
        return tr(if next{"On"}else{"Off"}).into()
    }
    let mut o=options().lock().unwrap();
    match i{0=>o.road=!o.road,1=>o.gap=(o.gap+step as f32*0.5).clamp(0.5,5.),2=>o.limit=(o.limit as i32+step).clamp(1,50) as usize,3=>o.previous=!o.previous,4=>o.inside=!o.inside,_=>return String::new()}
    if crate::log::beside("vehicle_spawn.ini").is_some_and(|p|crate::remember::write(p,format!("road={}\ngap={}\nlimit={}\nprevious={}\ninside={}\n",o.road as u8,o.gap,o.limit,o.previous as u8,o.inside as u8)).is_ok()){tr("Saved").into()}else{tr("Failed to save settings").into()}
}
#[derive(Clone,Copy)]struct Foot{w:f32,l:f32,z:f32,bottom:f32}
fn footprint(g:&Game,model:u32)->Foot{crate::spawn::model_info(g,model).and_then(|mi|{let lo=read::<[f32;3]>(mi+0x30)?;let hi=read::<[f32;3]>(mi+0x40)?;if !lo.iter().chain(hi.iter()).all(|v|v.is_finite()){return None}Some(Foot{w:(hi[0]-lo[0]).clamp(0.3,15.)/2.,l:(hi[1]-lo[1]).clamp(0.5,40.)/2.,z:(hi[2]-lo[2]).clamp(0.3,25.),bottom:lo[2].clamp(-6.,0.)})}).unwrap_or(Foot{w:1.,l:2.5,z:2.,bottom:-0.5})}
#[derive(Clone,Copy)]struct BoxAt{p:[f32;3],f:[f32;2],fp:Foot}
fn overlap(a:BoxAt,b:BoxAt,gap:f32)->bool{if (a.p[2]-b.p[2]).abs()>(a.fp.z+b.fp.z)/2.+1.{return false}let ar=[a.f[1],-a.f[0]];let br=[b.f[1],-b.f[0]];let delta=[a.p[0]-b.p[0],a.p[1]-b.p[1]];let dot=|a:[f32;2],b:[f32;2]|a[0]*b[0]+a[1]*b[1];for axis in [a.f,ar,b.f,br]{let r=a.fp.l*dot(axis,a.f).abs()+a.fp.w*dot(axis,ar).abs()+b.fp.l*dot(axis,b.f).abs()+b.fp.w*dot(axis,br).abs()+gap;if dot(delta,axis).abs()>r{return false}}true}
fn box_of(g:&Game,v:u64)->Option<BoxAt>{let p=world_position(v)?;let rot=read::<[[f32;4];3]>(v+0x40)?;let model=crate::spawn::model_index(v)?;let f=[rot[1][0],rot[1][1]];Some(BoxAt{p,f,fp:footprint(g,model)})}
/// The vehicle the spawner is holding still right now, as a script handle's first word, `0` when none. Read by the
/// car-stop watch: a car that stops while this names it stopped because a spawn was choosing a spot, not because
/// anything zeroed its speed.
pub static FROZEN: AtomicU64 = AtomicU64::new(0);

pub fn frozen_by_spawner(veh: [u64; 2]) -> bool {
    let held = FROZEN.load(Ordering::Relaxed);
    held != 0 && held == veh[0]
}

/// Hold an entity still, or let it go again. On the script thread, where the natives belong.
fn freeze(veh:u64,on:bool){let base=st::game_base();st::call(move||{let h=st::handle_of(base,veh);let held=FROZEN.load(Ordering::Relaxed);FROZEN.store(if on{h[0]}else if held==h[0]{0}else{held},Ordering::Relaxed);native(FREEZE_ENTITY_POSITION,&[h[0],h[1],u64::from(on)])});}
fn spot(g:&Game,model:u32,p:[f32;3],f:[f32;2],moving:bool,current:Option<u64>)->Option<([f32;3],[f32;2])>{
    let o=*options().lock().unwrap();
    let fp=footprint(g,model);
    let mut obstacles:Vec<_>=crate::spawn::vehicles_near(g,[p[0],p[1]],60.).into_iter().take(128).filter_map(|v|box_of(g,v)).collect();
    let reference=current.and_then(|v|box_of(g,v)).unwrap_or(BoxAt{p,f,fp:Foot{w:0.6,l:0.6,z:2.,bottom:-1.}});
    if current.is_none(){obstacles.push(reference)}
    let base=crate::spawn::ground_z(g,reference.p[0],reference.p[1],reference.p[2]).filter(|z|*z<=reference.p[2]+0.5&&*z>reference.p[2]-reference.fp.bottom-3.).unwrap_or(reference.p[2]-reference.fp.bottom);
    let right=[f[1],-f[0]];
    let mut candidates=Vec::new();
    if o.road{
        // All four probes in one round trip: four `st::call`s of five seconds each is a spawn that looks
        // frozen for twenty seconds when the road query finds nothing (Kerosene waits on a fiber; here the
        // wait is a thread, so it is spent once).
        let probes:Vec<[u64;2]>=[8.,18.,0.,30.].iter().map(|d|st::v3([p[0]+f[0]*d,p[1]+f[1]*d,p[2]])).collect();
        let found=st::call(move||{
            probes.into_iter().filter_map(|probe|{
                #[repr(align(16))]struct Out([f32;8]);
                let mut at=Out([0.;8]);let mut heading=Out([0.;8]);
                native(GET_CLOSEST_VEHICLE_NODE,&[probe[0],probe[1],at.0.as_mut_ptr() as u64,heading.0.as_mut_ptr() as u64,1,3f32.to_bits() as u64,0]).filter(|r|r[0]&255!=0)?;
                Some(([at.0[0],at.0[1],at.0[2]],heading.0[0]))
            }).collect::<Vec<_>>()
        }).unwrap_or_default();
        for (node,heading) in found{
            if node.iter().all(|v|v.is_finite())&&heading.is_finite()&&(node[0]-p[0]).hypot(node[1]-p[1])<40.&&(node[2]-p[2]).abs()<8.{
                let h=if heading.abs()>6.3{heading.to_radians()}else{heading};
                let forward=[-h.sin(),h.cos()];
                for k in [0.,1.,-1.,2.,-2.,3.,-3.]{let step=k*(2.*fp.l+o.gap+0.5);candidates.push(([node[0]+forward[0]*step,node[1]+forward[1]*step,node[2]],forward));}
            }
        }
    }
    let ahead=reference.fp.l+o.gap+0.8+fp.l;let step=2.*fp.l+o.gap+0.8;let side=2.*fp.w+o.gap+0.6;let beside=reference.fp.w+o.gap+0.6+fp.w;
    if moving{for s in [beside,-beside]{candidates.push(([p[0]+right[0]*s,p[1]+right[1]*s,base],f));}}
    for row in 0..3{for col in [0,1,-1,2,-2,3,-3]{let a=ahead+row as f32*step;let s=col as f32*side;candidates.push(([p[0]+f[0]*a+right[0]*s,p[1]+f[1]*a+right[1]*s,base],f));}}
    for k in 0..3{let a=-(ahead+k as f32*step);candidates.push(([p[0]+f[0]*a,p[1]+f[1]*a,base],f));}
    let mut best=None;let mut rank=3;for(at,dir)in candidates{let ground=crate::spawn::ground_z(g,at[0],at[1],at[2]+2.);if ground.is_some_and(|z|z>base+2.5){continue}let r=ground.map_or(1,|z|if z>=base-2.5{0}else{2});if r>=rank{continue}let z=ground.unwrap_or(base)-fp.bottom+0.08;let b=BoxAt{p:[at[0],at[1],z],f:dir,fp};if obstacles.iter().any(|v|overlap(b,*v,o.gap)){continue}best=Some((b.p,dir));rank=r;if r==0{break}}best
}
pub fn spawn(g:&Game,hash:u64,name:&str)->String{spawn_mode(g,hash,name,false)}
/// The vehicle the last `spawn_mode` made, `0` when it failed (Saved Vehicles restores onto it).
pub static SPAWNED_NOW:AtomicU64=AtomicU64::new(0);

struct Watch{v:u64,pos:[f32;3],until:std::time::Instant}
static WATCH:Mutex<Vec<Watch>>=Mutex::new(Vec::new());

/// The new car's first second is watched (Kerosene's `g_watch`): one that sinks through the ground is put
/// back where it was made, before it lands on something and blows up.
fn watch(v:u64,pos:[f32;3]){
    let mut w=WATCH.lock().unwrap_or_else(|e|e.into_inner());
    w.retain(|x|x.v!=v);
    if w.len()>=16{w.remove(0);}
    w.push(Watch{v,pos,until:std::time::Instant::now()+std::time::Duration::from_secs(1)});
}

/// Runs on the game's script thread (see `scriptthread::on_tick`): only there are the natives safe.
pub fn tick(){
    if WATCH.lock().is_ok_and(|w|w.is_empty()){return}
    let now=std::time::Instant::now();
    let mut sunk=Vec::new();
    {
        let Ok(mut w)=WATCH.lock()else{return};
        w.retain(|x|now<x.until);
        for x in w.iter(){
            if let Some(p)=world_position(x.v)
                && p[2]<x.pos[2]-1.5
            {
                sunk.push((x.v,x.pos));
            }
        }
    }
    for (v,pos) in sunk{
        let at=st::v3(pos);
        let h=st::handle_of(st::game_base(),v);
        native(SET_ENTITY_COORDS,&[h[0],h[1],at[0],at[1],0,1,1,0,(-1f32).to_bits() as u64]);
        native(SET_VEHICLE_ON_GROUND_PROPERLY,&[h[0],h[1],0,0,0]);
        log::action(&format!("vehicle spawn: {v:#x} sank after it was made; put back at ({:.1}, {:.1}, {:.1})",pos[0],pos[1],pos[2]));
        WATCH.lock().unwrap_or_else(|e|e.into_inner()).retain(|x|x.v!=v);
    }
}

pub fn spawn_mode(g:&Game,hash:u64,name:&str,fixed_preset:bool)->String{
    SPAWNED_NOW.store(0,Ordering::Relaxed);
    log::action(&format!("vehicle spawn requested: {hash:016x} ({name})"));
    let Some(model)=crate::spawn::model_by_hash(g,hash)else{
        log::action(&format!("vehicle spawn: {hash:016x} ({name}) is not a model in this build"));
        return format!("{name}: {}",tr("not in this build"));
    };
    if !crate::spawn::ensure_loaded(g,model){
        log::action(&format!("vehicle spawn: model {model:#x} ({hash:016x}) did not stream; nothing was created"));
        return format!("{name}: {}",tr("Model loading timed out"));
    }
    log::action(&format!("vehicle spawn model ready: {hash:016x}"));
    let Ok(ped)=player_ped(g)else{return tr("no player").into()};
    let Some(p)=world_position(ped)else{return tr("no player").into()};
    let Some(rot)=read::<[[f32;4];3]>(ped+0x40)else{return tr("no player").into()};
    let f=[rot[1][0],rot[1][1]];
    let o=*options().lock().unwrap();
    let base=g.base;
    // One round trip for the car you are in and how fast it is going.
    let (current,moving)=st::call(move||{
        let h=st::handle_of(base,ped);
        let Some(v)=native(GET_VEHICLE_PED_IS_IN,&[h[0],h[1],0])else{return(None,false)};
        let speed=native(GET_ENTITY_SPEED,&[v[0],v[1]]).map_or(0.,|r|f32::from_bits(r[0] as u32));
        (crate::vehmods::entity([v[0],v[1]]),speed>3.)
    }).unwrap_or((None,false));
    let moving=moving&&!o.inside;
    // 1. Room first: the ones this spawner made and you are not in go before the new one is made, so the
    // spot is chosen and the car created in a world that already has room for it.
    let mut removed=0;
    {
        let mut cars=crate::spawn::SPAWNED_VEHICLES.lock().unwrap().clone();
        cars.retain(|old|crate::spawn::is_live_vehicle(g,*old));
        let keep=if o.previous{0}else{o.limit.saturating_sub(1)};
        let drop=cars.len().saturating_sub(keep);
        for old in cars.iter().copied().take(drop){
            if Some(old)==current{continue}  // never the car you are sitting in
            crate::spawn::delete_one(g,old);
            removed+=1;
        }
        cars.retain(|v|crate::spawn::is_live_vehicle(g,*v));
        *crate::spawn::SPAWNED_VEHICLES.lock().unwrap()=cars;
    }
    // 2. The car you are in holds still while the new one is made, so it cannot roll into the new spot.
    let held=current.filter(|&v|crate::spawn::is_live_vehicle(g,v));
    if let Some(v)=held{freeze(v,true)}
    // 3. A spot clear of everything there now (your car included), then the vehicle.
    let picked=spot(g,model,p,f,moving,current);
    let Some((at,dir))=picked else{
        if let Some(v)=held{freeze(v,false)}
        log::action(&format!("vehicle spawn: no clear spot near you for {name}; nothing was created"));
        return format!("{}: {name}",tr("No clear spot nearby; move somewhere more open"));
    };
    let heading=(-dir[0]).atan2(dir[1]).to_degrees();
    let attempt=crate::scriptspawn::vehicle_attempt(g,hash,at,heading);
    if let Some(v)=held{freeze(v,false)}
    let found = match attempt {
        crate::scriptspawn::VehicleAttempt::Completed(h) =>
            crate::spawn::vehicles_near(g,[at[0],at[1]],20.)
                .into_iter()
                .find(|v|st::handle_of(base,*v)==h),
        crate::scriptspawn::VehicleAttempt::Unavailable => {
            log::action("vehicle spawn aborted: Kerosene script task unavailable; unsafe raw constructor fallback disabled");
            return format!("{name}: {}",tr("spawn failed (see log)"));
        }
        crate::scriptspawn::VehicleAttempt::StartedWithoutResult => {
            log::action("vehicle spawn pending without a confirmed result; duplicate creation suppressed");
            return format!("{name}: {}",tr("spawn failed (see log)"));
        }
    };
    let Some(v)=found else {
        log::action(&format!("vehicle spawn task completed but its entity handle was not found nearby: {hash:016x}"));
        return format!("{name}: {}",tr("spawn failed (see log)"));
    };
    log::action(&format!("vehicle spawn entity created: {hash:016x}"));
    let h=st::call(move||st::handle_of(base,v)).unwrap_or([0;2]);
    let seat=o.inside;
    if seat{crate::spawn::seat_driver(g,ped,v);}
    let seated=if seat{let mut seated=false;for _ in 0..20{let now=st::call(move||{let h=st::handle_of(base,ped);native(GET_VEHICLE_PED_IS_IN,&[h[0],h[1],0]).map(|r|[r[0],r[1]])}).flatten().unwrap_or([0;2]);seated=now==h;if seated{break}if !crate::nap(std::time::Duration::from_millis(16)){break}}seated}else{false};
    let mut cars=crate::spawn::SPAWNED_VEHICLES.lock().unwrap().clone();
    cars.retain(|v|crate::spawn::is_live_vehicle(g,*v));cars.push(v);*crate::spawn::SPAWNED_VEHICLES.lock().unwrap()=cars;
    crate::spawn::LAST_VEHICLE.store(v,Ordering::Relaxed);crate::vehicle_key::watch_spawn(g.base,v);crate::vehicle_tracker::watch_spawn_mode(g,v,fixed_preset);
    watch(v,at);
    SPAWNED_NOW.store(v,Ordering::Relaxed);
    crate::addons::entity_spawned(1, hash, h);
    log::action(&format!("vehicle spawn completed: {hash:016x} ({name}) at ({:.1}, {:.1}, {:.1}) heading {heading:.1}; {removed} earlier removed; enter={}, {}",at[0],at[1],at[2],o.inside,if seat{if seated{"you're in it"}else{"you didn't get in"}}else{"you stay where you are"}));
    format!("{} {name}",tr("spawned"))
}
