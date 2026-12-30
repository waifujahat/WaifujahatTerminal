/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Strict project JSON
 * Purpose : Parses bounded JSON without duplicate fields or implicit expansion.
 */
use std::fmt;
use serde::{Deserialize,Deserializer,de::{self,MapAccess,SeqAccess,Visitor}};
use serde_json::Value;
use super::project_discovery::MAX_BYTES;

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
pub(super) fn parse(bytes:&[u8])->Option<Value>{
    if bytes.len()>MAX_BYTES || bytes.contains(&0){return None;}
    let Strict(value)=serde_json::from_slice(bytes).ok()?;
    Some(value)
}
