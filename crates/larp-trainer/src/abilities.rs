//! Native player abilities, following Kerosene 0.11's frame controllers.
use crate::{lang::tr, locate::Game, scriptthread::{native, to_v3, v3}};
use std::{sync::{Mutex, OnceLock, atomic::Ordering}, time::{Duration, Instant}};
type Ped = [u64; 2];
fn f(v: f32)->u64 { u64::from(v.to_bits()) }
fn ent(id:u64,p:Ped,args:&[u64]) { native(id,&[p.as_slice(),args].concat()); }
fn yes(id:u64,p:Ped)->bool { native(id,&p).is_some_and(|r|r[0]&255!=0) }
fn velocity(p:Ped)->[f32;3] { native(0x95be623a0d24f67e,&[p[0],p[1],0]).map_or([0.;3],|r|to_v3(&r)) }
fn coords(p:Ped)->[f32;3] { native(0x6c660bb25792a0f9,&[p[0],p[1],1]).map_or([0.;3],|r|to_v3(&r)) }
fn set_velocity(p:Ped,v:[f32;3]) { ent(0x91692e90e3664484,p,&v3(v)); }
fn force(p:Ped,v:[f32;3],relative:bool) { ent(0xccc0f63b0ea170a2,p,&[1,v3(v)[0],v3(v)[1],0,0,0,relative.into(),1,1,0,1]); }
fn on_foot(p:Ped)->bool { yes(0x4c80a64dfe011982,p) }
fn dead(p:Ped)->bool { native(0x7736afc7cce82124,&[p[0],p[1],1]).is_none_or(|r|r[0]&255!=0) }
fn exists(p:Ped)->bool { p!=[0;2] && yes(0xd1f0e9882bd42914,p) }
fn ragdoll(p:Ped,on:bool) {
    ent(0xa95ab1d54ed7c88f,p,&[on.into()]);
    ent(0x16f545da2066c11a,p,&[on.into()]);
    ent(if on {0x302ff5b42792efe0}else{0x988d727bd996a138},p,&[0x2f7f7]);
}
#[derive(Clone,Copy)]
struct Options { run:f32,jump:bool,height:f32,forward:bool,freeze:bool }
impl Default for Options { fn default()->Self { Self{run:1.,jump:false,height:10.,forward:false,freeze:false} } }
fn options()->&'static Mutex<Options> {
    static O:OnceLock<Mutex<Options>>=OnceLock::new();
    O.get_or_init(||{
        let mut o=Options::default();
        if let Some(t)=crate::log::beside("abilities.ini").and_then(|p|crate::remember::read_to_string(p).ok()) { for l in t.lines(){if let Some((k,v))=l.split_once('='){match k.trim(){
            "run"=>o.run=v.trim().parse::<f32>().ok().filter(|v|v.is_finite()).unwrap_or(1.).clamp(1.,5.),
            "jump"=>o.jump=v.trim()=="1", "height"=>o.height=v.trim().parse::<f32>().ok().filter(|v|v.is_finite()).unwrap_or(10.).clamp(2.,50.),
            "forward"=>o.forward=v.trim()=="1",_=>{}
        }}}}
        Mutex::new(o)
    })
}
pub fn rows()->Vec<(&'static str,String)> {
    let o=*options().lock().unwrap(); let r=runtime().lock().unwrap();
    vec![("Run Speed",format!("{:.2}x",o.run)),("Super Jump",tr(if o.jump{"On"}else{"Off"}).into()),("Jump Height",format!("{:.0} m",o.height)),("Jump Forward",tr(if o.forward{"On"}else{"Off"}).into()),("Freeze Player",tr(if o.freeze{"On"}else{"Off"}).into()),("Refill Focus",r.focus.map_or_else(||tr("Unavailable").into(),|n|format!("{n:.1}"))),("Armour Vest",if r.armour[1]>0.{format!("{:.0} / {:.0}",r.armour[0],r.armour[1])}else{tr("none").into()})]
}
pub fn change(g:Game,i:usize,step:i32)->String {
    if i==5 {return tr(if crate::scriptthread::call(||native(0x6471f11ff69d8a77,&[]).is_some_and(|p|refill_focus([p[0],p[1]]))).unwrap_or(false){"Applied"}else{"Focus is not enabled for this character"}).into()}
    if i==6 {return vest(g)}
    let mut o=options().lock().unwrap();
    match i {0=>o.run=(o.run+step as f32*0.25).clamp(1.,5.),1=>o.jump=!o.jump,2=>o.height=(o.height+step as f32).clamp(2.,50.),3=>o.forward=!o.forward,4=>o.freeze=!o.freeze,_=>return String::new()}
    let text=format!("run={}\njump={}\nheight={}\nforward={}\n",o.run,u8::from(o.jump),o.height,u8::from(o.forward));
    if crate::log::beside("abilities.ini").is_none_or(|p|crate::remember::write(p,text).is_err()){return tr("Failed to save settings").into()}
    tr("Applied").into()
}
pub fn fill_vitals(p:Ped) { for i in 0..6 { if let Some(r)=native(0x9b2b5774602469a3,&[p[0],p[1],i]) {let mx=f32::from_bits(r[0] as u32);if mx.is_finite()&&mx>0. {ent(0xc3357af4a6e5dec9,p,&[f(mx),i]);}}} }
pub fn refill_focus(p:Ped)->bool {
    if !native(0xa062b76b21937a68,&[p[0],p[1],0]).is_some_and(|r|r[0]&255!=0){return false}
    let amount=||native(0xcb46515410d66217,&[p[0],p[1],0]).map(|r|f32::from_bits(r[0] as u32));
    let Some(mut was)=amount() else{return false};
    for _ in 0..12 { if native(0x8c63a2329e25363c,&[p[0],p[1],0,f(100.),1,0]).is_none(){return false}let Some(now)=amount()else{return false};if now<=was+0.01{break}was=now; }
    true
}
fn vest(g:Game)->String {
    let Some((_,p))=crate::appearance::player(g) else{return tr("No player character right now").into()};
    let profile=crate::addons::joaat("standard_player_armour");
    crate::scriptthread::call(move||ent(0x3a50383585bb93aa,p,&[profile as u64]));
    let max=move||crate::scriptthread::call(move||native(0x9b2b5774602469a3,&[p[0],p[1],1]).map(|r|f32::from_bits(r[0] as u32))).flatten().unwrap_or(0.);
    if max()<=0. {
        if !crate::nap(Duration::from_millis(750)){return tr("Trainer action cancelled").into()}
        if crate::appearance::player(g).is_none_or(|(_,h)|h!=p){return tr("That ped is gone").into()}
        if max()<=0. {
            let male=crate::scriptthread::call(move||yes(0x8b7745b99260a055,p)).unwrap_or(false);
            let item=if male{0x63eebfa8}else{0xaa9decef};
            let Some(i)=crate::wardrobe::items().iter().position(|i|i.id==item)else{return tr("The game has no such piece for this body").into()};
            crate::wardrobe::wear(g,false,i);
            let start=Instant::now();
            while max()<=0. {if start.elapsed()>=Duration::from_secs(15){return tr("The vest did not give this character armour").into()}if !crate::nap(Duration::from_millis(250)){return tr("Trainer action cancelled").into()}if crate::appearance::player(g).is_none_or(|(_,h)|h!=p){return tr("That ped is gone").into()}}
        }
    }
    crate::scriptthread::call(move||{ent(0x3a50383585bb93aa,p,&[profile as u64]);fill_vitals(p);});
    tr("Armour refilled").into()
}
#[derive(Default)]
struct Boost { integ:f32,ramp:f32,since:f32,ground:f32 }
impl Boost {
    fn idle(&mut self){self.integ=0.;self.ramp=0.;}
    fn tick(&mut self,p:Ped,mult:f32,dt:f32){
        self.since+=dt;ent(0x5af5c62ef7a407f0,p,&[f(mult.min(1.15))]);
        let v=velocity(p);let hs=v[0].hypot(v[1]);let air=yes(0xb68dff497791c813,p)||yes(0x0e3b205c046d5efd,p)||yes(0xff5f4068312543a6,p);
        if air||!on_foot(p)||[0xa7e3a4aab81b1688,0xed6a4b3d621cd89c,0xb74019dcac1734b0,0x0a8cf4a1ee838f2e,0x901064eeaad847db,0x0d0ff113d58b1e2a].iter().any(|&id|yes(id,p))||crate::toggles::is_on(23){self.idle();if air&&self.since<0.6&&hs>self.ground+0.5&&hs>0.1{let k=self.ground/hs;set_velocity(p,[v[0]*k,v[1]*k,v[2]]);}return}
        self.ground=hs;
        let base=if yes(0xd3f03e97a81ba832,p){7.}else if yes(0xe890d75d3ad79003,p){4.5}else if yes(0xd464f8e521b3e7b4,p){1.6}else{0.};
        if mult<=1.001||base==0.||hs<0.5*base{self.idle();return}
        let target=base*mult;self.ground=hs.min(target);let ff=(target-base)/0.8;
        self.integ=(self.integ+2.5*(target-hs)*dt/0.8).clamp(-ff,70.);self.ramp=(self.ramp+dt/0.3).min(1.);
        let push=((ff+self.integ)*self.ramp).clamp(0.,70.);if push<=0.{return}
        let fw=native(0xa44f6468dbed263f,&p).map_or([0.;3],|r|to_v3(&r));
        force(p,[(v[0]*fw[1]-v[1]*fw[0])/hs*push,(v[0]*fw[0]+v[1]*fw[1])/hs*push,0.],true);self.since=0.;
    }
}
#[derive(Default)]
struct Jump { active:bool,lifted:bool,in_air:f32,landed:f32,h:[f32;2],carry:bool,blocked:u32,touched:bool,ready:bool,d:[f32;2],last:[f32;3],top:f32,up:f32,flight:f32,integral:[f32;3],previous:Option<[f32;3]> }
impl Jump {
    fn protect(p:Ped,on:bool) {if on||!crate::player::GOD.load(Ordering::Relaxed){ent(0x3bd903475a3c78c9,p,&[on.into()]);ent(0x46f179e0f2f92add,p,&[u64::from(!on)]);}if on||(!crate::toggles::is_on(1)&&!crate::toggles::is_on(18)){ragdoll(p,!on);}}
    fn end(&mut self,p:Ped){if self.active&&exists(p){Self::protect(p,false)}self.active=false;self.lifted=false;}
    fn start(&mut self,p:Ped){
        *self=Self::default();self.active=true;let v=velocity(p);let h=v[0].hypot(v[1]);let fw=native(0xa44f6468dbed263f,&p).map_or([0.,1.,0.],|r|to_v3(&r));let hf=fw[0].hypot(fw[1]).max(0.001);
        self.d=if h>1.{[v[0]/h,v[1]/h]}else{[fw[0]/hf,fw[1]/hf]};self.last=coords(p);self.top=self.last[2];Self::protect(p,true);
    }
    fn tick(&mut self,p:Ped,o:Options,dt:f32){
        if !self.active {if !yes(0xff5f4068312543a6,p)||!on_foot(p)||[0xed6a4b3d621cd89c,0xb74019dcac1734b0,0xa7e3a4aab81b1688].iter().any(|&id|yes(id,p))||taken_over(p,o){return}self.start(p);}
        if taken_over(p,o){self.end(p);return}let air=yes(0xb68dff497791c813,p)||yes(0x0e3b205c046d5efd,p);ragdoll(p,false);
        if !self.lifted {
            if !air{if !yes(0xff5f4068312543a6,p){self.end(p)}return}
            self.in_air+=dt;let v=velocity(p);let up=(2.*9.81*o.height.max(1.)).sqrt();
            if o.forward{self.h=[self.d[0]*up,self.d[1]*up];set_velocity(p,[self.h[0],self.h[1],v[2].max(up)]);}else{if v[2]<up{set_velocity(p,[v[0],v[1],up])}if v[0].hypot(v[1])>self.h[0].hypot(self.h[1]){self.h=[v[0],v[1]];}}
            if self.in_air>=0.12{self.lifted=true;self.carry=self.h[0].hypot(self.h[1])>0.5;self.up=up;self.flight=0.;self.integral=[0.;3];self.previous=None;}return
        }
        let at=coords(p);
        if air&&!self.touched {
            self.landed=0.;self.top=self.top.max(at[2]);let mut v=velocity(p);self.flight+=dt;
            if self.carry{let want=self.h[0].hypot(self.h[1])*dt;let moved=(at[0]-self.last[0]).hypot(at[1]-self.last[1]);self.blocked=if want>0.02&&moved<want/3.{self.blocked+1}else{0};if self.blocked>=6{self.carry=false}}
            let m=self.previous.map_or(v,|old|std::array::from_fn(|i|0.5*(v[i]+old[i])));self.previous=Some(v);
            let e=[if self.carry{self.h[0]-m[0]}else{0.},if self.carry{self.h[1]-m[1]}else{0.},if v[2]< -15.{0.}else{self.up-9.81*self.flight-m[2]}];
            for (i,&error) in e.iter().enumerate(){self.integral[i]=if i<2&&!self.carry{0.}else{(self.integral[i]+error*dt).clamp(-20.,20.)};}
            force(p,std::array::from_fn(|i|(0.8*e[i]+if i<2{4.}else{2.}*self.integral[i]).clamp(-20.,20.)),false);
            if v[2]< -15.{#[repr(align(16))]struct Out([f32;4]);let mut z=Out([0.;4]);let mut normal=Out([0.;4]);let a=v3([at[0],at[1],1000.]);if native(0x9ce61954d5d63565,&[a[0],a[1],z.0.as_mut_ptr() as u64,normal.0.as_mut_ptr() as u64]).is_some_and(|r|r[0]&255!=0)&&z.0[0].is_finite()&&at[2]-z.0[0]<4f32.max(-v[2]*0.25)&&at[2]>z.0[0]-1.{v[2]= -12.;set_velocity(p,v);}}
            self.last=at;return
        }
        self.last=at;if air{return}self.touched=true;
        if !yes(0xff5f4068312543a6,p){self.ready=true}else if self.ready{self.start(p);return}
        if self.landed==0.&&self.top-at[2]>=3.5{ent(0x834cdf67555cb075,p,&[0,0]);set_velocity(p,[0.;3]);self.top=at[2];}
        self.landed+=dt;if self.landed>=1.{self.end(p)}
    }
}
#[derive(Default)]
struct Fall { air:bool,peak:f32,last:f32,anchor:f32,stuck:f32,landed:f32,cooldown:f32 }
impl Fall {
    fn tick(&mut self,p:Ped,o:Options,dt:f32){
        self.cooldown=(self.cooldown-dt).max(0.);
        if taken_over(p,o)||[0xed6a4b3d621cd89c,0xb74019dcac1734b0,0xa7e3a4aab81b1688,0x0a8cf4a1ee838f2e,0x901064eeaad847db,0xf0e3edff82317425].into_iter().any(|id|yes(id,p)){*self=Self::default();return}
        let z=coords(p)[2];let air=yes(0xb68dff497791c813,p);if !z.is_finite()|| (self.last!=0.&&(z-self.last).abs()>15.){*self=Self::default();self.last=z;return}
        let mut recover=false;
        if air {
            if !self.air {self.peak=if self.landed>0.{self.peak.max(z)}else{z};self.air=true;self.landed=0.;self.stuck=0.;self.anchor=z;}
            self.peak=self.peak.max(z);
            if self.peak-z>=3.5 {
                if self.stuck==0.&&(z-self.last).abs()<0.03{self.stuck=dt;self.anchor=z;}
                else if self.stuck>0.{if(z-self.anchor).abs()>0.25{self.stuck=0.}else{self.stuck+=dt;recover=self.stuck>=0.25&&self.cooldown<=0.;}}
            }
        }else if self.air {self.air=false;self.stuck=0.;if self.peak-z>=3.5{self.landed=dt;}}
        else if self.landed>0.{self.landed+=dt;recover=self.landed>=0.1&&self.cooldown<=0.;}
        self.last=z;
        if recover{ent(0x834cdf67555cb075,p,&[0,0]);set_velocity(p,[0.;3]);*self=Self{last:z,cooldown:0.35,..Default::default()};}
    }
}
fn taken_over(p:Ped,o:Options)->bool{o.freeze||crate::teleport::busy()||crate::toggles::is_on(23)||crate::toggles::is_on(39)||!on_foot(p)||dead(p)}
#[derive(Default)]
struct Runtime { ped:Ped,last:Option<Instant>,next:Option<Instant>,regen_next:Option<Instant>,regen_hp:i32,regen_wait:Option<Instant>,boost:Boost,jump:Jump,fall:Fall,ragdoll_held:bool,run_held:bool,frozen:bool,armour:[f32;2],focus:Option<f32> }
fn runtime()->&'static Mutex<Runtime>{static R:OnceLock<Mutex<Runtime>>=OnceLock::new();R.get_or_init(||Mutex::new(Runtime::default()))}
/// Called only on the elected script thread; no queued calls or sleeps here.
pub fn tick(){
    let o=*options().lock().unwrap();let mut r=runtime().lock().unwrap();let now=Instant::now();
    let Some(h)=native(0x6471f11ff69d8a77,&[])else{return};let p=[h[0],h[1]];if !exists(p){return}
    if r.ped!=p{let old=r.ped;r.jump.end(old);if exists(old){if r.ragdoll_held{ragdoll(old,true);}if r.run_held{ent(0x5af5c62ef7a407f0,old,&[f(1.)]);}if r.frozen{ent(0x294e68ab82610485,old,&[0]);}}*r=Runtime{ped:p,..Default::default()};}
    let dt=r.last.map_or(0.,|last|now.duration_since(last).as_secs_f32().min(0.1));r.last=Some(now);
    if o.freeze!=r.frozen {ent(0x294e68ab82610485,p,&[o.freeze.into()]);r.frozen=o.freeze;}
    let mult=if crate::toggles::is_on(32){o.run.max(1.5)}else{o.run};
    if mult>1.001&&!taken_over(p,o){r.boost.tick(p,mult,dt);r.run_held=true;}else if r.run_held{ent(0x5af5c62ef7a407f0,p,&[f(1.)]);r.run_held=false;r.boost.idle();}
    if o.jump{r.jump.tick(p,o,dt)}else{r.jump.end(p)}
    if crate::toggles::is_on(1){ragdoll(p,false);r.ragdoll_held=true;if !r.jump.active{r.fall.tick(p,o,dt);}}
    else if r.ragdoll_held{if !r.jump.active&&!crate::toggles::is_on(18){ragdoll(p,true);}r.ragdoll_held=false;r.fall=Fall::default();}
    if crate::toggles::is_on(16)&&r.regen_next.is_none_or(|at|now>=at){
        r.regen_next=Some(now+Duration::from_millis(500));let hp=native(0x158c3f087dc97878,&p).map_or(0,|r|r[0] as i32);let mx=native(0x92e8f3c3ea28a89f,&[p[0],p[1],0]).map_or(0,|r|r[0] as i32);
        if hp<r.regen_hp{r.regen_wait=Some(now+Duration::from_millis(1500))}r.regen_hp=hp;
        if hp>0&&mx>hp&&r.regen_wait.is_none_or(|at|now>=at)&&!dead(p){let next=(hp+(mx/25).max(1)).min(mx);ent(0x742054ea53d89812,p,&[next as u64,0,0,0,0]);r.regen_hp=next;}
    }else if !crate::toggles::is_on(16){r.regen_hp=0;r.regen_wait=None;r.regen_next=None;}
    if r.next.is_none_or(|at|now>=at){r.next=Some(now+Duration::from_millis(250));if crate::toggles::is_on(3){refill_focus(p);}r.focus=native(0xa062b76b21937a68,&[p[0],p[1],0]).filter(|r|r[0]&255!=0).and_then(|_|native(0xcb46515410d66217,&[p[0],p[1],0])).map(|r|f32::from_bits(r[0] as u32));r.armour=[native(0x8a0d044446e8fb87,&[p[0],p[1],1]),native(0x9b2b5774602469a3,&[p[0],p[1],1])].map(|r|r.map_or(0.,|r|f32::from_bits(r[0] as u32)));}
}
pub fn shutdown(){crate::scriptthread::call(||{let mut r=runtime().lock().unwrap();let p=r.ped;r.jump.end(p);if exists(p){if r.ragdoll_held{ragdoll(p,true);}if r.run_held{ent(0x5af5c62ef7a407f0,p,&[f(1.)]);}if r.frozen{ent(0x294e68ab82610485,p,&[0]);}}*r=Runtime::default();});}

pub fn frozen()->bool{options().lock().unwrap().freeze}
