//! Optional, local accessories. No game-file writes, background scans, or telemetry.
use crate::{err, Paths, Res};
use serde::{Serialize, Deserialize};
use std::path::{Path,PathBuf};
use std::sync::Mutex;

#[derive(Serialize)]
pub struct StorageItem { pub name: &'static str, pub bytes:u64, pub files:usize, pub path:PathBuf }
fn count(path:&Path, budget:&mut usize)->(u64,usize) {
    if *budget==0{return (0,0)}
    *budget-=1;
    let Ok(m)=std::fs::symlink_metadata(path) else{return (0,0)};
    if m.is_symlink(){return (0,0)}
    if m.is_file(){return (m.len(),1)}
    if !m.is_dir(){return (0,0)}
    let (mut bytes,mut files)=(0,0);
    if let Ok(rd)=std::fs::read_dir(path){for e in rd.flatten(){let (b,f)=count(&e.path(),budget);bytes+=b;files+=f;if *budget==0{break}}}
    (bytes,files)
}
#[derive(Serialize)]
pub struct Storage {pub items:Vec<StorageItem>,pub total_bytes:u64,pub truncated:bool}
pub fn storage(p:&Paths)->Storage {
    let mut budget=100_000;
    let defs=[("Vehicle pictures","Assets"),("Downloaded databases","databases"),("Dev databases","databases-dev"),
        ("Game-file backups","backups"),("Browser and graphics cache","cache"),("GTK browser storage","webview"),
        ("Qt browser storage","webview-qt"),("Skin download scratch files","td3tmp"),("Bug reports","diagnostics"),
        ("Settings profiles","profiles"),("Test-drive notebook","accessories")];
    let items:Vec<_>=defs.into_iter().map(|(name,rel)|{let path=p.data_dir.join(rel);let(bytes,files)=count(&path,&mut budget);StorageItem{name,bytes,files,path}}).collect();
    Storage{total_bytes:items.iter().map(|i|i.bytes).sum(),items,truncated:budget==0}
}
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Note {pub id:String,pub title:String,pub text:String,pub created:String,pub wt:String}
static NOTES:Mutex<()>=Mutex::new(());
fn note_file(p:&Paths)->PathBuf {p.data_dir.join("accessories/notebook.json")}
fn read_notes(p:&Paths)->Res<Vec<Note>> {
    let path=note_file(p);
    match std::fs::read(&path){Ok(bytes)=>serde_json::from_slice(&bytes).map_err(|e|format!("Could not read the notebook: {e}")),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(vec![]),Err(e)=>Err(err(e))}
}
pub fn notes(p:&Paths)->Res<Vec<Note>> {let _guard=NOTES.lock().map_err(err)?;read_notes(p)}
pub fn save_note(p:&Paths,title:&str,text:&str,wt:&str)->Res<Note> {
    let title=title.trim();let text=text.trim();
    if text.is_empty(){return Err("Write an observation before saving.".into())}
    if title.len()>240||text.len()>32_768{return Err("Use a title under 240 bytes and a note under 32 KB.".into())}
    let _guard=NOTES.lock().map_err(err)?;
    let mut notes=read_notes(p)?;
    if notes.len()>=2000{return Err("Notebook is full (2,000 entries). Your existing notes are preserved.".into())}
    let now=chrono::Utc::now();
    let id=format!("{}-{}",now.timestamp_micros(),notes.len());
    let note=Note{id,title:if title.is_empty(){"Test drive".into()}else{title.into()},text:text.into(),created:now.to_rfc3339_opts(chrono::SecondsFormat::Secs,true),wt:wt.into()};
    notes.insert(0,note.clone());
    let path=note_file(p);std::fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    let tmp=path.with_extension("json.tmp");std::fs::write(&tmp,serde_json::to_vec_pretty(&notes).map_err(err)?).map_err(err)?;
    std::fs::rename(tmp,path).map_err(err)?;Ok(note)
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn notebook_preserves_entries_and_roundtrips_unicode(){let d=tempfile::tempdir().unwrap();let p=Paths{data_dir:d.path().join("data"),exe_dir:d.path().into()};
        assert!(notes(&p).unwrap().is_empty());let one=save_note(&p,"Rafale","Radar test – 20 km","/fixture/wt").unwrap();save_note(&p,"Tank","APFSDS: 1,500 m","/fixture/wt").unwrap();let all=notes(&p).unwrap();assert_eq!(all.len(),2);assert_eq!(all[1].id,one.id);assert_eq!(all[1].text,"Radar test – 20 km");assert!(save_note(&p,"","  ","").is_err());assert_eq!(notes(&p).unwrap().len(),2);}
    #[test]fn storage_counts_files_and_does_not_follow_symlinks(){let d=tempfile::tempdir().unwrap();let p=Paths{data_dir:d.path().join("data"),exe_dir:d.path().into()};std::fs::create_dir_all(p.data_dir.join("backups")).unwrap();std::fs::write(p.data_dir.join("backups/one"),b"12345").unwrap();std::os::unix::fs::symlink(d.path(),p.data_dir.join("backups/loop")).unwrap();let s=storage(&p);assert_eq!(s.total_bytes,5);assert_eq!(s.items.iter().find(|i|i.name=="Game-file backups").unwrap().files,1);assert!(!s.truncated);}
}

#[derive(Serialize,Deserialize,Default,Clone,Debug)]
#[serde(default,rename_all="camelCase")]
pub struct Preferences {pub low_memory_notice:bool,pub game_changed_notice:bool}
static PREFS:Mutex<()>=Mutex::new(());
fn pref_file(p:&Paths)->PathBuf {p.data_dir.join("accessories/preferences.json")}
pub fn preferences(p:&Paths)->Res<Preferences> {
    match std::fs::read(pref_file(p)){Ok(bytes)=>serde_json::from_slice(&bytes).map_err(err),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(Preferences::default()),Err(e)=>Err(err(e))}
}
pub fn set_preference(p:&Paths,key:&str,enabled:bool)->Res<Preferences> {
    let _guard=PREFS.lock().map_err(err)?;let mut pref=preferences(p)?;
    match key{"lowMemoryNotice"=>pref.low_memory_notice=enabled,"gameChangedNotice"=>pref.game_changed_notice=enabled,_=>return Err("Unknown accessory preference.".into())}
    let path=pref_file(p);std::fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    let tmp=path.with_extension("json.tmp");std::fs::write(&tmp,serde_json::to_vec_pretty(&pref).map_err(err)?).map_err(err)?;std::fs::rename(tmp,path).map_err(err)?;Ok(pref)
}
#[cfg(test)]mod preference_tests {
    use super::*;
    #[test]fn notices_are_opt_in_and_independent_of_main_settings(){let d=tempfile::tempdir().unwrap();let p=Paths{data_dir:d.path().into(),exe_dir:d.path().into()};let zero=preferences(&p).unwrap();assert!(!zero.low_memory_notice&&!zero.game_changed_notice);set_preference(&p,"lowMemoryNotice",true).unwrap();crate::save_settings(&p,&serde_json::json!({"skin":"clean"})).unwrap();let one=preferences(&p).unwrap();assert!(one.low_memory_notice&&!one.game_changed_notice);set_preference(&p,"gameChangedNotice",true).unwrap();set_preference(&p,"lowMemoryNotice",false).unwrap();let two=preferences(&p).unwrap();assert!(!two.low_memory_notice&&two.game_changed_notice);assert!(set_preference(&p,"arbitrary",true).is_err());}
}
