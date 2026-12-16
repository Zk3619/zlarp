//! Body control and persistent story-character recovery, ported from Kerosene 0.11.
use crate::{log, lang::tr, locate::Game, scriptthread::{self as st, PLAYER_PED_ID, native}};
use std::{collections::BTreeMap, sync::{Mutex, Once, atomic::{AtomicBool,AtomicI32,Ordering}}, time::{Duration,Instant}};
type Ped=[u64;2];
const EXISTS:u64=0xD1F0E9882BD42914;
const DEAD:u64=0x7736AFC7CCE82124;
const HUMAN:u64=0x566D8862467FF9E2;
const LEADS:[u32;2]=[0x072b3ff4,0xd058819f];
/// The lead Match Body swapped you away from (0 Jason, 1 Lucia; -1 none), Kerosene 0.12.0. Kept in state.ini across
/// runs so a save made after an automatic swap can be swapped back; cleared when you're that lead again.
static SWAPPED_FROM:AtomicI32=AtomicI32::new(-1);
#[derive(Clone,Default)]
struct Original { ped:Ped, character:u32, model:u64, spawned:Option<Ped> }
static ORIGINAL:Mutex<Option<Original>>=Mutex::new(None);
static CHANGING:AtomicBool=AtomicBool::new(false);
pub static PHONE_GUARD:AtomicBool=AtomicBool::new(true);
struct Changing;
impl Changing {fn begin()->Option<Self>{CHANGING.compare_exchange(false,true,Ordering::AcqRel,Ordering::Relaxed).ok().map(|_|Self)}}
impl Drop for Changing {fn drop(&mut self){CHANGING.store(false,Ordering::Release);}}
fn yes(id:u64,a:&[u64])->bool {native(id,a).is_some_and(|r|r[0]&255!=0)}
fn me()->Option<Ped>{native(PLAYER_PED_ID,&[]).map(|r|[r[0],r[1]]).filter(|p|p[0]!=0)}
pub(crate) fn exists(p:Ped)->bool{p[0]!=0&&yes(EXISTS,&p)}
/// Whether the ped is dead or dying (`IS_PED_DEAD_OR_DYING`).
pub(crate) fn dead(p:Ped)->bool{p[0]!=0&&yes(DEAD,&[p[0],p[1],1])}
/// The story character remembered for you (`state.ini` `original_char`), 0 when unknown.
pub fn original_character()->u32{load();values().get("original_char").and_then(|s|u32::from_str_radix(s,16).ok()).unwrap_or(0)}
/// The lead a restore should end on: the one Match Body swapped you away from, else the one you play.
pub fn home_lead()->Option<i32>{swapped_from().or_else(lead_now)}
pub(crate) fn character(p:Ped)->u32 {
    native(0xC2AFEF69CD5E1C47,&p).filter(|r|r[0]!=0).and_then(|pc|native(0xE14D40F7F7B2B95D,&[pc[0],pc[1]])).map_or(0,|r|r[0]as u32)
}
pub(crate) fn busy(p:Ped)->Option<&'static str>{
    if yes(0xAD6886E212DF34E0,&[])||yes(0xDDDB538E4C474272,&[]){Some(tr("a switch is already going on"))}
    else if yes(0x5729033625EDA6F2,&[])||yes(0x20D007B80AB8D37F,&[]){Some(tr("not during a cutscene"))}
    else if crate::spawn::MISSION_GPS_SLOTS.iter().any(|s|yes(0xA62271C0366ECBA9,&[*s])){Some(tr("not during a mission"))}
    else if native(0xE5D157829F6B52FE,&[p[0],p[1],0]).is_some_and(|r|r[0]!=0){Some(tr("get out of the car first"))}else{None}
}
fn check()->Result<Ped,String>{st::call(||{let p=me().ok_or_else(||tr("no player").to_string())?;if let Some(why)=busy(p){Err(why.into())}else{Ok(p)}}).unwrap_or_else(||Err(tr("script thread not ready").into()))}
fn hide(p:Ped,h:bool){if !exists(p){return}for(id,tail)in[(0x37B27ED0E86B4B03,vec![(!h).into()]),(0xF6BAC47309907DF6,vec![(!h).into(),(!h).into(),0]),(0x294E68AB82610485,vec![h.into()]),(0x3BD903475A3C78C9,vec![h.into()])]{native(id,&[&p[..],&tail].concat());}}
fn position(p:Ped)->Option<([u64;2],u64)>{let w=native(0x6C660BB25792A0F9,&[p[0],p[1],1])?;Some(([w[0],w[1]],native(0x91D0AAF83DCF226A,&p)?[0]))}
fn place(p:Ped,at:([u64;2],u64)){native(st::SET_ENTITY_COORDS,&[p[0],p[1],at.0[0],at.0[1],0,1,1,0,(-1f32).to_bits()as u64]);native(0xBA3B9AE430D463F9,&[p[0],p[1],at.1]);}
fn take_control(p:Ped,fresh:bool)->bool {
    if st::call(move||{if !exists(p){return false}let Some(player)=native(0x26A8372BB81C7A4F,&[])else{return false};native(0x0AB768C90340657C,&[player[0],p[0],p[1],fresh.into(),0,0]).is_some()})!=Some(true){return false}
    for _ in 0..30 {if st::call(move||me()==Some(p))==Some(true){return true}if !crate::nap(Duration::from_millis(50)){break}}
    st::call(move||me()==Some(p))==Some(true)
}
pub(crate) fn session()->String {
    // Creation time survives DLL hot reload but not a new process (PID alone can be reused).
    unsafe extern "system" {fn GetCurrentProcess()->isize;fn GetProcessTimes(p:isize,c:*mut u64,e:*mut u64,k:*mut u64,u:*mut u64)->i32;}
    let(mut c,mut e,mut k,mut u)=(0,0,0,0);unsafe{GetProcessTimes(GetCurrentProcess(),&mut c,&mut e,&mut k,&mut u);}
    format!("{}:{c:016X}",std::process::id())
}
fn values()->BTreeMap<String,String>{crate::log::beside("state.ini").and_then(|p|std::fs::read_to_string(p).ok()).unwrap_or_default().lines().filter_map(|l|l.split_once('=')).map(|(k,v)|(k.trim().into(),v.trim().into())).collect()}
fn persist(){let o=ORIGINAL.lock().unwrap().clone();let mut v=values();v.insert("away".into(),if o.is_some(){"1"}else{"0"}.into());v.insert("original_session".into(),session());for(k,x)in[("original_ped",o.as_ref().map_or(String::new(),|o|format!("{:016X}:{:016X}",o.ped[0],o.ped[1]))),("original_char",o.as_ref().map_or(String::new(),|o|format!("{:08X}",o.character))),("original_model",o.as_ref().map_or(String::new(),|o|format!("{:016X}",o.model))),("spawned_body",o.as_ref().and_then(|o|o.spawned).map_or(String::new(),|h|format!("{:016X}:{:016X}",h[0],h[1]))),("swapped_from",match SWAPPED_FROM.load(Ordering::Relaxed){0=>"0".into(),1=>"1".into(),_=>String::new()})]{v.insert(k.into(),x);}if let Some(p)=crate::log::beside("state.ini"){if let Err(e)=std::fs::write(p,v.into_iter().map(|(k,v)|format!("{k}={v}\n")).collect::<String>()){log!("swap state: {e}");}}}
fn parse_ped(s:&str)->Option<Ped>{let(a,b)=s.split_once(':')?;Some([u64::from_str_radix(a,16).ok()?,u64::from_str_radix(b,16).ok()?])}
fn load(){static ONCE:Once=Once::new();ONCE.call_once(||{
    if let Some(text)=crate::log::beside("body_control.ini").and_then(|p|crate::remember::read_to_string(p).ok()){for l in text.lines(){if let Some((k,v))=l.split_once('='){let flag=match k{"phone_guard"=>&PHONE_GUARD,"fight_like_player"=>&crate::asplayer::ENABLED,"copy_flags"=>&crate::asplayer::COPY_FLAGS,_=>continue};flag.store(v=="1",Ordering::Relaxed);}}}
    let v=values();if let Some(s)=v.get("swapped_from"){SWAPPED_FROM.store(match s.as_str(){"0"=>0,"1"=>1,_=>-1},Ordering::Relaxed);}if v.get("away").is_none_or(|s|s!="1"){return}let same=v.get("original_session")==Some(&session());let ch=v.get("original_char").and_then(|s|u32::from_str_radix(s,16).ok()).unwrap_or(0);if !same&&ch==0{return}let ped=if same{v.get("original_ped").and_then(|s|parse_ped(s)).unwrap_or([0,0])}else{[0,0]};*ORIGINAL.lock().unwrap()=Some(Original{ped,character:ch,model:v.get("original_model").and_then(|s|u64::from_str_radix(s,16).ok()).unwrap_or(0),spawned:if same{v.get("spawned_body").and_then(|s|parse_ped(s))}else{None}});});}
