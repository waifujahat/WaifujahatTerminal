/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Inline Intelligence bridge
 * Purpose : Owns a bounded per-session local pipe and explicit user acceptance.
 */
use std::{ffi::c_void, fs::File, io::{Read,Write}, os::windows::io::{AsRawHandle,FromRawHandle,RawHandle},
    sync::{Arc,Mutex,OnceLock,mpsc::{sync_channel,SyncSender},atomic::{AtomicBool,AtomicU32,Ordering}}, thread::{self,JoinHandle}, time::{Duration,Instant}};
use super::{PengirimSinyalRuntime, intelligence_lanjutan::{Context,Input,Kind,Offer,Session},project_discovery::{self,ProjectSnapshot}};

type Handle = *mut c_void;
#[link(name="kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(name:*const u16,open:u32,mode:u32,max:u32,out_size:u32,in_size:u32,timeout:u32,security:*mut c_void)->Handle;
    fn ConnectNamedPipe(pipe:Handle,overlapped:*mut c_void)->i32;
    fn DisconnectNamedPipe(pipe:Handle)->i32;
    fn GetNamedPipeClientProcessId(pipe:Handle,pid:*mut u32)->i32;
}
#[link(name="bcrypt")]
unsafe extern "system" {fn BCryptGenRandom(algorithm:Handle,buffer:*mut u8,length:u32,flags:u32)->i32;}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct InlineOffer {pub kind:Kind,pub text:String}
impl From<Offer> for InlineOffer {
    fn from(o:Offer)->Self{Self{kind:o.kind,text:o.text.to_owned()}}
}
impl InlineOffer {
    fn replacement(&self)->Option<&str>{(self.kind!=Kind::Warning).then_some(self.text.as_str())}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct InlineView {pub text:String,pub offers:Vec<InlineOffer>,pub selected:usize}

struct ProjectInput {prompt:u64,revision:u64,text:String}
enum Pending {Static(usize),Project(ProjectInput,String)}
struct Gate {
    session:Session,armed:bool,view:Option<InlineView>,presented:bool,pending:Option<Pending>,
    project_prompt:u64,project:Option<ProjectSnapshot>,project_input:Option<ProjectInput>,
}
impl Gate {
    fn new()->Self{Self{session:Session::new(1),armed:false,view:None,presented:false,pending:None,project_prompt:0,project:None,project_input:None}}
    fn clear(&mut self){self.armed=false;self.view=None;self.presented=false;self.pending=None;self.project_input=None;}
    fn suspend_presentation(&mut self){self.presented=false;}
    fn arm(&mut self){self.clear();self.armed=true;}
    fn publish_cmdlets(&mut self,prompt:u64,mask:u64)->bool {
        if !self.session.set_cmdlets(prompt,mask){return false;}
        self.clear();true
    }
    fn publish_project(&mut self,prompt:u64)->bool{self.publish_context(prompt,None)}
    fn publish_context(&mut self,prompt:u64,mask:Option<u64>)->bool{
        if prompt<=self.project_prompt || !self.session.can_publish_project(prompt){return false;}
        if let Some(mask)=mask && !self.session.set_cmdlets(prompt,mask){return false;}
        self.project_prompt=prompt;self.project=None;self.clear();true
    }
    fn finish_project(&mut self,prompt:u64,project:impl Into<ProjectSnapshot>)->bool{
        if prompt!=self.project_prompt || self.project.is_some(){return false;}
        self.project=Some(project.into());self.clear();true
    }
    fn project_for(&self,prompt:u64)->Option<&ProjectSnapshot>{(prompt==self.project_prompt).then_some(self.project.as_ref()).flatten()}
    fn context(&self,prompt:u64,text:&str)->Context{self.project_for(prompt).map_or_else(Context::default,|p|p.context(text))}
    fn update(&mut self,input:Input<'_>)->bool {
        if !self.armed{return false;}
        if input.prompt<self.project_prompt{self.clear();return true;}
        let input=Input{context:self.context(input.prompt,input.text),..input};
        let Some(static_offers)=self.session.update_checked(input)else{self.clear();return true;};
        if input.prompt>self.project_prompt{self.project_prompt=input.prompt;self.project=None;}
        self.pending=None;self.presented=false;self.project_input=None;
        let mut offers:Vec<InlineOffer>=static_offers.into_iter().map(InlineOffer::from).collect();
        if (matches!(input.text.split(' ').next(),Some("git"|"cmake"|"ctest"|"dotnet"|"npm"|"pnpm"|"yarn"|"bun"|"python"|"py"|"uv"|"poetry"|"pytest"|"make"|"gmake"|"mingw32-make"|"just"))
            || !offers.iter().any(|o|o.replacement().is_some())) && let Some(project)=self.project_for(input.prompt){
            let project_offers=project.choices(input);
            if !project_offers.is_empty() || project.owns_node_slot(input) || project.owns_task_slot(input) || project.owns_git_slot(input){
                offers=project_offers.into_iter().map(|text|InlineOffer{kind:Kind::Prediction,text}).collect();
                if !offers.is_empty(){self.project_input=Some(ProjectInput{prompt:input.prompt,revision:input.revision,text:input.text.to_owned()});}
            }
        }
        self.view=(!offers.is_empty()).then(||InlineView{text:input.text.to_owned(),offers,selected:0});true
    }
    fn present(&mut self)->Option<InlineView>{self.presented=self.view.is_some();self.view.clone()}
    fn move_selection(&mut self,down:bool)->bool{
        let Some(v)=self.view.as_mut().filter(|_|self.presented)else{return false;};
        v.selected=if down{(v.selected+1).min(v.offers.len()-1)}else{v.selected.saturating_sub(1)};true
    }
    fn authorize(&mut self)->bool{
        self.pending=self.view.as_ref().filter(|_|self.presented).and_then(|v|{
            let replacement=v.offers.get(v.selected)?.replacement()?;
            Some(match self.project_input.take(){Some(input)=>Pending::Project(input,replacement.to_owned()),None=>Pending::Static(v.selected)})
        });
        self.armed=false;self.view=None;self.presented=false;self.pending.is_some()
    }
    fn accept(&mut self,input:Input<'_>)->Option<String>{
        let pending=self.pending.take()?;if input.prompt<self.project_prompt{return None;}
        let input=Input{context:self.context(input.prompt,input.text),..input};
        match pending{
            Pending::Static(index)=>self.session.accept(input,index).map(str::to_owned),
            Pending::Project(cached,replacement)=>{
                if input.session!=1 || input.prompt!=cached.prompt || input.revision!=cached.revision || input.text!=cached.text
                    || !self.project_for(input.prompt)?.choices(input).contains(&replacement){return None;}
                Some(replacement)
            }
        }
    }
}
struct Shared {
    gate:Mutex<Gate>,pid:AtomicU32,stop:AtomicBool,dirty:AtomicBool,signal:OnceLock<PengirimSinyalRuntime>,project_tx:OnceLock<SyncSender<(u64,String)>>,
}
impl Shared {
    fn notify(&self){self.dirty.store(true,Ordering::Release);if let Some(s)=self.signal.get(){s.beri_sinyal();}}
}
pub struct InlineBridge {shared:Arc<Shared>,worker:Option<JoinHandle<()>>,name:String,token:String}
impl InlineBridge {
    pub fn start()->Option<Self>{
        let mut random=[0u8;32];
        if unsafe{BCryptGenRandom(std::ptr::null_mut(),random.as_mut_ptr(),32,2)}!=0{return None;}
        let name=format!("waifujahat-inline-{}",hex(&random[..16]));let token=hex(&random[16..]);
        let wide:Vec<u16>=format!(r"\\.\pipe\{name}").encode_utf16().chain(Some(0)).collect();
        let raw=unsafe{CreateNamedPipeW(wide.as_ptr(),0x00080003,0x00000009,1,1024,1024,100,std::ptr::null_mut())};
        if raw as isize == -1{return None;}
        let pipe=unsafe{File::from_raw_handle(raw as RawHandle)};
        let shared=Arc::new(Shared{gate:Mutex::new(Gate::new()),pid:AtomicU32::new(0),stop:AtomicBool::new(false),dirty:AtomicBool::new(false),signal:OnceLock::new(),project_tx:OnceLock::new()});
        start_project_worker(&shared);
        super::command_discovery::start();
        let worker_shared=Arc::clone(&shared);let worker_token=token.clone();
        let worker=thread::Builder::new().name("waifujahat-inline-pipe".into()).spawn(move||serve(pipe,worker_shared,&worker_token)).ok()?;
        Some(Self{shared,worker:Some(worker),name,token})
    }
    pub fn name(&self)->&str{&self.name}
    pub fn token(&self)->&str{&self.token}
    pub fn bind_pid(&self,pid:u32){self.shared.pid.store(pid,Ordering::Release);}
    pub fn signal(&self,s:PengirimSinyalRuntime){let _=self.shared.signal.set(s);}
    pub fn changed(&self)->bool{self.shared.dirty.swap(false,Ordering::AcqRel)}
    pub fn clear(&self){if let Ok(mut g)=self.shared.gate.lock(){g.clear();}}
    pub fn arm(&self){if let Ok(mut g)=self.shared.gate.lock(){g.arm();}}
    pub fn suspend_presentation(&self){if let Ok(mut g)=self.shared.gate.lock(){g.suspend_presentation();}}
    pub fn present(&self)->Option<InlineView>{self.shared.gate.lock().ok()?.present()}
    pub fn move_selection(&self,down:bool)->bool{self.shared.gate.lock().is_ok_and(|mut g|g.move_selection(down))}
    pub fn dismiss(&self)->bool{self.shared.gate.lock().is_ok_and(|mut g|{let value=g.presented;g.clear();value})}
    pub fn authorize(&self)->bool{self.shared.gate.lock().is_ok_and(|mut g|g.authorize())}
}
impl Drop for InlineBridge {
    fn drop(&mut self){self.shared.stop.store(true,Ordering::Release);if let Some(worker)=self.worker.take(){let _=worker.join();}}
}
fn start_project_worker(shared:&Arc<Shared>){
    let (tx,rx)=sync_channel::<(u64,String)>(1);let weak=Arc::downgrade(shared);
    if thread::Builder::new().name("waifujahat-project-discovery".into()).spawn(move||{
        while let Ok((prompt,path))=rx.recv(){
            if let Some(project)=project_discovery::discover(&path){
                let Some(shared)=weak.upgrade()else{break;};
                if shared.stop.load(Ordering::Acquire){break;}
                let changed=shared.gate.lock().is_ok_and(|mut g|g.finish_project(prompt,project));
                if changed{shared.notify();}
            }
        }
    }).is_ok(){let _=shared.project_tx.set(tx);}
}
fn hex(data:&[u8])->String{
    use std::fmt::Write as _;
    let mut result=String::with_capacity(data.len()*2);for b in data{let _=write!(result,"{b:02x}");}result
}
fn unhex(value:&str)->Option<String>{
    if value.len()>512 || !value.len().is_multiple_of(2) || !value.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
    String::from_utf8((0..value.len()).step_by(2).map(|i|u8::from_str_radix(&value[i..i+2],16)).collect::<Result<Vec<_>,_>>().ok()?).ok()
}
fn respond(shared:&Shared,request:&str,token:&str)->String{
    let f:Vec<_>=request.split('|').collect();
    if f[0]!=token{return "N".into();}
    if (f.len()==5 && f[1]=="1" && f[3]=="P") || (f.len()==6 && f[1]=="1" && f[3]=="C") {
        let combined=f[3]=="C";
        let mask=if combined && f[4]!="-"{let Ok(mask)=f[4].parse::<u64>()else{return "N".into();};Some(mask)}else{None};
        let (Ok(prompt),Some(path))=(f[2].parse::<u64>(),unhex(f[if combined{5}else{4}]))else{return "N".into();};
        let Ok(mut gate)=shared.gate.lock()else{return "N".into();};
        let accepted=if combined{gate.publish_context(prompt,mask)}else{gate.publish_project(prompt)};
        if !accepted{return "N".into();}
        drop(gate);shared.notify();
        if !path.is_empty() && let Some(tx)=shared.project_tx.get(){let _=tx.try_send((prompt,path));}
        return f[3].into();
    }
    if f.len()==5 && f[1]=="1" && f[3]=="D" {
        let (Ok(prompt),Ok(mask))=(f[2].parse::<u64>(),f[4].parse::<u64>()) else{return "N".into();};
        let Ok(mut gate)=shared.gate.lock()else{return "N".into();};
        if gate.publish_cmdlets(prompt,mask){drop(gate);shared.notify();return "D".into();}
        return "N".into();
    }
    if f.len()!=8{return "N".into();}
    let (Some(session),Some(prompt),Some(revision),Some(cursor),Some(text))=(f[1].parse().ok(),f[2].parse().ok(),f[3].parse().ok(),f[5].parse().ok(),unhex(f[7]))else{return "N".into();};
    let selected=match f[6]{"0"=>false,"1"=>true,_=>return "N".into()};
    let input=Input{session,prompt,revision,cursor,selected,text:&text,context:Context::default()};
    let Ok(mut gate)=shared.gate.lock()else{return "N".into();};
    gate.session.set_discovery(super::command_discovery::snapshot());
    match f[4]{
        "S"=>{let changed=gate.update(input);drop(gate);if changed{shared.notify();}"N".into()},
        "A"=>gate.accept(input).map_or_else(||"N".into(),|s|format!("A|{}",hex(s.as_bytes()))),
        _=>"N".into(),
    }
}
fn serve(mut pipe:File,shared:Arc<Shared>,token:&str){
    let raw=pipe.as_raw_handle() as Handle;
    while !shared.stop.load(Ordering::Acquire){
        let connected=unsafe{ConnectNamedPipe(raw,std::ptr::null_mut())}!=0 || std::io::Error::last_os_error().raw_os_error()==Some(535);
        if !connected{thread::sleep(Duration::from_millis(12));continue;}
        let mut pid=0;
        let valid=unsafe{GetNamedPipeClientProcessId(raw,&mut pid)}!=0 && pid!=0 && pid==shared.pid.load(Ordering::Acquire);
        if valid {
            let deadline=Instant::now()+Duration::from_millis(120);
            let mut frame=Vec::with_capacity(640);let mut buf=[0u8;128];
            while Instant::now()<deadline && !shared.stop.load(Ordering::Acquire){
                match pipe.read(&mut buf){
                    Ok(n) if n>0=>{frame.extend_from_slice(&buf[..n]);if frame.len()>640 || frame.contains(&b'\n'){break;}},
                    Err(e) if !matches!(e.raw_os_error(),Some(232|536))=>break,
                    _=>thread::sleep(Duration::from_millis(2)),
                }
            }
            let result=if frame.len()<=640 && frame.last()==Some(&b'\n') && !frame[..frame.len()-1].contains(&b'\n'){
                std::str::from_utf8(&frame[..frame.len()-1]).map_or_else(|_|"N".into(),|s|respond(&shared,s,token))
            }else{"N".into()};
            let response=format!("{result}\n");
            let _=pipe.write_all(response.as_bytes());
            let end=Instant::now()+Duration::from_millis(120);
            while Instant::now()<end && !shared.stop.load(Ordering::Acquire){
                match pipe.read(&mut buf){Err(e) if !matches!(e.raw_os_error(),Some(232|536))=>break,_=>thread::sleep(Duration::from_millis(2))}
            }
        }
        unsafe{DisconnectNamedPipe(raw)};
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn input(text:&str,revision:u64)->Input<'_>{Input{session:1,prompt:1,revision,cursor:text.len(),selected:false,text,context:Context::default()}}
    #[test]fn cmdlet_snapshot_clears_pending_gate(){let mut g=Gate::new();assert!(g.publish_cmdlets(1,1));g.arm();assert!(g.update(input("Get-Jo",1)));assert!(g.present().is_some());assert!(g.authorize());assert!(g.publish_cmdlets(2,0));assert_eq!(g.accept(input("Get-Jo",1)).as_deref(),None);}
    #[test]fn cmdlet_snapshot_rejects_unbounded_or_repeat(){let mut g=Gate::new();assert!(!g.publish_cmdlets(0,0));assert!(!g.publish_cmdlets(1,1<<63));assert!(g.publish_cmdlets(1,1));assert!(!g.publish_cmdlets(1,0));}
    #[test]fn repaint_preserves_armed_input_before_snapshot(){let mut g=Gate::new();g.arm();g.suspend_presentation();assert!(g.update(input("cargo b",1)));g.present();assert!(g.authorize());assert_eq!(g.accept(input("cargo b",1)).as_deref(),Some("cargo build"));}
    #[test]fn repaint_preserves_ranked_view_and_resumes(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));let before=g.present().unwrap();g.suspend_presentation();assert!(!g.move_selection(true));let restored=g.present().unwrap();assert_eq!(before,restored);assert!(g.authorize());assert_eq!(g.accept(input("cargo tset",1)).as_deref(),Some("cargo test"));}
    #[test]fn hidden_offer_cannot_authorize(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();g.suspend_presentation();assert!(!g.authorize());assert_eq!(g.accept(input("cargo tset",1)).as_deref(),None);}
    #[test]fn repaint_preserves_already_authorized_tab(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();assert!(g.authorize());g.suspend_presentation();assert_eq!(g.accept(input("cargo tset",1)).as_deref(),Some("cargo test"));assert_eq!(g.accept(input("cargo tset",1)).as_deref(),None);}
    #[test]fn no_armed_input_no_offer(){let mut g=Gate::new();assert!(!g.update(input("cargo tset",1)));assert!(g.present().is_none());}
    #[test]fn unpresented_offer_cannot_accept(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));assert!(!g.authorize());assert_eq!(g.accept(input("cargo tset",1)).as_deref(),None);}
    #[test]fn explicit_tab_replaces_exactly_once(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();assert!(g.authorize());assert_eq!(g.accept(input("cargo tset",1)).as_deref(),Some("cargo test"));assert_eq!(g.accept(input("cargo tset",1)).as_deref(),None);}
    #[test]fn stale_cursor_fails(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();g.authorize();assert_eq!(g.accept(Input{cursor:9,..input("cargo tset",1)}).as_deref(),None);}
    #[test]fn clear_cancels_pending(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();g.authorize();g.clear();assert_eq!(g.accept(input("cargo tset",1)).as_deref(),None);}
    #[test]fn warning_cannot_authorize(){let mut g=Gate::new();g.arm();g.update(input("git commit -m",1));g.present();assert!(!g.authorize());}
    #[test]fn selection_uses_ranked_index(){let mut g=Gate::new();g.arm();g.update(input("cargo test --no",1));let v=g.present().unwrap();assert!(g.move_selection(true));assert!(g.authorize());assert_eq!(g.accept(input("cargo test --no",1)).as_deref(),v.offers[1].replacement());}
    #[test]fn unsupported_input_disarms(){let mut g=Gate::new();g.arm();g.update(input("cargo tset",1));g.present();g.clear();assert!(!g.update(input("cargo tset",2)));assert!(g.present().is_none());}

    fn project()->project_discovery::CargoProject{let text="[package]\nname='demo-rust'\n[features]\nfast=[]";project_discovery::parse(text.as_bytes()).unwrap()}
    #[test]fn project_prompt_guards(){let mut g=Gate::new();assert!(!g.publish_project(0));assert!(g.publish_project(1));assert!(!g.publish_project(1));assert!(!g.finish_project(0,project()));assert!(g.finish_project(1,project()));assert!(!g.finish_project(1,project()));assert!(g.publish_project(2));assert!(g.project_for(1).is_none());assert!(!g.finish_project(1,project()));}
    #[test]fn project_explicit_tab_once(){let mut g=Gate::new();assert!(g.publish_project(1));assert!(g.finish_project(1,project()));let i=input("cargo check --features fa",1);g.arm();assert!(g.update(i));assert!(!g.authorize());g.arm();let i=Input{revision:2,..i};g.update(i);assert_eq!(g.present().unwrap().offers[0].text,"cargo check --features fast");assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some("cargo check --features fast"));assert!(g.accept(i).is_none());}
    #[test]fn project_stale_acceptance(){let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project());let i=input("cargo check --features fa",1);g.arm();g.update(i);g.present();g.authorize();assert!(g.accept(Input{revision:2,..i}).is_none());g.arm();let i=Input{revision:3,..i};g.update(i);g.present();g.authorize();assert!(g.publish_project(2));assert!(g.accept(i).is_none());}
    #[test]fn project_session_and_missing_prompt(){let mut g=Gate::new();let mut other=Gate::new();g.publish_project(1);g.finish_project(1,project());let i=input("cargo check --features fa",1);other.arm();other.update(i);assert!(other.present().is_none());g.arm();g.update(Input{prompt:2,..i});assert!(g.present().is_none());}
    #[test]fn project_late_and_replayed_input(){let mut g=Gate::new();let i=input("cargo check --features fa",1);g.arm();g.update(i);assert!(!g.publish_project(1));g.publish_project(2);g.finish_project(2,project());g.arm();g.update(Input{prompt:2,..i});g.arm();g.update(Input{prompt:2,..i});assert!(g.present().is_none());}
    #[test]fn project_combined_refresh_across_prompts(){
        let mut g=Gate::new();
        let manifest=b"[package]\nname='demo-rust'\n[features]\nfast=[]\n[[bin]]\nname='demo-cli'\n[[example]]\nname='quickstart'";
        for (index,(prefix,expected)) in [("cargo check --features fa","cargo check --features fast"),("cargo test -p demo","cargo test -p demo-rust"),
            ("cargo run --bin demo","cargo run --bin demo-cli"),("cargo run --example qui","cargo run --example quickstart"),("cargo check --features fa","cargo check --features fast")].into_iter().enumerate(){
            let prompt=index as u64+1;let i=Input{prompt,..input(prefix,prompt)};
            assert!(g.publish_context(prompt,Some(1)));
            assert!(g.project_for(prompt).is_none());assert!(g.finish_project(prompt,project_discovery::parse(manifest).unwrap()));
            g.arm();assert!(g.update(i));assert_eq!(g.present().unwrap().offers[0].text,expected);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(expected));assert!(g.accept(i).is_none());
            g.clear();
        }
    }
    #[test]fn project_combined_missing_mask_and_invalid_snapshot(){
        let mut g=Gate::new();assert!(!g.publish_context(1,Some(1<<63)));
        assert_eq!(g.project_prompt,0);assert!(g.publish_context(1,Some(1)));assert!(g.finish_project(1,project()));
        g.arm();g.update(input("Get-Jo",1));assert!(g.present().is_some());
        assert!(!g.publish_context(1,None));assert!(g.publish_context(2,None));assert!(g.project_for(1).is_none());
        g.arm();g.update(Input{prompt:2,..input("Get-Jo",2)});assert!(g.present().is_none());
        assert!(g.finish_project(2,project()));g.arm();let i=Input{prompt:2,..input("cargo check --features fa",3)};g.update(i);
        assert!(g.present().is_some());assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some("cargo check --features fast"));
    }
    #[test]fn project_combined_frame_auth_and_bounds(){
        let shared=Shared{gate:Mutex::new(Gate::new()),pid:AtomicU32::new(0),stop:AtomicBool::new(false),dirty:AtomicBool::new(false),
            signal:OnceLock::new(),project_tx:OnceLock::new()};
        for frame in ["wrong|1|1|C|1|","fixture|2|1|C|1|","fixture|1|0|C|1|","fixture|1|1|C|9223372036854775808|",
            "fixture|1|1|C|bad|","fixture|1|1|C|1|zz","fixture|1|1|C|1"]{assert_eq!(respond(&shared,frame,"fixture"),"N");}
        assert_eq!(shared.gate.lock().unwrap().project_prompt,0);
        assert_eq!(respond(&shared,"fixture|1|1|C|1|","fixture"),"C");
        assert_eq!(respond(&shared,"fixture|1|1|C|-|","fixture"),"N");
        assert_eq!(respond(&shared,"fixture|1|2|C|-|","fixture"),"C");
        assert_eq!(shared.gate.lock().unwrap().project_prompt,2);
    }
    #[test]fn unified_context_refresh_and_explicit_acceptance(){
        let mut g=Gate::new();
        for (idx,(text,want)) in [("cargo check --features fa","cargo check --features fast"),("cmake --preset de","cmake --preset dev"),("dotnet build De","dotnet build Demo.csproj"),("dotnet build Demo.csproj -c Pro","dotnet build Demo.csproj -c Profile"),("cargo check --features fa","cargo check --features fast")].into_iter().enumerate(){
            let prompt=idx as u64+1;assert!(g.publish_context(prompt,Some(1)));assert!(g.finish_project(prompt,project_discovery::combined_fixture()));
            let i=Input{prompt,..input(text,prompt)};g.arm();assert!(g.update(i));assert_eq!(g.present().unwrap().offers[0].text,want);assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
    }
    #[test]fn expanded_project_explicit_tab_and_stale_guard(){
        let mut g=Gate::new();
        for (idx,(text,want)) in [("npm run de","npm run deploy"),("npm run build:","npm run build:preview"),
            ("uv run insp","uv run inspect-local"),("python -m pytest integ","python -m pytest integration_tests")].into_iter().enumerate(){
            let prompt=idx as u64+1;assert!(g.publish_context(prompt,Some(1)));assert!(g.finish_project(prompt,project_discovery::combined_fixture()));
            let i=Input{prompt,..input(text,prompt)};g.arm();assert!(g.update(i));assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.publish_context(5,Some(1));g.finish_project(5,project_discovery::combined_fixture());
        let i=Input{prompt:5,..input("npm run build:p",5)};g.arm();g.update(i);g.present();assert!(g.authorize());
        assert!(g.accept(Input{revision:6,..i}).is_none());
    }
    #[test]fn expanded_node_slot_suppresses_guessed_script(){
        let mut g=Gate::new();g.publish_context(1,Some(1));g.finish_project(1,project_discovery::combined_fixture());
        g.arm();g.update(input("npm run te",1));assert!(g.present().is_none());
        g.arm();g.update(input("npm run deploy",2));assert!(g.present().is_none());
        assert!(g.publish_context(2,None));g.arm();g.update(Input{prompt:2,..input("npm run te",3)});
        assert!(g.present().is_some());
    }
    #[test]fn task_runner_explicit_tab_and_stale_guard(){
        let mut g=Gate::new();
        for (idx,(text,want)) in [("make comp","make compile-local"),("gmake lint-l","gmake lint-local"),("mingw32-make pack","mingw32-make package-preview"),("just syn","just sync-local")].into_iter().enumerate(){
            let prompt=idx as u64+1;assert!(g.publish_context(prompt,Some(1)));assert!(g.finish_project(prompt,project_discovery::combined_fixture()));
            let i=Input{prompt,..input(text,prompt)};g.arm();assert!(g.update(i));assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        assert!(g.publish_context(5,None));assert!(g.finish_project(5,project_discovery::combined_fixture()));
        g.arm();g.update(Input{prompt:5,..input("make compile-local",5)});assert!(g.present().is_none());
        g.arm();g.update(Input{prompt:5,..input("just missing",6)});assert!(g.present().is_none());
        let i=Input{prompt:5,..input("make comp",7)};g.arm();g.update(i);g.present();assert!(g.authorize());
        assert!(g.publish_context(6,None));assert!(g.accept(i).is_none());
    }
    #[test]fn git_branch_explicit_tab_stale_guard(){
        let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project_discovery::git_fixture());
        for (revision,text,want) in [(1,"git switch fea","git switch feature/terminal"),(2,"git branch --list re","git branch --list release-stable")]{
            let i=input(text,revision);g.arm();g.update(i);assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.arm();g.update(input("git switch missing",3));assert!(g.present().is_none());g.arm();g.update(input("git switch main",4));assert!(g.present().is_none());
        let i=input("git switch fea",5);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.accept(Input{revision:6,..i}).is_none());
        let i=Input{revision:6,..i};g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_project(2));assert!(g.accept(i).is_none());
    }
    #[test]fn git_tag_explicit_tab_stale_guard(){
        let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project_discovery::git_fixture());
        for (revision,text,want) in [(1,"git tag --list v0","git tag --list v0.2.0"),(2,"git show refs/tags/v1","git show refs/tags/v1.0.0")]{
            let i=input(text,revision);g.arm();g.update(i);assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.arm();g.update(input("git tag --list missing",3));assert!(g.present().is_none());
        g.arm();g.update(input("git tag --list v0.2.0",4));assert!(g.present().is_none());
        let i=input("git tag --list v0",5);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.accept(Input{revision:6,..i}).is_none());
        let i=Input{revision:6,..i};g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_project(2));assert!(g.accept(i).is_none());
    }
    #[test]fn git_remote_explicit_tab_stale_guard(){
        let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project_discovery::git_fixture());
        for (revision,text,want) in [(1,"git branch -r --list origin/ma","git branch -r --list origin/main"),
            (2,"git show refs/remotes/origin/feature-2","git show refs/remotes/origin/feature-2027")]{
            let i=input(text,revision);g.arm();g.update(i);assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.arm();g.update(input("git branch -r --list origin/missing",3));assert!(g.present().is_none());
        g.arm();g.update(input("git show refs/remotes/origin/main",4));assert!(g.present().is_none());
        let i=input("git show refs/remotes/origin/ma",5);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.accept(Input{revision:6,..i}).is_none());
        let i=Input{revision:6,..i};g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_project(2));assert!(g.accept(i).is_none());
    }
    #[test]fn git_inspection_explicit_tab_stale_guard(){
        let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project_discovery::git_fixture());
        for (revision,text,want) in [(1,"git show refs/heads/ma","git show refs/heads/main"),
            (2,"git log refs/tags/v1","git log refs/tags/v1.0.0"),(3,"git log --oneline refs/remotes/origin/ma","git log --oneline refs/remotes/origin/main")]{
            let i=input(text,revision);g.arm();g.update(i);assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.arm();g.update(input("git log refs/heads/missing",4));assert!(g.present().is_none());
        g.arm();g.update(input("git log refs/heads/main",5));assert!(g.present().is_none());
        let i=input("git log --oneline refs/heads/ma",6);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.accept(Input{revision:7,..i}).is_none());
        let i=Input{revision:7,..i};g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_project(2));assert!(g.accept(i).is_none());
    }
    #[test]fn git_diff_explicit_tab_stale_guard(){
        let mut g=Gate::new();g.publish_project(1);g.finish_project(1,project_discovery::git_fixture());
        for (revision,text,want) in [(1,"git diff refs/heads/ma","git diff refs/heads/main"),
            (2,"git diff --stat refs/tags/v1","git diff --stat refs/tags/v1.0.0"),
            (3,"git diff --name-only refs/remotes/origin/ma","git diff --name-only refs/remotes/origin/main"),
            (4,"git diff --name-status refs/tags/v0","git diff --name-status refs/tags/v0.2.0"),
            (5,"git diff --cached refs/heads/ma","git diff --cached refs/heads/main")]{
            let i=input(text,revision);g.arm();g.update(i);assert_eq!(g.present().unwrap().offers[0].text,want);
            assert!(g.authorize());assert_eq!(g.accept(i).as_deref(),Some(want));assert!(g.accept(i).is_none());
        }
        g.arm();g.update(input("git diff --cached refs/heads/missing",6));assert!(g.present().is_none());
        g.arm();g.update(input("git diff --name-only refs/remotes/origin/main",7));assert!(g.present().is_none());
        let i=input("git diff --stat refs/heads/ma",8);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.accept(Input{revision:9,..i}).is_none());
        let i=Input{revision:9,..i};g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_project(2));assert!(g.accept(i).is_none());
    }
    #[test]fn unified_context_stale_rejected(){
        let mut g=Gate::new();assert!(g.publish_context(1,Some(1)));assert!(g.finish_project(1,project_discovery::combined_fixture()));
        let i=input("dotnet build De",1);g.arm();g.update(i);g.present();assert!(g.authorize());assert!(g.publish_context(2,None));assert!(g.accept(i).is_none());assert!(!g.finish_project(1,project_discovery::combined_fixture()));
    }
}
