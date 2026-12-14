//! Kerosene 0.11 mod-item protocol, implemented in Rust. Game build 1.0.2.1.
//! Layouts and siren parts: Kerosene (MIT), VISE and Gamen0ut; no C++ backend calls.
use crate::{foreign::guarded, mem::{read, ptr_ok}, scriptthread::{native,game_base}};
use std::sync::{Arc,Mutex};
pub type Entity=[u64;2];
pub const PAINT_SLOTS:[u32;4]=[0xfdb508cb,0x96853611,0x5a3d8325,0x32a87bf6];
#[derive(Clone,Copy)]pub struct Part{pub def:u64,pub hash:u32}
#[derive(Clone,Copy)]pub struct Info{pub ecs:u32,pub comp:u64,pub kit:u32}
#[derive(Clone,Copy)]pub struct Item{pub def:u64,pub hash:u32,pub slot:u32,pub paint:bool}
static CATALOG:Mutex<Option<Arc<Vec<Item>>>>=Mutex::new(None);
unsafe fn raw<T:Copy>(p:u64)->T{unsafe{std::ptr::read_unaligned(p as *const T)}}
pub fn supported()->bool{let b=game_base();let Some(pe)=read::<u32>(b+0x3c).filter(|p|(0x40..=0x1000).contains(p))else{return false};read::<u32>(b+pe as u64+8)==Some(1794606036)&&read::<u32>(b+pe as u64+0x50)==Some(0xb06d000)}
pub fn vehicle()->Option<Entity>{let p=native(0x6471f11ff69d8a77,&[])?;native(0xe5d157829f6b52fe,&[p[0],p[1],0]).map(|v|[v[0],v[1]]).filter(|h|native(0xd1f0e9882bd42914,h).is_some_and(|v|v[0]&255!=0))}
pub fn inspect(h:Entity)->Option<Info>{if !supported(){return None}let b=game_base();guarded(||unsafe{
    let resolve:unsafe extern "system" fn(*const Entity)->u64=std::mem::transmute(b+0xd35050);let at=resolve(&h);if !ptr_ok(at){return None}let ecs=raw::<u32>(at+0x9c);if ecs==0{return None}
    let comp:unsafe extern "system" fn(u32)->u64=std::mem::transmute(b+0x4e68150);let comp=comp(ecs);if !ptr_ok(comp){return None}Some(Info{ecs,comp,kit:raw(comp+0x2e0)})
}).flatten()}
pub fn parts(info:Info)->Option<Vec<Part>>{let mut parts=Vec::with_capacity(1024);guarded(||unsafe{let n=raw::<u32>(info.comp+0x304);let arr=raw::<u64>(info.comp+0x308);if n>1024||n>0&&!ptr_ok(arr){return false}for i in 0..n{let def=raw::<u64>(arr+i as u64*8);if !ptr_ok(def){return false}parts.push(Part{def,hash:raw(def+0x20)});}true}).filter(|v|*v).map(|_|parts)}
pub fn slot(h:Entity,s:u32)->Option<u32>{if let Some(i)=inspect(h){if let Some(v)=slot_of(i,s){return Some(v)}}native(0x5f92584040affa8b,&[h[0],h[1],s as u64]).map(|v|v[0] as u32).filter(|v|*v!=s)}
/// The part in a slot from an `Info` already resolved: reading forty slots must not resolve the entity forty times.
pub fn slot_of(i:Info,s:u32)->Option<u32>{let mut out=0u32;let b=game_base();guarded(||unsafe{let get:unsafe extern "system" fn(*mut u32,u32,u32)->u64=std::mem::transmute(b+0x1244dc0);get(&mut out,i.ecs,s);}).map(|_|out)}
pub fn add(i:Info,def:u64)->bool{const SIG:[u8;22]=[0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x81,0xec,0x58,0x04,0,0,0x48,0x89,0xce];let b=game_base();if read::<[u8;22]>(b+0x3d1e560)!=Some(SIG){return false}guarded(||unsafe{let add:unsafe extern "system" fn(u64,u64,u32,u8)=std::mem::transmute(b+0x3d1e560);add(i.comp,def,0,1);}).is_some()}
pub fn catalog()->Option<Arc<Vec<Item>>>{if let Some(c)=CATALOG.lock().unwrap().clone(){return Some(c)}if !supported(){return None}let b=game_base();let mut items=Vec::with_capacity(262144);let ok=guarded(||unsafe{let cat=raw::<u64>(b+0xab83eb8);let db=raw::<u64>(b+0xab83ec0);if !ptr_ok(cat)||!ptr_ok(db){return false}let n=raw::<u32>(cat+0x14);let offsets=raw::<u64>(cat+0x18);if n==0||n>262144||!ptr_ok(offsets){return false}for i in 0..n{let off=raw::<u32>(offsets+4*i as u64);if off==0{continue}let e=db+off as u64;if raw::<u8>(e+0x19)!=1{continue}let meta=raw::<u64>(e+0x10);let slot=if ptr_ok(meta){raw::<u32>(meta+0xc)}else{0};let mut paint=PAINT_SLOTS.contains(&slot);if !paint{let all=raw::<u32>(e+0x2c);let first=raw::<u8>(e+0x70) as u32;let traits=raw::<u64>(e+0x50);if all>first&&all-first<=64&&ptr_ok(traits){let ids=traits+raw::<u8>(e+0x71) as u64*4;paint=(first..all).any(|j|raw::<u32>(ids+(j-first) as u64*4)==3);}}items.push(Item{def:e,hash:raw(e+0x20),slot,paint});}true}).unwrap_or(false);if !ok||items.is_empty(){return None}let c=Arc::new(items);*CATALOG.lock().unwrap()=Some(c.clone());Some(c)}
#[derive(Clone,Copy)]struct GameList{capacity:u32,count:u32,data:u64,spare:[u64;2]}
static LIST_OK:std::sync::atomic::AtomicI8=std::sync::atomic::AtomicI8::new(0);
fn read_game_list(info:Info,slot:u32,slots:bool)->Option<Vec<u32>>{use std::sync::atomic::Ordering;let state=LIST_OK.load(Ordering::Acquire);if state<0{return None}let b=game_base();let (a,c,d)= (0x03816db0u64,0x03817190u64,0x04d9c130u64);if !supported()||!ptr_ok(b+a)||!ptr_ok(b+c)||!ptr_ok(b+d){LIST_OK.store(-1,Ordering::Release);return None}LIST_OK.store(1,Ordering::Release);guarded(||unsafe{let mut l=GameList{capacity:0,count:0,data:0,spare:[0;2]};if slots{let f:unsafe extern "system" fn(u32,*mut GameList)=std::mem::transmute(b+a);f(info.ecs,&mut l)}else{let f:unsafe extern "system" fn(u32,u32,*mut GameList)=std::mem::transmute(b+c);f(info.ecs,slot,&mut l)}let free:unsafe extern "system" fn(u64)=std::mem::transmute(b+d);if l.count>512{if l.data!=0&&ptr_ok(l.data){free(l.data)}return None}let mut out=Vec::new();if l.count>0{if !ptr_ok(l.data){return None}for i in 0..l.count{out.push(raw::<u32>(l.data+i as u64*4));}}if l.data!=0{free(l.data)}Some(out)}).flatten().or_else(||{LIST_OK.store(-1,Ordering::Release);None})}
pub fn slot_list(info:Info)->Option<Vec<u32>>{read_game_list(info,0,true)}
pub fn slot_parts(info:Info,slot:u32)->Option<Vec<u32>>{read_game_list(info,slot,false)}
pub fn remove(h:Entity,item:u32){native(0xbaf45734dd937c4e,&[h[0],h[1],item as u64]);}
pub fn fit(h:Entity,item:u32){native(0xf8d9720ab9633c40,&[h[0],h[1],item as u64,0]);}
pub fn put(h:Entity,s:u32,item:u32)->bool{let Some(old)=slot(h,s)else{return false};if old==item{return true}if old!=0{remove(h,old)}if item!=0{fit(h,item)}true}

