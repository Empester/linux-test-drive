//! Thin Tauri shell: every command name/argument matches what the original frontend invokes
//! (recovered from its JS bundle). All logic lives in `td3-core`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use td3_core::backup::{BackupInfo, Change};
use td3_core::net::{DbInfo, PicEvent, PicturesStatus};
use td3_core::{backup, game, net, skins, wt, Paths};

mod runtime;

type R<T> = Result<T, String>;

#[tauri::command]
fn customization_get(p: State<'_,Paths>) -> R<serde_json::Value> { td3_core::customization::get(&p) }
#[tauri::command]
fn customization_save(p: State<'_,Paths>,data:serde_json::Value) -> R<serde_json::Value> { td3_core::customization::save(&p,&data) }
#[tauri::command]
fn window_decoration_theme() -> R<serde_json::Value> { td3_core::decorations::theme() }


#[tauri::command]
fn accessory_preferences(p: State<'_,Paths>) -> R<td3_core::accessories::Preferences> {td3_core::accessories::preferences(&p)}
#[tauri::command]
fn accessory_set_preference(p: State<'_,Paths>,key:String,enabled:bool) -> R<td3_core::accessories::Preferences> {td3_core::accessories::set_preference(&p,&key,enabled)}
#[tauri::command]
async fn accessory_storage(p: State<'_, Paths>) -> R<td3_core::accessories::Storage> {
    let p=p.inner().clone();blocking(move||Ok(td3_core::accessories::storage(&p))).await
}
#[tauri::command]
async fn accessory_notes(p: State<'_, Paths>) -> R<Vec<td3_core::accessories::Note>> {
    let p=p.inner().clone();blocking(move||td3_core::accessories::notes(&p)).await
}
#[tauri::command]
async fn accessory_save_note(p: State<'_, Paths>, title:String, text:String, wt:String) -> R<td3_core::accessories::Note> {
    let p=p.inner().clone();blocking(move||td3_core::accessories::save_note(&p,&title,&text,&wt)).await
}

struct Pics(AtomicBool);

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

fn p_str(p: &Option<PathBuf>) -> Option<String> {
    p.as_ref().map(|p| p.to_string_lossy().into_owned())
}

#[derive(Serialize)]
struct AppPaths {
    exe_dir: String,
    data_dir: String,
}

#[tauri::command]
fn app_paths(p: State<'_, Paths>) -> AppPaths {
    AppPaths { exe_dir: p.exe_dir.to_string_lossy().into(), data_dir: p.data_dir.to_string_lossy().into() }
}

// ---- databases ----
#[tauri::command]
fn find_database(p: State<'_, Paths>) -> Option<String> {
    p_str(&net::find_database(&p))
}
#[tauri::command]
fn find_dev_database(p: State<'_, Paths>) -> Option<String> {
    p_str(&net::find_dev_database(&p))
}
#[tauri::command]
async fn check_db_update(p: State<'_, Paths>) -> R<Option<DbInfo>> {
    let p = p.inner().clone();
    blocking(move || net::check_db_update(&p)).await
}
#[tauri::command]
async fn install_db_update(p: State<'_, Paths>, info: DbInfo) -> R<()> {
    let p = p.inner().clone();
    blocking(move || {let _=td3_core::lab::remember_favorites(&p);net::install_db_update(&p, &info, false).map(|_| ())}).await
}
#[tauri::command]
async fn check_dev_db_update(p: State<'_, Paths>) -> R<Option<DbInfo>> {
    let p = p.inner().clone();
    blocking(move || net::check_dev_db_update(&p)).await
}
/// One answer for "is the vehicle database the newest, and is it intact?": `{state, installed, info}`.
#[tauri::command]
async fn db_status(p: State<'_, Paths>) -> R<net::DbStatus> {
    let p = p.inner().clone();
    blocking(move || net::db_status(&p)).await
}
#[tauri::command]
async fn install_dev_db_update(p: State<'_, Paths>, info: DbInfo) -> R<String> {
    let p = p.inner().clone();
    blocking(move || net::install_db_update(&p, &info, true).map(|d| d.to_string_lossy().into_owned())).await
}

#[tauri::command]
fn installation_identity(path:String) -> R<td3_core::installation::Identity> { td3_core::installation::identify(&path) }

#[tauri::command]
fn installation_guard(p:State<'_,Paths>,path:String)->R<td3_core::installation::Identity>{td3_core::installation::guard(&p,&path)}
#[tauri::command]
fn installation_pin(p:State<'_,Paths>,path:String)->R<td3_core::installation::Identity>{td3_core::installation::pin(&p,&path)}

#[tauri::command]fn lab_runs(p:State<'_,Paths>)->R<Vec<serde_json::Value>>{td3_core::lab::list(&p)}
#[tauri::command]fn lab_export(p:State<'_,Paths>,id:String)->R<String>{td3_core::lab::export(&p,&id).map(|x|x.to_string_lossy().into_owned())}
#[tauri::command]fn lab_inspect_package(path:String)->R<serde_json::Value>{td3_core::lab::inspect_package(Path::new(&path))}
#[tauri::command]fn lab_compare(p:State<'_,Paths>,good:String,bad:String)->R<serde_json::Value>{td3_core::lab::compare(&p,&good,&bad)}
#[tauri::command]fn lab_variant(p:State<'_,Paths>,good:String,bad:String,half:bool)->R<serde_json::Value>{td3_core::lab::variant(&p,&good,&bad,half)}
#[tauri::command]fn lab_vehicle_changes(p:State<'_,Paths>)->R<serde_json::Value>{td3_core::lab::vehicle_changes(&p)}
#[tauri::command]fn lab_vehicle_baseline(p:State<'_,Paths>)->R<serde_json::Value>{td3_core::lab::reset_vehicle_baseline(&p)}
#[tauri::command]async fn course_preview(p:State<'_,Paths>,wt:String,spec:td3_core::course::Spec)->R<serde_json::Value>{let p=p.inner().clone();blocking(move||td3_core::course::preview(&p,&wt,&spec)).await}
#[tauri::command]async fn course_apply(p:State<'_,Paths>,wt:String,spec:td3_core::course::Spec)->R<String>{let p=p.inner().clone();blocking(move||td3_core::course::apply(&p,&wt,&spec)).await}
#[tauri::command]fn course_threat_options(wt:String)->R<Vec<serde_json::Value>>{td3_core::course::threat_options(&wt)}
#[tauri::command]fn course_info(wt:String)->R<serde_json::Value>{td3_core::course::info(&wt)}
#[tauri::command]fn course_load_draft(p:State<'_,Paths>)->R<Option<td3_core::course::Spec>>{td3_core::course::load_draft(&p)}
#[tauri::command]fn course_save_draft(p:State<'_,Paths>,spec:td3_core::course::Spec)->R<()>{td3_core::course::save_draft(&p,&spec)}
#[tauri::command]fn lab_set_outcome(p:State<'_,Paths>,id:String,outcome:String)->R<()>{td3_core::lab::set_outcome(&p,&id,&outcome)}
// ---- War Thunder folders ----
#[tauri::command]
fn find_wt() -> Vec<String> {
    wt::find_wt()
}
#[tauri::command]
fn find_dev_server() -> Vec<String> {
    wt::find_dev_server()
}
#[tauri::command]
fn check_wt(path: String) -> bool {
    wt::check_wt(&path)
}
#[tauri::command]
fn resolve_wt(path: String) -> R<String> {
    let root = wt::resolve_wt(&path)?;
    // a folder picked at run time may hold files an earlier build wrote: bring them up to date before the UI reads any
    backup::fix_pkg_local_case(&root);
    for line in td3_core::legacy::migrate_game_files(&root) {
        eprintln!("repaired {root}: moved to the Empester names: {line}");
    }
    let n = backup::fix_skin_paths(&root);
    if n > 0 {
        eprintln!("repaired {root}: user-skin texture paths fixed in {n} file(s)");
    }
    let n = backup::sync_aliases(&root);
    if n > 0 {
        eprintln!("repaired {root}: {n} path spelling(s) now resolve exactly as the game files write them");
    }
    Ok(root)
}
#[derive(Serialize)]
struct Mem {
    total_mb: u64,
    available_mb: u64,
    swap_total_mb: u64,
    swap_free_mb: u64,
}

/// What the machine has left (from `/proc/meminfo`): War Thunder alone peaks around 4 GB, and the
/// system's out-of-memory killer ends it without a word when there is less.
fn parse_meminfo(text: &str) -> Mem {
    let kb = |key: &str| -> u64 {
        text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0)
    };
    Mem { total_mb: kb("MemTotal") / 1024, available_mb: kb("MemAvailable") / 1024, swap_total_mb: kb("SwapTotal") / 1024, swap_free_mb: kb("SwapFree") / 1024 }
}

#[tauri::command]
fn mem_status() -> Mem {
    parse_meminfo(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default())
}

// ---- Tools panel ----
#[tauri::command]
async fn launch_game(wt: String) -> R<String> {
    if !wt::running_games().is_empty() {
        return Err("War Thunder is already running.".into());
    }
    blocking(move || td3_core::tools::launch_game(&wt)).await
}
#[tauri::command]
async fn skins_overview(wt: String) -> R<Vec<td3_core::tools::SkinInfo>> {
    blocking(move || td3_core::tools::skins_overview(&wt)).await
}
#[tauri::command]
fn skin_enable(wt: String, folder: String, enable: bool) -> R<()> {
    td3_core::tools::skin_enable(&wt, &folder, enable)
}
#[tauri::command]
fn skin_delete(wt: String, folder: String) -> R<()> {
    td3_core::tools::skin_delete(&wt, &folder)
}
#[tauri::command]
async fn skins_repair(wt: String) -> R<usize> {
    blocking(move || Ok(td3_core::tools::skins_repair(&wt))).await
}
/// Skin archives dropped on the window: installs each one, returns the folders (or the reason) per file.
#[tauri::command]
async fn install_skin_files(p: State<'_, Paths>, wt: String, files: Vec<String>) -> R<Vec<serde_json::Value>> {
    let tmp = p.data_dir.join("td3tmp");
    blocking(move || {
        let mut out = vec![];
        for f in files {
            let ext = Path::new(&f).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if !["zip", "7z", "rar"].contains(&ext.as_str()) {
                out.push(serde_json::json!({ "file": f, "error": "Not a skin archive (zip, 7z or rar)." }));
                continue;
            }
            match skins::install_archive(&wt, Path::new(&f), &tmp) {
                Ok(folder) => out.push(serde_json::json!({ "file": f, "folder": folder })),
                Err(e) => out.push(serde_json::json!({ "file": f, "error": e })),
            }
        }
        td3_core::tools::skins_repair(&wt);
        Ok(out)
    })
    .await
}
#[tauri::command]
fn profiles_list(p: State<'_, Paths>) -> Vec<String> {
    td3_core::tools::profiles_list(&p)
}
#[tauri::command]
fn profile_save(p: State<'_, Paths>, name: String) -> R<String> {
    td3_core::tools::profile_save(&p, &name)
}
#[tauri::command]
fn profile_apply(p: State<'_, Paths>, name: String) -> R<()> {
    td3_core::tools::profile_apply(&p, &name)
}
#[tauri::command]
fn profile_delete(p: State<'_, Paths>, name: String) -> R<()> {
    td3_core::tools::profile_delete(&p, &name)
}
#[tauri::command]
fn export_all(p: State<'_, Paths>) -> R<String> {
    td3_core::tools::export_all(&p).map(|f| f.to_string_lossy().into_owned())
}
#[tauri::command]
fn import_all(p: State<'_, Paths>, file: String) -> R<usize> {
    td3_core::tools::import_all(&p, Path::new(&file))
}
#[tauri::command]
async fn applied_status(p: State<'_, Paths>, wt: String) -> R<td3_core::tools::AppliedStatus> {
    let p = p.inner().clone();
    blocking(move || td3_core::tools::applied_status(&p, &wt)).await
}
#[tauri::command]
async fn make_report(p: State<'_, Paths>, wt: String, note: String) -> R<String> {
    let p = p.inner().clone();
    blocking(move || td3_core::tools::diagnostics(&p, &wt, &note).map(|f| f.to_string_lossy().into_owned())).await
}

/// Which programs hold the most memory (this app's own processes are one entry), for the Memory panel.
#[tauri::command]
fn mem_groups() -> Vec<td3_core::mem::Group> {
    td3_core::mem::top_groups(Path::new("/proc"), unsafe { libc::getuid() }, std::process::id(), 10)
}

/// close = ask the program to quit; otherwise mark it as the first to be ended if memory runs out.
#[tauri::command]
fn mem_act(name: String, close: bool) -> R<usize> {
    td3_core::mem::act_on(Path::new("/proc"), unsafe { libc::getuid() }, std::process::id(), &name, close)
}

#[tauri::command]
fn mem_trim() {
    td3_core::mem::trim();
}

/// A window without a title bar still gets GTK's rounded top corners and shadow margin; the page fills the window
/// and is square, so the corners showed as black dots. Square them off for every window of the app.
fn square_corners() {
    use gtk::prelude::CssProviderExt;
    let css = gtk::CssProvider::new();
    if css.load_from_data(b"window, window.background, decoration { border-radius: 0; box-shadow: none; margin: 0; }").is_ok() {
        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(&screen, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    }
}

/// Tell WebKit to look after its own memory: it releases caches and collects garbage once the web process passes a
/// third of this limit (the default limit is half the machine's RAM, which a 8 GB PC with a game never reaches).
fn tune_webkit() {
    if gtk::init().is_err() {
        return;
    }
    use webkit2gtk::MemoryPressureSettings;
    let mut s = MemoryPressureSettings::new();
    s.set_memory_limit(384);
    s.set_poll_interval(15.0);
    webkit2gtk::WebsiteDataManager::set_memory_pressure_settings(&mut s);
}

#[tauri::command]
fn running_games() -> Vec<String> {
    wt::running_games()
}

// ---- generic file helpers ----
#[tauri::command]
fn read_text(path: String) -> R<String> {
    std::fs::read_to_string(&path).map_err(|e| format!("Can't read {path}: {e}"))
}
#[tauri::command]
fn path_exists(path: String) -> bool {
    Path::new(&path).exists()
}
#[tauri::command]
fn open_path(path: String) -> R<()> {
    td3_core::open_path(&path)
}

/// Folder / file picker. Prefers `kdialog` (KDE's own file dialog, the one Dolphin shows) on a KDE desktop and
/// falls back to the toolkit dialog everywhere else. Returns None when the user cancels.
#[tauri::command]
fn pick_path(app: tauri::AppHandle, directory: bool, title: String, filter_name: Option<String>, extensions: Option<Vec<String>>) -> R<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let kde = std::env::var("XDG_CURRENT_DESKTOP").map(|d| d.to_uppercase().contains("KDE")).unwrap_or(false)
        || std::env::var("KDE_FULL_SESSION").is_ok();
    if kde && std::env::var("TD3_PICKER").map(|v| v != "gtk").unwrap_or(true) {
        let start = std::env::var("HOME").unwrap_or_else(|_| "/".into());
        let mut c = std::process::Command::new("kdialog");
        if directory {
            c.args(["--getexistingdirectory", &start]);
        } else {
            let exts = extensions.clone().unwrap_or_default().iter().map(|e| format!("*.{e}")).collect::<Vec<_>>().join(" ");
            let filter = if exts.is_empty() { "*|All files".to_string() } else { format!("{exts}|{}", filter_name.clone().unwrap_or_else(|| "Files".into())) };
            c.args(["--getopenfilename", &start, &filter]);
        }
        c.args(["--title", &title]);
        if let Ok(o) = c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output() {
            // 0 = chosen, 1 = cancelled; anything else means kdialog itself failed, so try the other dialog
            match o.status.code() {
                Some(0) => {
                    let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    return Ok(if p.is_empty() { None } else { Some(p) });
                }
                Some(1) => return Ok(None),
                _ => {}
            }
        }
    }
    let mut b = app.dialog().file().set_title(&title);
    if let Some(ex) = &extensions {
        let refs: Vec<&str> = ex.iter().map(|s| s.as_str()).collect();
        b = b.add_filter(filter_name.unwrap_or_else(|| "Files".into()), &refs);
    }
    let r = if directory { b.blocking_pick_folder() } else { b.blocking_pick_file() };
    Ok(r.map(|p| p.to_string()))
}

// ---- game data ----
#[tauri::command]
async fn read_game_files(wt: String, paths: Vec<String>) -> R<Vec<Option<String>>> {
    blocking(move || game::read_game_files(&wt, &paths)).await
}
#[tauri::command]
async fn read_flight_model(wt: String, id: String) -> R<String> {
    blocking(move || game::read_flight_model(&wt, &id)).await
}
#[tauri::command]
async fn read_game_file(wt: String, path: String) -> R<String> {
    blocking(move || game::read_game_file(&wt, &path)).await
}
#[tauri::command]
async fn game_version(wt: String) -> R<String> {
    blocking(move || game::game_version(&wt)).await
}
#[tauri::command]
fn level_ground(wt: String, level: String) -> R<tauri::ipc::Response> {
    game::level_ground(&wt, &level).map(tauri::ipc::Response::new)
}
#[tauri::command]
fn level_heights(wt: String, level: String, pts: Vec<(f64, f64)>) -> R<Vec<f64>> {
    game::level_heights(&wt, &level, &pts)
}

// ---- writing + undo ----
#[tauri::command]
async fn apply_changes(p: State<'_, Paths>, wt: String, label: String, changes: Vec<Change>, snapshot: Option<serde_json::Value>) -> R<String> {
    let p = p.inner().clone();
    blocking(move || {
        td3_core::installation::guard(&p,&wt)?;
    let id = backup::apply_changes_with_snapshot(&p, &wt, &label, &changes, snapshot.as_ref())?;
        td3_core::tools::remember_game(&p, &wt);
        Ok(id)
    })
    .await
}
#[tauri::command]
fn list_backups(p: State<'_, Paths>) -> R<Vec<BackupInfo>> {
    backup::list_backups(&p)
}
#[tauri::command]
fn clear_old_backups(p: State<'_, Paths>) -> R<usize> {
    backup::clear_old_backups(&p)
}
#[tauri::command]
fn restore_backup(p: State<'_, Paths>, id: String) -> R<usize> {
    backup::restore_backup(&p, &id)
}
#[tauri::command]
fn install_missing(wt: String, files: Vec<Change>) -> R<Vec<String>> {
    backup::install_missing(&wt, &files)
}
#[tauri::command]
fn install_map(p: State<'_, Paths>, wt: String, repair: bool) -> R<Vec<String>> {
    backup::install_map(&p, &wt, repair)
}

// ---- settings / background ----
#[tauri::command]
fn load_settings(p: State<'_, Paths>) -> R<serde_json::Value> {
    td3_core::load_settings(&p)
}
#[tauri::command]
fn save_settings(p: State<'_, Paths>, settings: serde_json::Value) -> R<()> {
    td3_core::save_settings(&p, &settings)
}
#[tauri::command]
fn copy_background(p: State<'_, Paths>, src: String) -> R<String> {
    td3_core::copy_background(&p, &src)
}
#[tauri::command]
fn remove_background(p: State<'_, Paths>) -> R<()> {
    td3_core::remove_background(&p)
}

// ---- pictures ----
#[tauri::command]
fn find_previews(p: State<'_, Paths>) -> Option<String> {
    let d = p.previews_dir();
    net::KINDS.iter().any(|k| d.join(k).is_dir()).then(|| d.to_string_lossy().into_owned())
}
#[tauri::command]
fn pictures_status(p: State<'_, Paths>, r: State<'_, Pics>) -> PicturesStatus {
    net::pictures_status(&p, r.0.load(Ordering::SeqCst))
}
#[tauri::command]
fn pictures_missing(p: State<'_, Paths>, ids: Vec<String>) -> Vec<String> {
    net::pictures_missing(&p, &ids)
}
#[tauri::command]
async fn download_pictures(app: AppHandle, p: State<'_, Paths>, r: State<'_, Pics>) -> R<()> {
    if r.0.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let p = p.inner().clone();
    let a = app.clone();
    let res = blocking(move || net::download_pictures(&p, &|e: PicEvent| { let _ = a.emit("pictures", e); })).await;
    r.0.store(false, Ordering::SeqCst);
    res
}
#[tauri::command]
async fn download_new_pictures(app: AppHandle, p: State<'_, Paths>) -> R<()> {
    let p = p.inner().clone();
    blocking(move || net::download_new_pictures(&p, &|e: PicEvent| { let _ = app.emit("pictures", e); })).await
}
#[tauri::command]
async fn check_app_update() -> R<Option<net::AppUpdate>> {
    blocking(|| net::check_app_update(env!("CARGO_PKG_VERSION"))).await
}

// ---- skins ----
// The Skin Browser is a second window, inside the app, on live.warthunder.com. Two scripts recovered
// from the original are injected (`skin/folders.js` gets the installed folder list in place of FOLDERS).
// The page talks back by navigating to fake `/a3…` URLs, which we intercept and cancel.
const SKIN_FEED: &str = "https://live.warthunder.com/feed/camouflages/";
const SKIN_LABEL: &str = "skins";

#[derive(Serialize, Clone)]
struct SkinEvent {
    kind: &'static str,
    folder: String,
}

static DL_SEQ: AtomicU32 = AtomicU32::new(1);

/// A skin download in flight: where WebKit writes it, and the flag that stops its progress poller.
struct DlJob {
    id: u32,
    dest: PathBuf,
    url: String,
    stop: Arc<AtomicBool>,
}

fn js_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

fn host_ok(u: &tauri::Url) -> bool {
    u.scheme() == "https"
        && u.host_str().is_some_and(|h| ["warthunder.com", "gaijin.net"].iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
}

/// Skin files are fetched by the app itself (WebKit on Linux does not turn the site's plain
/// `application/octet-stream` answer into a download): real byte progress, then install into UserSkins.
fn skin_download(app: AppHandle, wt: String, tmp: PathBuf, url: String) {
    static BUSY: Mutex<Vec<String>> = Mutex::new(Vec::new());
    {
        let mut b = BUSY.lock().unwrap();
        if b.contains(&url) {
            return; // the same link twice (the page and the site both asked): one download
        }
        b.push(url.clone());
    }
    std::thread::spawn(move || {
        let id = DL_SEQ.fetch_add(1, Ordering::Relaxed);
        let say = |js: String| {
            if let Some(w) = app.get_webview_window(SKIN_LABEL) {
                let _ = w.eval(js);
            }
        };
        say(format!("window.__a3&&window.__a3.start({id},'')"));
        let cookie = url
            .parse::<tauri::Url>()
            .ok()
            .and_then(|u| app.get_webview_window(SKIN_LABEL).and_then(|w| w.cookies_for_url(u).ok()))
            .map(|c| c.iter().map(|c| format!("{}={}", c.name(), c.value())).collect::<Vec<_>>().join("; "))
            .unwrap_or_default();
        let dir = tmp.join(format!("dl{id}"));
        let last = std::cell::Cell::new(std::time::Instant::now() - std::time::Duration::from_secs(1));
        let res = skins::fetch_archive(&url, &dir, &cookie, &|done, total, name| {
            if last.get().elapsed() >= std::time::Duration::from_millis(150) || (total > 0 && done >= total) {
                last.set(std::time::Instant::now());
                say(format!("window.__a3&&window.__a3.prog({id},{done},{total},{})", js_str(name)));
            }
        });
        let res = res.and_then(|file| {
            say(format!("window.__a3&&window.__a3.stage({id},'install')"));
            let folder = skins::install_archive(&wt, &file, &tmp)?;
            td3_core::tools::skins_repair(&wt);
            Ok(folder)
        });
        let _ = std::fs::remove_dir_all(&dir);
        BUSY.lock().unwrap().retain(|u| u != &url);
        match res {
            Ok(folder) => {
                say(format!("window.__a3&&window.__a3.done({id},{})", js_str(&folder)));
                let _ = app.emit("skins", SkinEvent { kind: "added", folder });
            }
            Err(e) => say(format!("window.__a3&&window.__a3.fail({id},{})", js_str(&e))),
        }
    });
}

#[tauri::command]
fn list_skins(wt: String, id: String) -> R<Vec<skins::Skin>> {
    skins::list_skins(&wt, &id)
}
#[tauri::command]
fn open_skins_folder(wt: String) -> R<()> {
    let d = skins::skins_dir(&wt)?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    td3_core::open_path(&d.to_string_lossy())
}
#[tauri::command]
fn close_skin_browser(app: AppHandle) {
    if let Some(w) = app.get_webview_window(SKIN_LABEL) {
        let _ = w.close();
    }
}

#[tauri::command]
async fn open_skin_browser(app: AppHandle, p: State<'_, Paths>, wt: String, tag: String) -> R<()> {
    use tauri::{WebviewUrl, WebviewWindowBuilder, WindowEvent};
    if let Some(w) = app.get_webview_window(SKIN_LABEL) {
        let _ = w.close();
    }
    let tag = tag.trim().trim_start_matches('#').to_string();
    let url = if tag.is_empty() {
        SKIN_FEED.to_string()
    } else {
        format!("{SKIN_FEED}?q=%23{}", percent_encoding::utf8_percent_encode(&tag, percent_encoding::NON_ALPHANUMERIC))
    };
    let url: tauri::Url = url.parse().map_err(|e| format!("{e}"))?;
    let folders = serde_json::to_string(&skins::folders(&wt)).map_err(|e| e.to_string())?;
    let tmp = p.data_dir.join("td3tmp");
    let _ = std::fs::create_dir_all(&tmp);
    // leftovers of a download or install that was cut off (app closed, power loss): anything over an hour old
    if let Ok(rd) = std::fs::read_dir(&tmp) {
        for e in rd.flatten() {
            let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d > std::time::Duration::from_secs(3600));
            if old {
                let _ = std::fs::remove_dir_all(e.path()).or_else(|_| std::fs::remove_file(e.path()));
            }
        }
    }

    let nav_app = app.clone();
    let nav_wt = wt.clone();
    let dl_app = app.clone();
    let dl_wt = wt.clone();
    let dl_tmp = tmp.clone();
    let nav_tmp = tmp.clone();
    let dl_jobs: Arc<Mutex<Vec<DlJob>>> = Arc::new(Mutex::new(Vec::new()));

    let mut b = WebviewWindowBuilder::new(&app, SKIN_LABEL, WebviewUrl::External(url))
        .title(format!("Skin Browser {tag}").trim_end().to_string())
        .inner_size(1180.0, 820.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .decorations(app.get_webview_window("main").and_then(|w|w.is_decorated().ok()).unwrap_or(true))
        .data_directory(p.data_dir.join("webview"))
        .initialization_script(include_str!("../skin/folders.js").replacen("__A3_FOLDERS__", &folders, 1))
        .initialization_script(include_str!("../skin/browser.js"))
        .initialization_script(format!("document.addEventListener('DOMContentLoaded',()=>{{const s=document.createElement('style');s.textContent={};document.head.appendChild(s)}});",js_str(include_str!("../../frontend/assets/scrollbars.css"))))
        .on_navigation(move |u| {
            let path = u.path();
            let q = |k: &str| u.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
            if u.fragment() == Some("a3ext") {
                let mut ext = u.clone();
                ext.set_fragment(None);
                let _ = td3_core::open_path(ext.as_str());
                return false;
            }
            if host_ok(u) && path.starts_with("/a3close") {
                if let Some(w) = nav_app.get_webview_window(SKIN_LABEL) {
                    let _ = w.close();
                }
                return false;
            }
            if host_ok(u) && path.starts_with("/a3use") {
                if let Some(f) = q("f") {
                    let _ = nav_app.emit("skins", SkinEvent { kind: "use", folder: f });
                }
                return false;
            }
            if host_ok(u) && path.starts_with("/a3pic") {
                if let (Some(f), Some(pic)) = (q("f"), q("u")) {
                    let (app, wt) = (nav_app.clone(), nav_wt.clone());
                    std::thread::spawn(move || {
                        if skins::save_picture(&wt, &f, &pic).is_ok() {
                            let _ = app.emit("skins", SkinEvent { kind: "pic", folder: f });
                        }
                    });
                }
                return false;
            }
            // a skin file (the site's /dl/ link, or the file host itself): the app downloads it, the page does not navigate
            if host_ok(u) && (path.starts_with("/dl/") || [".zip", ".7z", ".rar"].iter().any(|e| path.to_ascii_lowercase().ends_with(e))) {
                skin_download(nav_app.clone(), nav_wt.clone(), nav_tmp.clone(), u.to_string());
                return false;
            }
            // Pages, their frames (ads, captcha, analytics) and redirects all navigate inside this window.
            // Nothing is ever sent to the system browser on its own: only a link the page marks `#a3ext`.
            let ok = matches!(u.scheme(), "https" | "http" | "about" | "blob" | "data");
            if std::env::var_os("TD3_DEBUG").is_some() {
                eprintln!("skin browser navigation {} -> {}", u, if ok { "allowed" } else { "blocked" });
            }
            ok
        })
        .on_download(move |webview, ev| {
            use tauri::webview::DownloadEvent;
            if std::env::var_os("TD3_DEBUG").is_some() {
                eprintln!("skin browser download event: {}", match &ev { DownloadEvent::Requested { url, .. } => format!("requested {url}"), DownloadEvent::Finished { url, path, success } => format!("finished {url} {path:?} {success}"), _ => "other".into() });
            }
            match ev {
                DownloadEvent::Requested { url, destination } => {
                    // every download gets its own id and its own temp file; the page's progress panel follows it by id
                    let id = DL_SEQ.fetch_add(1, Ordering::Relaxed);
                    let name = destination.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "skin.zip".into());
                    // own folder per download, so the archive keeps its real name (it names the skin folder)
                    let dir = dl_tmp.join(format!("dl{id}"));
                    let _ = std::fs::create_dir_all(&dir);
                    let dest = dir.join(&name);
                    *destination = dest.clone();
                    let stop = Arc::new(AtomicBool::new(false));
                    dl_jobs.lock().unwrap().push(DlJob { id, dest: dest.clone(), url: url.to_string(), stop: stop.clone() });
                    let _ = webview.eval(format!("window.__a3&&window.__a3.start({id},{})", js_str(&name)));
                    // WebKit writes the file as it arrives, so its size is the progress
                    let wv = webview.clone();
                    std::thread::spawn(move || {
                        let mut last = u64::MAX;
                        while !stop.load(Ordering::Relaxed) {
                            let n = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                            if n != last {
                                last = n;
                                let _ = wv.eval(format!("window.__a3&&window.__a3.prog({id},{n})"));
                            }
                            std::thread::sleep(std::time::Duration::from_millis(250));
                        }
                    });
                    true
                }
                DownloadEvent::Finished { url, path, success } => {
                    let job = {
                        let mut v = dl_jobs.lock().unwrap();
                        let at = v.iter().position(|j| path.as_ref() == Some(&j.dest)).or_else(|| v.iter().position(|j| j.url == url.as_str())).or(if v.is_empty() { None } else { Some(0) });
                        at.map(|i| v.remove(i))
                    };
                    let Some(job) = job else { return true };
                    job.stop.store(true, Ordering::Relaxed);
                    let (app, wt, tmp, wv) = (dl_app.clone(), dl_wt.clone(), dl_tmp.clone(), webview.clone());
                    std::thread::spawn(move || {
                        let id = job.id;
                        let fail = |t: &str| {
                            let _ = std::fs::remove_dir_all(job.dest.parent().unwrap_or(&job.dest));
                            let _ = wv.eval(format!("window.__a3&&window.__a3.fail({id},{})", js_str(t)));
                        };
                        if !success || !job.dest.is_file() {
                            return fail("The download did not finish");
                        }
                        let size = std::fs::metadata(&job.dest).map(|m| m.len()).unwrap_or(0);
                        let _ = wv.eval(format!("window.__a3&&window.__a3.prog({id},{size});window.__a3&&window.__a3.stage({id},'install')"));
                        match skins::install_archive(&wt, &job.dest, &tmp) {
                            Ok(folder) => {
                                let _ = std::fs::remove_dir_all(job.dest.parent().unwrap_or(&job.dest));
                                let _ = wv.eval(format!("window.__a3&&window.__a3.done({id},{})", js_str(&folder)));
                                let _ = app.emit("skins", SkinEvent { kind: "added", folder });
                            }
                            Err(e) => fail(&e),
                        }
                    });
                    true
                }
                _ => true,
            }
        });
    if let Some(main) = app.get_webview_window("main") {
        b = b.parent(&main).map_err(|e| e.to_string())?;
    }
    let win = b.build().map_err(|e| e.to_string())?;
    let _ = app.emit("skin-popup", true);
    // developer aid, debug builds only: run a script inside the skin window once the site has had time to load
    #[cfg(debug_assertions)]
    if let Some(script) = std::env::var_os("TD3_SKIN_AUTOTEST") {
        let w = win.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(25));
            let _ = w.eval(script.to_string_lossy().as_ref());
        });
    }
    let a = app.clone();
    win.on_window_event(move |e| {
        if matches!(e, WindowEvent::Destroyed) {
            let _ = a.emit("skin-popup", false);
        }
    });
    Ok(())
}

// ---- td3file:// : serves picture/video files to the webview, with Range for video ----
fn mime(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "ivf" => "video/x-ivf",
        _ => return None,
    })
}

