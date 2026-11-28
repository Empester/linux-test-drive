//! Reproducible applied runs, exports, and guided setup comparison.
use crate::{backup, err, fsx::sha256_hex, Paths, Res};
use serde_json::{json,Value};
use std::{io::{Read,Write},path::{Path,PathBuf}};
const MAX_RUN:usize=32*1024*1024;
fn valid_id(id:&str)->Res<&str>{if id.is_empty()||id.len()>80||!id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'){Err("Invalid run ID".into())}else{Ok(id)}}
fn run_path(p:&Paths,id:&str)->Res<PathBuf>{let id=valid_id(id)?;let independent=p.data_dir.join("lab/runs").join(format!("{id}.json.zst"));Ok(if independent.exists(){independent}else{p.data_dir.join("backups").join(id).join("run.json.zst")})}
pub fn run(p:&Paths,id:&str)->Res<Value>{let path=run_path(p,id)?;let file=std::fs::File::open(path).map_err(|_|"Run record not found".to_string())?;let mut decoder=zstd::Decoder::new(file).map_err(err)?;let mut bytes=Vec::new();decoder.by_ref().take((MAX_RUN+1) as u64).read_to_end(&mut bytes).map_err(err)?;if bytes.len()>MAX_RUN{return Err("Run record exceeds size limit".into())}let v:Value=serde_json::from_slice(&bytes).map_err(err)?;if v["format"]!=1||v["id"]!=id{return Err("Invalid run record".into())}Ok(v)}
pub fn list(p:&Paths)->Res<Vec<Value>>{let mut out=Vec::new();let marks=outcomes(p)?;let mut ids=std::collections::BTreeSet::new();if let Ok(rd)=std::fs::read_dir(p.data_dir.join("lab/runs")){for e in rd.flatten(){if let Some(id)=e.file_name().to_str().and_then(|s|s.strip_suffix(".json.zst")){if valid_id(id).is_ok(){ids.insert(id.to_string());}}}}for b in backup::list_backups(p)?{ids.insert(b.id);}for id in ids.into_iter().rev(){if let Ok(v)=run(p,&id){out.push(json!({"id":id,"label":v["label"],"vehicle":v["snapshot"]["vehicle"],"mission":v["snapshot"]["session"]["mission"],"wt":v["wt"],"files":v["after"].as_array().map_or(0,|a|a.len()),"outcome":marks.get(&id)}))}}Ok(out)}
fn setup(v:&Value)->Res<&Value>{let s=&v["snapshot"];if s["vehicle"].as_str().is_none()||!s["session"].is_object(){return Err("Run has no usable setup".into())}Ok(s)}
pub fn export(p:&Paths,id:&str)->Res<PathBuf>{let v=run(p,id)?;let snapshot=setup(&v)?;let dir=p.data_dir.join("lab/exports");std::fs::create_dir_all(&dir).map_err(err)?;let path=dir.join(format!("empester-run-{id}.zip"));let tmp=path.with_extension("zip.tmp");let f=std::fs::File::create(&tmp).map_err(err)?;let mut zip=zip::ZipWriter::new(f);let opts=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
 let manifest=json!({"format":1,"runId":id,"label":v["label"],"installationId":crate::fsx::sha256_hex(v["wt"].as_str().unwrap_or("").as_bytes())[..12].to_string(),"files":v["after"].as_array().unwrap_or(&vec![]).iter().map(|c|json!({"path":c["path"],"sha256":c["sha256"]})).collect::<Vec<_>>()});
 for (name,bytes) in [("manifest.json",serde_json::to_vec_pretty(&manifest).map_err(err)?),("setup.json",serde_json::to_vec_pretty(snapshot).map_err(err)?)]{zip.start_file(name,opts).map_err(err)?;zip.write_all(&bytes).map_err(err)?}
 for (i,c) in v["after"].as_array().ok_or("Invalid run files")?.iter().enumerate(){let text=c["text"].as_str().ok_or("Invalid run file")?;let rel=c["path"].as_str().ok_or("Invalid run path")?;if rel.starts_with('/')||rel.contains("..")||rel.contains('\\'){return Err("Unsafe run path".into())}if sha256_hex(text.as_bytes())!=c["sha256"].as_str().unwrap_or(""){return Err("Run file checksum mismatch".into())}zip.start_file(format!("files/{i:03}-{}",Path::new(rel).file_name().unwrap_or_default().to_string_lossy()),opts).map_err(err)?;zip.write_all(text.as_bytes()).map_err(err)?}
 zip.finish().map_err(err)?;std::fs::rename(tmp,&path).map_err(err)?;Ok(path)}
pub fn inspect_package(path:&Path)->Res<Value>{let f=std::fs::File::open(path).map_err(err)?;let mut z=zip::ZipArchive::new(f).map_err(err)?;if z.len()>100{return Err("Package has too many entries".into())}let mut setup_bytes=Vec::new();let mut manifest_bytes=Vec::new();for (name,dst) in [("setup.json",&mut setup_bytes),("manifest.json",&mut manifest_bytes)]{let mut e=z.by_name(name).map_err(err)?;if e.size()>1024*1024{return Err("Package metadata too large".into())}e.read_to_end(dst).map_err(err)?;}let setup:Value=serde_json::from_slice(&setup_bytes).map_err(err)?;let manifest:Value=serde_json::from_slice(&manifest_bytes).map_err(err)?;if manifest["format"]!=1||setup["vehicle"].as_str().is_none()||!setup["session"].is_object(){return Err("Unsupported reproduction package".into())}
 let files=manifest["files"].as_array().ok_or("Package has no file manifest")?;
 if files.len()>96{return Err("Package contains too many generated files".into())}
 let mut total=0usize;
 for (i,item) in files.iter().enumerate(){let rel=item["path"].as_str().ok_or("Invalid package path")?;
  if rel.starts_with('/')||rel.contains("..")||rel.contains('\\'){return Err("Unsafe package path".into())}
  let base=Path::new(rel).file_name().and_then(|x|x.to_str()).ok_or("Invalid package file name")?;
  let mut entry=z.by_name(&format!("files/{i:03}-{base}")).map_err(err)?;
  if entry.size()>16*1024*1024{return Err("Generated file is too large".into())}
  let mut bytes=Vec::new();entry.read_to_end(&mut bytes).map_err(err)?;total+=bytes.len();
  if total>64*1024*1024{return Err("Package contents are too large".into())}
  if sha256_hex(&bytes)!=item["sha256"].as_str().unwrap_or(""){return Err("Package checksum mismatch".into())}
 }
 Ok(json!({"manifest":manifest,"setup":setup}))}
fn diff(a:&Value,b:&Value,path:&str,out:&mut Vec<String>){if a==b{return}if let (Some(x),Some(y))=(a.as_object(),b.as_object()){let mut keys:Vec<_>=x.keys().chain(y.keys()).collect();keys.sort();keys.dedup();for k in keys{diff(x.get(k).unwrap_or(&Value::Null),y.get(k).unwrap_or(&Value::Null),&format!("{}/{}",path,k.replace('~',"~0").replace('/',"~1")),out)}}else{out.push(path.into())}}
pub fn compare(p:&Paths,good:&str,bad:&str)->Res<Value>{let a=run(p,good)?;let b=run(p,bad)?;let sa=setup(&a)?;let sb=setup(&b)?;if sa["vehicle"]!=sb["vehicle"]{return Err("Compare runs of the same vehicle".into())}let mut paths=Vec::new();diff(sa,sb,"",&mut paths);Ok(json!({"good":good,"bad":bad,"changed":paths}))}
fn copy_pointer(target:&mut Value,source:&Value,ptr:&str){
 if ptr.is_empty(){*target=source.clone();return}
 let Some((parent,key))=ptr.rsplit_once('/') else{return};
 let key=key.replace("~1","/").replace("~0","~");
 if let Some(obj)=target.pointer_mut(parent).and_then(Value::as_object_mut){
  if let Some(v)=source.pointer(ptr){obj.insert(key,v.clone());}else{obj.remove(&key);}
 }
}
pub fn variant(p:&Paths,good:&str,bad:&str,half:bool)->Res<Value>{let c=compare(p,good,bad)?;let a=run(p,good)?;let b=run(p,bad)?;let mut result=setup(&b)?.clone();let paths=c["changed"].as_array().ok_or("Invalid differences")?;let count=if half{paths.len().div_ceil(2)}else{1};for ptr in paths.iter().take(count).filter_map(Value::as_str){copy_pointer(&mut result,setup(&a)?,ptr)}Ok(json!({"parent":bad,"setup":result,"changed":paths.len(),"reverted":count}))}
// Only favourites are retained, keeping patch comparisons small and private.
fn favorite_snapshot(p:&Paths)->Res<Value>{
 let settings=crate::load_settings(p)?;
 let favorites:std::collections::HashSet<String>=settings["favourites"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
 let db=crate::net::find_database(p).ok_or("No vehicle database is installed")?;
 let manifest:Value=serde_json::from_slice(&std::fs::read(db.join("manifest.json")).map_err(err)?).map_err(err)?;
 let mut vehicles=serde_json::Map::new();
 if !favorites.is_empty(){for kind in ["ground","air","heli","naval"]{
  let path=db.join(format!("{kind}.json"));if !path.exists(){continue}
  if std::fs::metadata(&path).map_err(err)?.len()>64*1024*1024{return Err("Vehicle database file exceeds size limit".into())}
  let data:Value=serde_json::from_slice(&std::fs::read(path).map_err(err)?).map_err(err)?;
  for v in data["vehicles"].as_array().into_iter().flatten(){if let Some(id)=v["id"].as_str(){if favorites.contains(id){vehicles.insert(id.into(),v.clone());}}}
 }}
 Ok(json!({"version":manifest["dbVersion"],"favorites":favorites,"vehicles":vehicles}))
}
fn favorite_path(p:&Paths)->PathBuf{p.data_dir.join("lab/favorites-baseline.json.zst")}
pub fn remember_favorites(p:&Paths)->Res<()> {
 let path=favorite_path(p);if path.exists(){return Ok(())}
 let current=favorite_snapshot(p)?;std::fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
 let bytes=zstd::encode_all(serde_json::to_vec(&current).map_err(err)?.as_slice(),3).map_err(err)?;
 let tmp=path.with_extension("zst.tmp");std::fs::write(&tmp,bytes).map_err(err)?;std::fs::rename(tmp,path).map_err(err)
}
pub fn vehicle_changes(p:&Paths)->Res<Value>{
 let current=favorite_snapshot(p)?;
 if !favorite_path(p).exists(){remember_favorites(p)?;return Ok(json!({"baseline":true,"version":current["version"],"changes":[]}))}
 let bytes=std::fs::read(favorite_path(p)).map_err(err)?;
 let old:Value=serde_json::from_slice(&zstd::decode_all(bytes.as_slice()).map_err(err)?).map_err(err)?;
 let mut changes=Vec::new();
 let old_map=old["vehicles"].as_object().ok_or("Invalid vehicle baseline")?;
 let now_map=current["vehicles"].as_object().ok_or("Invalid vehicle database")?;
 let current_favorites:std::collections::HashSet<&str>=current["favorites"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
 let mut ids:Vec<_>=old_map.keys().filter(|id|current_favorites.contains(id.as_str())).collect();ids.sort();
 for id in ids{let a=old_map.get(id).unwrap_or(&Value::Null);let b=now_map.get(id).unwrap_or(&Value::Null);let mut fields=Vec::new();diff(a,b,"",&mut fields);if !fields.is_empty(){fields.truncate(100);changes.push(json!({"id":id,"name":b["name"].as_str().or_else(||a["name"].as_str()).unwrap_or(id),"fields":fields,"added":a.is_null(),"removed":b.is_null()}))}}
 Ok(json!({"baseline":false,"from":old["version"],"to":current["version"],"changes":changes}))
}
pub fn reset_vehicle_baseline(p:&Paths)->Res<Value>{let path=favorite_path(p);if path.exists(){std::fs::remove_file(path).map_err(err)?}remember_favorites(p)?;vehicle_changes(p)}

use std::sync::Mutex;
static OUTCOMES:Mutex<()>=Mutex::new(());
fn outcome_path(p:&Paths)->PathBuf{p.data_dir.join("lab/outcomes.json")}
fn outcomes(p:&Paths)->Res<std::collections::BTreeMap<String,String>>{match std::fs::read(outcome_path(p)){Ok(b)=>serde_json::from_slice(&b).map_err(err),Err(e)if e.kind()==std::io::ErrorKind::NotFound=>Ok(Default::default()),Err(e)=>Err(err(e))}}
pub fn set_outcome(p:&Paths,id:&str,outcome:&str)->Res<()> {valid_id(id)?;run(p,id)?;if !["worked","failed","unknown"].contains(&outcome){return Err("Invalid run outcome".into())}let _guard=OUTCOMES.lock().map_err(err)?;let mut all=outcomes(p)?;if outcome=="unknown"{all.remove(id);}else{all.insert(id.into(),outcome.into());}let path=outcome_path(p);std::fs::create_dir_all(path.parent().unwrap()).map_err(err)?;let tmp=path.with_extension("json.tmp");std::fs::write(&tmp,serde_json::to_vec_pretty(&all).map_err(err)?).map_err(err)?;std::fs::rename(tmp,path).map_err(err)}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn package_and_midpoint_from_applied_runs(){
  let t=tempfile::tempdir().unwrap();let p=Paths{exe_dir:t.path().into(),data_dir:t.path().join("data")};
  let wt=t.path().join("game");std::fs::create_dir_all(wt.join("UserMissions")).unwrap();
  let one=json!({"vehicle":"tank","session":{"mission":"ground","weather":"good","time":"Day"}});
  let two=json!({"vehicle":"tank","session":{"mission":"ground","weather":"rain","time":"Night"}});
  let change=|after:&str|vec![backup::Change{path:"UserMissions/test.blk".into(),before:None,after:after.into()}];
  let a=backup::apply_changes_with_snapshot(&p,wt.to_str().unwrap(),"First",&change("mission1"),Some(&one)).unwrap();
  let b=backup::apply_changes_with_snapshot(&p,wt.to_str().unwrap(),"Second",&[backup::Change{path:"UserMissions/test.blk".into(),before:Some("mission1".into()),after:"mission2".into()}],Some(&two)).unwrap();
  set_outcome(&p,&a,"worked").unwrap();set_outcome(&p,&b,"failed").unwrap();assert_eq!(list(&p).unwrap()[0]["outcome"],"failed");assert_eq!(list(&p).unwrap().len(),2);assert_eq!(compare(&p,&a,&b).unwrap()["changed"].as_array().unwrap().len(),2);
  let mid=variant(&p,&a,&b,true).unwrap();assert_ne!(mid["setup"],one);assert_ne!(mid["setup"],two);
  let archive=export(&p,&b).unwrap();let imported=inspect_package(&archive).unwrap();assert_eq!(imported["setup"],two);
 }
}
#[cfg(test)]mod vehicle_tests{
 use super::*;
 #[test]fn favorite_tracker_reports_only_selected_vehicle_changes(){
  let t=tempfile::tempdir().unwrap();let db=t.path().join("database");std::fs::create_dir(&db).unwrap();
  let p=Paths{exe_dir:t.path().into(),data_dir:t.path().join("data")};
  crate::save_settings(&p,&json!({"favourites":["one"]})).unwrap();
  std::fs::write(db.join("manifest.json"),r#"{"dbVersion":"1.0"}"#).unwrap();
  std::fs::write(db.join("ground.json"),r#"{"vehicles":[{"id":"one","name":"One","br":1},{"id":"two","name":"Two","br":1}]}"#).unwrap();
  assert_eq!(vehicle_changes(&p).unwrap()["baseline"],true);
  std::fs::write(db.join("manifest.json"),r#"{"dbVersion":"1.1"}"#).unwrap();
  std::fs::write(db.join("ground.json"),r#"{"vehicles":[{"id":"one","name":"One","br":2},{"id":"two","name":"Two","br":2}]}"#).unwrap();
  let report=vehicle_changes(&p).unwrap();assert_eq!(report["changes"].as_array().unwrap().len(),1);assert_eq!(report["changes"][0]["id"],"one");
 }
}
