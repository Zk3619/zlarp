//! Native inventory records and asynchronous item grants (Kerosene 0.11 layout).
use crate::{locate::Game, scriptthread::{self as st, native}};
#[derive(Clone, Copy)]
pub struct Item { pub guid: [u64; 2], pub item: u32, pub slot: u32, pub worn: bool }
#[repr(C, align(16))]
struct Record([u8;128]);
impl Record {
    fn word(&self, at:usize)->u32 { u32::from_le_bytes(self.0[at..at+4].try_into().unwrap()) }
    fn guid_at(&self, at:usize)->[u64;2] { [u64::from_le_bytes(self.0[at..at+8].try_into().unwrap()),u64::from_le_bytes(self.0[at+8..at+16].try_into().unwrap())] }
    fn item(&self)->Item { Item{guid:self.guid_at(0),item:self.word(0x10),slot:self.word(0x24),worn:self.0[0x28]!=0} }
}
pub fn id(h:[u64;2])->Option<i32> { st::call(move||native(0x5c09919cec2dcb5d,&h).map(|r|r[0] as i32).filter(|i|*i!=-1)).flatten() }
pub fn find(inv:i32,item:u32,slot:u32)->Option<[u64;2]> { st::call(move||{
    #[repr(C,align(16))] struct Guid([u64;4]);
    let zero=Guid([0;4]); let mut out=Guid([0;4]);
    native(0xe7a37576779202c1,&[inv as u32 as u64,zero.0.as_ptr() as u64,item as u64,slot as u64,out.0.as_mut_ptr() as u64]).filter(|r|r[0]&255!=0)?;
    (out.0[0]!=0||out.0[1]!=0).then_some([out.0[0],out.0[1]])
}).flatten() }
fn record_now(inv:i32,guid:[u64;2],child:Option<u32>)->Option<Record> {
    #[repr(C,align(16))] struct Guid([u64;4]);let g=Guid([guid[0],guid[1],0,0]);let mut out=Record([0;128]);
    let args=if let Some(i)=child{vec![inv as u32 as u64,g.0.as_ptr() as u64,i as u64,out.0.as_mut_ptr() as u64]}else{vec![inv as u32 as u64,g.0.as_ptr() as u64,out.0.as_mut_ptr() as u64,0]};
    native(if child.is_some(){0xd4c7c4bb3265b7a0}else{0x3b546f7668ff1710},&args).filter(|r|r[0]&255!=0)?;Some(out)
}
fn record(inv:i32,guid:[u64;2],child:Option<u32>)->Option<Record> {st::call(move||record_now(inv,guid,child)).flatten()}
pub fn equip(inv:i32,guid:[u64;2],on:bool)->bool { st::call(move||{
    #[repr(C,align(16))] struct Guid([u64;4]);let g=Guid([guid[0],guid[1],0,0]);
    native(0x7ad89f2f8cbcee1d,&[inv as u32 as u64,g.0.as_ptr() as u64,u64::from(on),0xe4df46d5]).is_some_and(|r|r[0] as i32!=0)
}).unwrap_or(false) }
pub fn give(g:Game,h:[u64;2],item:u32)->bool {
    crate::scriptspawn::run_task(&g,||crate::scriptspawn::owns(crate::scriptspawn::VEHICLE_TASK),crate::scriptspawn::VEHICLE_TASK,0xf6b90b9a3b4f8493,move|token|vec![h[0],h[1],0,0,item as u64,0xffffffff00000001,0xe4df46d500000000,1,0,token as u64]).is_some()
}
/// Walk the same character/wardrobe tree as upstream. Each read yields to the
/// script scheduler; a large wardrobe never holds a single frame for 8,192 calls.
pub fn wardrobe(h:[u64;2])->Option<(i32,Vec<Item>)> {
    let inv=id(h)?;let mut root=find(inv,0x350bcc77,0x3dabbfa7)?;
    for _ in 0..8 { let r=record(inv,root,None)?;let parent=r.guid_at(0x14);if parent==[0;2]{break}root=parent; }
    let root_rec=record(inv,root,None)?;
    let male=st::call(move||native(0xe14d40f7f7b2b95d,&h).map(|r|r[0] as u32!=0xd058819f)).flatten()?;
    for i in 0..root_rec.word(0x38).min(64) {
        let Some(c)=record(inv,root,Some(i)).filter(|c|c.word(0x10)==0x4f31c2d3) else{continue};
        for j in 0..c.word(0x38).min(256) {
            let Some(w)=record(inv,c.guid_at(0),Some(j)).filter(|w|w.word(0x10)==0x350bcc77) else{continue};
            let mut items=Vec::new();let mut matches=false;
            for first in (0..w.word(0x38).min(8192)).step_by(64) {if crate::STOP.load(std::sync::atomic::Ordering::Relaxed){return None}let end=(first+64).min(w.word(0x38));let guid=w.guid_at(0);let batch=st::call(move||(first..end).filter_map(|k|record_now(inv,guid,Some(k)).map(|r|r.item())).collect::<Vec<_>>())?;for it in batch{matches|=it.item==if male{0x28b9713f}else{0xf31883a7};items.push(it);} }
            if matches {return Some((inv,items))}
        }
    }None
}
pub fn phone_case(g:Game,h:[u64;2],item:u32)->bool {
    let Some(inv)=id(h) else{return false};let mut guid=find(inv,item,0x851847c4);
    if guid.is_none(){give(g,h,item);for _ in 0..20{guid=find(inv,item,0x851847c4);if guid.is_some(){break}if !crate::nap(std::time::Duration::from_millis(100)){return false}}}
    guid.is_some_and(|v|equip(inv,v,true))
}
