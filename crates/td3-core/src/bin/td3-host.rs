//! Qt's private, pipe-only backend. No network listener or GUI dependencies.
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};
use td3_core::{backup, game, legacy, mem, net, skins, tools, wt, Paths, Res};

fn send(v: Value) {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let _ = serde_json::to_writer(&mut out, &v);
    let _ = out.write_all(b"\n");
    let _ = out.flush();
}
fn event(name: &str, payload: Value) { send(json!({"event":name,"payload":payload})); }
fn arg<T: serde::de::DeserializeOwned>(a: &Value, key: &str) -> Res<T> {
    serde_json::from_value(a.get(key).cloned().unwrap_or(Value::Null)).map_err(|e| format!("Invalid {key}: {e}"))
}
fn value<T: serde::Serialize>(v: T) -> Res<Value> { serde_json::to_value(v).map_err(td3_core::err) }
fn string(a: &Value, k: &str) -> Res<String> { arg(a, k) }
fn b64(bytes: &[u8]) -> String {
    const B: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((c.get(1).copied().unwrap_or(0) as u32) << 8) | c.get(2).copied().unwrap_or(0) as u32;
        s.push(B[(n >> 18) as usize] as char); s.push(B[((n >> 12) & 63) as usize] as char);
        s.push(if c.len() > 1 { B[((n >> 6) & 63) as usize] as char } else { '=' });
        s.push(if c.len() > 2 { B[(n & 63) as usize] as char } else { '=' });
    }
    s
}
static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