fn reply(status: u16, body: Vec<u8>) -> tauri::http::Response<Vec<u8>> {
    tauri::http::Response::builder().status(status).header("Access-Control-Allow-Origin", "*").body(body).unwrap()
}

fn serve_file(req: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let raw = req.uri().path().trim_start_matches('/');
    let path = percent_encoding::percent_decode_str(raw).decode_utf8_lossy().into_owned();
    let ext = Path::new(&path).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let (Some(ct), true) = (mime(&ext), Path::new(&path).is_absolute()) else { return reply(403, b"Blocked".to_vec()) };
    let Ok(mut f) = std::fs::File::open(&path) else { return reply(404, b"Not found".to_vec()) };
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    let range = req
        .headers()
        .get("range")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("bytes="))
        .and_then(|v| {
            let (a, b) = v.split_once('-')?;
            let start: u64 = a.parse().ok()?;
            let end: u64 = b.parse().ok().unwrap_or(total.saturating_sub(1));
            (start < total).then_some((start, end.min(total - 1)))
        });
    let (start, end, status) = match range {
        Some((s, e)) => (s, e, 206),
        None => (0, total.saturating_sub(1), 200),
    };
    let mut buf = vec![0u8; if total == 0 { 0 } else { (end - start + 1) as usize }];
    if f.seek(SeekFrom::Start(start)).and_then(|_| f.read_exact(&mut buf)).is_err() {
        return reply(500, b"Read failed".to_vec());
    }
    let mut b = tauri::http::Response::builder()
        .status(status)
        .header("Content-Type", ct)
        .header("Cache-Control", "max-age=3600")
        .header("Accept-Ranges", "bytes")
        .header("Access-Control-Allow-Origin", "*");
    if status == 206 {
        b = b.header("Content-Range", format!("bytes {start}-{end}/{total}"));
    }
    b.body(buf).unwrap()
}

