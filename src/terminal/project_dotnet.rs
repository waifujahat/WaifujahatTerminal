/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / .NET project metadata
 * Purpose : Discovers bounded immediate project names and literal XML configurations.
 */
use std::{collections::BTreeMap,fs,path::Path,os::windows::fs::MetadataExt};
use quick_xml::{Reader,events::Event};
use super::{intelligence_lanjutan::Input,project_discovery::{MAX_BYTES,MAX_NAMES,names,safe_name,read_manifest}};

#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct DotNetProject {projects:Vec<String>,configurations:BTreeMap<String,Vec<String>>}
fn project_filename(s:&str)->bool{
    if !safe_name(s) || !s.to_ascii_lowercase().ends_with(".csproj") || !safe_name(&s[..s.len()-7]){return false;}
    let stem=s[..s.len()-7].split('.').next().unwrap_or("").to_ascii_uppercase();
    !matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9")
}
fn project_names(entries:Vec<(String,bool)>)->Vec<String>{
    if entries.len()>256{return Vec::new();}
    let mut counts=BTreeMap::new();
    for (name,_) in entries.iter().filter(|(n,_)|project_filename(n)){*counts.entry(name.to_ascii_lowercase()).or_insert(0usize)+=1;}
    names(entries.iter().filter(|(n,ok)|*ok && project_filename(n) && counts.get(&n.to_ascii_lowercase())==Some(&1)).map(|(n,_)|n.as_str()))
}
fn configurations(bytes:&[u8])->Option<Vec<String>>{
    if bytes.len()>MAX_BYTES || bytes.contains(&0) || bytes.contains(&b'&'){return None;}
    let text=std::str::from_utf8(bytes).ok()?;
    let mut reader=Reader::from_str(text);
    let (mut depth,mut nodes)=(0usize,0usize);let (mut root,mut plain_group)=(false,false);
    let mut values=Vec::new();let mut active:Option<(String,bool)>=None;
    loop{
        match reader.read_event().ok()?{
            event @ (Event::Start(_)|Event::Empty(_))=>{
                let empty=matches!(&event,Event::Empty(_));
                let e=match &event{Event::Start(e)|Event::Empty(e)=>e,_=>return None};
                nodes+=1;depth+=1;if depth>32 || nodes>1024{return None;}
                let q=e.name();let tag=q.as_ref();let mut attrs=0usize;
                for attr in e.attributes(){
                    let a=attr.ok()?;attrs+=1;let k=a.key.as_ref();
                    if k==b"xmlns" {
                        if depth!=1 || a.value.as_ref()!=b"http://schemas.microsoft.com/developer/msbuild/2003"{return None;}
                    }else if k.starts_with(b"xmlns:"){return None;}
                }
                if depth==1{if root || tag!=b"Project"{return None;}root=true;}
                if depth==2{plain_group=tag==b"PropertyGroup" && attrs==0;}
                if depth==3 && plain_group && tag==b"Configurations" && attrs==0{active=Some((String::new(),true));}
                else if depth>3 && let Some((_,valid))=active.as_mut(){*valid=false;}
                if empty{
                    if depth==3 && let Some((v,valid))=active.take() && valid{values.push(v);}
                    depth-=1;
                }
            }
            Event::End(_)=>{
                if depth==0{return None;}
                if depth==3 && let Some((v,valid))=active.take() && valid{values.push(v);}
                depth-=1;
            }
            Event::Text(e)=>{
                let s=std::str::from_utf8(e.as_ref()).ok()?;
                if depth==0 && !s.trim().is_empty(){return None;}
                if let Some((v,_))=active.as_mut(){v.push_str(s);}
            }
            Event::CData(e)=>{
                if depth==0{return None;}
                if let Some((v,_))=active.as_mut(){v.push_str(std::str::from_utf8(e.as_ref()).ok()?);}
            }
            Event::DocType(_)=>return None,
            Event::Eof=>break,
            _=>{}
        }
    }
    if !root || depth!=0 || values.len()!=1{return None;}
    let vals:Vec<_>=values[0].trim().split(';').collect();
    if vals.len()>MAX_NAMES || !vals.iter().all(|v|safe_name(v)){return None;}Some(names(vals.into_iter()))
}
pub(super) fn discover(dir:&Path)->Option<DotNetProject>{
    let mut entries=Vec::new();
    for e in fs::read_dir(dir).ok()?{
        let e=e.ok()?;if entries.len()==256{return None;}
        let name=e.file_name().to_str().unwrap_or("").to_owned();
        let regular=project_filename(&name) && fs::symlink_metadata(e.path()).is_ok_and(|m|m.is_file() && m.file_attributes()&0x400==0);
        entries.push((name,regular));
    }
    let projects=project_names(entries);if projects.is_empty(){return None;}
    let mut configs=BTreeMap::new();
    if projects.len()<=4{for name in &projects{if let Some(bytes)=read_manifest(&dir.join(name)){configs.insert(name.clone(),configurations(&bytes).unwrap_or_default());}}}
    Some(DotNetProject{projects,configurations:configs})
}
impl DotNetProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return Vec::new();}
        let parts:Vec<_>=input.text.split(' ').collect();
        let find=|name:&str|self.configurations.get(name).map(Vec::as_slice).unwrap_or(&[]);
        let config_verb=|verb:&str|matches!(verb,"build"|"test"|"publish"|"pack"|"clean");
        let flag=|value:&str|matches!(value,"-c"|"--configuration");
        let (prefix,group)=match parts.as_slice(){
            ["dotnet",verb,p] if config_verb(verb) || *verb=="restore"=>(*p,self.projects.as_slice()),
            ["dotnet","run","--project",p]=>(*p,self.projects.as_slice()),
            ["dotnet",verb,project,f,p] if config_verb(verb) && flag(f)=>(*p,find(project)),
            ["dotnet","run","--project",project,f,p] if flag(f)=>(*p,find(project)),
            ["dotnet",verb,f,p] if (config_verb(verb) || *verb=="run") && flag(f) && self.projects.len()==1=>(*p,find(&self.projects[0])),
            _=>return Vec::new()
        };
        if !safe_name(prefix){return Vec::new();}
        let start=&input.text[..input.text.len()-prefix.len()];
        group.iter().filter(|n|n.len()>prefix.len() && n.starts_with(prefix)).take(8).map(|n|format!("{start}{n}")).collect()
    }
}
#[cfg(test)]
pub(super) fn test_fixture()->DotNetProject{
    DotNetProject{projects:vec!["Demo.csproj".into()],configurations:BTreeMap::from([("Demo.csproj".into(),vec!["Profile".into()])])}
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::terminal::intelligence_lanjutan::Context;
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    fn xml(value:&str)->Vec<u8>{format!("<Project><PropertyGroup><Configurations>{value}</Configurations></PropertyGroup></Project>").into_bytes()}
    fn sample()->DotNetProject{DotNetProject{projects:vec!["Demo.csproj".into(),"Tests.csproj".into()],configurations:BTreeMap::from([("Demo.csproj".into(),vec!["Debug".into(),"Profile".into(),"Release".into()]),("Tests.csproj".into(),vec!["CI".into(),"Debug".into()])])}}
    #[test]fn literal_xml(){assert_eq!(configurations(&xml("Debug;Release;Profile")).unwrap(),["Debug","Profile","Release"]);assert_eq!(configurations(br#"<Project xmlns="http://schemas.microsoft.com/developer/msbuild/2003"><PropertyGroup><Configurations>Debug;Release</Configurations></PropertyGroup></Project>"#).unwrap(),["Debug","Release"]);}
    #[test]fn xml_no_evaluation(){for data in [b"<Project/>".as_slice(),br#"<Project><PropertyGroup Condition="true"><Configurations>Debug</Configurations></PropertyGroup></Project>"#,br#"<Project><PropertyGroup><Configurations Condition="true">Debug</Configurations></PropertyGroup></Project>"#,b"<Project><PropertyGroup><Configurations>Debug</Configurations><Configurations>Release</Configurations></PropertyGroup></Project>",b"<Project><PropertyGroup><Configurations><Debug/></Configurations></PropertyGroup></Project>",b"<Project><PropertyGroup><Configurations>$(Configurations)</Configurations></PropertyGroup></Project>",b"<Project><PropertyGroup><Configurations>&#68;ebug</Configurations></PropertyGroup></Project>",b"<!DOCTYPE Project [<!ENTITY x SYSTEM 'file:///C:/outside'>]><Project>&x;</Project>"]{assert!(configurations(data).unwrap_or_default().is_empty());}}
    #[test]fn xml_structural_bounds(){for data in [b"<Project>".as_slice(),b"<Other/>",b"<Project/><Project/>",b"<Project xmlns='urn:untrusted'/>",b"<Project/>\0",b"\xff"]{assert!(configurations(data).unwrap_or_default().is_empty());}assert!(configurations(&vec![b' ';MAX_BYTES+1]).is_none());assert!(configurations(&xml(&"a".repeat(65))).is_none());let deep=format!("<Project>{}{}</Project>","<a>".repeat(33),"</a>".repeat(33));assert!(configurations(deep.as_bytes()).is_none());}
    #[test]fn xml_import_and_collisions(){assert_eq!(configurations(br#"<Project><Import Project="../outside.props"/><PropertyGroup><Configurations>Foo;foo;Release</Configurations></PropertyGroup></Project>"#).unwrap(),["Release"]);}
    #[test]fn safe_inventory(){assert_eq!(project_names(vec![("Demo.csproj".into(),true),("Other.CSPROJ".into(),true),("Link.csproj".into(),false),("CON.csproj".into(),true),("../Outside.csproj".into(),true)]),["Demo.csproj","Other.CSPROJ"]);assert!(project_names(vec![("Demo.csproj".into(),true),("demo.csproj".into(),false)]).is_empty());assert!(project_names((0..257).map(|i|(format!("p{i}.txt"),true)).collect()).is_empty());assert!(project_names((0..65).map(|i|(format!("p{i}.csproj"),true)).collect()).is_empty());}
    #[test]fn explicit_project_grammar(){let p=sample();for (text,want) in [("dotnet build De","dotnet build Demo.csproj"),("dotnet test Te","dotnet test Tests.csproj"),("dotnet run --project De","dotnet run --project Demo.csproj"),("dotnet build Demo.csproj -c Pro","dotnet build Demo.csproj -c Profile"),("dotnet test Tests.csproj --configuration C","dotnet test Tests.csproj --configuration CI")]{assert_eq!(p.choices(input(text)),[want]);}}
    #[test]fn configuration_owner_and_unsafe(){let mut p=sample();for text in ["dotnet build -c De","dotnet test Tests.csproj -c Pro","dotnet build Missing.csproj -c De","dotnet build Demo.csproj","dotnet build ../De","dotnet build De;","dotnet restore Demo.csproj -c De","cmake --preset de"]{assert!(p.choices(input(text)).is_empty(),"{text}");}p.projects.truncate(1);assert_eq!(p.choices(input("dotnet run -c Re")),["dotnet run -c Release"]);assert!(p.choices(Input{selected:true,..input("dotnet build De")}).is_empty());}
    #[test]fn local_discovery_reads_literal_configs(){
        let dir=tempfile::tempdir().unwrap();fs::write(dir.path().join("Demo.csproj"),xml("Debug;Profile")).unwrap();fs::write(dir.path().join("Tests.csproj"),xml("CI")).unwrap();
        fs::create_dir(dir.path().join("Folder.csproj")).unwrap();fs::create_dir(dir.path().join("nested")).unwrap();fs::write(dir.path().join("nested/Hidden.csproj"),xml("No")).unwrap();
        let p=discover(dir.path()).unwrap();assert_eq!(p.projects,["Demo.csproj","Tests.csproj"]);assert_eq!(p.configurations["Demo.csproj"],["Debug","Profile"]);assert_eq!(p.configurations["Tests.csproj"],["CI"]);
    }
    #[test]fn configuration_read_budget(){
        let dir=tempfile::tempdir().unwrap();for i in 0..5{fs::write(dir.path().join(format!("p{i}.csproj")),xml("Debug")).unwrap();}
        let p=discover(dir.path()).unwrap();assert_eq!(p.projects.len(),5);assert!(p.configurations.is_empty());
    }
}
