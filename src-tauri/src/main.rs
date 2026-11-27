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

type R<T> = Result<T, String>;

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
    blocking(move || net::install_db_update(&p, &info, false).map(|_| ())).await
}
#[tauri::command]
async fn check_dev_db_update(p: State<'_, Paths>) -> R<Option<DbInfo>> {
    let p = p.inner().clone();
    blocking(move || net::check_dev_db_update(&p)).await
}
#[tauri::command]
async fn install_dev_db_update(p: State<'_, Paths>, info: DbInfo) -> R<String> {
    let p = p.inner().clone();
    blocking(move || net::install_db_update(&p, &info, true).map(|d| d.to_string_lossy().into_owned())).await
}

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
    Ok(root)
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
async fn apply_changes(p: State<'_, Paths>, wt: String, label: String, changes: Vec<Change>) -> R<String> {
    let p = p.inner().clone();
    blocking(move || backup::apply_changes(&p, &wt, &label, &changes)).await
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
            skins::install_archive(&wt, &file, &tmp)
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
        .decorations(false)
        .data_directory(p.data_dir.join("webview"))
        .initialization_script(include_str!("../skin/folders.js").replacen("__A3_FOLDERS__", &folders, 1))
        .initialization_script(include_str!("../skin/browser.js"))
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

fn main() {
    let data_dir = data_dir();
    let _ = std::fs::create_dir_all(&data_dir);
    // GTK, WebKit, GStreamer and the GPU driver keep caches under XDG_CACHE_HOME: keep them in the app's folder too
    // (set before any thread or window exists)
    unsafe { std::env::set_var("XDG_CACHE_HOME", data_dir.join("cache")) };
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
            app.manage(paths);
            app.manage(Pics(AtomicBool::new(false)));
            let _win = tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
                .title("Empester Test Drive 1.0 Linux")
                .inner_size(1366.0, 860.0)
                .min_inner_size(1100.0, 680.0)
                .decorations(false)
                .center()
                .data_directory(webview)
                .build()?;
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
            app_paths, find_database, find_dev_database, check_db_update, install_db_update,
            check_dev_db_update, install_dev_db_update, find_wt, find_dev_server, check_wt, resolve_wt,
            running_games, read_text, path_exists, open_path, read_game_files, read_flight_model,
            read_game_file, game_version, level_ground, level_heights, apply_changes, list_backups,
            clear_old_backups, restore_backup, install_missing, install_map, load_settings,
            save_settings, copy_background, remove_background, find_previews, pictures_status,
            pictures_missing, download_pictures, download_new_pictures, check_app_update, list_skins,
            open_skins_folder, open_skin_browser, close_skin_browser,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Empester Test Drive 1.0 Linux");
}
