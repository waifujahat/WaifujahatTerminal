/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Python project metadata
 * Purpose : Completes literal Python entry points and explicit pytest test paths.
 */
use super::{intelligence_lanjutan::Input,project_discovery::{MAX_BYTES,MAX_NAMES,names,safe_name}};

#[derive(Default,Debug,PartialEq,Eq)]
pub(super) struct PythonProject {scripts:Vec<String>,poetry:Vec<String>,testpaths:Vec<String>}
fn dotted_identifier(s:&str)->bool{
    !s.is_empty() && s.split('.').all(|p|p.as_bytes().first().is_some_and(|b|b.is_ascii_alphabetic() || *b==b'_')
        && p.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'_'))
}
fn entrypoint(s:&str)->bool{s.split_once(':').is_some_and(|(module,callable)|dotted_identifier(module) && dotted_identifier(callable))}
fn script_names(table:Option<&toml::Table>)->Vec<String>{
    let Some(table)=table.filter(|t|t.len()<=MAX_NAMES)else{return Vec::new();};
    names(table.iter().filter(|(_,v)|v.as_str().is_some_and(entrypoint)).map(|(k,_)|k.as_str()))
}
pub(super) fn parse(bytes:&[u8])->Option<PythonProject>{
    if bytes.len()>MAX_BYTES || bytes.contains(&0){return None;}
    let root=std::str::from_utf8(bytes).ok()?.parse::<toml::Table>().ok()?;
    let project=root.get("project").and_then(toml::Value::as_table);
    let tool=root.get("tool").and_then(toml::Value::as_table);
    let poetry=tool.and_then(|t|t.get("poetry")).and_then(toml::Value::as_table);
    let pytest=tool.and_then(|t|t.get("pytest")).and_then(toml::Value::as_table)
        .and_then(|t|t.get("ini_options")).and_then(toml::Value::as_table);
    if project.is_none() && poetry.is_none() && pytest.is_none(){return None;}
    let declared=project.and_then(|p|p.get("scripts"));
    let scripts=script_names(declared.and_then(toml::Value::as_table));
    let poetry=if declared.is_some(){scripts.clone()}else{script_names(poetry.and_then(|p|p.get("scripts")).and_then(toml::Value::as_table))};
    let testpaths=pytest.and_then(|t|t.get("testpaths")).and_then(toml::Value::as_array)
        .filter(|a|a.len()<=MAX_NAMES).map(|a|names(a.iter().filter_map(toml::Value::as_str))).unwrap_or_default();
    Some(PythonProject{scripts,poetry,testpaths})
}
impl PythonProject {
    pub(super) fn choices(&self,input:Input<'_>)->Vec<String>{
        if input.selected || input.cursor!=input.text.len() || input.text.len()>256{return Vec::new();}
        let parts:Vec<_>=input.text.split(' ').collect();
        let (prefix,group)=match parts.as_slice(){
            ["uv","run",p]=>(*p,&self.scripts),["poetry","run",p]=>(*p,&self.poetry),
            ["pytest",p]|["python"|"py","-m","pytest",p]|["uv"|"poetry","run","pytest",p]=>(*p,&self.testpaths),
            _=>return Vec::new()
        };
        if !safe_name(prefix) || group.iter().any(|n|n==prefix){return Vec::new();}
        let start=&input.text[..input.text.len()-prefix.len()];
        group.iter().filter(|n|n.len()>prefix.len() && n.starts_with(prefix)).take(8).map(|n|format!("{start}{n}")).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::intelligence_lanjutan::Context;
    fn input(text:&str)->Input<'_>{Input{session:1,prompt:1,revision:1,cursor:text.len(),selected:false,text,context:Context::default()}}
    fn sample()->PythonProject{parse(b"[project]\nname='fixture'\n[project.scripts]\ninspect-local='fixture.cli:main'\n[tool.pytest.ini_options]\ntestpaths=['integration_tests','tests']\n").unwrap()}
    #[test]fn literal_metadata(){
        let p=sample();assert_eq!(p.scripts,["inspect-local"]);assert_eq!(p.poetry,["inspect-local"]);assert_eq!(p.testpaths,["integration_tests","tests"]);
        let p=parse(b"[tool.poetry.scripts]\nlegacy-run='fixture.cli:main'\n").unwrap();
        assert!(p.scripts.is_empty());assert_eq!(p.poetry,["legacy-run"]);
    }
    #[test]fn metadata_exclusions(){
        let p=parse(b"[project.scripts]\nvalid='fixture.cli:main'\nbad='fixture;run:main'\n'bad;script'='fixture:main'\nFoo='a:b'\nfoo='a:b'\n[tool.poetry.scripts]\nlegacy='a:b'\n[tool.pytest.ini_options]\ntestpaths=['tests','../secret','wild*','args;run','nested/path','-flag']\n").unwrap();
        assert_eq!(p.scripts,["valid"]);assert_eq!(p.poetry,["valid"]);assert_eq!(p.testpaths,["tests"]);
    }
    #[test]fn valid_grammars(){
        let p=sample();
        for (text,want) in [("uv run insp","uv run inspect-local"),("poetry run insp","poetry run inspect-local"),("pytest integ","pytest integration_tests"),
            ("python -m pytest te","python -m pytest tests"),("py -m pytest te","py -m pytest tests"),("uv run pytest te","uv run pytest tests"),
            ("poetry run pytest te","poetry run pytest tests")]{assert_eq!(p.choices(input(text)),[want]);}
    }
    #[test]fn strict_storage_and_input(){
        let p=sample();for text in ["uv run ","uv run inspect-local","uv run -i","uv run in;","uv run in/","pytest te\n","python -m pytest te;","poetry install i","python -m insp","pytest  te"]{assert!(p.choices(input(text)).is_empty(),"{text}");}
        assert!(p.choices(Input{selected:true,..input("uv run insp")}).is_empty());
        assert!(p.choices(Input{cursor:3,..input("uv run insp")}).is_empty());
        let exact=parse(b"[project.scripts]\napp='fixture:main'\napp-dev='fixture:main'").unwrap();assert!(exact.choices(input("uv run app")).is_empty());
        assert!(parse(b"[project.scripts]\nf='a:b'\nf='c:d'").is_none());assert!(parse(b"[other]").is_none());assert!(parse(&vec![b' ';MAX_BYTES+1]).is_none());
    }
    #[test]fn bounded_explicit_names(){
        let raw=format!("[project.scripts]\n{}",(0..65).map(|i|format!("task{i}='a:b'\n")).collect::<String>());
        assert!(parse(raw.as_bytes()).unwrap().scripts.is_empty());
    }
}
