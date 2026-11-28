//! Read-only identity for a selected War Thunder installation.
use crate::{fsx::sha256_hex, wt, Res};
use serde::Serialize;
use std::path::Path;
#[derive(Serialize)]
pub struct Identity { pub id:String, pub path:String, pub name:String, pub source:String, pub version:Option<String> }
pub fn identify(path:&str)->Res<Identity> {
    let root=wt::resolve_wt(path)?;
    let canonical=std::fs::canonicalize(&root).map_err(crate::err)?;
    if !canonical.join("aces.vromfs.bin").is_file(){return Err("War Thunder installation marker is missing".into())}
    let path=canonical.to_string_lossy().into_owned();
    let id=sha256_hex(path.as_bytes())[..12].to_string();
    let source=if path.contains("/steamapps/common/"){"Steam"}else{"Standalone"}.to_string();
    let name=Path::new(&path).file_name().map(|x|x.to_string_lossy().into_owned()).unwrap_or_else(||"War Thunder".into());
    let version=crate::game::game_version(&path).ok();
    Ok(Identity{id,path,name,source,version})
}
use crate::Paths;
use std::sync::Mutex;
static PIN_LOCK:Mutex<()>=Mutex::new(());
fn pin_path(p:&Paths)->std::path::PathBuf{p.data_dir.join("installation-pin.json")}
pub fn guard(p:&Paths,path:&str)->Res<Identity>{
    let current=identify(path)?;
    let saved=std::fs::read_to_string(pin_path(p)).ok();
    let pin=saved.as_deref().and_then(|s|serde_json::from_str::<IdentityPin>(s).ok());
    if pin.as_ref().is_some_and(|x|x.id==current.id&&x.path==current.path){Ok(current)}
    else{Err("Confirm this War Thunder installation in the app before applying changes.".into())}
}
#[derive(serde::Serialize,serde::Deserialize)]struct IdentityPin{id:String,path:String}
pub fn pin(p:&Paths,path:&str)->Res<Identity>{
    let current=identify(path)?;let _lock=PIN_LOCK.lock().map_err(crate::err)?;
    std::fs::create_dir_all(&p.data_dir).map_err(crate::err)?;
    let tmp=p.data_dir.join("installation-pin.json.tmp");
    let record=IdentityPin{id:current.id.clone(),path:current.path.clone()};
    std::fs::write(&tmp,serde_json::to_vec_pretty(&record).map_err(crate::err)?).map_err(crate::err)?;
    std::fs::rename(tmp,pin_path(p)).map_err(crate::err)?;
    Ok(current)
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn pin_is_required_and_bound_to_canonical_install() {
  let d=tempfile::tempdir().unwrap();let p=Paths{exe_dir:d.path().into(),data_dir:d.path().join("data")};
  let a=d.path().join("Game A");let b=d.path().join("Game B");
  std::fs::create_dir(&a).unwrap();std::fs::create_dir(&b).unwrap();
  std::fs::write(a.join("aces.vromfs.bin"),b"x").unwrap();std::fs::write(b.join("aces.vromfs.bin"),b"x").unwrap();
  assert!(guard(&p,a.to_str().unwrap()).is_err());let first=pin(&p,a.to_str().unwrap()).unwrap();
  assert_eq!(guard(&p,a.to_str().unwrap()).unwrap().id,first.id);
  assert!(guard(&p,b.to_str().unwrap()).is_err());
  let second=pin(&p,b.to_str().unwrap()).unwrap();assert_ne!(first.id,second.id);
  assert!(guard(&p,a.to_str().unwrap()).is_err());
 }
}
