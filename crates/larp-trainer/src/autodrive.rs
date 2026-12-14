//! Kerosene 0.11 driving tasks and recovery, owned entirely by Rust.
use crate::{lang::tr,locate::Game,scriptthread::{self as st,native,to_v3,v3}};
use std::{sync::{Mutex,OnceLock,atomic::Ordering},time::{Duration,Instant}};
type Entity=[u64;2];
const STYLES:[(&str,u64,f32,bool);4]=[("Calm (obeys traffic)",786603,0.,true),("Fast (avoids traffic)",786468,0.5,true),("Aggressive (rushed)",1074528293|256|512|2097152,1.,true),("Off-Road (shortest way)",786468|256|512|2097152|4194304,1.,false)];
fn f(v:f32)->u64{v.to_bits() as u64}
fn exists(h:Entity)->bool{h!=[0;2]&&native(0xd1f0e9882bd42914,&h).is_some_and(|r|r[0]&255!=0)}
fn ent(id:u64,h:Entity,a:&[u64]){native(id,&[h.as_slice(),a].concat());}
fn coords(h:Entity)->[f32;3]{native(0x6c660bb25792a0f9,&[h[0],h[1],1]).map_or([0.;3],|r|to_v3(&r))}
fn distance(a:[f32;3],b:[f32;3])->f32{(a[0]-b[0]).hypot(a[1]-b[1])}
fn waypoint()->Option<[f32;3]>{native(0x3954a11bdfd4e440,&[]).filter(|r|r[0]&255!=0)?;native(0x3c0878c4d64cf2f8,&[]).map(|r|to_v3(&r)).filter(|p|p.iter().all(|v|v.is_finite()))}
#[derive(Clone,Copy,Default,PartialEq)]enum Kind{#[default]Car,Boat,Heli,Plane}
#[derive(Clone,Copy,Default,PartialEq)]enum Phase{#[default]Off,Driving,Reversing,Stopping,Landing}
#[derive(Clone,Copy,Default,PartialEq)]enum Target{#[default]Waypoint,Fixed,Wander,Follow(Entity)}
#[derive(Clone,Copy)]struct Options{speed:i32,style:usize}
fn options()->&'static Mutex<Options>{static O:OnceLock<Mutex<Options>>=OnceLock::new();O.get_or_init(||{let mut o=Options{speed:90,style:0};if let Some(t)=crate::log::beside("autodrive.ini").and_then(|p|crate::remember::read_to_string(p).ok()){for l in t.lines(){if let Some((k,v))=l.split_once('='){match k{"speed"=>o.speed=v.parse().unwrap_or(90).clamp(30,200),"style"=>o.style=v.parse::<usize>().unwrap_or(0).min(3),_=>{}}}}}Mutex::new(o)})}
#[derive(Default)]struct Runtime{ped:Entity,car:Entity,kind:Kind,phase:Phase,target:Target,label:String,wp:[f32;3],dest:[f32;3],slow:bool,since:Option<Instant>,next:Option<Instant>,still:Option<Instant>,until:Option<Instant>,retries:u8,notice:Option<String>,changed:bool}
static RUN:Mutex<Runtime>=Mutex::new(Runtime{ped:[0;2],car:[0;2],kind:Kind::Car,phase:Phase::Off,target:Target::Waypoint,label:String::new(),wp:[0.;3],dest:[0.;3],slow:false,since:None,next:None,still:None,until:None,retries:0,notice:None,changed:false});
static OBSTACLES:Mutex<Vec<(Entity,[f32;3])>>=Mutex::new(Vec::new());
fn kind(model:u64)->Kind{static TYPES:OnceLock<std::collections::HashMap<u64,Kind>>=OnceLock::new();*TYPES.get_or_init(||include_str!("../data/vehicles.txt").lines().filter_map(|l|{let mut c=l.split_whitespace();let h=u64::from_str_radix(c.next()?,16).ok()?;Some((h,if l.contains("category=Helicopters"){Kind::Heli}else if l.contains("category=Planes"){Kind::Plane}else if l.contains("category=Boats"){Kind::Boat}else{Kind::Car}))}).collect()).get(&model).unwrap_or(&Kind::Car)}
fn road(wp:[f32;3],z:f32)->[f32;3]{
    #[repr(align(16))]struct Out([f32;8]);let mut best=wp;let mut d=120.;
    for z in [wp[2],z]{let p=v3([wp[0],wp[1],z]);let mut pos=Out([0.;8]);let mut hdg=Out([0.;8]);if native(0x34dbccabdc3002b3,&[p[0],p[1],pos.0.as_mut_ptr() as u64,hdg.0.as_mut_ptr() as u64,1,f(3.),0]).is_some_and(|r|r[0]&255!=0){let p=[pos.0[0],pos.0[1],pos.0[2]];let n=distance(wp,p);if p.iter().all(|v|v.is_finite())&&n<d{d=n;best=p;}}}best
}
fn speed(r:&Runtime,o:Options)->f32{let s=if r.kind==Kind::Plane{o.speed.max(250)}else if r.slow{o.speed.min(40)}else{o.speed};s as f32/3.6}
fn give_task(r:&Runtime,o:Options,land:bool){
    let p=r.ped;let h=r.car;let s=STYLES[o.style];let speed=if land{10.}else{speed(r,o)};let mut dest=r.dest;if r.kind==Kind::Plane{dest[2]+=150.}let v=v3(dest);
    ent(0xfbd03a3c4e6a0057,p,&[f(1.)]);ent(0x35efb1c358ce09f7,p,&[f(s.2)]);
    if r.kind!=Kind::Car{ent(0x3465d18749b305eb,h,&[1,1,0]);}
    let prefix=[p[0],p[1],h[0],h[1]];
    let (id,args)=if r.target==Target::Wander{(0x62cc82ffb7febd6a,vec![f(speed),s.1,0])}else{match r.kind{
        Kind::Car=>(0x9a6288581d5d55d0,vec![v[0],v[1],f(speed),1,0,s.1,f(7.5),f(-1.)]),
        Kind::Boat=>(0xed8319c0ea379fec,vec![0,0,0,0,v[0],v[1],4,f(speed),s.1,f(7.5),0]),
        Kind::Heli=>(0x785d414b252fd61e,vec![0,0,0,0,v[0],v[1],if land{20}else{4},f(speed),f(if land{10.}else{20.}),f(-1.),if land{0}else{150},f(if land{0.}else{40.}),0,0,0,0,0]),
        Kind::Plane=>(0xab17c477dc8fc32e,vec![0,0,0,0,v[0],v[1],4,f(speed),f(50.),f(-1.),300,0,0,0,0]),
    }};
    native(id,&[prefix.as_slice(),args.as_slice()].concat());
    if r.kind==Kind::Car{ent(0x827750982531e41c,p,&[s.1]);ent(0x82ce26f7a3647b42,p,&[f(speed)]);}
}
fn set_target(r:&mut Runtime,o:Options,to:[f32;3]){r.wp=to;r.dest=if r.kind==Kind::Car&&STYLES[o.style].3{road(to,coords(r.car)[2])}else{to};r.slow=false;}
fn end(r:&mut Runtime,why:&'static str){if r.phase!=Phase::Off&&exists(r.ped){ent(0xe9500d321e10c3ed,r.ped,&[0,0]);}r.phase=Phase::Off;crate::car::AUTOPILOT.store(false,Ordering::Release);if !why.is_empty(){r.notice=Some(tr(why).into());}}
fn begin(target:Target,to:[f32;3],label:String)->String{
    let o=*options().lock().unwrap();let mut r=RUN.lock().unwrap();let Some(p)=native(0x6471f11ff69d8a77,&[])else{return tr("No player character right now").into()};let p=[p[0],p[1]];
    let Some(h)=native(0xe5d157829f6b52fe,&[p[0],p[1],0]).map(|r|[r[0],r[1]]).filter(|h|exists(*h))else{return tr("Get in the driver's seat first").into()};
    if native(0x8f49ac9944bf22dd,&[h[0],h[1],u32::MAX as u64]).is_none_or(|d|[d[0],d[1]]!=p){return tr("Get in the driver's seat first").into()}
    let k=kind(native(0x6def2c9a2589560c,&h).map_or(0,|r|r[0]));
    if target==Target::Wander&&k!=Kind::Car{return tr("Cruise Around works in cars only").into()}
    if matches!(target,Target::Fixed|Target::Waypoint)&&distance(coords(h),to)<if matches!(k,Kind::Heli|Kind::Plane){60.}else{15.}{return tr("You're already there").into()}
    let task=if target==Target::Wander{0x62cc82ffb7febd6a}else{match k{Kind::Car=>0x9a6288581d5d55d0,Kind::Boat=>0xed8319c0ea379fec,Kind::Heli=>0x785d414b252fd61e,Kind::Plane=>0xab17c477dc8fc32e}};if !st::has_native(task){return tr("Auto Drive is unavailable on this game build").into()}
    end(&mut r,"");*r=Runtime{ped:p,car:h,kind:k,target,label,since:Some(Instant::now()),phase:Phase::Driving,..Default::default()};set_target(&mut r,o,to);give_task(&r,o,false);crate::car::AUTOPILOT.store(true,Ordering::Release);tr("Auto Drive started; a driving key takes over").into()
}
pub fn fixed(to:[f32;3],label:String)->String{st::call(move||begin(Target::Fixed,to,label)).unwrap_or_else(||tr("Trainer action failed").into())}
pub fn action(g:Game,i:usize,step:i32)->String{
    if i>=4{let mut o=options().lock().unwrap();match i{4=>o.speed=(o.speed+step*10).clamp(30,200),5=>o.style=(o.style as i32+step).rem_euclid(4) as usize,_=>return String::new()}let ok=crate::log::beside("autodrive.ini").is_some_and(|p|crate::remember::write(p,format!("speed={}\nstyle={}\n",o.speed,o.style)).is_ok());drop(o);RUN.lock().unwrap().changed=true;return tr(if ok{"Applied"}else{"Failed to save settings"}).into()}
    let follow=if i==3{crate::appearance::selected(g).map(|(_,h)|h)}else{None};
    st::call(move||match i{1=>{end(&mut RUN.lock().unwrap(),"");tr("Auto Drive stopped").into()},2=>begin(Target::Wander,[0.;3],String::new()),3=>follow.filter(|h|exists(*h)).map_or_else(||tr("Select a ped in NPC Inspector first").into(),|h|begin(Target::Follow(h),coords(h),tr("Selected Ped").into())),_=>waypoint().map_or_else(||tr("No waypoint set: put one on the map first").into(),|p|begin(Target::Waypoint,p,String::new()))}).unwrap_or_else(||tr("Trainer action failed").into())
}
pub fn toggle(g:Game)->String{let i=if crate::car::AUTOPILOT.load(Ordering::Acquire){1}else{0};action(g,i,1)}
pub fn rows()->Vec<(&'static str,String)>{let o=*options().lock().unwrap();let r=RUN.lock().unwrap();vec![("Drive to Waypoint",tr(if r.phase!=Phase::Off{"On"}else{"Off"}).into()),("Stop Auto Drive",String::new()),("Cruise Around",String::new()),("Follow Selected Ped",r.label.clone()),("Cruise Speed",format!("{} km/h",o.speed)),("Driving Style",tr(STYLES[o.style].0).into())]}
fn drive_key()->bool{[0x57,0x41,0x53,0x44,0x20,0x26,0x28,0x25,0x27].iter().any(|k|crate::pressed(*k))||crate::input::pad().is_some_and(|p|p.lx.unsigned_abs()>16000||p.ly.unsigned_abs()>16000||p.lt>60||p.rt>60)}
fn offset(h:Entity,forward:f32)->[f32;3]{let v=v3([0.,forward,0.]);native(0x4f1ed7b7e7660cd7,&[h[0],h[1],v[0],v[1]]).map_or(coords(h),|r|to_v3(&r))}
fn blocked(h:Entity,forward:f32)->bool{let p=offset(h,forward);OBSTACLES.lock().unwrap().iter().any(|(o,at)|*o!=h&&distance(*at,p)<4.5&&(at[2]-p[2]).abs()<4.)}
fn arrive(r:&mut Runtime,o:Options,now:Instant){match r.kind{Kind::Heli=>{give_task(r,o,true);r.phase=Phase::Landing;r.until=Some(now+Duration::from_secs(40));r.notice=Some(tr("Auto Drive: landing").into());},Kind::Plane=>end(r,"Auto Drive: you're there: take the controls"),_=>{ent(0xe9500d321e10c3ed,r.ped,&[0,0]);r.phase=Phase::Stopping;r.until=Some(now+Duration::from_secs(4));}}}
pub fn tick(){
    let o=*options().lock().unwrap();let mut r=RUN.lock().unwrap();if r.phase==Phase::Off{return}let now=Instant::now();
    if crate::game_focused()&&!crate::menu::is_open()&&r.since.is_some_and(|t|now.duration_since(t).as_secs_f32()>1.)&&drive_key(){end(&mut r,"Auto Drive off: you're driving");return}
    if r.next.is_some_and(|t|now<t){return}r.next=Some(now+Duration::from_millis(if matches!(r.phase,Phase::Driving|Phase::Landing){250}else{100}));
    let current=native(0x6471f11ff69d8a77,&[]).map(|r|[r[0],r[1]]);
    if current!=Some(r.ped)||!exists(r.ped)||native(0x7736afc7cce82124,&[r.ped[0],r.ped[1],1]).is_none_or(|r|r[0]&255!=0){end(&mut r,"");return}
    if !exists(r.car)||native(0x8f49ac9944bf22dd,&[r.car[0],r.car[1],u32::MAX as u64]).is_none_or(|p|[p[0],p[1]]!=r.ped)||crate::toggles::is_on(crate::toggles::NOCLIP){end(&mut r,"Auto Drive off: you left the driver's seat");return}
    let speed_now=native(0x5acc207e04945aef,&r.car).map_or(0.,|v|f32::from_bits(v[0] as u32));let expired=r.until.is_some_and(|at|now>=at);
    match r.phase{
        Phase::Stopping=>{crate::motion::WRITER_TAG.store(2,std::sync::atomic::Ordering::Relaxed);ent(0x60ed09180606d50b,r.car,&[f(if speed_now<1.||expired{0.}else{speed_now*0.75}),0]);if speed_now<1.||expired{let label=r.label.clone();end(&mut r,"Auto Drive: you've arrived");if !label.is_empty(){r.notice=Some(format!("{}: {label}",tr("Auto Drive: you've arrived")));}}return},
        Phase::Landing=>{if expired||(native(0x5f709c16f2c4a451,&[r.car[0],r.car[1],1]).is_some_and(|v|f32::from_bits(v[0] as u32)<2.)&&speed_now<1.){end(&mut r,"Auto Drive: you've arrived")}return},
        Phase::Reversing=>{if !expired&&!blocked(r.car,-5.5){ent(0x60ed09180606d50b,r.car,&[f(-4.),0]);}else{ent(0x60ed09180606d50b,r.car,&[f(0.),0]);r.phase=Phase::Driving;r.still=None;give_task(&r,o,false);}return},_=>{}
    }
    let at=coords(r.car);let air=matches!(r.kind,Kind::Heli|Kind::Plane);
    if r.changed{r.changed=false;let to=r.wp;set_target(&mut r,o,to);give_task(&r,o,false);}
    if r.target==Target::Waypoint{match waypoint(){Some(wp)=>{if distance(wp,r.wp)>25.{set_target(&mut r,o,wp);r.retries=0;r.still=None;give_task(&r,o,false);r.notice=Some(tr("Auto Drive: new waypoint").into());return}},None=>{if distance(at,r.dest).min(distance(at,r.wp))<80.{arrive(&mut r,o,now)}else{end(&mut r,"Auto Drive off: the waypoint was removed")}return}}}
    if let Target::Follow(h)=r.target{if !exists(h){end(&mut r,"That ped is gone");return}let to=coords(h);if distance(to,r.wp)>10.{set_target(&mut r,o,to);give_task(&r,o,false);}if distance(at,to)<20.{ent(0x82ce26f7a3647b42,r.ped,&[f(0.)]);r.still=None;return}else{ent(0x82ce26f7a3647b42,r.ped,&[f(speed(&r,o))]);}}
    else if r.target!=Target::Wander{let left=distance(at,r.dest).min(distance(at,r.wp));if left<if air{60.}else{15.}{arrive(&mut r,o,now);return}if !air&&!r.slow&&left<80.&&o.speed>40{r.slow=true;ent(0x82ce26f7a3647b42,r.ped,&[f(speed(&r,o))]);}}
    if speed_now<0.5{let ahead=!air&&blocked(r.car,6.5);let since=*r.still.get_or_insert(now);let wait=if air{16.}else if ahead{45.}else if o.style==0{25.}else{8.};if now.duration_since(since).as_secs_f32()>wait{r.retries+=1;if r.retries>5{end(&mut r,"Auto Drive off: the car isn't moving (no road route?)");return}if air||ahead||blocked(r.car,-6.5)||r.kind==Kind::Boat{r.still=Some(now);give_task(&r,o,false);}else{ent(0xe9500d321e10c3ed,r.ped,&[0,0]);r.phase=Phase::Reversing;r.until=Some(now+Duration::from_millis(1500));}}}else{r.still=None;if speed_now>5.{r.retries=0}}
}
pub fn worker(g:Game){
    let (on,notice)={let mut r=RUN.lock().unwrap();(r.phase!=Phase::Off,r.notice.take())};if let Some(s)=notice{crate::menu::notify(s)}if !on{return}
    static NEXT:Mutex<Option<Instant>>=Mutex::new(None);let mut next=NEXT.lock().unwrap();let now=Instant::now();if next.is_some_and(|t|now<t){return}*next=Some(now+Duration::from_millis(250));drop(next);
    let Some(at)=crate::game::player_ped(&g).ok().and_then(crate::game::world_position)else{return};let list:Vec<_>=crate::world::pool(&g,2).into_iter().filter(|p|crate::game::world_position(*p).is_some_and(|pos|distance(pos,at)<40.&&(pos[2]-at[2]).abs()<15.)).take(48).collect();let mut out=Vec::new();for chunk in list.chunks(16){let rows:Vec<_>=chunk.iter().filter_map(|&p|crate::game::world_position(p).map(|at|(p,at))).collect();out.extend(st::call(move||rows.into_iter().map(|(p,at)|(st::handle_of(g.base,p),at)).collect::<Vec<_>>()).unwrap_or_default());}*OBSTACLES.lock().unwrap()=out;
}
pub fn shutdown(){st::call(||end(&mut RUN.lock().unwrap(),""));}