/// Folder holding the shipped `database/` and `maps/`.
fn find_exe_dir(app: &tauri::App) -> PathBuf {
    let mut cands: Vec<PathBuf> = vec![];
    if let Some(d) = std::env::var_os("TD3_EXE_DIR") {
        cands.push(d.into());
    }
    if let Ok(d) = app.path().resource_dir() {
        cands.push(d);
    }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        cands.push(d);
    }
    cands.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources"));
    cands.iter().find(|c| c.join("database/manifest.json").is_file()).cloned().unwrap_or_else(|| cands[0].clone())
}

/// Where everything the app saves goes: `data/` beside the executable (see `td3_core::default_data_dir`).
fn data_dir() -> PathBuf {
    std::env::var_os("TD3_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."));
        td3_core::default_data_dir(&exe)
    })
}

/// Which window system GTK uses. Decided before any window exists: `TD3_BACKEND` (wayland | x11 | auto),
/// else the "backend" saved in settings.json, else auto. Auto means Wayland in a Wayland session (falling back to
/// X11 only if that fails) and leaves an explicit `GDK_BACKEND` from the environment alone.
fn choose_backend(data_dir: &Path) -> &'static str {
    let saved = std::fs::read_to_string(data_dir.join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["backend"].as_str().map(str::to_owned));
    let want = std::env::var("TD3_BACKEND").ok().or(saved).unwrap_or_default().to_ascii_lowercase();
    pick_backend(&want, std::env::var_os("WAYLAND_DISPLAY").is_some(), std::env::var_os("GDK_BACKEND").is_some())
}