pub fn is_borrowed()->bool{ORIGINAL.lock().unwrap().is_some()}
fn bring_story(ch:u32)->Option<Ped>{
    let pc=st::call(move||native(0xCFF4391AEED220A9,&[ch as u64]).filter(|r|r[0]!=0).or_else(||native(0x9A7C26AEB0891C98,&[ch as u64])).map(|r|[r[0],r[1]]))??;
    if st::call(move||yes(0x6ECCAA0C7FF20C03,&pc))!=Some(true){return None}
    st::call(move||{if yes(0x59F8BD2814674C73,&pc){native(0x687EADEAB6573D32,&pc);}});
    for phase in 0..2 {
        if phase==1 {st::call(move||{native(0x093C2D7884DFB077,&pc);});for _ in 0..40{let gone=st::call(move||native(0x9351E011CE38F58E,&pc).is_none_or(|r|!exists([r[0],r[1]])))==Some(true);if gone{break}if !crate::nap(Duration::from_millis(50)){return None}}}
        st::call(move||{native(0x88668B8DF3523C56,&pc);});
        for _ in 0..if phase==0{100}else{120}{if let Some(p)=st::call(move||native(0x9351E011CE38F58E,&pc).map(|r|[r[0],r[1]]).filter(|p|exists(*p)&&!yes(DEAD,&[p[0],p[1],1]))).flatten(){return Some(p)}if !crate::nap(Duration::from_millis(50)){return None}}
    }None
}
fn refused(p:Ped,from:Ped)->Option<&'static str>{
    if !exists(p){Some("That ped is gone")}else if p==from||yes(0x73934974EDACB3CB,&p){Some("That's you")}
    else if yes(DEAD,&[p[0],p[1],1]){Some("That ped is dead")}
    else if !yes(HUMAN,&p){Some("Animals can't be taken over: become one in Spawner > Ped Spawner > Animals")}
    else if crate::people::guards().contains(&p){Some("That's one of your bodyguards")}
    else if character(p)!=0{Some("Story characters can't be taken over")}
    else if native(0xE5D157829F6B52FE,&[p[0],p[1],0]).is_some_and(|r|r[0]!=0){Some("That ped is in a vehicle")}
    else if native(0x492847A4521D779D,&p).is_none_or(|r|!(1..=5).contains(&(r[0]as u32)))&&crate::people::last_spawned()!=Some(p){Some("That ped belongs to a scene: use Copy Nearest NPC instead")}
    else{None}
}
fn enter(g:Game,p:Ped,spawned:bool)->String{
    load();let Some(_changing)=Changing::begin()else{return tr("a switch is already going on").into()};
    if is_borrowed(){return tr("go back to yourself first").into()}
    let from=match check(){Ok(p)=>p,Err(e)=>return e};
    if !spawned&&let Some(why)=st::call(move||refused(p,from)).flatten(){return tr(why).into()}
    let Some((ch,at))=st::call(move||Some((character(from),position(from)?))).flatten()else{return tr("no player").into()};
    let model=crate::appearance::player(g).map_or(0,|v|v.0);
    let snapshot=crate::asplayer::capture(from);
    if !spawned{crate::asplayer::keep(p);}
    if !take_control(p,spawned){if !spawned{crate::asplayer::release(p);}return tr("the game did not switch").into()}
    *ORIGINAL.lock().unwrap()=Some(Original{ped:from,character:ch,model,spawned:spawned.then_some(p)});persist();
    // Only move after control settled. Moving and taking over in one frame is unsafe in this build.
    crate::nap(Duration::from_millis(150));st::call(move||{place(p,at);hide(from,true);hide(p,false);});
    crate::asplayer::apply(g,p,snapshot,!spawned);
    tr("you are them now (Back to yourself to return)").into()
}
pub fn play_selected(g:Game,p:Ped)->String{
    crate::failsafe::before_change(g, "a model change");enter(g,p,false)}
