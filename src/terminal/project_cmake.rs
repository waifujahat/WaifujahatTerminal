/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / CMake project metadata
 * Purpose : Parses bounded literal presets and project-scoped completion.
 */
use std::{collections::BTreeMap,fmt};
use serde::{Deserialize,Deserializer,de::{self,MapAccess,SeqAccess,Visitor}};
use serde_json::Value;
use super::{intelligence_lanjutan::Input,project_discovery::{MAX_BYTES,MAX_NAMES,names,safe_name}};

struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D:Deserializer<'de>>(d:D)->Result<Self,D::Error>{
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value=Strict;
            fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("JSON without duplicate fields")}
            fn visit_bool<E:de::Error>(self,v:bool)->Result<Strict,E>{Ok(Strict(Value::Bool(v)))}
            fn visit_i64<E:de::Error>(self,v:i64)->Result<Strict,E>{Ok(Strict(Value::from(v)))}
            fn visit_u64<E:de::Error>(self,v:u64)->Result<Strict,E>{Ok(Strict(Value::from(v)))}
            fn visit_f64<E:de::Error>(self,v:f64)->Result<Strict,E>{
                serde_json::Number::from_f64(v).map(|n|Strict(Value::Number(n))).ok_or_else(||E::custom("invalid number"))
            }
            fn visit_str<E:de::Error>(self,v:&str)->Result<Strict,E>{Ok(Strict(Value::String(v.to_owned())))}
            fn visit_string<E:de::Error>(self,v:String)->Result<Strict,E>{Ok(Strict(Value::String(v)))}
            fn visit_unit<E:de::Error>(self)->Result<Strict,E>{Ok(Strict(Value::Null))}
            fn visit_seq<A:SeqAccess<'de>>(self,mut a:A)->Result<Strict,A::Error>{
                let mut out=Vec::new();while let Some(Strict(v))=a.next_element()?{out.push(v);}Ok(Strict(Value::Array(out)))
            }
            fn visit_map<A:MapAccess<'de>>(self,mut a:A)->Result<Strict,A::Error>{
                let mut out=serde_json::Map::new();
                while let Some((k,Strict(v)))=a.next_entry::<String,Strict>()?{
                    if out.insert(k,v).is_some(){return Err(de::Error::custom("duplicate JSON field"));}
                }
                Ok(Strict(Value::Object(out)))
            }
        }
        d.deserialize_any(V)
    }
}
#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct CMakeProject {configure:Vec<String>,build:Vec<String>,test:Vec<String>,targets:BTreeMap<String,Vec<String>>}
fn preset_name(v:&Value)->Option<&str>{v.get("name")?.as_str().filter(|s|safe_name(s))}
fn rows<'a>(root:&'a Value,key:&str)->Vec<&'a Value>{
    let Some(all)=root.get(key).and_then(Value::as_array).filter(|a|a.len()<=MAX_NAMES)else{return Vec::new();};
    let mut counts=BTreeMap::new();
    for name in all.iter().filter_map(preset_name){*counts.entry(name.to_ascii_lowercase()).or_insert(0usize)+=1;}
    all.iter().filter(|v|preset_name(v).is_some_and(|n|counts.get(&n.to_ascii_lowercase())==Some(&1))
        && v.get("hidden").is_none_or(|h|h.as_bool()==Some(false))
        && v.get("inherits").is_none() && v.get("condition").is_none()).collect()
}
pub(super) fn parse(bytes:&[u8])->Option<CMakeProject>{
    if bytes.len()>MAX_BYTES || bytes.contains(&0){return None;}
    let Strict(root)=serde_json::from_slice(bytes).ok()?;
    if !root.is_object() || !root.get("version").and_then(Value::as_u64).is_some_and(|n|(3..=10).contains(&n))
        || root.get("include").is_some(){return None;}
    let configure=names(rows(&root,"configurePresets").into_iter().filter_map(preset_name));
    let valid=|v:&&Value|v.get("configurePreset").and_then(Value::as_str).is_some_and(|n|configure.iter().any(|s|s==n));
    let builds:Vec<_>=rows(&root,"buildPresets").into_iter().filter(valid).collect();
    let build=names(builds.iter().filter_map(|v|preset_name(v)));
    let test=names(rows(&root,"testPresets").into_iter().filter(valid).filter_map(preset_name));
    let targets=builds.into_iter().filter_map(|v|{
        let name=preset_name(v)?.to_owned();
        let values=match v.get("targets"){Some(Value::String(s))=>names(std::iter::once(s.as_str())),
            Some(Value::Array(a)) if a.len()<=MAX_NAMES=>names(a.iter().filter_map(Value::as_str)),_=>Vec::new()};
        Some((name,values))
    }).collect();
    Some(CMakeProject{configure,build,test,targets})
}
impl CMakeProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return Vec::new();}
        let parts:Vec<_>=input.text.split(' ').collect();
        let (prefix,group)=match parts.as_slice(){
            ["cmake","--preset",p]=>(*p,self.configure.as_slice()),
            ["cmake","--build","--preset",p]=>(*p,self.build.as_slice()),
            ["ctest","--preset",p]=>(*p,self.test.as_slice()),
            ["cmake","--build","--preset",preset,"--target",p]=>(*p,self.targets.get(*preset).map(Vec::as_slice).unwrap_or(&[])),
            _=>return Vec::new()
        };
        if !safe_name(prefix){return Vec::new();}
        let start=&input.text[..input.text.len()-prefix.len()];
        group.iter().filter(|n|n.len()>prefix.len() && n.starts_with(prefix)).take(8).map(|n|format!("{start}{n}")).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::intelligence_lanjutan::Context;
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    fn sample()->CMakeProject{parse(br#"{"version":3,"configurePresets":[{"name":"dev"},{"name":"release"}],"buildPresets":[{"name":"debug-build","configurePreset":"dev","targets":["app","$macro"]},{"name":"release-build","configurePreset":"release","targets":"package"}],"testPresets":[{"name":"unit","configurePreset":"dev"}]}"#).unwrap()}
    #[test]fn literal_presets(){let p=sample();assert_eq!(p.configure,["dev","release"]);assert_eq!(p.build,["debug-build","release-build"]);assert_eq!(p.test,["unit"]);assert_eq!(p.targets["debug-build"],["app"]);assert_eq!(p.targets["release-build"],["package"]);}
    #[test]fn strict_json_bounds(){for bytes in [br#"{"version":3,"version":3}"#.as_slice(),br#"{"version":3,"other":{"x":1,"x":2}}"#,br#"{"version":3,"include":[]}"#,br#"{"version":3,"x":NaN}"#,br#"{"version":3.0}"#,br#"{"version":99}"#,b"[]",b"{",b"\xff",b"{}\0"]{assert!(parse(bytes).is_none());}assert!(parse(&vec![b' ';MAX_BYTES+1]).is_none());}
    #[test]fn preset_exclusions(){
        let p=parse(br#"{"version":3,"configurePresets":[{"name":"dev"},{"name":"foo"},{"name":"Foo"},{"name":"dup"},{"name":"dup"},{"name":"hidden","hidden":true},{"name":"derived","inherits":"dev"},{"name":"cond","condition":false},{"name":"bad;cmd"}],"buildPresets":[{"name":"bad","configurePreset":"missing"},{"name":"ok","configurePreset":"dev"}]}"#).unwrap();
        assert_eq!(p.configure,["dev"]);assert_eq!(p.build,["ok"]);assert!(p.targets["ok"].is_empty());
    }
    #[test]fn preset_count_bound(){let vals:Vec<_>=(0..65).map(|i|serde_json::json!({"name":format!("p{i}")})).collect();let p=parse(&serde_json::to_vec(&serde_json::json!({"version":3,"configurePresets":vals})).unwrap()).unwrap();assert!(p.configure.is_empty());}
    #[test]fn explicit_grammar(){let p=sample();for (text,want) in [("cmake --preset de","cmake --preset dev"),("cmake --build --preset deb","cmake --build --preset debug-build"),("ctest --preset un","ctest --preset unit"),("cmake --build --preset debug-build --target ap","cmake --build --preset debug-build --target app")]{assert_eq!(p.choices(input(text)),[want]);}}
    #[test]fn no_cross_preset_or_unsafe(){let p=sample();for text in ["cmake --preset dev","cmake --preset ","cmake --preset d;","CMake --preset de","cmake --build --target ap","cmake --build --preset release-build --target ap","dotnet build De","cargo check --features fa"]{assert!(p.choices(input(text)).is_empty(),"{text}");}assert!(p.choices(Input{selected:true,..input("cmake --preset de")}).is_empty());assert!(p.choices(Input{cursor:1,..input("cmake --preset de")}).is_empty());}
}
