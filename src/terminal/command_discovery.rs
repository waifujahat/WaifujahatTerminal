/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Local executable discovery
 * Purpose : Bounded metadata-only discovery of known executable roots.
 */
use std::{env,fs,path::{Component,Path,PathBuf,Prefix},os::windows::fs::MetadataExt,
    sync::{Once,atomic::{AtomicU64,Ordering}},thread,time::{Duration,Instant}};

pub(super) const ROOTS:&[&str]=&[
    "cargo-nextest","cargo-audit","cargo-deny","cargo-expand","cargo-outdated","cargo-watch","cargo-binstall",
    "cargo-dist","cargo-machete","cargo-llvm-cov","rust-script","vcpkg","conan","ccache",
    "sccache","cmake-gui","cmake-format","clang-repl","dotnet-ef","dotnet-format","dotnet-script",
    "nuget","csharpier","ilspycmd","just","rg","fd","bat",
    "delta","jq","yq","fzf","watchexec","hyperfine","protoc",
    "buf","uvx",
];
const READY:u64=1<<63;
const EXTENSIONS:[&str;4]=["exe","com","cmd","bat"];
const MAX_DIRS:usize=64;
const MAX_PATH_UNITS:usize=32768;
const MAX_DEPTH:usize=32;
const BUDGET:Duration=Duration::from_secs(8);
static START:Once=Once::new();
static SNAPSHOT:AtomicU64=AtomicU64::new(0);
#[link(name="kernel32")]
unsafe extern "system" {fn GetDriveTypeW(root:*const u16)->u32;}

pub(super) fn start(){
    START.call_once(||{
        if thread::Builder::new().name("waifujahat-command-discovery".into()).spawn(||{
            SNAPSHOT.store(READY|scan(),Ordering::Release);
        }).is_err(){SNAPSHOT.store(READY,Ordering::Release);}
    });
}
pub(super) fn snapshot()->u64{SNAPSHOT.load(Ordering::Acquire)}
pub(super) fn matching<'a>(snapshot:u64,text:&'a str)->impl Iterator<Item=&'static str>+'a {
    ROOTS.iter().copied().enumerate().filter_map(move |(i,root)|{
        (snapshot&READY!=0 && snapshot&(1u64<<i)!=0 && root.len()>text.len()
            && root.get(..text.len()).is_some_and(|prefix|prefix.eq_ignore_ascii_case(text))).then_some(root)
    })
}
fn safe_component(value:&str)->bool {
    if value.is_empty() || value.ends_with(['.',' ']) || value.chars().any(|c|c.is_control() || ":*?<>|\"%".contains(c)){return false;}
    let stem=value.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    !matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"CONIN$"|"CONOUT$")
        && !["COM","LPT"].iter().any(|p|stem.strip_prefix(*p).is_some_and(|s|matches!(s,"1"|"2"|"3"|"4"|"5"|"6"|"7"|"8"|"9"|"¹"|"²"|"³")))
}
fn fixed_path(path:&Path)->Option<(PathBuf,Vec<&std::ffi::OsStr>)>{
    let mut parts=path.components();
    let Component::Prefix(prefix)=parts.next()? else{return None;};
    let Prefix::Disk(drive)=prefix.kind() else{return None;};
    if !matches!(parts.next(),Some(Component::RootDir)){return None;}
    let mut names=Vec::new();
    for part in parts {
        let Component::Normal(name)=part else{return None;};
        if !safe_component(name.to_str()?) || names.len()>=MAX_DEPTH{return None;}
        names.push(name);
    }
    if names.is_empty(){return None;}
    let wide=[drive as u16,b':' as u16,b'\\' as u16,0];
    if unsafe{GetDriveTypeW(wide.as_ptr())}!=3{return None;}
    Some((PathBuf::from(format!("{}:\\",drive as char)),names))
}
fn plain_directory(path:&Path)->bool {
    fs::symlink_metadata(path).is_ok_and(|m|m.is_dir() && m.file_attributes()&0x400==0)
}
fn safe_directory(path:&Path,deadline:Instant)->bool{
    let Some((mut current,names))=fixed_path(path) else{return false;};
    if Instant::now()>=deadline || !plain_directory(&current){return false;}
    for name in names {
        current.push(name);
        if Instant::now()>=deadline || !plain_directory(&current){return false;}
    }
    true
}
fn plain_executable(path:&Path)->bool {
    fs::symlink_metadata(path).is_ok_and(|m|m.is_file() && m.len()>0 && m.file_attributes()&0x400==0)
}
fn scan()->u64 {
    let Some(value)=env::var_os("PATH") else{return 0;};
    use std::os::windows::ffi::OsStrExt;
    if value.encode_wide().take(MAX_PATH_UNITS+1).count()>MAX_PATH_UNITS{return 0;}
    let deadline=Instant::now()+BUDGET;
    let mut found=0;
    let mut seen=Vec::new();
    for directory in env::split_paths(&value).take(MAX_DIRS) {
        if Instant::now()>=deadline{break;}
        let key=directory.to_string_lossy().to_lowercase();
        if seen.contains(&key) || !safe_directory(&directory,deadline){continue;}
        seen.push(key);
        for (i,root) in ROOTS.iter().enumerate(){
            if found&(1u64<<i)!=0 {continue;}
            for ext in EXTENSIONS {
                if Instant::now()>=deadline{return found;}
                if plain_executable(&directory.join(format!("{root}.{ext}"))){found|=1u64<<i;break;}
            }
        }
    }
    found
}
#[cfg(test)]
pub(super) fn fixture(names:&[&str])->u64{
    ROOTS.iter().enumerate().fold(READY,|bits,(i,root)|if names.contains(root){bits|(1u64<<i)}else{bits})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn discovery_allowlist_size(){assert_eq!(ROOTS.len(),37);for (i,root) in ROOTS.iter().enumerate(){assert!(!ROOTS[..i].contains(root));assert!(root.bytes().all(|b|b.is_ascii_lowercase()||b==b'-'));}}
    #[test] fn discovery_pending_and_absent(){assert_eq!(matching(0,"hy").count(),0);assert_eq!(matching(fixture(&[]),"hy").count(),0);assert_eq!(matching(fixture(&["hyperfine"]),"hy").collect::<Vec<_>>(),vec!["hyperfine"]);}
    #[test] fn discovery_case_and_exact(){let s=fixture(&["cargo-audit"]);assert_eq!(matching(s,"CARGO-AU").collect::<Vec<_>>(),vec!["cargo-audit"]);assert_eq!(matching(s,"cargo-audit").count(),0);}
    #[test] fn discovery_unsafe_paths(){for p in ["relative",r"\\server\share\bin",r"\\?\C:\bin",r"C:bin",r"C:\",r"C:\bin\..\other",r"C:\NUL.txt",r"C:\bad."]{assert!(fixed_path(Path::new(p)).is_none());}}
    #[test] fn discovery_components(){for value in ["NUL","con.txt","LPT1","com¹.log","bad.","bad ","a:b","a%b","a?b"]{assert!(!safe_component(value));}assert!(safe_component("Program Files"));}
}