const SIREN:[u32;4]=[0x4fd248b1,0xe98f6ca0,0xeceabcd5,0x8b99f1d5];
fn is_def(def:u64,hash:u32)->bool{let b=game_base();read::<[u64;2]>(def).is_some_and(|h|h[0]>=b&&h[0]<b+0xb06d000&&h[1]&0xffff==0xffff)&&read::<u32>(def+0x20)==Some(hash)}
fn scan_defs(parts:&[Part],found:&mut [u64;4]){
    use windows_sys::Win32::System::Memory::{VirtualQuery,MEMORY_BASIC_INFORMATION,MEM_COMMIT,PAGE_GUARD,PAGE_NOACCESS};
    let Some(lo)=parts.iter().map(|p|p.def).min()else{return};let hi=parts.iter().map(|p|p.def).max().unwrap_or(lo);
    let mut ranges=vec![(lo.saturating_sub(128<<20).max(0x10000),hi.saturating_add(128<<20))];
    for p in parts{let mut mi:MEMORY_BASIC_INFORMATION=unsafe{std::mem::zeroed()};if unsafe{VirtualQuery(p.def as *const _,&mut mi,size_of_val(&mi))}==0{continue}let base=mi.AllocationBase as u64;let range=(base,base.saturating_add(4<<30));if ranges.len()<5&&!ranges.contains(&range){ranges.push(range)}}
    let b=game_base();let mut frame=0;for(lo,hi)in ranges{let mut at=lo;while at<hi&&found.iter().any(|p|*p==0){let mut mi:MEMORY_BASIC_INFORMATION=unsafe{std::mem::zeroed()};if unsafe{VirtualQuery(at as *const _,&mut mi,size_of_val(&mi))}==0{break}let end=(mi.BaseAddress as u64+mi.RegionSize as u64).min(hi);if end<=at{break}if mi.State==MEM_COMMIT&&mi.Protect&0xee!=0&&mi.Protect&(PAGE_GUARD|PAGE_NOACCESS)==0{let mut p=(at+15)&!15;while p<end{let n=(end-p).min(0x10000) as usize;if let Some(buf)=crate::mem::read_bytes(p,n){for o in (0..n.saturating_sub(0x23)).step_by(16){let hash=u32::from_le_bytes(buf[o+0x20..o+0x24].try_into().unwrap());let Some(i)=SIREN.iter().position(|v|*v==hash)else{continue};let t=u64::from_le_bytes(buf[o..o+8].try_into().unwrap());let tag=u16::from_le_bytes(buf[o+8..o+10].try_into().unwrap());if !(p+o as u64>=buf.as_ptr() as u64&&(p+o as u64)<(buf.as_ptr() as u64+buf.len() as u64))&&found[i]==0&&t>=b&&t<b+0xb06d000&&tag==0xffff&&is_def(p+o as u64,hash){found[i]=p+o as u64;}}}p+=n as u64;frame+=n;if frame>=8<<20{frame=0;std::thread::sleep(std::time::Duration::from_millis(1));}}}at=end;}}
}
/// Run on the trainer worker. Only installation touches the script thread.
pub fn siren()->String{
    use crate::lang::tr;
    if !supported(){return tr("Police Siren: needs game build 1.0.2.1").into()}
    let Some((h,car))=crate::scriptthread::call(||{let p=native(0x6471f11ff69d8a77,&[])?;let v=native(0xe5d157829f6b52fe,&[p[0],p[1],0])?;let h=[v[0],v[1]];let parts=parts(inspect(h)?)?;Some((h,parts))}).flatten()else{return tr("Police Siren: can't read this vehicle's parts").into()};
    let mut defs=[0;4];if let Some(items)=catalog(){if car.first().is_some_and(|p|items.iter().any(|i|i.hash==p.hash&&i.def==p.def)){for(i,h)in SIREN.iter().enumerate(){defs[i]=items.iter().find(|p|p.hash==*h&&is_def(p.def,*h)).map_or(0,|p|p.def);}}}if defs.contains(&0){scan_defs(&car,&mut defs)}if defs.contains(&0){return tr("Police Siren: the game's siren parts weren't found").into()}
    crate::scriptthread::call(move||{let Some(info)=inspect(h)else{return tr("Police Siren: the vehicle is gone").into()};let mut count=0;for(hash,def)in SIREN.into_iter().zip(defs){if parts(info).is_some_and(|p|p.iter().any(|p|p.hash==hash)){count+=1;continue}if !is_def(def,hash)||!add(info,def){break}if parts(info).is_some_and(|p|p.iter().any(|p|p.hash==hash)){count+=1}else{break}}if count==4{tr("Police siren added: the horn turns it on and off").into()}else{format!("{} ({count}/4)",tr("Police Siren: the game refused a part"))}}).unwrap_or_else(||tr("Trainer action failed").into())
}

