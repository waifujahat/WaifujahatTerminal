/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Local task discovery
 * Purpose : Completes bounded literal Make targets and Just recipes without execution or expansion.
 */
use std::{fs,io::ErrorKind,path::Path};
use super::{intelligence_lanjutan::Input,project_discovery::{MAX_BYTES,names,read_manifest,safe_name}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Tool{Make,Just}
#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct TaskProject{make:Option<Vec<String>>,just:Option<Vec<String>>}
fn text(bytes:&[u8])->Option<&str>{
    if bytes.len()>MAX_BYTES || bytes.contains(&0){return None;}
    std::str::from_utf8(bytes).ok()
}
fn literal_make(bytes:&[u8])->Option<Vec<String>>{
    let raw=text(bytes)?;let mut found=Vec::new();let mut conditional=0usize;let mut recipe_cont=false;
    for line in raw.lines(){
        if recipe_cont || line.starts_with('\t'){recipe_cont=line.ends_with('\\');continue;}
        let line=line.split('#').next()?.trim_end();
        if line.trim().is_empty(){continue;}
        if line.ends_with('\\'){return None;}
        let directive=line.trim_start();
        let first=directive.split_ascii_whitespace().next()?;
        if first=="define" || first=="endef" || directive.split_ascii_whitespace().any(|w|w=="define" && matches!(first,"override"|"export"|"private")) || directive.contains(".RECIPEPREFIX"){return None;}
        match first{
            "ifeq"|"ifneq"|"ifdef"|"ifndef"=>{conditional=conditional.checked_add(1)?;continue;}
            "else"=>{if conditional==0{return None;}continue;}
            "endif"=>{conditional=conditional.checked_sub(1)?;continue;}
            _=>{}
        }
        if conditional!=0 || line.starts_with(char::is_whitespace){continue;}
        if matches!(first,"include"|"-include"|"sinclude"|"override"|"export"|"unexport"|"private"|"vpath"|"undefine"){continue;}
        let Some((left,right))=line.split_once(':')else{continue;};
        if right.starts_with(':') || right.contains('=') || right.contains(':'){continue;}
        let names:Vec<_>=left.split_ascii_whitespace().collect();
        if names.is_empty() || !names.iter().all(|s|safe_name(s)){continue;}
        found.extend(names);
    }
    if conditional!=0 || recipe_cont{return None;}
    Some(names(found.into_iter()))
}
fn just_name(s:&str)->bool{safe_name(s) && !s.contains('.')}
fn literal_just(bytes:&[u8])->Option<Vec<String>>{
    let raw=text(bytes)?;
    if raw.contains("\"\"\"") || raw.contains("'''"){return None;}
    let mut found=Vec::new();let mut attributed=false;let mut continuation=false;
    for source in raw.lines(){
        if continuation{continuation=source.ends_with('\\');continue;}
        if source.starts_with(char::is_whitespace){continuation=source.ends_with('\\');continue;}
        let line=source.split('#').next()?.trim_end();
        if line.is_empty(){continue;}
        if line.ends_with('\\') || !line.bytes().filter(|&b|b==b'`').count().is_multiple_of(2){return None;}
        if line.starts_with('['){if !line.ends_with(']'){return None;}attributed=true;continue;}
        let skip=attributed;attributed=false;
        let Some((left,right))=line.split_once(':')else{continue;};
        if skip || right.trim_start().starts_with('=') || !just_name(left.trim_end()){continue;}
        found.push(left.trim_end());
    }
    if continuation || attributed{return None;}
    Some(names(found.into_iter()))
}
fn first_manifest(root:&Path,paths:&[&str],parse:fn(&[u8])->Option<Vec<String>>)->Option<Vec<String>>{
    for n in paths{
        let path=root.join(n);
        match fs::symlink_metadata(&path){
            Ok(_)=>return read_manifest(&path).and_then(|b|parse(&b)),
            Err(e) if e.kind()==ErrorKind::NotFound=>continue,
            Err(_)=>return None,
        }
    }
    None
}
pub(super) fn discover(root:&Path)->Option<TaskProject>{
    let make=first_manifest(root,&["GNUmakefile","makefile","Makefile"],literal_make);
    let just=first_manifest(root,&["justfile",".justfile"],literal_just);
    (make.is_some() || just.is_some()).then_some(TaskProject{make,just})
}
fn slot<'a>(input:Input<'a>)->Option<(Tool,&'a str)>{
    if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return None;}
    let (root,prefix)=input.text.split_once(' ')?;
    if !safe_name(prefix){return None;}
    let tool=match root{"make"|"gmake"|"mingw32-make"=>Tool::Make,"just"=>Tool::Just,_=>return None};
    (tool!=Tool::Just || just_name(prefix)).then_some((tool,prefix))
}
impl TaskProject {
    fn group(&self,tool:Tool)->Option<&[String]>{match tool{Tool::Make=>self.make.as_deref(),Tool::Just=>self.just.as_deref()}}
    pub(super) fn owns_slot(&self,input:Input<'_>)->bool{slot(input).is_some_and(|(tool,_)|self.group(tool).is_some())}
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        let Some((tool,prefix))=slot(input)else{return Vec::new();};
        let Some(group)=self.group(tool)else{return Vec::new();};
        if group.iter().any(|n|n==prefix){return Vec::new();}
        let start=&input.text[..input.text.len()-prefix.len()];
        group.iter().filter(|n|n.len()>prefix.len() && n.starts_with(prefix)).take(8).map(|n|format!("{start}{n}")).collect()
    }
}
#[cfg(test)]
pub(super) fn test_fixture()->TaskProject{
    TaskProject{make:literal_make(b"compile-local:\n\tnever execute\nlint-local:\npackage-preview:\n"),just:literal_just(b"sync-local:\n    never execute\ncheck-local:\n")}
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::terminal::intelligence_lanjutan::Context;
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    #[test]fn make_literal_targets(){
        let p=literal_make(b"all release: prepare # comment\n\tbad: ignored\n.PHONY: all\nVAR := x\nother: VAR = x\n%.o: %.c\npath/file: x\n$(dynamic): x\nphony-only:\n").unwrap();
        assert_eq!(p,["all","phony-only","release"]);
    }
    #[test]fn make_conditionals_and_directives(){
        let p=literal_make(b"include external.mk\nifdef X\nhidden:\nelse\nother:\nendif\nknown:\n").unwrap();assert_eq!(p,["known"]);
        for raw in [b"ifdef X\ninside:\n".as_slice(),b"endif\n",b"define BODY\nfalse:\nendef\n",b".RECIPEPREFIX = >\nfalse:\n",b"target: \\\nother:\n"]{assert!(literal_make(raw).is_none());}
    }
    #[test]fn make_recipe_continuation(){
        assert_eq!(literal_make(b"compile:\n\tcommand \\\nnot-a-target: text\nvalid:\n").unwrap(),["compile","valid"]);
    }
    #[test]fn just_literal_recipes(){
        let p=literal_just(b"build-local:\n    never execute\n[private]\nsecret-task:\n# ignored\narg-required x:\nvar := 'text'\nalias x := build-local\n_internal:\ncheck-local: build-local\n").unwrap();
        assert_eq!(p,["build-local","check-local"]);
    }
    #[test]fn malformed_and_size(){
        for raw in [b"\xff".as_slice(),b"bad\0"]{assert!(literal_make(raw).is_none());assert!(literal_just(raw).is_none());}
        let big=vec![b'x';MAX_BYTES+1];assert!(literal_make(&big).is_none());assert!(literal_just(&big).is_none());
        assert!(literal_just(b"message := \"\"\"\nfalse:\n\"\"\"").is_none());assert!(literal_just(b"[private").is_none());
    }
    #[test]fn bounded_names_and_collisions(){
        assert_eq!(literal_make(b"Foo:\nfoo:\nvalid:\n-flag:\na..b:\n").unwrap(),["valid"]);
        let raw=(0..65).map(|i|format!("job{i}:\n")).collect::<String>();assert!(literal_make(raw.as_bytes()).unwrap().is_empty());assert!(literal_just(raw.as_bytes()).unwrap().is_empty());
    }
    #[test]fn choices_each_tool(){
        let p=test_fixture();
        for (text,want) in [("make comp","make compile-local"),("gmake lint-l","gmake lint-local"),("mingw32-make pack","mingw32-make package-preview"),("just syn","just sync-local")]{assert_eq!(p.choices(input(text)),[want]);assert!(p.owns_slot(input(text)));}
        for text in ["make sync","just compile","make compile-local","just missing"]{assert!(p.choices(input(text)).is_empty());assert!(p.owns_slot(input(text)));}
    }
    #[test]fn exact_unsafe_and_cursor(){
        let p=test_fixture();
        for text in ["make","make ","make  co","make -c","make c;","make c/","make c..","make co other","make co\n","Make co","just --list","just sync-local extra"]{assert!(p.choices(input(text)).is_empty());assert!(!p.owns_slot(input(text)));}
        assert!(p.choices(Input{selected:true,..input("make comp")}).is_empty());assert!(p.choices(Input{cursor:3,..input("just syn")}).is_empty());
        assert!(!TaskProject::default().owns_slot(input("make comp")));
    }
}
