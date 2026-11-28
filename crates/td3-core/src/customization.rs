//! Optional interface customization, shared by the GTK and Qt shells.
use crate::{err, Paths, Res};
use serde_json::{json, Value};
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());
fn file(p: &Paths) -> std::path::PathBuf { p.data_dir.join("customization.json") }
pub fn get(p: &Paths) -> Res<Value> {
    match std::fs::read(file(p)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(err),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(err(e)),
    }
}
pub fn save(p: &Paths, data: &Value) -> Res<Value> {
    let obj = data.as_object().ok_or("Invalid customization data")?;
    if serde_json::to_vec(data).map_err(err)?.len() > 64 * 1024 { return Err("Customization data is too large".into()); }
    let allowed = ["accent", "surface", "text", "radius", "density", "font", "fontScale", "barHeight", "logoSize", "panelWidth", "vehicleBackdrop", "home", "homeCards", "profiles"];
    if obj.keys().any(|key| !allowed.contains(&key.as_str())) { return Err("Unknown customization option".into()); }
    for key in ["accent", "surface", "text"] {
        if let Some(v) = obj.get(key) { let s = v.as_str().ok_or("Invalid color")?; if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) { return Err("Use a six-digit hex color".into()); } }
    }
    if let Some(v) = obj.get("density") { if !["compact", "normal", "spacious"].contains(&v.as_str().unwrap_or("")) { return Err("Invalid density".into()); } }
    if let Some(v) = obj.get("font") { if !["default", "system", "serif", "mono"].contains(&v.as_str().unwrap_or("")) { return Err("Invalid font".into()); } }
    if let Some(v) = obj.get("home") { if !["default", "recent", "favorites", "dashboard"].contains(&v.as_str().unwrap_or("")) { return Err("Invalid home screen".into()); } }
    for (key,min,max) in [("radius",0.,24.),("fontScale",0.8,1.4),("barHeight",32.,64.),("logoSize",12.,30.),("panelWidth",240.,540.)] {
        if let Some(v) = obj.get(key) { let n = v.as_f64().ok_or("Invalid size")?; if !n.is_finite() || n < min || n > max { return Err(format!("{key} is out of range")); } }
    }
    if let Some(v) = obj.get("vehicleBackdrop") { if !v.is_boolean() { return Err("Invalid backdrop setting".into()); } }
    if let Some(v) = obj.get("homeCards") {
        let cards = v.as_array().ok_or("Invalid home cards")?;
        if cards.len()>4 || cards.iter().any(|card| !["lastVehicle","favorites","recent","lastRun"].contains(&card.as_str().unwrap_or(""))) { return Err("Invalid home card selection".into()); }
    }
    if let Some(v) = obj.get("profiles") {
        let profiles = v.as_object().ok_or("Invalid theme profiles")?;
        if profiles.len() > 20 || profiles.keys().any(|k| k.len() > 60) { return Err("Too many or invalid theme profiles".into()); }
    }
    let _guard = LOCK.lock().map_err(err)?;
    let path = file(p);
    std::fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(data).map_err(err)?).map_err(err)?;
    std::fs::rename(tmp, path).map_err(err)?;
    Ok(data.clone())
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn opt_in_and_shared_file() {
        let dir=tempfile::tempdir().unwrap();
        let p=Paths{exe_dir:dir.path().into(),data_dir:dir.path().join("data")};
        assert_eq!(get(&p).unwrap(),json!({}));
        let custom=json!({"accent":"#aabbcc","density":"compact","profiles":{"Mine":{"accent":"#aabbcc"}}});
        save(&p,&custom).unwrap();
        assert_eq!(get(&p).unwrap(),custom);
        assert!(save(&p,&json!({"accent":"red"})).is_err());
        assert_eq!(get(&p).unwrap(),custom);
    }
}
