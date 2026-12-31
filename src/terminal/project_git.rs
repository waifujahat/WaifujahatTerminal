/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Local Git branch discovery
 * Purpose : Reads bounded local branch references without invoking Git or executing repository content.
 */
use std::{fs,io::ErrorKind,path::Path};
use super::{intelligence_lanjutan::Input,project_discovery::{names_with,open_dir,read_manifest,read_metadata,safe_name}};

const MAX_REF_BYTES:usize=128;
const MAX_BRANCH_DEPTH:usize=3;
const MAX_BRANCH_BYTES:usize=128;
const MAX_ENTRIES:usize=128;

#[derive(Debug,PartialEq,Eq)]
pub(super) struct GitProject {branches:Vec<String>}
fn component(s:&str)->bool{
    if !safe_name(s) || s.ends_with('.') || s.to_ascii_lowercase().ends_with(".lock"){return false;}
    let base=s.split('.').next().unwrap_or("").to_ascii_uppercase();
    !matches!(base.as_str(),"CON"|"PRN"|"AUX"|"NUL")
        && !["COM","LPT"].iter().any(|p|base.strip_prefix(*p).is_some_and(|n|n.len()==1 && n.as_bytes()[0].is_ascii_digit()))
}
fn branch_name(s:&str)->bool{
    !s.is_empty() && s.len()<=MAX_BRANCH_BYTES && s.split('/').count()<=MAX_BRANCH_DEPTH
        && s.split('/').all(component)
        && !matches!(s.to_ascii_uppercase().as_str(),"HEAD"|"FETCH_HEAD"|"ORIG_HEAD"|"MERGE_HEAD"|"CHERRY_PICK_HEAD"|"REVERT_HEAD"|"BISECT_HEAD"|"AUTO_MERGE")
}
fn branch_prefix(s:&str)->bool{
    if let Some(parent)=s.strip_suffix('/'){
        s.len()<MAX_BRANCH_BYTES && branch_name(parent) && parent.split('/').count()<MAX_BRANCH_DEPTH
    }else{branch_name(s)}
}
fn oid(s:&str)->bool{
    matches!(s.len(),40|64) && s.bytes().all(|b|b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) && s.bytes().any(|b|b!=b'0')
}
fn line(bytes:&[u8])->Option<&str>{
    let raw=std::str::from_utf8(bytes).ok()?;
    Some(raw.strip_suffix("\r\n").or_else(||raw.strip_suffix('\n')).unwrap_or(raw))
}
fn valid_head(bytes:&[u8])->bool{
    line(bytes).is_some_and(|s|s.strip_prefix("ref: refs/heads/").map_or_else(||oid(s),branch_name))
}
fn missing(path:&Path)->Option<bool>{
    match fs::symlink_metadata(path){Ok(_)=>Some(false),Err(e) if e.kind()==ErrorKind::NotFound=>Some(true),Err(_)=>None}
}
fn packed(bytes:&[u8],branches:&mut Vec<String>)->Option<()>{
    let content=std::str::from_utf8(bytes).ok()?;
    for row in content.lines(){
        if row.starts_with('#'){continue;}
        if let Some(peeled)=row.strip_prefix('^'){if !oid(peeled){return None;}continue;}
        let (hash,name)=row.split_once(' ')?;
        if !oid(hash) || !name.starts_with("refs/") || name.bytes().any(|b|b<=32 || b==127){return None;}
        if let Some(name)=name.strip_prefix("refs/heads/") && branch_name(name){branches.push(name.to_owned());}
        if branches.len()>MAX_ENTRIES{return None;}
    }
    Some(())
}
fn loose(path:&Path,prefix:&str,depth:usize,budget:&mut usize,branches:&mut Vec<String>)->Option<()>{
    let _guard=open_dir(path)?;
    for entry in fs::read_dir(path).ok()?{
        *budget=(*budget).checked_sub(1)?;
        let entry=entry.ok()?;let name=entry.file_name();let Some(name)=name.to_str()else{continue;};
        if !component(name){continue;}
        let branch=format!("{prefix}{name}");
        if !branch_name(&branch){continue;}
        let kind=entry.file_type().ok()?;
        if kind.is_dir(){
            if depth<MAX_BRANCH_DEPTH{loose(&entry.path(),&format!("{branch}/"),depth+1,budget,branches)?;}
        }else if kind.is_file(){
            let bytes=read_metadata(&entry.path(),MAX_REF_BYTES)?;
            if !line(&bytes).is_some_and(oid){return None;}
            branches.push(branch);
            if branches.len()>MAX_ENTRIES{return None;}
        }else{return None;}
    }
    Some(())
}
pub(super) fn discover(root:&Path)->Option<GitProject>{
    let git=root.join(".git");let _git=open_dir(&git)?;
    if !missing(&git.join("commondir"))? || !valid_head(&read_metadata(&git.join("HEAD"),MAX_REF_BYTES)?){return None;}
    let _objects=open_dir(&git.join("objects"))?;
    let refs=git.join("refs");let _refs=open_dir(&refs)?;
    let mut branches=Vec::new();let file=git.join("packed-refs");
    if !missing(&file)?{packed(&read_manifest(&file)?,&mut branches)?;}
    let mut budget=MAX_ENTRIES;
    let heads=refs.join("heads");
    if !missing(&heads)?{loose(&heads,"",1,&mut budget,&mut branches)?;}
    Some(GitProject{branches:names_with(branches.iter().map(String::as_str),branch_name)})
}
pub(super) fn slot<'a>(input:Input<'a>)->Option<(&'a str,&'a str)>{
    if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return None;}
    let (base,prefix)=input.text.rsplit_once(' ')?;
    if !matches!(base,"git switch"|"git branch --list") || !branch_prefix(prefix){return None;}
    Some((base,prefix))
}
impl GitProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        let Some((base,prefix))=slot(input)else{return Vec::new();};
        self.branches.iter().filter(|name|name.starts_with(prefix) && name.len()>prefix.len()).take(8)
            .map(|name|format!("{base} {name}")).collect()
    }
}
#[cfg(test)]
pub(super) fn test_fixture()->GitProject{
    GitProject{branches:vec!["feature/terminal".into(),"main".into(),"release-stable".into()]}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::intelligence_lanjutan::Context;
    use std::path::PathBuf;
    const OID:&str="1111111111111111111111111111111111111111";
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    struct Fixture(PathBuf);
    impl Fixture{
        fn new()->Self{
            let p=std::env::temp_dir().join(format!("waifujahat-git-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&p).unwrap();let f=Self(p);
            fs::create_dir_all(f.0.join(".git/refs/heads")).unwrap();fs::create_dir(f.0.join(".git/objects")).unwrap();
            f.put(".git/HEAD","ref: refs/heads/main\n");f
        }
        fn put(&self,name:&str,value:&str){let p=self.0.join(name);fs::create_dir_all(p.parent().unwrap()).unwrap();fs::write(p,value).unwrap();}
        fn branch(&self,name:&str){self.put(&format!(".git/refs/heads/{name}"),&format!("{OID}\n"));}
    }
    impl Drop for Fixture{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    #[test]fn git_branch_loose_nested_and_packed(){
        let f=Fixture::new();f.branch("main");f.branch("feature/terminal");f.branch("feature/core/native");
        f.put(".git/packed-refs",&format!("# pack-refs with: peeled fully-peeled sorted\n{OID} refs/heads/main\n{OID} refs/heads/release-stable\n{OID} refs/remotes/origin/foreign\n{OID} refs/tags/v1\n^{OID}\n"));
        let p=discover(&f.0).unwrap();assert_eq!(p.branches,["feature/core/native","feature/terminal","main","release-stable"]);
        for (text,want) in [("git switch feature/t","git switch feature/terminal"),("git switch feature/core/","git switch feature/core/native"),("git branch --list release","git branch --list release-stable")]{assert_eq!(p.choices(input(text)),[want]);}
    }
    #[test]fn git_branch_grammar_and_cursor(){
        let p=test_fixture();
        for text in ["git switch ","git switch --h","git switch -","git switch main","git switch ma;","git switch ma..","git switch ma\n","git switch ma ","git  switch ma","git switch -c ma","git checkout ma","git branch -D ma","git branch --list *","git branch --list -m","git switch ../ma","git switch feature//","Git switch ma"]{assert!(p.choices(input(text)).is_empty(),"{text}");}
        let i=input("git switch ma");
        assert!(p.choices(Input{selected:true,..i}).is_empty());assert!(p.choices(Input{cursor:3,..i}).is_empty());
        assert_eq!(p.choices(input("git switch fea")),["git switch feature/terminal"]);
    }
    #[test]fn git_branch_ref_name_and_oid_guards(){
        for name in ["../main","bad;cmd","-branch","a//b","a/b/c/d","a\\b","a..b","a.lock","a.LOCK","HEAD","NUL","COM1","feature/PRN.txt","abc.","ab cd","a@{x","a*","a$"]{assert!(!branch_name(name),"{name}");}
        assert!(branch_name("feature/a-1"));assert!(oid(OID));assert!(oid(&"a".repeat(64)));assert!(!oid(&"0".repeat(40)));assert!(!oid(&"G".repeat(40)));
        assert!(valid_head(b"ref: refs/heads/main\n"));assert!(valid_head(OID.as_bytes()));assert!(!valid_head(b"ref: refs/remotes/origin/main\n"));assert!(!valid_head(b"ref: refs/heads/main\nextra"));
    }
    #[test]fn git_branch_bad_metadata_fails_closed(){
        let f=Fixture::new();f.branch("main");f.put(".git/packed-refs","invalid refs/heads/phantom\n");assert!(discover(&f.0).is_none());
        fs::remove_file(f.0.join(".git/packed-refs")).unwrap();f.put(".git/refs/heads/main","ref: refs/heads/other\n");assert!(discover(&f.0).is_none());
        f.branch("main");f.put(".git/commondir","../external\n");assert!(discover(&f.0).is_none());
        fs::remove_file(f.0.join(".git/commondir")).unwrap();f.put(".git/HEAD","ref: refs/heads/../other");assert!(discover(&f.0).is_none());
    }
    #[test]fn git_branch_bounded_and_sorted(){
        let f=Fixture::new();let rows=(0..12).rev().map(|i|format!("{OID} refs/heads/feature-{i:02}\n")).collect::<String>();
        f.put(".git/packed-refs",&rows);let p=discover(&f.0).unwrap();let values=p.choices(input("git switch feature-"));
        assert_eq!(values.len(),8);assert_eq!(values[0],"git switch feature-00");assert_eq!(values[7],"git switch feature-07");
        f.put(".git/packed-refs",&(0..65).map(|i|format!("{OID} refs/heads/f{i:02}\n")).collect::<String>());assert!(discover(&f.0).unwrap().branches.is_empty());
        fs::remove_file(f.0.join(".git/packed-refs")).unwrap();
        for i in 0..=MAX_ENTRIES{f.branch(&format!("b{i:03}"));}assert!(discover(&f.0).is_none());
    }
    #[test]fn git_branch_size_and_depth(){
        let f=Fixture::new();f.branch("main");f.branch("feature/core/native");f.branch("feature/core/deep/ignored");
        assert_eq!(discover(&f.0).unwrap().branches,["feature/core/native","main"]);
        f.put(".git/packed-refs",&"x".repeat(65537));assert!(discover(&f.0).is_none());
        fs::remove_file(f.0.join(".git/packed-refs")).unwrap();f.put(".git/refs/heads/main",&"a".repeat(MAX_REF_BYTES+1));assert!(discover(&f.0).is_none());
        f.branch("main");fs::remove_dir(f.0.join(".git/objects")).unwrap();assert!(discover(&f.0).is_none());
    }
    #[test]fn git_branch_packed_collision_and_gitfile(){
        let f=Fixture::new();f.branch("main");
        f.put(".git/packed-refs",&format!("{OID} refs/heads/Fix\n{OID} refs/heads/fix\n{OID} refs/heads/main\n"));assert_eq!(discover(&f.0).unwrap().branches,["main"]);
        fs::remove_dir_all(f.0.join(".git/refs/heads")).unwrap();assert_eq!(discover(&f.0).unwrap().branches,["main"]);
        fs::remove_dir_all(f.0.join(".git")).unwrap();f.put(".git","gitdir: elsewhere\n");assert!(discover(&f.0).is_none());
    }
}
