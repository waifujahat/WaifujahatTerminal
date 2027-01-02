/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Project discovery
 * Purpose : Reads bounded explicit project metadata from authenticated local prompt context.
 */
use std::{fs::{File,OpenOptions},io::Read,os::windows::fs::{MetadataExt,OpenOptionsExt},path::{Path,PathBuf}};
use super::intelligence_lanjutan::{Context,Input,Project};
use super::{FaktaLingkunganIntelligence,project_cmake::{self,CMakeProject},project_dotnet::{self,DotNetProject},
    project_git::{self,GitProject},project_node::{self,NodeProject},project_python::{self,PythonProject},project_tasks::{self,TaskProject}};

pub(super) const MAX_BYTES:usize=65536;
pub(super) const MAX_NAMES:usize=64;
pub(super) const MAX_NAME:usize=64;
const MAX_WORKSPACE_MEMBERS:usize=4;

#[link(name="kernel32")]
unsafe extern "system" {
    fn GetDriveTypeW(root:*const u16)->u32;
    fn QueryDosDeviceW(device:*const u16,target:*mut u16,max:u32)->u32;
}

#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct CargoProject {
    packages:Vec<String>,features:Vec<String>,bins:Vec<String>,examples:Vec<String>,
    root_package:Option<String>,members:Vec<CargoMember>
}
#[derive(Debug,PartialEq,Eq)]
struct CargoMember {name:String,features:Vec<String>,bins:Vec<String>,examples:Vec<String>}
pub(super) fn safe_name(s:&str)->bool{
    (1..=MAX_NAME).contains(&s.len()) && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes().all(|b|b.is_ascii_alphanumeric() || b"_.-".contains(&b)) && !s.contains("..")
}
pub(super) fn names<'a>(values:impl Iterator<Item=&'a str>)->Vec<String>{
    names_with(values,safe_name)
}
pub(super) fn names_with<'a>(values:impl Iterator<Item=&'a str>,valid:impl Fn(&str)->bool)->Vec<String>{
    let mut out:Vec<_>=values.filter(|s|valid(s)).map(str::to_owned).collect();
    out.sort_by(|a,b|a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()).then(a.cmp(b)));
    out.dedup();
    if out.len()>MAX_NAMES{return Vec::new();}
    let collisions:Vec<_>=out.windows(2).filter(|w|w[0].eq_ignore_ascii_case(&w[1])).map(|w|w[0].to_ascii_lowercase()).collect();
    out.retain(|s|!collisions.contains(&s.to_ascii_lowercase()));out
}
fn parse_table(root:&toml::Table)->Option<CargoProject>{
    let package=root.get("package").and_then(toml::Value::as_table);
    let workspace=root.get("workspace").and_then(toml::Value::as_table);
    if package.is_none() && workspace.is_none(){return None;}
    let packages=names(package.and_then(|p|p.get("name")).and_then(toml::Value::as_str).into_iter());
    let features=names(root.get("features").and_then(toml::Value::as_table).into_iter().flat_map(|t|t.keys().map(String::as_str)));
    let explicit=|key:&str|names(root.get(key).and_then(toml::Value::as_array).into_iter().flatten()
        .filter_map(|v|v.as_table()?.get("name")?.as_str()));
    let root_package=packages.first().cloned();
    Some(CargoProject{packages,features,bins:explicit("bin"),examples:explicit("example"),root_package,members:Vec::new()})
}
#[cfg(test)]
pub(super) fn parse(bytes:&[u8])->Option<CargoProject>{
    if bytes.len()>MAX_BYTES{return None;}
    parse_table(&std::str::from_utf8(bytes).ok()?.parse::<toml::Table>().ok()?)
}
fn member_path(path:&str)->bool{
    path.len()<=128 && path.split('/').count()<=2 && path.split('/').all(|s|{
        if !safe_name(s) || s.ends_with('.') {return false;}
        let base=s.split('.').next().unwrap_or("").to_ascii_uppercase();
        !matches!(base.as_str(),"CON"|"PRN"|"AUX"|"NUL")
            && !["COM","LPT"].iter().any(|p|base.strip_prefix(*p).is_some_and(|n|n.len()==1 && n.as_bytes()[0].is_ascii_digit()))
    })
}
fn member_paths(value:Option<&toml::Value>)->Option<Vec<&str>>{
    let Some(value)=value else{return Some(Vec::new());};
    let entries=value.as_array()?;
    if entries.len()>MAX_WORKSPACE_MEMBERS{return None;}
    let mut paths:Vec<&str>=Vec::new();
    for entry in entries{
        let path=entry.as_str()?;
        if !member_path(path) || paths.iter().any(|p|p.eq_ignore_ascii_case(path)){return None;}
        paths.push(path);
    }
    Some(paths)
}
fn member_package(bytes:&[u8])->Option<CargoMember>{
    if bytes.len()>MAX_BYTES{return None;}
    let root=std::str::from_utf8(bytes).ok()?.parse::<toml::Table>().ok()?;
    if root.contains_key("workspace"){return None;}
    let package=root.get("package")?.as_table()?;
    if package.contains_key("workspace"){return None;}
    let name=package.get("name")?.as_str()?;
    if !safe_name(name){return None;}
    let CargoProject{features,bins,examples,..}=parse_table(&root)?;
    Some(CargoMember{name:name.to_owned(),features,bins,examples})
}
fn parse_workspace(bytes:&[u8],mut load:impl FnMut(&str)->Option<Vec<u8>>)->Option<CargoProject>{
    if bytes.len()>MAX_BYTES{return None;}
    let root=std::str::from_utf8(bytes).ok()?.parse::<toml::Table>().ok()?;
    let mut cargo=parse_table(&root)?;
    let Some(workspace)=root.get("workspace").and_then(toml::Value::as_table)else{return Some(cargo);};
    let (Some(members),Some(excluded))=(member_paths(workspace.get("members")),member_paths(workspace.get("exclude")))else{return Some(cargo);};
    let mut packages=cargo.packages.clone();let mut metadata=Vec::new();
    for member in members{
        if excluded.iter().any(|p|p.eq_ignore_ascii_case(member)){continue;}
        let Some(package)=load(member).and_then(|data|member_package(&data))else{return Some(cargo);};
        if packages.iter().any(|p|p.eq_ignore_ascii_case(&package.name)){return Some(cargo);}
        packages.push(package.name.clone());metadata.push(package);
    }
    cargo.packages=names(packages.iter().map(String::as_str));cargo.members=metadata;Some(cargo)
}
fn local_parts(path:&str)->Option<(&str,Vec<&str>)>{
    let b=path.as_bytes();
    if b.len()<3 || b.len()>256 || !b[0].is_ascii_alphabetic() || &b[1..3]!=b":\\" {return None;}
    let tail=&path[3..];let parts:Vec<_>=if tail.is_empty(){Vec::new()}else{tail.split('\\').collect()};
    if parts.iter().any(|s|s.is_empty() || s.ends_with(['.',' ']) || s.bytes().any(|b|b<32 || b==127 || b"<>:\"/|?*".contains(&b))){return None;}
    Some((&path[..3],parts))
}
pub(super) fn open_dir(path:&Path)->Option<File>{
    let file=OpenOptions::new().access_mode(0).share_mode(1).custom_flags(0x02200000).open(path).ok()?;
    let meta=file.metadata().ok()?;
    (meta.is_dir() && meta.file_attributes()&0x400==0).then_some(file)
}
pub(super) fn read_manifest(path:&Path)->Option<Vec<u8>>{read_metadata(path,MAX_BYTES)}
pub(super) fn read_metadata(path:&Path,limit:usize)->Option<Vec<u8>>{
    let file=OpenOptions::new().read(true).share_mode(1).custom_flags(0x00200000).open(path).ok()?;
    let meta=file.metadata().ok()?;
    if !meta.is_file() || meta.file_attributes()&0x400!=0 || meta.len()>limit as u64{return None;}
    let mut bytes=Vec::new();file.take((limit+1) as u64).read_to_end(&mut bytes).ok()?;
    (bytes.len()<=limit).then_some(bytes)
}
fn read_workspace_member(root:&Path,member:&str)->Option<Vec<u8>>{
    if !member_path(member){return None;}
    let mut directory=root.to_path_buf();let mut guards=Vec::new();
    for part in member.split('/'){directory.push(part);guards.push(open_dir(&directory)?);}
    let result=read_manifest(&directory.join("Cargo.toml"));
    drop(guards);result
}
#[derive(Default)]
pub(super) struct ProjectSnapshot {
    cargo:Option<CargoProject>,cmake:Option<CMakeProject>,dotnet:Option<DotNetProject>,node:Option<NodeProject>,python:Option<PythonProject>,tasks:Option<TaskProject>,git:Option<GitProject>
}
impl From<CargoProject> for ProjectSnapshot {
    fn from(cargo:CargoProject)->Self{Self{cargo:Some(cargo),..Self::default()}}
}
impl ProjectSnapshot {
    pub(super) fn context(&self,text:&str)->Context{
        match text.split(' ').next().unwrap_or(""){
            "git"=>if self.git.is_some(){
                Context{project:if self.cargo.is_some(){Project::RustGit}else{Project::Git},git:FaktaLingkunganIntelligence::AdaTerverifikasi,
                    cargo:if self.cargo.is_some(){FaktaLingkunganIntelligence::AdaTerverifikasi}else{FaktaLingkunganIntelligence::TidakDiketahui}}
            }else{Context::default()},
            "cmake"|"ctest"=>if self.cmake.is_some(){Context{project:Project::CMake,..Context::default()}}else{Context::default()},
            "dotnet"=>if self.dotnet.is_some(){Context{project:Project::DotNet,..Context::default()}}else{Context::default()},
            "npm"|"pnpm"|"yarn"|"bun"=>if self.node.is_some(){Context{project:Project::NodeJs,..Context::default()}}else{Context::default()},
            "python"|"py"|"uv"|"poetry"|"pytest"=>if self.python.is_some(){Context{project:Project::Python,..Context::default()}}else{Context::default()},
            "make"|"gmake"|"mingw32-make"|"just"=>Context::default(),
            _=>self.cargo.as_ref().map_or_else(Context::default,CargoProject::context)
        }
    }
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        match input.text.split(' ').next().unwrap_or(""){
            "git"=>self.git.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "cargo"=>self.cargo.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "cmake"|"ctest"=>self.cmake.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "dotnet"=>self.dotnet.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "npm"|"pnpm"|"yarn"|"bun"=>self.node.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "python"|"py"|"uv"|"poetry"|"pytest"=>self.python.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            "make"|"gmake"|"mingw32-make"|"just"=>self.tasks.as_ref().map(|p|p.choices(input)).unwrap_or_default(),
            _=>Vec::new()
        }
    }
    pub(super) fn owns_node_slot(&self,input:Input<'_>)->bool{self.node.is_some() && project_node::slot(input).is_some()}
    pub(super) fn owns_git_slot(&self,input:Input<'_>)->bool{self.git.is_some() && project_git::slot(input).is_some()}
    pub(super) fn owns_task_slot(&self,input:Input<'_>)->bool{self.tasks.as_ref().is_some_and(|p|p.owns_slot(input))}
}
pub(super) fn discover(path:&str)->Option<ProjectSnapshot>{
    let (root,parts)=local_parts(path)?;
    let wide:Vec<_>=root.encode_utf16().chain(Some(0)).collect();
    if unsafe{GetDriveTypeW(wide.as_ptr())}!=3{return None;}
    let drive:Vec<_>=root[..2].encode_utf16().chain(Some(0)).collect();let mut mapping=[0u16;512];
    if unsafe{QueryDosDeviceW(drive.as_ptr(),mapping.as_mut_ptr(),mapping.len() as u32)}==0{return None;}
    let target=String::from_utf16(&mapping[..mapping.iter().position(|&c|c==0)?]).ok()?;
    if !target.strip_prefix(r"\Device\HarddiskVolume").is_some_and(|n|!n.is_empty() && n.bytes().all(|b|b.is_ascii_digit())){return None;}
    let mut current=PathBuf::from(root);let mut guards=vec![open_dir(&current)?];
    for part in parts{current.push(part);guards.push(open_dir(&current)?);}
    let cargo=read_manifest(&current.join("Cargo.toml")).and_then(|data|parse_workspace(&data,|member|read_workspace_member(&current,member)));
    let cmake=read_manifest(&current.join("CMakePresets.json")).and_then(|data|project_cmake::parse(&data));
    let dotnet=project_dotnet::discover(&current);
    let node=read_manifest(&current.join("package.json")).and_then(|data|project_node::parse(&data));
    let python=read_manifest(&current.join("pyproject.toml")).and_then(|data|project_python::parse(&data));
    let tasks=project_tasks::discover(&current);
    let git=project_git::discover(&current);
    drop(guards);
    (cargo.is_some() || cmake.is_some() || dotnet.is_some() || node.is_some() || python.is_some() || tasks.is_some() || git.is_some())
        .then_some(ProjectSnapshot{cargo,cmake,dotnet,node,python,tasks,git})
}
impl CargoProject {
    pub(super) fn context(&self)->Context{Context{project:Project::Rust,cargo:FaktaLingkunganIntelligence::AdaTerverifikasi,..Context::default()}}
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return Vec::new();}
        let t:Vec<_>=input.text.split(' ').collect();
        let (verb,flag,prefix,selected)=match t.as_slice(){
            ["cargo",verb,flag,prefix]=>(*verb,*flag,*prefix,None),
            ["cargo",verb,"-p"|"--package",package,flag,prefix] if safe_name(package)=>(*verb,*flag,*prefix,Some(*package)),
            _=>return Vec::new()
        };
        if !matches!(verb,"build"|"check"|"run"|"test"|"clippy"|"bench"|"doc") || !safe_name(prefix){return Vec::new();}
        let (features,bins,examples)=match selected{
            Some(name) if self.root_package.as_deref()==Some(name)=>(&self.features,&self.bins,&self.examples),
            Some(name)=>match self.members.iter().find(|p|p.name==name){
                Some(p)=>(&p.features,&p.bins,&p.examples),None=>return Vec::new()
            },
            None=>(&self.features,&self.bins,&self.examples)
        };
        let group=match flag{
            "-p"|"--package" if selected.is_none()=>&self.packages,"--features"=>features,
            "--bin" if verb!="doc"=>bins,"--example" if verb!="doc"=>examples,_=>return Vec::new()
        };
        let Some(base)=input.text.strip_suffix(prefix)else{return Vec::new();};
        group.iter().filter(|name|name.len()>prefix.len() && name.starts_with(prefix)).take(8)
            .map(|name|format!("{base}{name}")).collect()
    }
}
#[cfg(test)]
pub(super) fn combined_fixture()->ProjectSnapshot{
    let cargo=parse(b"[package]\nname='demo-rust'\n[features]\nfast=[]");
    let cmake=project_cmake::parse(br#"{"version":3,"configurePresets":[{"name":"dev"}]}"#);
    let dotnet=project_dotnet::test_fixture();
    let node=project_node::parse(br#"{"name":"fixture","scripts":{"deploy":"never run","build:preview":"never run","lint-local":"never run"}}"#);
    let python=project_python::parse(b"[project]\nname='fixture'\n[project.scripts]\ninspect-local='fixture.cli:main'\n[tool.pytest.ini_options]\ntestpaths=['integration_tests']\n");
    ProjectSnapshot{cargo,cmake,dotnet:Some(dotnet),node,python,tasks:Some(project_tasks::test_fixture()),git:None}
}
#[cfg(test)]
pub(super) fn git_fixture()->ProjectSnapshot{ProjectSnapshot{git:Some(project_git::test_fixture()),..ProjectSnapshot::default()}}
#[cfg(test)]
mod tests{
    use super::*;
    fn fixture()->CargoProject{parse(b"[package]\nname='demo-rust'\n[features]\nfast=[]\nportable=[]\n[[bin]]\nname='demo-cli'\n[[example]]\nname='quickstart'\n").unwrap()}
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    #[test]fn explicit_metadata(){let p=fixture();assert_eq!(p.packages,["demo-rust"]);assert_eq!(p.features,["fast","portable"]);assert_eq!(p.bins,["demo-cli"]);assert_eq!(p.examples,["quickstart"]);assert_eq!(p.context().project,Project::Rust);}
    #[test]fn no_workspace_inference(){assert_eq!(parse(b"[workspace]\nmembers=['crates/*','../elsewhere']").unwrap(),CargoProject::default());}
    #[test]fn workspace_literal_member_choices(){
        let p=parse_workspace(b"[workspace]\nmembers=['cli','crates/core']",|path|Some(match path{
            "cli"=>b"[package]\nname='terminal-cli'".to_vec(),
            "crates/core"=>b"[package]\nname='engine-core'\n[features]\nchild=[]".to_vec(),_=>panic!("unexpected path")
        })).unwrap();
        assert_eq!(p.packages,["engine-core","terminal-cli"]);assert!(p.features.is_empty());
        let snapshot=ProjectSnapshot::from(p);
        assert_eq!(snapshot.choices(input("cargo check -p term")),["cargo check -p terminal-cli"]);
        assert_eq!(snapshot.choices(input("cargo test --package eng")),["cargo test --package engine-core"]);
        assert!(snapshot.choices(Input{cursor:1,..input("cargo check -p term")}).is_empty());
        assert!(snapshot.choices(Input{selected:true,..input("cargo check -p term")}).is_empty());
    }
    #[test]fn workspace_unsupported_paths_do_not_read(){
        for path in ["crates/*","../outside","C:/outside","/root","//server/share","a/b/c","a//b","a/../b","a/.","a/NUL.txt","COM1","a.","a b","$variable"]{
            let root=format!("[package]\nname='root-app'\n[workspace]\nmembers=['safe','{path}']");
            let p=parse_workspace(root.as_bytes(),|_|panic!("unsupported member must not be read")).unwrap();
            assert_eq!(p.packages,["root-app"],"{path}");
        }
        assert!(!member_path(r"a\b"));assert!(!member_path(&"a".repeat(129)));
        for value in ["['a','b','c','d','e']","['a','A']","true","[1]"]{
            let root=format!("[workspace]\nmembers={value}");
            assert!(parse_workspace(root.as_bytes(),|_|panic!("invalid members must not be read")).unwrap().packages.is_empty());
        }
    }
    #[test]fn workspace_literal_exclude(){
        let p=parse_workspace(b"[workspace]\nmembers=['cli','crates/core']\nexclude=['CLI']",|path|{
            assert_eq!(path,"crates/core");Some(b"[package]\nname='engine-core'".to_vec())
        }).unwrap();assert_eq!(p.packages,["engine-core"]);
        assert!(parse_workspace(b"[workspace]\nmembers=['cli']\nexclude=['crates/*']",|_|panic!("unsupported exclude")).unwrap().packages.is_empty());
    }
    #[test]fn workspace_missing_invalid_and_foreign_member(){
        for child in [None,Some(b"[package".to_vec()),Some(b"[package]\nname='bad;cmd'".to_vec()),Some(b"[package]\nname='child'\nworkspace='../other'".to_vec()),
            Some(b"[package]\nname='child'\n[workspace]".to_vec()),Some(vec![b'#';MAX_BYTES+1])]{
            let p=parse_workspace(b"[package]\nname='root-app'\n[workspace]\nmembers=['ok','child']",|path|if path=="ok"{Some(b"[package]\nname='first'".to_vec())}else{child.clone()}).unwrap();
            assert_eq!(p.packages,["root-app"]);
        }
    }
    #[test]fn workspace_duplicate_package_names_fail_closed(){
        let p=parse_workspace(b"[package]\nname='root-app'\n[workspace]\nmembers=['cli']",|_|Some(b"[package]\nname='Root-App'".to_vec())).unwrap();
        assert_eq!(p.packages,["root-app"]);
        let p=parse_workspace(b"[workspace]\nmembers=['cli','core']",|_|Some(b"[package]\nname='same'".to_vec())).unwrap();
        assert!(p.packages.is_empty());
    }
    #[test]fn workspace_root_metadata_preserved(){
        let root=b"[package]\nname='root-app'\n[workspace]\nmembers=['cli']\n[features]\nfast=[]\n[[bin]]\nname='root-bin'\n[[example]]\nname='root-example'";
        let p=parse_workspace(root,|_|Some(b"[package]\nname='child-app'\n[features]\nchild=[]\n[[bin]]\nname='child-bin'".to_vec())).unwrap();
        assert_eq!(p.packages,["child-app","root-app"]);assert_eq!(p.features,["fast"]);assert_eq!(p.bins,["root-bin"]);assert_eq!(p.examples,["root-example"]);
        assert_eq!(p.choices(input("cargo check --features fa")),["cargo check --features fast"]);
        assert!(p.choices(input("cargo check --features ch")).is_empty());
    }
    fn scoped_fixture()->CargoProject{
        parse_workspace(b"[package]\nname='root-app'\n[workspace]\nmembers=['cli','core']\n[features]\nroot-fast=[]\n[[bin]]\nname='root-bin'\n[[example]]\nname='root-example'",|path|Some(match path{
            "cli"=>b"[package]\nname='terminal-cli'\n[features]\ncli-fast=[]\n[[bin]]\nname='terminal-tool'\n[[example]]\nname='cli-demo'".to_vec(),
            "core"=>b"[package]\nname='engine-core'\n[features]\ncore-fast=[]\n[[bin]]\nname='engine-tool'\n[[example]]\nname='core-demo'".to_vec(),_=>panic!("unexpected path")
        })).unwrap()
    }
    #[test]fn scoped_package_features(){
        let p=scoped_fixture();
        for (text,want) in [("cargo check -p engine-core --features core","cargo check -p engine-core --features core-fast"),
            ("cargo test --package terminal-cli --features cli","cargo test --package terminal-cli --features cli-fast"),
            ("cargo doc -p root-app --features root","cargo doc -p root-app --features root-fast")]{
            assert_eq!(p.choices(input(text)),[want]);
        }
        assert!(p.choices(input("cargo check -p engine-core --features cli")).is_empty());
        assert!(p.choices(input("cargo check -p terminal-cli --features root")).is_empty());
    }
    #[test]fn scoped_package_targets(){
        let p=scoped_fixture();
        for (text,want) in [("cargo run -p terminal-cli --bin terminal","cargo run -p terminal-cli --bin terminal-tool"),
            ("cargo run --package engine-core --example core","cargo run --package engine-core --example core-demo"),
            ("cargo build -p root-app --bin root","cargo build -p root-app --bin root-bin")]{
            assert_eq!(p.choices(input(text)),[want]);
        }
        assert!(p.choices(input("cargo run -p terminal-cli --bin engine")).is_empty());
        assert!(p.choices(input("cargo run --package engine-core --example cli")).is_empty());
    }
    #[test]fn scoped_package_grammar_guards(){
        let p=scoped_fixture();
        for text in ["cargo check -p engine --features core","cargo check -p ENGINE-CORE --features core","cargo check -p external --features core",
            "cargo check -p engine-core --features core-fast","cargo check -p engine-core --features ","cargo check -p engine-core --features core;",
            "cargo check -p engine-core --features core,","cargo check -p engine-core --features core/","cargo check -p engine-core --features core\n",
            "cargo check -p engine-core -p term","cargo check --features core -p engine-core","cargo check -p engine-core -- --features core",
            "cargo doc -p engine-core --bin engine","cargo doc -p engine-core --example core","cargo install -p engine-core --bin engine",
            "cargo check  -p engine-core --features core","cargo check -p engine-core --features \"core"]{
            assert!(p.choices(input(text)).is_empty(),"{text}");
        }
        let q=input("cargo check -p engine-core --features core");
        assert!(p.choices(Input{cursor:1,..q}).is_empty());assert!(p.choices(Input{selected:true,..q}).is_empty());
        let long=format!("cargo check -p engine-core --features {}","c".repeat(256));
        assert!(p.choices(input(&long)).is_empty());
    }
    #[test]fn scoped_package_root_and_legacy_isolation(){
        let p=scoped_fixture();
        assert_eq!(p.choices(input("cargo check --features root")),["cargo check --features root-fast"]);
        assert!(p.choices(input("cargo check --features cli")).is_empty());
        assert_eq!(p.choices(input("cargo check -p term")),["cargo check -p terminal-cli"]);
        assert_eq!(fixture().choices(input("cargo check -p demo-rust --features fa")),["cargo check -p demo-rust --features fast"]);
        let snapshot=ProjectSnapshot::from(p);let text="cargo test -p engine-core --features core";
        assert_eq!(snapshot.context(text).project,Project::Rust);assert_eq!(snapshot.choices(input(text)),["cargo test -p engine-core --features core-fast"]);
    }
    #[test]fn scoped_package_partial_metadata_discarded(){
        for second in [None,Some(b"[package]\nname='child-app'".to_vec()),Some(b"[package]\nname='other'\nworkspace='../foreign'".to_vec())]{
            let p=parse_workspace(b"[package]\nname='root-app'\n[workspace]\nmembers=['a','b']\n[features]\nroot-fast=[]",|path|
                if path=="a"{Some(b"[package]\nname='child-app'\n[features]\nchild-fast=[]".to_vec())}else{second.clone()}).unwrap();
            assert!(p.members.is_empty());assert_eq!(p.packages,["root-app"]);
            assert!(p.choices(input("cargo test -p child-app --features child")).is_empty());
            assert_eq!(p.choices(input("cargo test -p root-app --features root")),["cargo test -p root-app --features root-fast"]);
        }
    }
    #[test]fn scoped_package_bounded_choices_and_exclude(){
        let features=(0..12).map(|i|format!("f{i:02}=[]\n")).collect::<String>();
        let child=format!("[package]\nname='child-app'\n[features]\n{features}");
        let p=parse_workspace(b"[workspace]\nmembers=['a','b']\nexclude=['B']",|path|{
            assert_eq!(path,"a");Some(child.as_bytes().to_vec())
        }).unwrap();
        let choices=p.choices(input("cargo check --package child-app --features f"));
        assert_eq!(choices.len(),8);assert_eq!(choices[0],"cargo check --package child-app --features f00");
        assert_eq!(choices[7],"cargo check --package child-app --features f07");
        assert!(p.root_package.is_none());assert!(p.choices(input("cargo check --features f")).is_empty());
    }
    #[test]fn malformed_and_size(){assert!(parse(b"[package").is_none());assert!(parse(&vec![b'#';MAX_BYTES+1]).is_none());assert!(parse(b"[other]").is_none());}
    #[test]fn name_guards_and_collisions(){assert_eq!(names(["ok","bad;cmd","-x","a..b","Foo","foo","x/y","x y","$env","a\n"].into_iter()),["ok"]);assert!(names((0..65).map(|_|"")).is_empty());let vals:Vec<_>=(0..65).map(|i|format!("x{i}")).collect();assert!(names(vals.iter().map(String::as_str)).is_empty());assert!(!safe_name(&"a".repeat(65)));}
    #[test]fn exact_grammar(){let p=fixture();for (text,expected) in [("cargo test -p demo","cargo test -p demo-rust"),("cargo check --features fa","cargo check --features fast"),("cargo run --bin demo","cargo run --bin demo-cli"),("cargo run --example qui","cargo run --example quickstart")]{assert_eq!(p.choices(input(text)),[expected]);}}
    #[test]fn no_unsafe_or_exact_completion(){let p=fixture();for text in ["cargo run --bin demo-cli","cargo run --bin ","cargo run --bin -d","cargo run --bin d;","cargo run --bin d/","cargo run --bin d..","cargo run -q --bin d","cargo run --bin d\n","cargo doc --bin d","cargo install --bin d","Cargo run --bin d"]{assert!(p.choices(input(text)).is_empty(),"{text}");}assert!(p.choices(Input{selected:true,..input("cargo run --bin d")}).is_empty());}
    #[test]fn path_shape(){assert!(local_parts(r"C:\").is_some());assert!(local_parts(r"E:\safe\project").is_some());for path in [r"\\server\share",r"\\?\C:\x",r"C:relative",r"C:\a\..\b",r"C:\a:stream",r"C:\a.",r"C:\a ",r"C:\a/b",r"C:\a\\b"]{assert!(local_parts(path).is_none(),"{path}");}}
    #[test]fn expanded_context_and_routing(){
        let s=combined_fixture();
        for (text,want,project) in [("npm run build:p","npm run build:preview",Project::NodeJs),
            ("pnpm run de","pnpm run deploy",Project::NodeJs),("uv run insp","uv run inspect-local",Project::Python),
            ("python -m pytest integ","python -m pytest integration_tests",Project::Python)]{
            assert_eq!(s.context(text).project,project);assert_eq!(s.choices(input(text)),[want]);
        }
        assert!(s.owns_node_slot(input("npm run missing")));assert!(!s.owns_node_slot(input("npm install d")));
        assert!(s.choices(input("npm run missing")).is_empty());
        assert!(ProjectSnapshot::default().choices(input("uv run insp")).is_empty());
    }
    #[test]fn task_runner_context_and_routing(){
        let s=combined_fixture();
        for (text,want) in [("make comp","make compile-local"),("gmake lint-l","gmake lint-local"),("mingw32-make pack","mingw32-make package-preview"),("just syn","just sync-local")]{
            assert_eq!(s.context(text),Context::default());assert_eq!(s.choices(input(text)),[want]);assert!(s.owns_task_slot(input(text)));
        }
        assert!(s.owns_task_slot(input("make missing")));assert!(s.choices(input("make missing")).is_empty());
        assert!(!s.owns_task_slot(input("make --help")));assert!(!ProjectSnapshot::default().owns_task_slot(input("just syn")));
    }
    #[test]fn git_branch_project_routing(){
        let mut s=git_fixture();assert_eq!(s.context("git switch fea").project,Project::Git);assert_eq!(s.context("git status").git,FaktaLingkunganIntelligence::AdaTerverifikasi);
        assert_eq!(s.choices(input("git switch fea")),["git switch feature/terminal"]);assert!(s.owns_git_slot(input("git switch missing")));
        assert!(s.choices(input("git switch missing")).is_empty());assert!(!s.owns_git_slot(input("git switch --help")));assert!(!ProjectSnapshot::default().owns_git_slot(input("git switch fea")));
        s.cargo=Some(fixture());assert_eq!(s.context("git status").project,Project::RustGit);assert_eq!(s.context("cargo check").project,Project::Rust);
        assert_eq!(s.choices(input("cargo check --features fa")),["cargo check --features fast"]);
    }
    #[test]fn git_tag_project_routing(){
        let mut s=git_fixture();
        assert_eq!(s.choices(input("git tag --list v0")),["git tag --list v0.2.0"]);
        assert_eq!(s.choices(input("git show refs/tags/release/")),["git show refs/tags/release/2027.1"]);
        assert!(s.owns_git_slot(input("git tag --list missing")));assert!(s.choices(input("git tag --list missing")).is_empty());
        assert!(!s.owns_git_slot(input("git tag -d v0")));assert!(!ProjectSnapshot::default().owns_git_slot(input("git tag --list v0")));
        s.cargo=Some(fixture());assert_eq!(s.context("git tag --list v0").project,Project::RustGit);
        assert_eq!(s.choices(input("git switch fea")),["git switch feature/terminal"]);
    }
    #[test]fn git_remote_project_routing(){
        let mut s=git_fixture();
        assert_eq!(s.choices(input("git branch --remotes --list origin/ma")),["git branch --remotes --list origin/main"]);
        assert_eq!(s.choices(input("git show refs/remotes/origin/feature-2")),["git show refs/remotes/origin/feature-2027"]);
        assert!(s.owns_git_slot(input("git branch -r --list origin/missing")));assert!(s.choices(input("git branch -r --list origin/missing")).is_empty());
        assert!(!s.owns_git_slot(input("git branch -r -d origin/ma")));assert!(!ProjectSnapshot::default().owns_git_slot(input("git show refs/remotes/origin/ma")));
        s.cargo=Some(fixture());assert_eq!(s.context("git show refs/remotes/origin/ma").project,Project::RustGit);
        assert_eq!(s.choices(input("git show refs/tags/v1")),["git show refs/tags/v1.0.0"]);
    }
    #[test]fn git_inspection_project_routing(){
        let mut s=git_fixture();
        assert_eq!(s.choices(input("git show refs/heads/ma")),["git show refs/heads/main"]);
        assert_eq!(s.choices(input("git log refs/tags/v1")),["git log refs/tags/v1.0.0"]);
        assert_eq!(s.choices(input("git log --oneline refs/remotes/origin/ma")),["git log --oneline refs/remotes/origin/main"]);
        assert!(s.owns_git_slot(input("git log refs/heads/missing")));assert!(s.choices(input("git log refs/heads/missing")).is_empty());
        assert!(!s.owns_git_slot(input("git log refs/other/ma")));assert!(!ProjectSnapshot::default().owns_git_slot(input("git log refs/heads/ma")));
        s.cargo=Some(fixture());assert_eq!(s.context("git log --oneline refs/heads/ma").project,Project::RustGit);
        assert_eq!(s.choices(input("git branch -r --list origin/ma")),["git branch -r --list origin/main"]);
    }
    #[test]fn git_diff_project_routing(){
        let mut s=git_fixture();
        assert_eq!(s.choices(input("git diff refs/heads/ma")),["git diff refs/heads/main"]);
        assert_eq!(s.choices(input("git diff --stat refs/tags/v1")),["git diff --stat refs/tags/v1.0.0"]);
        assert_eq!(s.choices(input("git diff --name-only refs/remotes/origin/ma")),["git diff --name-only refs/remotes/origin/main"]);
        assert!(s.owns_git_slot(input("git diff --cached refs/heads/missing")));assert!(s.choices(input("git diff --cached refs/heads/missing")).is_empty());
        assert!(!s.owns_git_slot(input("git diff --no-index refs/heads/ma")));assert!(!ProjectSnapshot::default().owns_git_slot(input("git diff refs/heads/ma")));
        s.cargo=Some(fixture());assert_eq!(s.context("git diff --name-status refs/tags/v1").project,Project::RustGit);
        assert_eq!(s.choices(input("git log --oneline refs/heads/ma")),["git log --oneline refs/heads/main"]);
    }
    #[test]fn unified_context_and_routing(){
        let s=combined_fixture();
        for (text,want,project) in [("cargo check --features fa","cargo check --features fast",Project::Rust),
            ("cmake --preset de","cmake --preset dev",Project::CMake),("dotnet build De","dotnet build Demo.csproj",Project::DotNet)]{
            assert_eq!(s.context(text).project,project);assert_eq!(s.choices(input(text)),[want]);
        }
        assert!(s.choices(input("ctest --preset un")).is_empty());
        assert!(s.choices(input("other de")).is_empty());assert!(ProjectSnapshot::default().choices(input("cargo check --features fa")).is_empty());
    }
}