fn pick_backend(want: &str, wayland_session: bool, gdk_set: bool) -> &'static str {
    match want {
        "x11" => "x11",
        "wayland" if wayland_session => "wayland",
        _ if gdk_set && want != "wayland" => "env",
        _ if wayland_session => "wayland,x11",
        _ => "env",
    }
}

#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart();
}

/// What the running app uses (for the Settings row): the setting, and whether the session offers Wayland at all.
#[tauri::command]
fn backend_info() -> serde_json::Value {
    serde_json::json!({
        "active": std::env::var("GDK_BACKEND").unwrap_or_default(),
        "waylandSession": std::env::var_os("WAYLAND_DISPLAY").is_some(),
    })
}

fn main() {
    let data_dir = data_dir();
    runtime::maybe_start_qt(&data_dir);
    let native_frame = false;
    let frame_style = runtime::decoration_style(&data_dir);
    let _ = std::fs::create_dir_all(&data_dir);
    // GTK, WebKit, GStreamer and the GPU driver keep caches under XDG_CACHE_HOME: keep them in the app's folder too
    // (set before any thread or window exists)
    unsafe { std::env::set_var("XDG_CACHE_HOME", data_dir.join("cache")) };
    let backend = choose_backend(&data_dir);
    if backend != "env" {
        unsafe { std::env::set_var("GDK_BACKEND", backend) };
    }
    // Mesa's gbm library corrupts memory when a web view process shuts down (a crash report each time a window
    // closes). WebKit's shared-memory renderer never touches it; the interface does not need the GPU path.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    // this app and its web engines go first if the system runs out of memory, never the game
    td3_core::mem::prefer_to_be_ended_first();
    tune_webkit();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("td3file", |_ctx, req| serve_file(&req))
        .setup(move |app| {
            let paths = Paths { exe_dir: find_exe_dir(app), data_dir };
            std::fs::create_dir_all(&paths.data_dir)?;
            // everything lives in one folder: fold in what earlier builds kept under ~/.local/share
            for old in td3_core::legacy::old_data_dirs() {
                match td3_core::legacy::migrate_data_dir(&paths, &old) {
                    Ok(done) => done.iter().for_each(|l| eprintln!("old data folder: {l}")),
                    Err(e) => eprintln!("old data folder {}: {e}", old.display()),
                }
            }
            if let Err(e) = td3_core::legacy::rename_settings(&paths) {
                eprintln!("settings: {e}");
            }
            // pictures from earlier builds sit in a folder the UI can't read: sort them into place
            if let Err(e) = net::migrate_legacy_previews(&paths) {
                eprintln!("preview migration: {e}");
            }
            // installs made by earlier builds: old file names, `gameData` casing, picture paths, missing map files
            if let Ok(settings) = td3_core::load_settings(&paths) {
                for k in ["wtDir", "devDir"] {
                    if let Some(d) = settings[k].as_str() {
                        for line in backup::heal_install(&paths, d) {
                            eprintln!("repaired {d}: {line}");
                        }
                    }
                }
            }
            let webview = paths.data_dir.join("webview");
            // War Thunder starting: give its memory back first. The Skin Browser is a second web engine
            // (about 260 MB) and the game gets killed by the system when memory runs out.
            {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    let mut was = false;
                    loop {
                        std::thread::sleep(std::time::Duration::from_secs(3));
                        let now = !wt::running_games().is_empty();
                        if now && !was {
                            if let Some(w) = handle.get_webview_window(SKIN_LABEL) {
                                let _ = w.close();
                            }
                            let _ = handle.emit("game-started", true);
                        }
                        was = now;
                    }
                });
            }
            app.manage(paths);
            app.manage(Pics(AtomicBool::new(false)));
            if !native_frame { square_corners(); }
            let window_icon = app.default_window_icon().cloned().map(|i| i.to_owned());
            let mut builder = tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
                .initialization_script(format!("window.__TD3_SHELL__ = 'gtk'; window.__TD3_DECORATIONS__ = {};", js_str(&frame_style)))
                .title("Empester Test Drive 1.0 Linux")
                .inner_size(1366.0, 860.0)
                .min_inner_size(1100.0, 680.0)
                .decorations(native_frame)
                .center()
                .data_directory(webview);
            if let Some(icon) = window_icon {
                builder = builder.icon(icon)?;
            }
            let _win = builder.build()?;
            // developer aid, debug builds only: run a script in the page a few seconds after start
            #[cfg(debug_assertions)]
            if let Some(script) = std::env::var_os("TD3_AUTOTEST") {
                let w = _win.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(10));
                    let _ = w.eval(script.to_string_lossy().as_ref());
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            customization_get, customization_save, accessory_preferences, accessory_set_preference, accessory_storage, accessory_notes, accessory_save_note, window_decoration_theme, runtime::runtime_info, app_paths, find_database, find_dev_database, check_db_update, db_status, install_db_update,
            check_dev_db_update, install_dev_db_update, installation_identity, installation_guard, installation_pin, lab_runs, lab_set_outcome, lab_export, lab_inspect_package, lab_compare, lab_variant, lab_vehicle_changes, lab_vehicle_baseline, course_preview, course_apply, course_threat_options, course_info, course_load_draft, course_save_draft, find_wt, find_dev_server, check_wt, resolve_wt,
            running_games, mem_status, mem_groups, mem_act, mem_trim, launch_game, skins_overview, skin_enable, skin_delete, skins_repair, install_skin_files, profiles_list, profile_save, profile_apply, profile_delete, export_all, import_all, applied_status, make_report, restart_app, backend_info, read_text, path_exists, open_path, pick_path, read_game_files, read_flight_model,
            read_game_file, game_version, level_ground, level_heights, apply_changes, list_backups,
            clear_old_backups, restore_backup, install_missing, install_map, load_settings,
            save_settings, copy_background, remove_background, find_previews, pictures_status,
            pictures_missing, download_pictures, download_new_pictures, check_app_update, list_skins,
            open_skins_folder, open_skin_browser, close_skin_browser,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Empester Test Drive 1.0 Linux");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_choice() {
        assert_eq!(pick_backend("", true, false), "wayland,x11"); // default: Wayland, X11 only as a fallback
        assert_eq!(pick_backend("auto", true, false), "wayland,x11");
        assert_eq!(pick_backend("wayland", true, true), "wayland"); // an explicit choice beats the environment
        assert_eq!(pick_backend("x11", true, false), "x11");
        assert_eq!(pick_backend("", true, true), "env"); // the user's own GDK_BACKEND stands in auto
        assert_eq!(pick_backend("wayland", false, false), "env"); // no Wayland session: nothing to force
        assert_eq!(pick_backend("", false, false), "env");
    }

    #[test]
    fn meminfo_is_read_in_megabytes() {
        let m = parse_meminfo("MemTotal:        7810312 kB\nMemFree:          543000 kB\nMemAvailable:    2220000 kB\nSwapCached:         1 kB\nSwapTotal:       4194300 kB\nSwapFree:          24000 kB\n");
        assert_eq!((m.total_mb, m.available_mb, m.swap_total_mb, m.swap_free_mb), (7627, 2167, 4095, 23));
        let none = parse_meminfo("");
        assert_eq!((none.total_mb, none.available_mb), (0, 0));
        // SwapCached must not be mistaken for SwapTotal and so on
        assert_eq!(parse_meminfo("SwapCached: 99999 kB\n").swap_total_mb, 0);
    }
}
