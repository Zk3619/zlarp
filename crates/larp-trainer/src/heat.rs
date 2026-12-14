//! Police search records (Kerosene 0.11 / game 1.0.2.1).
use crate::{lang::tr, locate::Game, mem::read};
use std::{sync::{Mutex, atomic::{AtomicU32,Ordering}},time::{Duration,Instant}};
use windows_sys::Win32::System::Memory::{VirtualQuery,MEMORY_BASIC_INFORMATION,MEM_COMMIT,MEM_PRIVATE,PAGE_READWRITE,PAGE_EXECUTE_READWRITE,PAGE_GUARD,PAGE_NOACCESS};
const TIERS:[u32;6]=[0xdce6e966,0xb846a9f9,0x79899614,0x622eeb4e,0x5d81effb,0x9326a70c];
const PARTS:[(u64,usize);3]=[(0x30,3),(0x10,8),(0x70,2)];
struct Record { at:u64,hidden:[bool;3],saved:[[u32;8];3] }
struct State { records:Vec<Record>,icons:[bool;3],next:Option<Instant> }
static STATE:Mutex<State>=Mutex::new(State{records:Vec::new(),icons:[true;3],next:None});
fn tier(at:u64)->Option<u32>{
    if at<0x10000{return None}let b=read::<[u32;54]>(at)?;
    // Kerosene 0.11.1 (#113, #114): the count pair is 6/1 and 6/5 while the stars are still on, so the record is
    // recognised by a second count up to the first, not only by the two being equal.
    (b[1]==1&&(1..=255).contains(&b[0])&&(1..=255).contains(&b[49])&&b[49]<=b[48]&&b[48]<=255&&b[53]==0x6b1418b5&&TIERS.contains(&b[52])).then_some(b[52])
}
fn swap(at:u64,old:u32,new:u32)->bool{crate::foreign::guarded(||unsafe{(&*(at as *const AtomicU32)).compare_exchange(old,new,Ordering::SeqCst,Ordering::SeqCst).is_ok()}).unwrap_or(false)}
fn forget(s:&mut State,reset:bool){let had=!s.records.is_empty();s.records.retain(|r|tier(r.at).is_some());if had&&s.records.is_empty()&&reset{s.icons=[true;3]}}
fn apply(s:&mut State){
    forget(s,false);
    for r in &mut s.records {if tier(r.at).is_none(){continue}for (i,&(offset,n))in PARTS.iter().enumerate(){
        if s.icons[i]&&r.hidden[i]{for k in 0..n{if r.saved[i][k]!=0{swap(r.at+offset+k as u64*4,0,r.saved[i][k]);}}r.hidden[i]=false;}
        else if !s.icons[i]&&!r.hidden[i]{for k in 0..n{let at=r.at+offset+k as u64*4;let v=read::<u32>(at).unwrap_or(0);r.saved[i][k]=if v!=0&&swap(at,v,0){v}else{0};}r.hidden[i]=true;}
    }}
}
fn supported(g:Game)->bool{read::<u32>(g.base+0x3c).is_some_and(|pe|read::<u32>(g.base+pe as u64+8)==Some(1794606036)&&read::<u32>(g.base+pe as u64+0x50)==Some(0x0b06d000))}
/// Worker scan; each 4 ms slice yields, leaving the script/render threads free.
fn find()->Vec<u64>{
    let mut found=Vec::new();let mut at=0x10000u64;let mut slice=Instant::now();
    while at<0x200000000&&found.len()<32 {
        let mut mi:MEMORY_BASIC_INFORMATION=unsafe{std::mem::zeroed()};
        if unsafe{VirtualQuery(at as *const _,&mut mi,std::mem::size_of_val(&mi))}==0{break}
        let end=(mi.BaseAddress as u64).saturating_add(mi.RegionSize as u64).min(0x200000000);if end<=at{break}
        if mi.State==MEM_COMMIT&&mi.Type==MEM_PRIVATE&&mi.Protect&(PAGE_READWRITE|PAGE_EXECUTE_READWRITE)!=0&&mi.Protect&(PAGE_GUARD|PAGE_NOACCESS)==0 {
            let mut p=at;
            while p<end&&found.len()<32 {
                let len=(end-p).min(0x10000) as usize;let mut hits=[0u32;64];
                let n=crate::foreign::guarded(||unsafe{let mut n=0;for i in (0..len.saturating_sub(7)).step_by(8){let a=(p+i as u64) as *const u32;let t=a.read();if a.add(1).read()==0x6b1418b5&&TIERS.contains(&t){hits[n]=i as u32;n+=1;if n==64{break}}}n}).unwrap_or(0);
                for offset in hits.into_iter().take(n){if let Some(r)=(p+offset as u64).checked_sub(0xd0){if tier(r).is_some()&&!found.contains(&r){found.push(r);if found.len()==32{break}}}}
                p+=len as u64;
                if slice.elapsed()>=Duration::from_millis(4){if !crate::nap(Duration::from_millis(16)){return found}slice=Instant::now();}
            }
        }
        at=end;
    }
    found
}
pub fn rows()->Vec<(&'static str,String)>{let mut s=STATE.lock().unwrap();forget(&mut s,true);let max=s.records.iter().filter_map(|r|tier(r.at)).filter_map(|t|TIERS.iter().position(|v|*v==t)).max().map_or_else(||"-".into(),|n|(n+1).to_string());vec![("Clear Heat",max),("Clear Identification",String::new()),("Clothing Identification",tr(if s.icons[0]{"On"}else{"Off"}).into()),("Appearance Identification",tr(if s.icons[1]{"On"}else{"Off"}).into()),("Vehicle Identification",tr(if s.icons[2]{"On"}else{"Off"}).into())]}
pub fn action(g:Game,i:usize)->String{
    if !supported(g){return tr("Heat: needs game build 1.0.2.1").into()}
    let mut cleared=0;
    {let mut s=STATE.lock().unwrap();forget(&mut s,false);match i{1=>s.icons=[false;3],2..=4=>s.icons[i-2]=!s.icons[i-2],_=>{}}if i!=0&&!s.records.is_empty(){apply(&mut s);return tr("Applied").into()}if i==0{for r in &s.records{if let Some(t)=tier(r.at){cleared+=usize::from(swap(r.at+0xd0,t,0));}}}}
    let found=find();let mut s=STATE.lock().unwrap();
    if i==0{let n=cleared+found.into_iter().filter(|&at|tier(at).is_some_and(|t|swap(at+0xd0,t,0))).count();forget(&mut s,true);return format!("{} ({n})",tr("Heat cleared"))}
    for at in found{if !s.records.iter().any(|r|r.at==at){s.records.push(Record{at,hidden:[false;3],saved:[[0;8];3]});}}
    if s.records.is_empty(){s.icons=[true;3];return tr("No heat: the icons only show while the police are searching").into()}apply(&mut s);tr("Applied").into()
}
pub fn tick(){let mut s=STATE.lock().unwrap();let now=Instant::now();if s.next.is_none_or(|at|now>=at){s.next=Some(now+Duration::from_secs(1));forget(&mut s,true);}}
pub fn shutdown(){let mut s=STATE.lock().unwrap();s.icons=[true;3];apply(&mut s);s.records.clear();}
