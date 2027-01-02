/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Local Git reference discovery
 * Purpose : Reads bounded local Git references and supplies explicit ref inspection suggestions without invoking Git.
 */
use std::{fs,io::ErrorKind,path::Path};
use super::{intelligence_lanjutan::Input,project_discovery::{names_with,open_dir,read_manifest,read_metadata,safe_name}};

const MAX_REF_BYTES:usize=128;
const MAX_BRANCH_DEPTH:usize=3;
const MAX_BRANCH_BYTES:usize=128;
const MAX_ENTRIES:usize=128;

#[derive(Debug,PartialEq,Eq)]
pub(super) struct GitProject {branches:Vec<String>,tags:Vec<String>,remotes:Vec<String>}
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
fn remote_name(s:&str)->bool{
    branch_name(s) && s.split_once('/').is_some_and(|(_,branch)|branch_name(branch))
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
fn packed(bytes:&[u8],namespace:&str,valid:fn(&str)->bool,names:&mut Vec<String>)->Option<()>{
    let content=std::str::from_utf8(bytes).ok()?;
    for row in content.lines(){
        if row.starts_with('#'){continue;}
        if let Some(peeled)=row.strip_prefix('^'){if !oid(peeled){return None;}continue;}
        let (hash,name)=row.split_once(' ')?;
        if !oid(hash) || !name.starts_with("refs/") || name.bytes().any(|b|b<=32 || b==127){return None;}
        if let Some(name)=name.strip_prefix(namespace) && valid(name){names.push(name.to_owned());}
        if names.len()>MAX_ENTRIES{return None;}
    }
    Some(())
}
fn loose(path:&Path,prefix:&str,depth:usize,budget:&mut usize,branches:&mut Vec<String>,remote:bool)->Option<()>{
    let _guard=open_dir(path)?;
    for entry in fs::read_dir(path).ok()?{
        *budget=(*budget).checked_sub(1)?;
        let entry=entry.ok()?;let name=entry.file_name();let Some(name)=name.to_str()else{continue;};
        if !component(name) || (remote && depth==2 && name.eq_ignore_ascii_case("HEAD")){continue;}
        let branch=format!("{prefix}{name}");
        if !branch_name(&branch){continue;}
        let kind=entry.file_type().ok()?;
        if kind.is_dir(){
            if depth<MAX_BRANCH_DEPTH{loose(&entry.path(),&format!("{branch}/"),depth+1,budget,branches,remote)?;}
        }else if kind.is_file(){
            if remote && !remote_name(&branch){continue;}
            let bytes=read_metadata(&entry.path(),MAX_REF_BYTES)?;
            if !line(&bytes).is_some_and(oid){return None;}
            branches.push(branch);
            if branches.len()>MAX_ENTRIES{return None;}
        }else{return None;}
    }
    Some(())
}
fn discover_refs(refs:&Path,namespace:&str,packed_refs:Option<&[u8]>)->Option<Vec<String>>{
    let mut names=Vec::new();let remote=namespace=="refs/remotes/";
    let valid:fn(&str)->bool=if remote{remote_name}else{branch_name};
    if let Some(bytes)=packed_refs{packed(bytes,namespace,valid,&mut names)?;}
    let directory=refs.join(namespace.strip_prefix("refs/")?.strip_suffix('/')?);
    let mut budget=MAX_ENTRIES;
    if !missing(&directory)?{loose(&directory,"",1,&mut budget,&mut names,remote)?;}
    Some(names_with(names.iter().map(String::as_str),valid))
}
pub(super) fn discover(root:&Path)->Option<GitProject>{
    let git=root.join(".git");let _git=open_dir(&git)?;
    if !missing(&git.join("commondir"))? || !valid_head(&read_metadata(&git.join("HEAD"),MAX_REF_BYTES)?){return None;}
    let _objects=open_dir(&git.join("objects"))?;
    let refs=git.join("refs");let _refs=open_dir(&refs)?;
    let file=git.join("packed-refs");
    let packed_refs=if missing(&file)?{None}else{Some(read_manifest(&file)?)};
    let branches=discover_refs(&refs,"refs/heads/",packed_refs.as_deref())?;
    let tags=discover_refs(&refs,"refs/tags/",packed_refs.as_deref()).unwrap_or_default();
    let remotes=discover_refs(&refs,"refs/remotes/",packed_refs.as_deref()).unwrap_or_default();
    Some(GitProject{branches,tags,remotes})
}
pub(super) fn slot<'a>(input:Input<'a>)->Option<(&'a str,&'static str,&'a str)>{
    if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return None;}
    let (base,prefix)=input.text.rsplit_once(' ')?;
    let (namespace,name)=match base{
        "git switch"|"git branch --list"|"git tag --list"|"git branch --remotes --list"|"git branch -r --list"=>("",prefix),
        "git show"|"git log"|"git log --oneline"|"git diff"|"git diff --stat"|"git diff --name-only"|"git diff --name-status"|"git diff --cached"=>
            ["refs/heads/","refs/tags/","refs/remotes/"].into_iter()
            .find_map(|namespace|prefix.strip_prefix(namespace).map(|name|(namespace,name)))?,
        _=>return None
    };
    branch_prefix(name).then_some((base,namespace,name))
}
impl GitProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        let Some((base,namespace,prefix))=slot(input)else{return Vec::new();};
        let names=match (base,namespace){
            ("git tag --list","")|(_,"refs/tags/")=>&self.tags,
            ("git branch --remotes --list"|"git branch -r --list","")|(_,"refs/remotes/")=>&self.remotes,
            ("git switch"|"git branch --list","")|(_,"refs/heads/")=>&self.branches,
            _=>return Vec::new()
        };
        names.iter().filter(|name|name.starts_with(prefix) && name.len()>prefix.len()).take(8)
            .map(|name|format!("{base} {namespace}{name}")).collect()
    }
}
#[cfg(test)]
pub(super) fn test_fixture()->GitProject{
    GitProject{branches:vec!["feature/terminal".into(),"main".into(),"release-stable".into()],
        tags:vec!["release/2027.1".into(),"v0.2.0".into(),"v1.0.0".into()],
        remotes:vec!["origin/feature-2027".into(),"origin/main".into(),"upstream/release/2027.1".into()]}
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
            static NEXT_ID:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
            let id=NEXT_ID.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            let p=std::env::temp_dir().join(format!("waifujahat-git-{}-{}-{id}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&p).unwrap();let f=Self(p);
            fs::create_dir_all(f.0.join(".git/refs/heads")).unwrap();fs::create_dir(f.0.join(".git/objects")).unwrap();
            f.put(".git/HEAD","ref: refs/heads/main\n");f
        }
        fn put(&self,name:&str,value:&str){let p=self.0.join(name);fs::create_dir_all(p.parent().unwrap()).unwrap();fs::write(p,value).unwrap();}
        fn branch(&self,name:&str){self.put(&format!(".git/refs/heads/{name}"),&format!("{OID}\n"));}
        fn tag(&self,name:&str){self.put(&format!(".git/refs/tags/{name}"),&format!("{OID}\n"));}
        fn remote(&self,name:&str){self.put(&format!(".git/refs/remotes/{name}"),&format!("{OID}\n"));}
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
    #[test]fn git_tag_loose_packed_and_namespaces(){
        let f=Fixture::new();f.branch("release-only");f.tag("v0.2.0");f.tag("release/2027.1");
        f.put(".git/packed-refs",&format!("# pack-refs with: peeled fully-peeled sorted\n{OID} refs/heads/v-branch\n{OID} refs/remotes/origin/v-remote\n{OID} refs/tags/v0.2.0\n{OID} refs/tags/v1.0.0\n^{OID}\n{OID} refs/tags/stable/latest\n"));
        let p=discover(&f.0).unwrap();assert_eq!(p.tags,["release/2027.1","stable/latest","v0.2.0","v1.0.0"]);
        assert_eq!(p.choices(input("git tag --list v0")),["git tag --list v0.2.0"]);
        assert_eq!(p.choices(input("git show refs/tags/v1")),["git show refs/tags/v1.0.0"]);
        assert_eq!(p.choices(input("git tag --list release/")),["git tag --list release/2027.1"]);
        assert!(p.choices(input("git switch v0")).is_empty());assert!(p.choices(input("git tag --list v-")).is_empty());
        assert_eq!(p.choices(input("git switch release-")),["git switch release-only"]);
    }
    #[test]fn git_tag_grammar_and_cursor(){
        let p=test_fixture();
        for text in ["git tag v0","git tag -d v0","git tag -a v0","git tag -s v0","git push origin v0","git checkout v0",
            "git show v0","git show -- refs/tags/v0","git show refs/tags/","git tag --list ","git tag --list v0.2.0",
            "git tag --list -v","git tag --list v*","git tag --list v0;","git tag --list ../v0","git  tag --list v0","git tag --list v0 ","Git tag --list v0",
            "git show refs/tags/../v0","git show refs/tags/v0^","git show refs/tags/v0~1","git show refs/tags/v0:file","git show refs/tags/v0 -- stat",
            "git tag --list v0\n","git tag --list release//","git tag --list release/2027.1"]{assert!(p.choices(input(text)).is_empty(),"{text}");}
        let i=input("git tag --list v0");assert!(p.choices(Input{selected:true,..i}).is_empty());assert!(p.choices(Input{cursor:1,..i}).is_empty());
        assert_eq!(p.choices(i),["git tag --list v0.2.0"]);
    }
    #[test]fn git_tag_bad_loose_metadata_preserves_branches(){
        let f=Fixture::new();f.branch("feature/core");f.tag("v-good");
        f.put(".git/refs/tags/v-bad","ref: refs/tags/v-good\n");
        let p=discover(&f.0).unwrap();assert!(p.tags.is_empty());assert_eq!(p.branches,["feature/core"]);
        fs::remove_file(f.0.join(".git/refs/tags/v-bad")).unwrap();
        f.put(".git/refs/tags/v-bad",&"a".repeat(MAX_REF_BYTES+1));
        let p=discover(&f.0).unwrap();assert!(p.tags.is_empty());assert_eq!(p.branches,["feature/core"]);
        fs::remove_file(f.0.join(".git/refs/tags/v-bad")).unwrap();assert_eq!(discover(&f.0).unwrap().tags,["v-good"]);
    }
    #[test]fn git_tag_bounds_collisions_and_order(){
        let f=Fixture::new();f.branch("main");
        let rows=(0..12).rev().map(|i|format!("{OID} refs/tags/v{i:02}\n")).collect::<String>();
        f.put(".git/packed-refs",&format!("{rows}{OID} refs/tags/Fix\n{OID} refs/tags/fix\n{OID} refs/tags/v00\n"));
        let p=discover(&f.0).unwrap();assert_eq!(p.tags.len(),12);assert!(!p.tags.iter().any(|s|s.eq_ignore_ascii_case("fix")));
        assert_eq!(p.choices(input("git tag --list v")),["git tag --list v00","git tag --list v01","git tag --list v02","git tag --list v03",
            "git tag --list v04","git tag --list v05","git tag --list v06","git tag --list v07"]);
        f.put(".git/packed-refs",&(0..=MAX_ENTRIES).map(|i|format!("{OID} refs/tags/v{i:03}\n")).collect::<String>());
        let p=discover(&f.0).unwrap();assert!(p.tags.is_empty());assert_eq!(p.branches,["main"]);
        f.put(".git/packed-refs",&(0..65).map(|i|format!("{OID} refs/tags/v{i:03}\n")).collect::<String>());
        assert!(discover(&f.0).unwrap().tags.is_empty());
    }
    #[test]fn git_tag_loose_budget_and_depth(){
        let f=Fixture::new();f.branch("main");f.tag("release/core/v1");f.tag("release/core/deep/ignored");
        assert_eq!(discover(&f.0).unwrap().tags,["release/core/v1"]);
        for i in 0..=MAX_ENTRIES{f.tag(&format!("tag{i:03}"));}
        let p=discover(&f.0).unwrap();assert!(p.tags.is_empty());assert_eq!(p.branches,["main"]);
    }
    #[test]fn git_tag_invalid_packed_and_empty(){
        let f=Fixture::new();f.branch("main");assert!(discover(&f.0).unwrap().tags.is_empty());
        f.put(".git/packed-refs",&format!("{OID} refs/tags/v-ok\n^invalid\n"));assert!(discover(&f.0).is_none());
        f.put(".git/packed-refs",&format!("{OID} refs/tags/v-ok\n{OID} refs/tags/bad;cmd\n{OID} refs/tags/a.lock\n{OID} refs/tags/NUL\n{OID} refs/tags/a/../b\n"));
        assert_eq!(discover(&f.0).unwrap().tags,["v-ok"]);
    }
    #[test]fn git_remote_loose_packed_namespace_and_head_alias(){
        let f=Fixture::new();f.branch("main");f.tag("v1");f.remote("origin/main");f.remote("origin/feature-2027");
        f.put(".git/refs/remotes/origin/HEAD","ref: refs/remotes/origin/main\n");
        f.put(".git/packed-refs",&format!("# pack-refs with: sorted\n{OID} refs/remotes/origin/main\n{OID} refs/remotes/upstream/release/2027.1\n{OID} refs/remotes/origin/HEAD\n{OID} refs/heads/origin/local-only\n{OID} refs/tags/origin/tag-only\n"));
        let p=discover(&f.0).unwrap();assert_eq!(p.remotes,["origin/feature-2027","origin/main","upstream/release/2027.1"]);
        assert_eq!(p.choices(input("git branch --remotes --list origin/ma")),["git branch --remotes --list origin/main"]);
        assert_eq!(p.choices(input("git branch -r --list upstream/release/")),["git branch -r --list upstream/release/2027.1"]);
        assert_eq!(p.choices(input("git show refs/remotes/origin/feature-2")),["git show refs/remotes/origin/feature-2027"]);
        assert!(p.choices(input("git switch origin/ma")).is_empty());assert!(p.choices(input("git tag --list origin/ma")).is_empty());
        assert!(p.choices(input("git show refs/remotes/origin/HE")).is_empty());
    }
    #[test]fn git_remote_safe_slots_and_cursor(){
        let p=test_fixture();
        for text in ["git branch --remotes origin/ma","git branch -r origin/ma","git branch -r -d origin/ma","git push origin ma",
            "git fetch origin/ma","git pull origin/ma","git switch origin/ma","git checkout origin/ma","git merge origin/ma",
            "git show origin/ma","git show refs/remotes/","git show refs/remotes/origin/main","git show refs/remotes/../ma",
            "git show refs/remotes/origin/ma^","git show refs/remotes/origin/ma:file","git show refs/remotes/origin/ma -- stat",
            "git branch --remotes --list origin/*","git branch -r --list origin/ma;","git branch -r --list origin//ma",
            "git branch -r --list origin/ma ","git branch -r --list -origin","git branch -r --list origin/ma\n"]{
            assert!(p.choices(input(text)).is_empty(),"{text}");
        }
        let i=input("git show refs/remotes/origin/ma");assert!(p.choices(Input{selected:true,..i}).is_empty());
        assert!(p.choices(Input{cursor:1,..i}).is_empty());assert_eq!(p.choices(i),["git show refs/remotes/origin/main"]);
    }
    #[test]fn git_remote_bad_loose_metadata_preserves_local_refs(){
        let f=Fixture::new();f.branch("main");f.tag("v1");f.remote("origin/main");
        f.put(".git/refs/remotes/origin/HEAD","ref: refs/remotes/origin/main\n");
        f.put(".git/refs/remotes/origin/bad","ref: refs/heads/main\n");
        let p=discover(&f.0).unwrap();assert!(p.remotes.is_empty());assert_eq!(p.branches,["main"]);assert_eq!(p.tags,["v1"]);
        fs::remove_file(f.0.join(".git/refs/remotes/origin/bad")).unwrap();assert_eq!(discover(&f.0).unwrap().remotes,["origin/main"]);
        f.put(".git/refs/remotes/origin/bad",&"a".repeat(MAX_REF_BYTES+1));assert!(discover(&f.0).unwrap().remotes.is_empty());
    }
    #[test]fn git_remote_bounds_collisions_and_order(){
        let f=Fixture::new();f.branch("main");f.tag("v1");
        let rows=(0..12).rev().map(|i|format!("{OID} refs/remotes/origin/feature-{i:02}\n")).collect::<String>();
        f.put(".git/packed-refs",&format!("{rows}{OID} refs/remotes/origin/Fix\n{OID} refs/remotes/origin/fix\n{OID} refs/remotes/origin/feature-00\n"));
        let p=discover(&f.0).unwrap();assert_eq!(p.remotes.len(),12);assert!(!p.remotes.iter().any(|s|s.eq_ignore_ascii_case("origin/fix")));
        let choices=p.choices(input("git branch -r --list origin/feature-"));assert_eq!(choices.len(),8);
        assert_eq!(choices[0],"git branch -r --list origin/feature-00");assert_eq!(choices[7],"git branch -r --list origin/feature-07");
        f.put(".git/packed-refs",&(0..=MAX_ENTRIES).map(|i|format!("{OID} refs/remotes/origin/f{i:03}\n")).collect::<String>());
        let p=discover(&f.0).unwrap();assert!(p.remotes.is_empty());assert_eq!(p.branches,["main"]);assert_eq!(p.tags,["v1"]);
        f.put(".git/packed-refs",&(0..65).map(|i|format!("{OID} refs/remotes/origin/f{i:03}\n")).collect::<String>());
        assert!(discover(&f.0).unwrap().remotes.is_empty());
    }
    #[test]fn git_remote_depth_and_name_guards(){
        let f=Fixture::new();f.branch("main");f.remote("origin/feature/core");f.remote("origin/feature/deep/ignored");
        f.remote("unqualified");f.remote("origin/HEAD");
        assert_eq!(discover(&f.0).unwrap().remotes,["origin/feature/core"]);
        for name in ["origin","origin/HEAD","origin/FETCH_HEAD","origin/a/../b","origin/feature/deep/ignored","origin/NUL","origin/bad;cmd","origin/a.lock","origin//a","../main"]{assert!(!remote_name(name),"{name}");}
        assert!(remote_name("origin/feature/core"));
        for i in 0..=MAX_ENTRIES{f.remote(&format!("origin/branch{i:03}"));}
        let p=discover(&f.0).unwrap();assert!(p.remotes.is_empty());assert_eq!(p.branches,["main"]);
    }
    #[test]fn git_inspection_explicit_ref_matrix(){
        let p=test_fixture();
        for verb in ["git show","git log","git log --oneline"]{
            for (prefix,expected) in [("refs/heads/fea","refs/heads/feature/terminal"),("refs/tags/v0","refs/tags/v0.2.0"),
                ("refs/remotes/origin/ma","refs/remotes/origin/main")]{
                let text=format!("{verb} {prefix}");assert_eq!(p.choices(input(&text)),[format!("{verb} {expected}")]);
            }
        }
        assert_eq!(p.choices(input("git log --oneline refs/remotes/upstream/release/")),["git log --oneline refs/remotes/upstream/release/2027.1"]);
        assert_eq!(p.choices(input("git show refs/heads/feature/")),["git show refs/heads/feature/terminal"]);
        for text in ["git show refs/heads/v0","git log refs/tags/fea","git log --oneline refs/remotes/feature/t","git log refs/heads/origin/ma",
            "git log refs/remotes/origin/missing","git show refs/heads/main","git log refs/tags/v0.2.0","git log --oneline refs/remotes/origin/main"]{
            assert!(slot(input(text)).is_some());assert!(p.choices(input(text)).is_empty(),"{text}");
        }
    }
    #[test]fn git_inspection_reject_ambiguous_and_unsafe_input(){
        let p=test_fixture();
        for text in ["git log ma","git log --oneline origin/ma","git log HEAD","git log refs/","git log refs/heads/","git log refs/heads/../ma",
            "git log refs/heads/ma^","git log refs/heads/ma~1","git log refs/heads/ma..release","git log refs/heads/ma:path",
            "git log refs/heads/ma -- file","git log -- refs/heads/ma","git log --format=oneline refs/heads/ma","git log --oneline --all refs/heads/ma",
            "git log --oneline refs/heads/ma;","git log --oneline refs/heads/ma ","git log refs/heads/feature//","git log refs/tags/v*",
            "git log refs/stash/ma","git log refs/heads/-ma","git show refs/pull/1","git  log refs/heads/ma","git LOG refs/heads/ma",
            "git log refs/heads/ma\n","git checkout refs/heads/ma","git reset refs/heads/ma","git merge refs/heads/ma","git push refs/heads/ma"]{
            assert!(slot(input(text)).is_none());assert!(p.choices(input(text)).is_empty(),"{text}");
        }
        let i=input("git log --oneline refs/heads/ma");
        assert!(slot(Input{selected:true,..i}).is_none());assert!(slot(Input{cursor:1,..i}).is_none());
        assert!(p.choices(Input{selected:true,..i}).is_empty());assert!(p.choices(Input{cursor:1,..i}).is_empty());
        assert_eq!(p.choices(i),["git log --oneline refs/heads/main"]);
        let over=format!("git log refs/heads/{}","a".repeat(257));assert!(slot(input(&over)).is_none());
    }
    #[test]fn git_inspection_order_and_namespace_budget(){
        let names=(0..12).map(|i|format!("feature/f{i:02}")).collect::<Vec<_>>();
        let p=GitProject{branches:names,tags:vec!["feature/tag".into()],remotes:vec!["feature/remote".into()]};
        let choices=p.choices(input("git log --oneline refs/heads/feature/"));
        assert_eq!(choices.len(),8);assert_eq!(choices[0],"git log --oneline refs/heads/feature/f00");
        assert_eq!(choices[7],"git log --oneline refs/heads/feature/f07");
        assert_eq!(p.choices(input("git log refs/tags/feature/")),["git log refs/tags/feature/tag"]);
        assert_eq!(p.choices(input("git show refs/remotes/feature/")),["git show refs/remotes/feature/remote"]);
        let empty=GitProject{branches:Vec::new(),tags:Vec::new(),remotes:Vec::new()};
        assert!(empty.choices(input("git log refs/heads/feature/")).is_empty());
    }
    #[test]fn git_diff_explicit_ref_matrix(){
        let p=test_fixture();
        for verb in ["git diff","git diff --stat","git diff --name-only","git diff --name-status","git diff --cached"]{
            for (prefix,want) in [("refs/heads/fea","refs/heads/feature/terminal"),("refs/tags/v0","refs/tags/v0.2.0"),
                ("refs/remotes/origin/ma","refs/remotes/origin/main")]{
                let text=format!("{verb} {prefix}");assert_eq!(p.choices(input(&text)),[format!("{verb} {want}")]);
            }
        }
        for text in ["git diff refs/heads/main","git diff --name-only refs/tags/v1.0.0","git diff --stat refs/remotes/origin/main",
            "git diff refs/heads/v0","git diff refs/tags/fea","git diff refs/remotes/missing"]{
            assert!(slot(input(text)).is_some());assert!(p.choices(input(text)).is_empty(),"{text}");
        }
    }
    #[test]fn git_diff_reject_ambiguous_and_unsafe_input(){
        let p=test_fixture();
        for text in ["git diff ma","git diff HEAD","git diff refs/heads/","git diff refs/pull/1","git diff --no-index refs/heads/ma",
            "git diff --ext-diff refs/heads/ma","git diff --stat --cached refs/heads/ma","git diff -- refs/heads/ma",
            "git diff refs/heads/main refs/tags/v1","git diff refs/heads/main..refs/tags/v1","git diff refs/heads/ma^",
            "git diff refs/heads/ma~1","git diff refs/heads/ma:path","git diff refs/heads/ma -- file","git diff refs/heads/../ma",
            "git diff refs/heads/ma;","git diff refs/heads/m*","git diff refs/heads/-ma","git diff refs/heads/ma ",
            "git diff refs/heads/ma\n","git  diff refs/heads/ma","git Diff refs/heads/ma","git diff refs/heads/feature//",
            "git reset refs/heads/ma","git merge refs/heads/ma","git checkout refs/heads/ma"]{
            assert!(slot(input(text)).is_none());assert!(p.choices(input(text)).is_empty(),"{text}");
        }
        let i=input("git diff --cached refs/heads/ma");
        assert!(slot(Input{selected:true,..i}).is_none());assert!(slot(Input{cursor:1,..i}).is_none());
        assert!(p.choices(Input{selected:true,..i}).is_empty());assert!(p.choices(Input{cursor:1,..i}).is_empty());
        assert_eq!(p.choices(i),["git diff --cached refs/heads/main"]);
        let over=format!("git diff refs/heads/{}","a".repeat(257));assert!(slot(input(&over)).is_none());
    }
    #[test]fn git_diff_namespace_and_budget(){
        let p=GitProject{branches:(0..12).map(|i|format!("feature/f{i:02}")).collect(),
            tags:vec!["feature/tag".into()],remotes:vec!["feature/remote".into()]};
        let choices=p.choices(input("git diff --stat refs/heads/feature/"));
        assert_eq!(choices.len(),8);assert_eq!(choices[0],"git diff --stat refs/heads/feature/f00");
        assert_eq!(choices[7],"git diff --stat refs/heads/feature/f07");
        assert_eq!(p.choices(input("git diff --name-status refs/tags/feature/")),["git diff --name-status refs/tags/feature/tag"]);
        assert_eq!(p.choices(input("git diff --name-only refs/remotes/feature/")),["git diff --name-only refs/remotes/feature/remote"]);
        assert!(p.choices(input("git diff refs/remotes/feature/tag")).is_empty());
    }
    #[test]fn git_inspection_fixture_unique_under_parallel_creation(){
        let barrier=std::sync::Barrier::new(8);
        let fixtures=std::thread::scope(|scope|{
            let jobs:Vec<_>=(0..8).map(|_|{let barrier=&barrier;scope.spawn(move ||{barrier.wait();Fixture::new()})}).collect();
            jobs.into_iter().map(|job|job.join().unwrap()).collect::<Vec<_>>()
        });
        for (i,fixture) in fixtures.iter().enumerate(){
            assert!(fixture.0.is_dir());assert!(fixtures[..i].iter().all(|other|other.0!=fixture.0));
        }
    }
}
