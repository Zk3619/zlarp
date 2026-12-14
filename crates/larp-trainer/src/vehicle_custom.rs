//! Vehicle modifications and frame controllers, Kerosene 0.11 native Rust port.
use crate::{lang::tr, scriptthread::{self as st,native}, vehmods::{self,Entity,PAINT_SLOTS}};
use std::{sync::{Mutex,OnceLock,atomic::{AtomicUsize,Ordering}},time::{Instant,Duration}};
const PRESETS:[(&str,[u8;3]);13]=[("Crimson Red",[200,20,20]),("Blaze Orange",[245,100,15]),("Race Yellow",[245,205,25]),("Lime Green",[110,225,40]),("Racing Green",[15,95,40]),("Electric Cyan",[25,205,235]),("Ultra Blue",[20,75,225]),("Royal Purple",[125,35,200]),("Hot Pink",[245,55,155]),("Pure White",[240,240,240]),("Metallic Silver",[165,170,178]),("Graphite",[48,52,58]),("Midnight Black",[12,12,14])];
const POWERS:[f32;8]=[1.,1.5,2.,3.,5.,10.,25.,50.];
const BOOST:u32=0xcf237743;const NITRO:u32=0x587b20f4;
fn f(v:f32)->u64{v.to_bits() as u64}
fn ent(id:u64,h:Entity,a:&[u64]){native(id,&[h.as_slice(),a].concat());}
fn exists(h:Entity)->bool{h!=[0;2]&&native(0xd1f0e9882bd42914,&h).is_some_and(|v|v[0]&255!=0)}
fn vehicle()->Option<Entity>{let p=native(0x6471f11ff69d8a77,&[])?;native(0xe5d157829f6b52fe,&[p[0],p[1],0]).map(|v|[v[0],v[1]]).filter(|h|exists(*h))}
#[derive(Clone,Copy)]struct Options{rgb:[u8;6],preset:usize,live:bool,power:usize,top:i32}
fn options()->&'static Mutex<Options>{static O:OnceLock<Mutex<Options>>=OnceLock::new();O.get_or_init(||{let mut o=Options{rgb:[200,20,20,12,12,14],preset:0,live:true,power:0,top:0};if let Some(t)=crate::log::beside("vehicle_mods.ini").and_then(|p|crate::remember::read_to_string(p).ok()){for l in t.lines(){if let Some((k,v))=l.split_once('='){match k{"rgb"=>{for(a,b)in o.rgb.iter_mut().zip(v.split(',')){*a=b.parse().unwrap_or(*a)}},"preset"=>o.preset=v.parse::<usize>().unwrap_or(0).min(12),"live"=>o.live=v=="1","power"=>o.power=v.parse::<usize>().unwrap_or(0).min(7),"top"=>o.top=v.parse::<i32>().unwrap_or(0).clamp(0,100),_=>{}}}}}Mutex::new(o)})}
fn save(o:Options){if let Some(p)=crate::log::beside("vehicle_mods.ini"){let rgb=o.rgb.iter().map(u8::to_string).collect::<Vec<_>>().join(",");let _=crate::remember::write(p,format!("rgb={rgb}\npreset={}\nlive={}\npower={}\ntop={}\n",o.preset,o.live as u8,o.power,o.top));}}
#[derive(Clone,Copy)]struct Paint{hash:u32,slot:u32,rgb:[i32;3]}
static PAINTS:Mutex<Vec<Paint>>=Mutex::new(Vec::new());static COUNT:AtomicUsize=AtomicUsize::new(0);
#[derive(Default)]struct Runtime{original:Option<(Entity,[Option<u32>;4])>,checks:Vec<(Entity,u32,u32,Instant)>,notice:Option<String>,nitro:Entity,fitted:bool,capacity:bool,fit_at:Option<Instant>,next:Option<Instant>,power_car:Entity,last_power:usize,last_top:i32}
static RUN:Mutex<Runtime>=Mutex::new(Runtime{original:None,checks:Vec::new(),notice:None,nitro:[0;2],fitted:false,capacity:false,fit_at:None,next:None,power_car:[0;2],last_power:0,last_top:0});
// Resolve a small catalog batch per script tick; never perform thousands of native calls in one frame.
pub fn load_paints()->bool{if COUNT.load(Ordering::Acquire)>0{return true}let Some(items)=vehmods::catalog()else{return false};let ids:Vec<_>=items.iter().filter(|i|i.paint).take(65536).map(|i|i.hash).collect();let mut paints=Vec::new();for chunk in ids.chunks(24){let ids=chunk.to_vec();paints.extend(st::call(move||{let mut out=Vec::new();for hash in ids{let mut rgb=[0i32;3];if native(0xcc9674c536710c5c,&[hash as u64,&raw mut rgb[0] as u64,&raw mut rgb[1] as u64,&raw mut rgb[2] as u64]).is_none_or(|v|v[0]&255==0){continue}let slot=native(0xac7e989ca0303b7a,&[hash as u64]).map_or(0,|v|v[0] as u32);if PAINT_SLOTS.contains(&slot){out.push(Paint{hash,slot,rgb:rgb.map(|c|c.clamp(0,255))});}}out}).unwrap_or_default());}let count=paints.len();if count>0{*PAINTS.lock().unwrap()=paints;COUNT.store(count,Ordering::Release)}count>0}
fn paint(h:Entity,primary:bool,secondary:bool)->String{let o=*options().lock().unwrap();let paints=PAINTS.lock().unwrap();let mut r=RUN.lock().unwrap();if r.original.is_none_or(|p|p.0!=h){r.original=Some((h,PAINT_SLOTS.map(|s|vehmods::slot(h,s))));}let mut applied=0;for yes in [true,false]{if (yes&&!primary)||(!yes&&!secondary){continue}let off=if yes{0}else{3};let find=|slot|paints.iter().filter(|p|p.slot==slot).min_by_key(|p|(0..3).map(|i|{let d=i64::from(p.rgb[i])-o.rgb[off+i] as i64;d*d}).sum::<i64>()).copied();let best=if yes{find(PAINT_SLOTS[0])}else{find(PAINT_SLOTS[1]).or_else(||find(PAINT_SLOTS[3]))};if let Some(p)=best{if vehmods::put(h,p.slot,p.hash){r.checks.push((h,p.slot,p.hash,Instant::now()+Duration::from_millis(400)));applied+=1}}}tr(if applied==usize::from(primary)+usize::from(secondary){"Paint on"}else if applied>0{"Paint on (no matching paint for the other colour)"}else{"No paint in the game's catalog for that slot"}).into()}
/// How many paints the game's catalog holds, as the Paint page's counter shows it.
pub fn paint_count()->usize{COUNT.load(Ordering::Acquire)}
/// Engine Power and Top Speed as this profile has them, for the stop log: both are written to the car every tick,
/// and both read as "no speed at all" when written as zero (see `tick`).
pub fn power_top()->(usize,i32){let o=*options().lock().unwrap();(o.power,o.top)}
/// The multiplier behind an Engine Power step, for the stop log.
pub fn power_multiplier(i:usize)->f32{POWERS[i.min(7)]}
/// Every paint in the game's catalog: (slot, item hash, RGB). Sorted by slot, then by the colour's name, so the list
/// reads as a colour chart rather than as a hash dump.
pub fn catalog_paints()->Vec<(u32,u32,[i32;3])>{
    let paints=PAINTS.lock().unwrap();
    let mut out:Vec<(u32,u32,[i32;3])>=paints.iter().map(|p|(p.slot,p.hash,p.rgb)).collect();
    let slot_of=|s:u32|PAINT_SLOTS.iter().position(|x|*x==s).unwrap_or(PAINT_SLOTS.len());
    out.sort_by_key(|(slot,_,rgb)|(slot_of(*slot),crate::vehicle_shop::colour_words(rgb[0],rgb[1],rgb[2]),(rgb[0]+rgb[1]+rgb[2])/3));
    out
}
/// Puts one paint of the game's catalog on the car you are in, by its own slot. This is what the Paint page's
/// "Paint Catalog" row opens: it used to answer with a count and nothing else, so the 1025 paints it counted could
/// not be looked at or chosen.
pub fn apply_paint(slot:u32,hash:u32)->String{
    st::call(move||{
        let Some(h)=vehicle()else{return tr("Get in a vehicle first").into()};
        if !vehmods::put(h,slot,hash){return tr("The game did not apply this vehicle modification").into()}
        RUN.lock().unwrap().checks.push((h,slot,hash,Instant::now()+Duration::from_millis(400)));
        tr("Paint on").into()
    }).unwrap_or_else(||tr("Trainer action failed").into())
}
fn release_nitro(r:&mut Runtime){if exists(r.nitro){if r.capacity{ent(0x20040cd6e8318d64,r.nitro,&[f(0.)]);}if r.fitted&&vehmods::slot(r.nitro,BOOST)==Some(NITRO){vehmods::remove(r.nitro,NITRO);}}r.nitro=[0;2];r.fitted=false;r.capacity=false;r.fit_at=None;}
// Top Speed Boost is only ever written as a real boost, once per car (Kerosene `vehicles.cpp:1215`): the game reads a 0
// here as "no speed at all", so writing the stock 0 — which this did on every car you got into, and again on the car you
// left — cut the throttle of a car that had no boost set. Engine power stays per-frame, as Kerosene's is.
fn release_power(r:&mut Runtime){if exists(r.power_car){ent(0xad41e5e73182066b,r.power_car,&[f(1.)]);}r.power_car=[0;2];}
pub fn tick(){let now=Instant::now();let o=*options().lock().unwrap();let mut r=RUN.lock().unwrap();let h=vehicle().unwrap_or([0;2]);
    let checks=std::mem::take(&mut r.checks);for(c,s,item,at)in checks{if now<at{r.checks.push((c,s,item,at));}else if exists(c)&&vehmods::slot(c,s).is_some_and(|v|v!=item){r.notice=Some(tr("The game did not apply this vehicle modification").into());}}
    if h!=r.power_car{release_power(&mut r);r.power_car=h;r.last_top=-1;}if h!=[0;2]{if o.power!=0||r.last_power!=o.power{ent(0xad41e5e73182066b,h,&[f(POWERS[o.power])]);}if o.top!=r.last_top{if o.top>0||r.last_top>0{ent(0x8b353295ca526c73,h,&[f(o.top as f32)]);}r.last_top=o.top;}r.last_power=o.power;}
    if !crate::toggles::is_on(7){if r.nitro!=[0;2]{release_nitro(&mut r)}return}
    if r.next.is_some_and(|t|now<t){return}r.next=Some(now+Duration::from_millis(250));if r.nitro!=h{release_nitro(&mut r);r.nitro=h;}if h==[0;2]{return}
    if native(0xcac43a3df62352dd,&h).is_some_and(|v|v[0]&255==0){if !r.fitted&&!r.capacity&&vehmods::slot(h,BOOST)==Some(0){vehmods::fit(h,NITRO);r.fitted=true;r.fit_at=Some(now);return}if !r.capacity&&r.fit_at.is_none_or(|t|now.duration_since(t)>Duration::from_secs(1)){ent(0x20040cd6e8318d64,h,&[f(100.)]);r.capacity=true;}}
    ent(0xf8608bd96bb7a1e7,h,&[f(1.)]);
}
pub fn worker(){let msg=RUN.lock().unwrap().notice.take();if let Some(msg)=msg{crate::menu::notify(msg)}}
pub fn shutdown(){let mut r=RUN.lock().unwrap();release_nitro(&mut r);release_power(&mut r);r.checks.clear();}
pub fn rows(paint_page:bool)->Vec<(&'static str,String)>{let o=*options().lock().unwrap();if paint_page{let mut rows=vec![("Paint Colour",crate::lang::text(PRESETS[o.preset].0)),("Live Paint",tr(if o.live{"On"}else{"Off"}).into())];for(i,name)in ["Primary Red","Primary Green","Primary Blue","Secondary Red","Secondary Green","Secondary Blue"].into_iter().enumerate(){rows.push((name,o.rgb[i].to_string()))}rows.extend([("Apply Paint",String::new()),("Secondary Same As Primary",String::new()),("Restore Original Paint",String::new()),("Paint Catalog",COUNT.load(Ordering::Acquire).to_string())]);rows}else{vec![("Nitrous",String::new()),("Refill Nitrous",String::new()),("Unlimited nitrous",tr(if crate::toggles::is_on(7){"On"}else{"Off"}).into()),("Police Siren",String::new()),("Engine Power",format!("x{}",POWERS[o.power])),("Top Speed Boost",format!("{}%",o.top)),("Max Performance",String::new()),("Speed Boost",String::new()),("Stop Vehicle",String::new()),("Flip Upright",String::new()),("Fix Tyres",String::new()),("Refuel",String::new()),("Infinite Fuel",tr(if crate::vehicle_fuel::infinite(){"On"}else{"Off"}).into()),("Brake Power",crate::vehicle_brake::label().into())]}}
pub fn paint_rgb()->[u8;3]{let o=*options().lock().unwrap();[o.rgb[0],o.rgb[1],o.rgb[2]]}
/// The six channels as they stand, for the rows that take a typed value.
pub fn paint_rgb_at(secondary:bool)->[u8;3]{let o=*options().lock().unwrap();let at=if secondary{3}else{0};[o.rgb[at],o.rgb[at+1],o.rgb[at+2]]}
/// Three numbers 0-255 (spaces or commas), or `#RRGGBB`: stepping five at a time can't reach a paint that needs 201.
fn parse_rgb(text:&str)->Option<[u8;3]>{
    let t=text.trim().trim_start_matches('#');
    if t.len()==6&&t.chars().all(|c|c.is_ascii_hexdigit()){
        let n=u32::from_str_radix(t,16).ok()?;
        return Some([(n>>16) as u8,(n>>8) as u8,n as u8])
    }
    let mut out=[0u8;3];let mut n=0;
    for part in t.split(|c:char|c==','||c.is_whitespace()).filter(|s|!s.is_empty()){
        if n==3{return None}
        out[n]=part.parse::<i32>().ok()?.clamp(0,255) as u8;
        n+=1;
    }
    (n==3).then_some(out)
}
/// Sets the primary or secondary colour from typed numbers, then puts it on when Live Paint is on.
pub fn set_rgb(secondary:bool,text:&str)->String{
    let Some(rgb)=parse_rgb(text)else{return tr("Type three numbers 0-255, or #RRGGBB").into()};
    let mut o=*options().lock().unwrap();
    let at=if secondary{3}else{0};
    o.rgb[at..at+3].copy_from_slice(&rgb);
    *options().lock().unwrap()=o;
    save(o);
    if !o.live{return tr("Applied").into()}
    if !load_paints(){return tr("The game's paint catalog can't be read on this build").into()}
    st::call(move||{let Some(h)=vehicle()else{return tr("Get in a vehicle first").into()};paint(h,!secondary,secondary)}).unwrap_or_else(||tr("Trainer action failed").into())
}
/// Kerosene's `vehicles.cpp` action switch, by the index the page gave the row.
pub fn action(paint_page:bool,i:usize,step:i32)->String{
    if !paint_page&&i==3{return vehmods::siren()}
    if !paint_page&&i==11{return crate::vehicle_fuel::refuel()}
    if !paint_page&&i==12{return crate::vehicle_fuel::toggle()}
    let mut o=*options().lock().unwrap();if paint_page{match i{0=>{o.preset=(o.preset as i32+step).rem_euclid(13) as usize;o.rgb[..3].copy_from_slice(&PRESETS[o.preset].1)},1=>o.live=!o.live,2..=7=>o.rgb[i-2]=(o.rgb[i-2] as i32+step*5).clamp(0,255) as u8,9=>{let c=[o.rgb[0],o.rgb[1],o.rgb[2]];o.rgb[3..].copy_from_slice(&c)},11=>return if load_paints(){format!("{}: {}",tr("Paint Catalog"),COUNT.load(Ordering::Acquire))}else{tr("The game's paint catalog can't be read on this build").into()},_=>{}}}else{match i{2=>{crate::toggles::toggle(7);return tr("Applied").into()},4=>o.power=(o.power as i32+step).rem_euclid(8) as usize,5=>o.top=(o.top+step*5).clamp(0,100),6=>{o.power=4;o.top=40;if !crate::toggles::is_on(11){crate::toggles::toggle(11);}},_=>{}}}
    *options().lock().unwrap()=o;save(o);
    if paint_page&&matches!(i,1..=7)&&!o.live{return tr("Applied").into()}
    if paint_page&&i!=10&&!load_paints(){return tr("The game's paint catalog can't be read on this build").into()}
    st::call(move||{let Some(h)=vehicle()else{return tr("Get in a vehicle first").into()};if paint_page{if i==10{let old=RUN.lock().unwrap().original.filter(|p|p.0==h);if let Some((_,items))=old{for(s,item)in PAINT_SLOTS.into_iter().zip(items){if let Some(item)=item{vehmods::put(h,s,item);}}return tr("Original paint back on").into()}return tr("This vehicle has no saved original paint").into()}paint(h,i==0||i==8||matches!(i,2..=4),i==8||i==9||matches!(i,5..=7))}else{match i{0=>{let Some(old)=vehmods::slot(h,BOOST)else{return tr("This game build doesn't have the mod item natives").into()};if old>0{vehmods::remove(h,old)}else{vehmods::put(h,BOOST,NITRO);RUN.lock().unwrap().checks.push((h,BOOST,NITRO,Instant::now()+Duration::from_millis(400)));}let mut r=RUN.lock().unwrap();if r.nitro==h{r.fitted=false}},1=>{if native(0xcac43a3df62352dd,&h).is_none_or(|v|v[0]&255==0){return tr("Fit nitrous first").into()}ent(0xf8608bd96bb7a1e7,h,&[f(1.)]);},3=>return String::new(),6=>{ent(0x562e51a9867eed7d,h,&[]);ent(0x74b9ab107423a466,h,&[f(1000.)]);ent(0x0d73985faa33551b,h,&[f(1000.)]);ent(0x1c4136b3954d6e71,h,&[f(1000.)]);ent(0x116ea2f58a73cb9f,h,&[f(0.)]);},7=>{let speed=native(0x5acc207e04945aef,&h).map_or(0.,|v|f32::from_bits(v[0] as u32));ent(0x60ed09180606d50b,h,&[f(speed+15.),0]);},8=>ent(0x60ed09180606d50b,h,&[f(0.),0]),9=>{let r=native(0x3cd34b701f635079,&[h[0],h[1],2]).map_or([0.;3],|r|st::to_v3(&r));ent(0x0121bbe16337ceb2,h,&[f(0.),f(0.),f(r[2]),2,1]);},10=>{for tyre in 0..8{ent(0xe96df8fd94b93678,h,&[tyre]);}},_=>{}}tr("Applied").into()}}).unwrap_or_else(||tr("Trainer action failed").into())
}