pub fn entity(h:Entity)->Option<u64>{if !supported(){return None}let b=game_base();guarded(||unsafe{let resolve:unsafe extern "system" fn(*const Entity)->u64=std::mem::transmute(b+0xd35050);resolve(&h)}).filter(|v|ptr_ok(*v))}
pub fn array(h:Entity,id:u64)->Vec<u32>{#[repr(align(16))]struct Out([u64;8]);let mut out=Out([0;8]);if native(id,&[h[0],h[1],out.0.as_mut_ptr() as u64]).is_none(){return Vec::new()}let mut hashes=Vec::with_capacity(1024);let at=out.0[0];if !ptr_ok(at){return hashes}if guarded(||unsafe{let count=raw::<u64>(at+0x10);if count>1024{return false}for i in 0..count{let h=raw::<u32>(at+0x28+4*i);if h!=0{hashes.push(h)}}true}).unwrap_or(false){hashes}else{Vec::new()}}
// These police presets omit the plain model's body; restoring only the known body parts preserves the police livery.
fn body_parts(preset:u32)->&'static [u32]{match preset{0x526bc3a0|0x6459677b=>&[0xd4f4f125,0x88201601,0xf4e59fe4,0x44fd5428,0x41158b4c,0x720d918d,0xf53e76ad,0xbe101aad,0xe2ffd230,0x004ded54,0x7633af9d],0x691e2c3b=>&[0x5cb36189,0xf4594156],_=>&[]}}
pub fn bodyless(preset:u32)->bool{!body_parts(preset).is_empty()}
static PRESETS:Mutex<Vec<(Entity,u32)>>=Mutex::new(Vec::new());
pub fn remembered(h:Entity)->u32{PRESETS.lock().unwrap().iter().find(|p|p.0==h).map_or(0,|p|p.1)}
/// Worker-only; polling yields between game-thread callbacks.
pub fn apply_preset(h:Entity,preset:u32)->bool{
    let keep=body_parts(preset);let before=if !keep.is_empty(){crate::scriptthread::call(move||inspect(h).and_then(parts)).flatten().unwrap_or_default()}else{Vec::new()};
    if crate::scriptthread::call(move||native(0x6641a3e95c5a9bcf,&[h[0],h[1],preset as u64]).is_some())!=Some(true){return false}
    if !before.is_empty(){for _ in 0..30{if !crate::nap(std::time::Duration::from_millis(16)){return false}let changed=crate::scriptthread::call(move||inspect(h).and_then(parts)).flatten();let Some(now)=changed else{continue};if before.len()==now.len()&&before.iter().all(|p|now.iter().any(|q|q.hash==p.hash)){continue}let back:Vec<_>=before.iter().filter(|p|keep.contains(&p.hash)&&!now.iter().any(|q|q.hash==p.hash)).copied().collect();crate::scriptthread::call(move||{if let Some(info)=inspect(h){for p in back{if is_def(p.def,p.hash){add(info,p.def);}}}});break}}
    let mut all=PRESETS.lock().unwrap();all.retain(|p|p.0!=h);if all.len()>=256{all.remove(0);}all.push((h,preset));true
}
pub fn cycle_preset(step:i32)->String{use crate::lang::tr;let Some(h)=crate::scriptthread::call(||{let p=native(0x6471f11ff69d8a77,&[])?;let v=native(0xe5d157829f6b52fe,&[p[0],p[1],0])?;Some([v[0],v[1]])}).flatten()else{return tr("Get in a vehicle first").into()};let list=crate::scriptthread::call(move||array(h,0xc16c62d9131b10a7)).unwrap_or_default();if list.is_empty(){return tr("No presets for this vehicle").into()}let i=list.iter().position(|p|*p==remembered(h)).map_or(if step<0{list.len()-1}else{0},|i|(i as i32+step).rem_euclid(list.len() as i32) as usize);tr(if apply_preset(h,list[i]){"Applied"}else{"Trainer action failed"}).into()}