pub fn play_nearest(g:&Game)->String {
    crate::failsafe::before_change(*g, "Play as Nearest NPC");
    if is_borrowed(){return tr("go back to yourself first").into()}
    let Some((_,from))=crate::appearance::player(*g)else{return tr("no player").into()};
    let Ok(e)=crate::game::player_ped(g)else{return tr("no player").into()};let Some(at)=crate::game::world_position(e)else{return tr("no player").into()};
    let mut near=crate::people::peds_near(g,e,at,10.);near.sort_by(|a,b|{let d=|e|crate::game::world_position(e).map_or(f32::MAX,|p|(p[0]-at[0]).hypot(p[1]-at[1]));d(*a).total_cmp(&d(*b))});let base=g.base;
    let p=st::call(move||near.into_iter().map(|e|st::handle_of(base,e)).find(|p|refused(*p,from).is_none())).flatten();
    p.map_or_else(||tr("nobody within 10 m").into(),|p|enter(*g,p,false))
}
pub fn play_as(g:&Game,key:u64,name:&str)->String{
    crate::failsafe::before_change(*g, "a model change");
    load();if is_borrowed(){return tr("go back to yourself first").into()}if let Err(e)=check(){return e}
    let old_model=crate::appearance::player(*g).map(|(model,_)|model);
    let p=match crate::people::spawn_story(g,key){Ok(p)=>p,Err(e)=>return format!("{name}: {e}")};let r=enter(*g,p,true);
    if is_borrowed() { if let (Some(old),Some((new,_)))=(old_model,crate::appearance::player(*g)){crate::addons::player_model_changed(old,new);} }
    if !is_borrowed()&&st::call(move||me()!=Some(p))==Some(true){crate::people::delete(p);}r
}
pub fn switch_lead()->String{
    load();let Some(_changing)=Changing::begin()else{return tr("a switch is already going on").into()};if is_borrowed(){return tr("go back to yourself first").into()}
    let from=match check(){Ok(p)=>p,Err(e)=>return e};let Some((ch,at))=st::call(move||Some((native(0xD619914E19AA62DD,&[])?[0]as u32,position(from)?))).flatten()else{return tr("your partner is not available here").into()};
    let Some(p)=bring_story(ch)else{return tr("your partner is not available here").into()};
    st::call(move||{hide(p,false);native(0xE9500D321E10C3ED,&[p[0],p[1],0,0]);});crate::nap(Duration::from_millis(300));
    if !take_control(p,false){return tr("the game did not switch").into()}
    crate::nap(Duration::from_millis(150));st::call(move||{if let Some(side)=native(0x4F1ED7B7E7660CD7,&[from[0],from[1],st::v3([-3.,0.,0.])[0],0]){place(from,([side[0],side[1]],at.1));}place(p,at);hide(p,false);});
    // Back in the lead Match Body swapped you away from: nothing left to undo.
    if let Some(was)=swapped_from(){if lead_now()==Some(was){SWAPPED_FROM.store(-1,Ordering::Relaxed);persist();log!("lead swap: back where you started");}}
    tr("switched").into()
}
/// Who you are playing (0 Jason, 1 Lucia), None when you're a model or an NPC (Kerosene 0.12.0 `game::lead`).
pub(crate) fn lead_now()->Option<i32>{
    st::call(||{let r=native(PLAYER_PED_ID,&[])?;let p=[r[0],r[1]];for(w,hash)in LEADS.iter().enumerate(){let pc=native(0xCFF4391AEED220A9,&[*hash as u64])?;let h=native(0x9351E011CE38F58E,&[pc[0],pc[1]])?;if[h[0],h[1]]==p{return Some(w as i32)}}None}).flatten()
}
/// The lead Match Body swapped you away from, if any (Kerosene 0.12.0 `game::swappedFrom`).
pub fn swapped_from()->Option<i32>{load();match SWAPPED_FROM.load(Ordering::Relaxed){0=>Some(0),1=>Some(1),_=>None}}
/// Remember a swap Kerosene made by itself: Match Body puts a woman's look on Lucia and a man's on Jason, so wearing
/// one can swap you. The first swap is the one to undo; arriving back at that lead clears it (Kerosene 0.12.0 `noteSwap`).
pub fn note_swap(from:i32){
    load();if from!=0&&from!=1{return}let Some(now)=lead_now()else{return};let cur=SWAPPED_FROM.load(Ordering::Relaxed);
    if cur<0&&now==1-from{SWAPPED_FROM.store(from,Ordering::Relaxed);}
    else if now==cur{SWAPPED_FROM.store(-1,Ordering::Relaxed);}
    else{return;}
    log!("lead swap: {}",if SWAPPED_FROM.load(Ordering::Relaxed)<0{"back where you started"}else if SWAPPED_FROM.load(Ordering::Relaxed)==0{"away from Jason (Match Body)"}else{"away from Lucia (Match Body)"});
    persist();
}
/// Undo that automatic swap (Kerosene 0.12.0 `game::swapBack`): `None` when there is nothing to undo or you're
/// already back; otherwise the switch's message (cleared only once the swap really landed).
pub fn swap_back()->Option<String>{
    load();let from=SWAPPED_FROM.load(Ordering::Relaxed);if from<0{return None}
    match lead_now(){
        Some(now)if now==from=>{SWAPPED_FROM.store(-1,Ordering::Relaxed);persist();None}
        Some(_)=>{let r=switch_lead();if lead_now()==Some(from){SWAPPED_FROM.store(-1,Ordering::Relaxed);persist();log!("lead swap: switched back to {}",if from==0{"Jason"}else{"Lucia"});}Some(r)}
        None=>Some(tr("you aren't Jason or Lucia right now").into()),
    }
}
pub fn back_to_me()->String{
    load();let Some(_changing)=Changing::begin()else{return tr("a switch is already going on").into()};
    let Some(mut o)=ORIGINAL.lock().unwrap().clone()else{return tr("you are yourself").into()};
    let from=match check(){Ok(p)=>p,Err(e)=>return e};let Some(at)=st::call(move||position(from)).flatten()else{return tr("no player").into()};
    let valid=st::call({let h=o.ped;let ch=o.character;move||exists(h)&&!yes(DEAD,&[h[0],h[1],1])&&(ch==0||character(h)==ch)})==Some(true);
    if !valid {let mut chars=vec![o.character];chars.extend(LEADS);let Some(p)=chars.into_iter().filter(|c|*c!=0).find_map(bring_story)else{return tr("The game would not bring your original character back; try Restore Original Character again").into()};o.ped=p;ORIGINAL.lock().unwrap().as_mut().unwrap().ped=p;persist();}
    let p=o.ped;st::call(move||{hide(p,false);native(0xE9500D321E10C3ED,&[p[0],p[1],0,0]);});crate::nap(Duration::from_millis(300));
    if !take_control(p,o.spawned.is_some())&&!take_control(p,false){st::call(move||hide(p,true));return tr("the game did not switch").into()}
    crate::nap(Duration::from_millis(150));st::call(move||{place(p,at);hide(p,false);});crate::asplayer::release(from);
    if o.spawned==Some(from){crate::people::delete(from);}
    *ORIGINAL.lock().unwrap()=None;persist();tr("Back to yourself").into()
}
/// Recreate the persistent story ped, keeping control in a temporary body until it exists.
pub fn rebuild_story(g:Game,ch:u32)->Option<Ped>{let _changing=Changing::begin()?;rebuild_inner(g,ch)}
fn rebuild_inner(g:Game,ch:u32)->Option<Ped>{
    if !LEADS.contains(&ch){return None}
    let pc=st::call(move||native(0x9A7C26AEB0891C98,&[ch as u64]).map(|r|[r[0],r[1]]).filter(|p|p[0]!=0))??;
    let old=st::call(move||native(0x9351E011CE38F58E,&pc).map(|r|[r[0],r[1]]))??;
    let playing=st::call(move||me()==Some(old))==Some(true);
    let hidden=ORIGINAL.lock().unwrap().as_ref().is_some_and(|o|o.ped==old);
    let at=st::call(move||position(old).or_else(||me().and_then(position)))??;
    let mut temp=None;let mut snapshot=None;
    if playing {
        if st::call(move||busy(old).is_some()||yes(DEAD,&[old[0],old[1],1]))!=Some(false){return None}
        let(model,_)=crate::appearance::player(g)?;
        let unpack=|v:[u64;2]|[f32::from_bits(v[0]as u32),f32::from_bits((v[0]>>32)as u32),f32::from_bits(v[1]as u32)];
        let mut pos=unpack(at.0);pos[2]+=0.5;
        let(t,_)=crate::people::create(&g,model,pos,f32::from_bits(at.1 as u32),|_,_|{})?;
        st::call(move||hide(t,true));snapshot=crate::asplayer::capture(old);
        if !take_control(t,true){if st::call(move||me()!=Some(t))==Some(true){crate::people::delete(t);}return None}
        temp=Some(t);
    }
    let stranded=|t:Ped|{st::call(move||{hide(t,false);place(t,at);});*ORIGINAL.lock().unwrap()=Some(Original{ped:[0,0],character:ch,model:0,spawned:Some(t)});persist();};
    st::call(move||{native(0x093C2D7884DFB077,&pc);});
    let mut cleared=false;
    for _ in 0..40 {if st::call(move||native(0x9351E011CE38F58E,&pc).is_none_or(|r|!exists([r[0],r[1]])))==Some(true){cleared=true;break}if !crate::nap(Duration::from_millis(50)){break}}
    if !cleared {if let Some(t)=temp{if take_control(old,true){st::call(move||hide(old,false));crate::people::delete(t);}else{stranded(t)}}return None}
    st::call(move||{native(0x88668B8DF3523C56,&pc);});let mut result=None;
    for i in 0..120 {result=st::call(move||native(0x9351E011CE38F58E,&pc).map(|r|[r[0],r[1]]).filter(|p|exists(*p))).flatten();if result.is_some(){break}if i%40==39{st::call(move||{native(0x88668B8DF3523C56,&pc);});}if !crate::nap(Duration::from_millis(50)){break}}
    let Some(p)=result else{if let Some(t)=temp{stranded(t)}return None};
    if let Some(t)=temp {
        st::call(move||hide(p,true));
        if !take_control(p,true){st::call(move||hide(p,false));stranded(t);return None}
        st::call(move||{hide(p,false);place(p,at);});
        let mut stable=0;
        for _ in 0..30 {if !crate::nap(Duration::from_millis(50)){break}let there=st::call(move||{let Some(now)=position(p)else{return false};let f=|v:u64|f32::from_bits(v as u32);let d=(f(now.0[0])-f(at.0[0])).hypot(f(now.0[0]>>32)-f(at.0[0]>>32)).hypot(f(now.0[1])-f(at.0[1]));if d>3.{place(p,at);}d<=3.})==Some(true);stable=if there{stable+1}else{0};if stable>=3{break}}
        crate::asplayer::apply(g,p,snapshot,false);crate::people::delete(t);
    }else if hidden{if let Some(o)=ORIGINAL.lock().unwrap().as_mut(){o.ped=p;}persist();st::call(move||hide(p,true));}else{st::call(move||{place(p,at);hide(p,false);});}
    for _ in 0..40 {if st::call(move||yes(0x273014C35F437051,&p))==Some(true){break}if !crate::nap(Duration::from_millis(50)){break}}
    Some(p)
}
pub fn options()->[bool;3]{[PHONE_GUARD.load(Ordering::Relaxed),crate::asplayer::ENABLED.load(Ordering::Relaxed),crate::asplayer::COPY_FLAGS.load(Ordering::Relaxed)]}
pub fn option(i:usize)->String{let flags=[&PHONE_GUARD,&crate::asplayer::ENABLED,&crate::asplayer::COPY_FLAGS];if let Some(f)=flags.get(i){f.fetch_xor(true,Ordering::Relaxed);}let s=options();if let Some(p)=crate::log::beside("body_control.ini"){let _=crate::remember::write(p,format!("phone_guard={}\nfight_like_player={}\ncopy_flags={}\n",u8::from(s[0]),u8::from(s[1]),u8::from(s[2])));}tr("Saved").into()}
pub fn tick(_g:Game){
    if CHANGING.load(Ordering::Acquire)||crate::menu::action_busy(){return}
    static NEXT:Mutex<Option<Instant>>=Mutex::new(None);{let mut next=NEXT.lock().unwrap();if next.is_some_and(|t|t.elapsed()<Duration::from_millis(250)){return}*next=Some(Instant::now());}
    if st::call(||me().is_some())!=Some(true){return}load();
    static PHONE_LATCH:AtomicBool=AtomicBool::new(false);
    let phone=PHONE_GUARD.load(Ordering::Relaxed)&&is_borrowed()&&st::call(||me().is_some_and(|p|yes(0x7D0DA88AD501AD08,&[p[0],p[1],0])))==Some(true);
    if !phone{PHONE_LATCH.store(false,Ordering::Relaxed);}else if !PHONE_LATCH.swap(true,Ordering::Relaxed){crate::menu::notify(back_to_me());}
}

pub(crate) fn base_ped()->Option<Ped>{ORIGINAL.lock().unwrap().as_ref().map(|o|o.ped).filter(|p|*p!=[0;2])}