fn dispatch(p: &Paths, busy: &AtomicBool, cmd: &str, a: &Value) -> Res<Value> {
    let _settings_guard = matches!(cmd,"save_settings"|"profile_save"|"profile_apply"|"profile_delete"|"import_all"|"export_all").then(|| SETTINGS_LOCK.lock().unwrap());
    macro_rules! s { ($key:literal) => { string(a, $key)? }; }
    macro_rules! get { ($key:literal) => { arg(a, $key)? }; }
    match cmd {
        "customization_get" => td3_core::customization::get(p),
        "customization_save" => td3_core::customization::save(p, &get!("data")),
        "window_decoration_theme" => td3_core::decorations::theme(),
        "accessory_preferences" => value(td3_core::accessories::preferences(p)?),
        "accessory_set_preference" => value(td3_core::accessories::set_preference(p,&s!("key"),get!("enabled"))?),
        "accessory_storage" => value(td3_core::accessories::storage(p)),
        "accessory_notes" => value(td3_core::accessories::notes(p)?),
        "accessory_save_note" => value(td3_core::accessories::save_note(p,&s!("title"),&s!("text"),&s!("wt"))?),
        "app_paths" => Ok(json!({"exe_dir":p.exe_dir,"data_dir":p.data_dir})),
        "find_database" => value(net::find_database(p)),
        "find_dev_database" => value(net::find_dev_database(p)),
        "check_db_update" => value(net::check_db_update(p)?),
        "db_status" => value(net::db_status(p)?),
        "check_dev_db_update" => value(net::check_dev_db_update(p)?),
        "install_db_update" => {let _=td3_core::lab::remember_favorites(p);value(net::install_db_update(p, &get!("info"), false)?)},
        "install_dev_db_update" => value(net::install_db_update(p, &get!("info"), true)?),
        "lab_vehicle_changes" => td3_core::lab::vehicle_changes(p),
        "lab_vehicle_baseline" => td3_core::lab::reset_vehicle_baseline(p),
        "course_load_draft" => value(td3_core::course::load_draft(p)?),
        "course_save_draft" => value(td3_core::course::save_draft(p,&get!("spec"))?),
        "course_info" => td3_core::course::info(&s!("wt")),
        "course_threat_options" => value(td3_core::course::threat_options(&s!("wt"))?),
        "course_preview" => td3_core::course::preview(p,&s!("wt"),&get!("spec")),
        "course_apply" => value(td3_core::course::apply(p,&s!("wt"),&get!("spec"))?),
        "lab_set_outcome" => value(td3_core::lab::set_outcome(p,&s!("id"),&s!("outcome"))?),
        "lab_runs" => value(td3_core::lab::list(p)?),
        "lab_export" => value(td3_core::lab::export(p,&s!("id"))?),
        "lab_inspect_package" => td3_core::lab::inspect_package(Path::new(&s!("path"))),
        "lab_compare" => td3_core::lab::compare(p,&s!("good"),&s!("bad")),
        "lab_variant" => td3_core::lab::variant(p,&s!("good"),&s!("bad"),get!("half")),
        "installation_identity" => value(td3_core::installation::identify(&s!("path"))?),
        "installation_guard" => value(td3_core::installation::guard(p,&s!("path"))?),
        "installation_pin" => value(td3_core::installation::pin(p,&s!("path"))?),
        "find_wt" => value(wt::find_wt()),
        "find_dev_server" => value(wt::find_dev_server()),
        "check_wt" => value(wt::check_wt(&s!("path"))),
        "resolve_wt" => {
            let root = wt::resolve_wt(&s!("path"))?;
            backup::fix_pkg_local_case(&root); legacy::migrate_game_files(&root);
            backup::fix_skin_paths(&root); backup::sync_aliases(&root); value(root)
        }
        "running_games" => value(wt::running_games()),
        "read_text" => value(std::fs::read_to_string(s!("path")).map_err(td3_core::err)?),
        "path_exists" => value(Path::new(&s!("path")).exists()),
        "open_path" => value(td3_core::open_path(&s!("path"))?),
        "read_game_files" => value(game::read_game_files(&s!("wt"), &arg::<Vec<String>>(a,"paths")?)?),
        "read_flight_model" => value(game::read_flight_model(&s!("wt"), &s!("id"))?),
        "read_game_file" => value(game::read_game_file(&s!("wt"), &s!("path"))?),
        "game_version" => value(game::game_version(&s!("wt"))?),
        "level_ground" => Ok(json!({"__td3_binary":b64(&game::level_ground(&s!("wt"), &s!("level"))?)})),
        "level_heights" => value(game::level_heights(&s!("wt"), &s!("level"), &arg::<Vec<(f64,f64)>>(a,"pts")?)?),
        "apply_changes" => {
            let wt = s!("wt"); td3_core::installation::guard(p,&wt)?; let snap=a.get("snapshot").filter(|v|!v.is_null()); let id = backup::apply_changes_with_snapshot(p, &wt, &s!("label"), &arg::<Vec<backup::Change>>(a,"changes")?, snap)?;
            tools::remember_game(p, &wt); value(id)
        }
        "list_backups" => value(backup::list_backups(p)?),
        "clear_old_backups" => value(backup::clear_old_backups(p)?),
        "restore_backup" => value(backup::restore_backup(p, &s!("id"))?),
        "install_missing" => value(backup::install_missing(&s!("wt"), &arg::<Vec<backup::Change>>(a,"files")?)?),
        "install_map" => value(backup::install_map(p, &s!("wt"), get!("repair"))?),
        "load_settings" => td3_core::load_settings(p),
        "save_settings" => value(td3_core::save_settings(p, &get!("settings"))?),
        "copy_background" => value(td3_core::copy_background(p, &s!("src"))?),
        "remove_background" => value(td3_core::remove_background(p)?),
        "find_previews" => value(net::KINDS.iter().any(|k| p.previews_dir().join(k).is_dir()).then(||p.previews_dir())),
        "pictures_status" => value(net::pictures_status(p, busy.load(Ordering::SeqCst))),
        "pictures_missing" => value(net::pictures_missing(p, &arg::<Vec<String>>(a,"ids")?)),
        "download_pictures" | "download_new_pictures" => {
            if busy.swap(true, Ordering::SeqCst) { return value(()); }
            let emit = |e: net::PicEvent| { if let Ok(v) = value(e) { event("pictures", v); } };
            let result = if cmd == "download_pictures" { net::download_pictures(p, &emit) } else { net::download_new_pictures(p, &emit) };
            busy.store(false, Ordering::SeqCst); value(result?)
        }
        "check_app_update" => value(net::check_app_update("1.0.0")?),
        "list_skins" => value(skins::list_skins(&s!("wt"), &s!("id"))?),
        "open_skins_folder" => {
            let d = skins::skins_dir(&s!("wt"))?;std::fs::create_dir_all(&d).map_err(td3_core::err)?;
            value(td3_core::open_path(&d.to_string_lossy())?)
        }
        "mem_status" => {
            let text = std::fs::read_to_string("/proc/meminfo").map_err(td3_core::err)?;
            let mb = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0)/1024;
            Ok(json!({"total_mb":mb("MemTotal"),"available_mb":mb("MemAvailable"),"swap_total_mb":mb("SwapTotal"),"swap_free_mb":mb("SwapFree")}))
        }
        "mem_groups" => value(mem::top_groups(Path::new("/proc"), unsafe { libc::getuid() }, unsafe {libc::getppid()} as u32, 10)),
        "mem_act" => value(mem::act_on(Path::new("/proc"), unsafe {libc::getuid()}, unsafe {libc::getppid()} as u32, &s!("name"), get!("close"))?),
        "mem_trim" => { mem::trim(); value(()) }
        "launch_game" => {
            if !wt::running_games().is_empty() { return Err("War Thunder is already running.".into()); }
            value(tools::launch_game(&s!("wt"))?)
        }
        "skins_overview" => value(tools::skins_overview(&s!("wt"))?),
        "skin_enable" => value(tools::skin_enable(&s!("wt"), &s!("folder"), get!("enable"))?),
        "skin_delete" => value(tools::skin_delete(&s!("wt"), &s!("folder"))?),
        "skins_repair" => value(tools::skins_repair(&s!("wt"))),
        "install_skin_files" => {
            let wt = s!("wt"); let files: Vec<String> = get!("files");
            let out: Vec<Value> = files.into_iter().map(|f| {
                if !["zip","7z","rar"].contains(&Path::new(&f).extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase().as_str()) {return json!({"file":f,"error":"Not a skin archive (zip, 7z or rar)."});}
                match skins::install_archive(&wt, Path::new(&f), &p.data_dir.join("td3tmp")) {
                    Ok(folder) => json!({"file":f,"folder":folder}), Err(e) => json!({"file":f,"error":e})
                }
            }).collect();tools::skins_repair(&wt);value(out)
        }
        "profiles_list" => value(tools::profiles_list(p)),
        "profile_save" => value(tools::profile_save(p, &s!("name"))?),
        "profile_apply" => value(tools::profile_apply(p, &s!("name"))?),
        "profile_delete" => value(tools::profile_delete(p, &s!("name"))?),
        "export_all" => value(tools::export_all(p)?),
        "import_all" => value(tools::import_all(p, Path::new(&s!("file")))?),
        "applied_status" => value(tools::applied_status(p, &s!("wt"))?),
        "make_report" => value(tools::diagnostics(p, &s!("wt"), &s!("note"))?),
        // Only Qt's trusted native skin navigation handler sends these; the remote page has no IPC bridge.
        "skin_folders" => value(skins::folders(&s!("wt"))),
        "skin_picture" => {let wt=s!("wt");let f=s!("folder");skins::save_picture(&wt,&f,&s!("url"))?;event("skins",json!({"kind":"pic","folder":f}));value(())}
        "skin_fetch" => {
            let wt=s!("wt");let id: u64=get!("job");let session: u64=get!("session");let tmp=p.data_dir.join("td3tmp").join(format!("qt-{session}-{id}"));
            let say=|js: String|event("__skin_js",json!({"session":session,"js":js}));
            let last=std::cell::Cell::new(std::time::Instant::now()-std::time::Duration::from_secs(1));
            let result=skins::fetch_archive(&s!("url"),&tmp,&s!("cookie"),&|done,total,name| {
                if last.get().elapsed()>=std::time::Duration::from_millis(150) || (total>0 && done>=total) {
                    last.set(std::time::Instant::now());say(format!("window.__a3&&window.__a3.prog({id},{done},{total},{})",json!(name)));
                }
            }).and_then(|file|{say(format!("window.__a3&&window.__a3.stage({id},'install')"));skins::install_archive(&wt,&file,&p.data_dir.join("td3tmp"))});
            let _=std::fs::remove_dir_all(&tmp);
            match result {Ok(f)=>{tools::skins_repair(&wt);say(format!("window.__a3&&window.__a3.done({id},{})",json!(f)));event("skins",json!({"kind":"added","folder":f}));},Err(e)=>say(format!("window.__a3&&window.__a3.fail({id},{})",json!(e)))}
            value(())
        }
        _ => Err(format!("Unknown backend command: {cmd}")),
    }
}
fn main() {
    mem::prefer_to_be_ended_first();
    let mut args=std::env::args().skip(1);
    let p=Paths{exe_dir:PathBuf::from(args.next().expect("resource directory")),data_dir:PathBuf::from(args.next().expect("data directory"))};
    let _=std::fs::create_dir_all(&p.data_dir);
    // Complete migrations before accepting commands, just as the GTK shell does.
    for old in legacy::old_data_dirs(){let _=legacy::migrate_data_dir(&p,&old);}
    let _=legacy::rename_settings(&p);let _=net::migrate_legacy_previews(&p);
    if let Ok(s)=td3_core::load_settings(&p){for k in ["wtDir","devDir"]{if let Some(d)=s[k].as_str(){backup::heal_install(&p,d);}}}
    let p=Arc::new(p);let busy=Arc::new(AtomicBool::new(false));
    // Bounded concurrency: a download does not block settings or window commands, nor create unbounded threads.
    let (tx,rx)=std::sync::mpsc::sync_channel::<Value>(8);let rx=Arc::new(Mutex::new(rx));
    for _ in 0..2 {let (p,busy,rx)=(p.clone(),busy.clone(),rx.clone());std::thread::spawn(move||loop{
        let req=rx.lock().unwrap().recv();let Ok(req)=req else{break};
        let id=req["id"].clone();let cmd=req["cmd"].as_str().unwrap_or("");
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||dispatch(&p,&busy,cmd,&req["args"])));
        let result=result.unwrap_or_else(|_|Err("Backend operation failed unexpectedly.".into()));
        match result {Ok(v)=>send(json!({"id":id,"ok":v})),Err(e)=>send(json!({"id":id,"error":e}))}
    });}
    // Parent pipe closes on normal exit or a crash. No orphan backend remains.
    for line in std::io::stdin().lock().lines(){let Ok(line)=line else{break};match serde_json::from_str::<Value>(&line){Ok(v)=>{if tx.send(v).is_err(){break}},Err(e)=>send(json!({"id":null,"error":e.to_string()}))}}
}
#[cfg(test)] mod tests {
    use super::*;
    #[test]fn base64_padding(){assert_eq!(b64(b""),"");assert_eq!(b64(b"f"),"Zg==");assert_eq!(b64(b"fo"),"Zm8=");assert_eq!(b64(b"foo"),"Zm9v");}
}
