/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Node.js project metadata
 * Purpose : Completes explicit package scripts without execution or workspace traversal.
 */
use serde_json::Value;
use super::{intelligence_lanjutan::Input,project_discovery::{MAX_NAME,MAX_NAMES,names_with,safe_name},project_json};

#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct NodeProject {scripts:Vec<String>}
fn script_name(s:&str)->bool{!s.is_empty() && s.len()<=MAX_NAME && s.split(':').all(safe_name)}
fn script_prefix(s:&str)->bool{s.len()<=MAX_NAME && script_name(s.strip_suffix(':').unwrap_or(s))}
pub(super) fn parse(bytes:&[u8])->Option<NodeProject>{
    let root=project_json::parse(bytes)?;
    let object=root.as_object()?;
    let Some(value)=object.get("scripts")else{return Some(NodeProject::default());};
    let scripts=value.as_object()?;
    let scripts=if scripts.len()>MAX_NAMES{Vec::new()}else{
        names_with(scripts.iter().filter(|(_,v)|matches!(v,Value::String(s) if !s.trim().is_empty())).map(|(k,_)|k.as_str()),script_name)
    };
    Some(NodeProject{scripts})
}
pub(super) fn slot<'a>(input:Input<'a>)->Option<&'a str>{
    if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return None;}
    let parts:Vec<_>=input.text.split(' ').collect();
    let prefix=match parts.as_slice(){
        ["npm","run"|"run-script",p]|["pnpm"|"yarn"|"bun","run",p]=>*p,
        _=>return None
    };
    script_prefix(prefix).then_some(prefix)
}
impl NodeProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        let Some(prefix)=slot(input)else{return Vec::new();};
        if self.scripts.iter().any(|n|n==prefix){return Vec::new();}
        let start=&input.text[..input.text.len()-prefix.len()];
        self.scripts.iter().filter(|n|n.len()>prefix.len() && n.starts_with(prefix)).take(8).map(|n|format!("{start}{n}")).collect()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::terminal::intelligence_lanjutan::Context;
    use crate::terminal::project_discovery::MAX_BYTES;
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    fn sample()->NodeProject{parse(br#"{"scripts":{"build:preview":"never run","deploy":"never run","lint-local":"never run"}}"#).unwrap()}
    #[test]fn explicit_names_only(){
        let p=parse(br#"{"scripts":{"build:preview":"anything","bad;cmd":"x","-x":"x","../x":"x","foo":"x","Foo":"x","none":null,"empty":"","x::y":"x","bad name":"x"},"dependencies":{"remote":"1"}}"#).unwrap();
        assert_eq!(p.scripts,["build:preview"]);assert!(parse(br#"{"name":"app"}"#).unwrap().scripts.is_empty());
    }
    #[test]fn grammar_for_every_manager(){
        let p=sample();
        for (text,want) in [("npm run de","npm run deploy"),("npm run-script de","npm run-script deploy"),("pnpm run build:","pnpm run build:preview"),
            ("yarn run build:p","yarn run build:preview"),("bun run lint","bun run lint-local")]{assert_eq!(p.choices(input(text)),[want]);}
    }
    #[test]fn strict_json_and_bounds(){
        for raw in [br#"{"scripts":{"a":"x","a":"y"}}"#.as_slice(),br#"{"scripts":[]}"#,br#"{"scripts":{},"scripts":{}}"#,b"[]",b"{",b"{}\0",b"\xff"]{assert!(parse(raw).is_none());}
        assert!(parse(&vec![b' ';MAX_BYTES+1]).is_none());
        let scripts:serde_json::Map<String,Value>=(0..65).map(|i|(format!("task{i}"),Value::String("unused".into()))).collect();
        let p=parse(&serde_json::to_vec(&serde_json::json!({"scripts":scripts})).unwrap()).unwrap();assert!(p.scripts.is_empty());
    }
    #[test]fn unsafe_exact_and_nonterminal_cursor(){
        let p=sample();
        for text in ["npm run ","npm run deploy","npm run -d","npm run build::","npm run build:;","npm run build:/","npm run build..","npm exec de","npm run de;","npm run de\n","NPM run de","npm  run de"]{
            assert!(p.choices(input(text)).is_empty(),"{text}");
        }
        assert!(p.choices(Input{selected:true,..input("npm run de")}).is_empty());
        assert!(p.choices(Input{cursor:3,..input("npm run de")}).is_empty());
        let exact=parse(br#"{"scripts":{"build":"x","build:preview":"x"}}"#).unwrap();assert!(exact.choices(input("npm run build")).is_empty());
    }
}
