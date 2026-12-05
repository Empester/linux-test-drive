//! Database updates, picture packs and app-update checks, all from GitHub releases.
use crate::fsx::sha256_hex;
use crate::{err, Paths, Res};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// This project's repository (releases, issues, update checks).
pub const REPO: &str = "Empester/linux-test-drive";
/// Where databases and picture packs are looked for, in order: this project's own `assets` release,
/// then the original Test Drive's, which still hosts the files this port has not republished.
const ASSET_SOURCES: [&str; 2] = [
    "https://github.com/Empester/linux-test-drive/releases/download/assets/",
    "https://github.com/ask3lad/wt-testdrive3/releases/download/assets/",
];
const SCHEMA: i64 = 1;

fn get(url: &str) -> Res<ureq::http::Response<ureq::Body>> {
    ureq::get(url).header("User-Agent", "empester-test-drive-linux").call().map_err(err)
}

fn get_bytes(url: &str) -> Res<Vec<u8>> {
    get(url)?.body_mut().with_config().limit(512 << 20).read_to_vec().map_err(err)
}

/// What `database.json` / `database-dev.json` on the release say about the newest database.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DbInfo {
    pub db_version: String,
    pub game_version: String,
    pub schema: i64,
    pub sha256: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
}

/// Version order for database names, dotted with an optional `dev-` prefix: `dev-2.62.0.21`,
/// `3.14`, `3.9.1`. Compared field by field as numbers, so `3.14` is newer than `3.9` (a plain
/// `parseFloat` reads both as 3.1 and would keep the older database). A missing field counts as 0.
pub fn version_key(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches("dev-")
        .split(['.', '-', '_'])
        .map(|f| f.parse::<u64>().unwrap_or(0))
        .collect()
}

/// Is `a` a newer database version than `b`?
pub fn version_newer(a: &str, b: &str) -> bool {
    let (ka, kb) = (version_key(a), version_key(b));
    let n = ka.len().max(kb.len());
    for i in 0..n {
        match ka.get(i).copied().unwrap_or(0).cmp(&kb.get(i).copied().unwrap_or(0)) {
            std::cmp::Ordering::Greater => return true,
            std::cmp::Ordering::Less => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    false
}

fn manifest_version(dir: &Path) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).ok()?).ok()?;
    match &v["dbVersion"] {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Newest usable database: the shipped one or a downloaded one.
pub fn find_database(p: &Paths) -> Option<PathBuf> {
    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    let mut cands = vec![p.exe_dir.join("database")];
    if let Ok(rd) = std::fs::read_dir(p.databases_dir(false)) {
        cands.extend(rd.flatten().map(|e| e.path()));
    }
    for c in cands {
        if let Some(v) = manifest_version(&c) {
            let key = version_key(&v);
            if best.as_ref().is_none_or(|(bv, _)| key > *bv) {
                best = Some((key, c));
            }
        }
    }
    best.map(|b| b.1)
}

/// Newest downloaded dev database (names look like `dev-2.60.0.24`).
pub fn find_dev_database(p: &Paths) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(p.databases_dir(true))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.join("manifest.json").is_file())
        .collect();
    // by the version in the manifest, not the folder name, so `dev-2.62.0.21` beats `dev-2.9.0.1`
    dirs.sort_by_key(|d| manifest_version(d).map(|v| version_key(&v)).unwrap_or_default());
    dirs.pop()
}

fn fetch_asset(file: &str) -> Res<Vec<u8>> {
    let mut last = String::from("no download source");
    for src in ASSET_SOURCES {
        match get_bytes(&format!("{src}{file}")) {
            Ok(b) => return Ok(b),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn fetch_info(file: &str) -> Res<DbInfo> {
    let i: DbInfo = serde_json::from_slice(&fetch_asset(file)?)
        .map_err(|_| "The database link isn't on the Test Drive download page.".to_string())?;
    if i.schema > SCHEMA {
        return Err("This database needs a newer version of the app.".into());
    }
    Ok(i)
}

/// Read `manifest.json` and answer whether every file it lists is on disk with the listed sha256.
/// A truncated or edited database fails here, so a repair install can be offered even when the
/// version number is the same.
pub fn database_intact(dir: &Path) -> Res<bool> {
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).map_err(err)?).map_err(|_| "The database's manifest.json can't be read.".to_string())?;
    let files = manifest.get("files").and_then(|f| f.as_object());
    let Some(files) = files else { return Ok(true) }; // older manifests list no per-file hashes
    for (name, info) in files {
        let Some(want) = info.get("sha256").and_then(|s| s.as_str()) else { continue };
        let bytes = match std::fs::read(dir.join(name)) {
            Ok(b) => b,
            Err(_) => return Ok(false),
        };
        if sha256_hex(&bytes) != want.to_ascii_lowercase() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The next step for the vehicle database, in one answer for the UI:
/// - `update`: a newer version is published
/// - `repair`: the same version is published but the installed files are damaged
/// - `none`: the installed database is the newest and intact
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DbStatus {
    pub state: &'static str,
    pub installed: Option<String>,
    pub info: Option<DbInfo>,
}

pub fn db_status(p: &Paths) -> Res<DbStatus> {
    let info = fetch_info("database.json")?;
    let newest = find_database(p);
    let installed = newest.as_ref().and_then(|d| manifest_version(d));
    let state = match &installed {
        None => "update",
        Some(v) if version_newer(&info.db_version, v) => "update",
        // same version: only worth a download if what is on disk doesn't match its own manifest
        Some(_) => match newest.as_ref().map(|d| database_intact(d)) {
            Some(Ok(true)) => "none",
            _ => "repair",
        },
    };
    Ok(DbStatus { state, installed, info: (state != "none").then_some(info) })
}

pub fn check_db_update(p: &Paths) -> Res<Option<DbInfo>> {
    let info = fetch_info("database.json")?;
    let local = find_database(p).and_then(|d| manifest_version(&d));
    let newer = match &local {
        Some(v) => version_newer(&info.db_version, v),
        None => true,
    };
    Ok(newer.then_some(info))
}

pub fn check_dev_db_update(p: &Paths) -> Res<Option<DbInfo>> {
    let info = fetch_info("database-dev.json")?;
    let have = p.databases_dir(true).join(&info.db_version).join("manifest.json").is_file();
    Ok((!have).then_some(info))
}

fn safe_name(s: &str) -> bool {
    s.len() <= 64
        && s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn version_dir(root: &Path, version: &str) -> Res<PathBuf> {
    let bad = || "The database version isn't valid.".to_string();
    if !safe_name(version) {
        return Err(bad());
    }
    let dest = root.join(version);
    if dest.parent() != Some(root) || dest.file_name().and_then(|n| n.to_str()) != Some(version) {
        return Err(bad());
    }
    Ok(dest)
}

fn staging_tag() -> String {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    format!("{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}

fn free_aside(preferred: &Path) -> Res<PathBuf> {
    let name = preferred.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for n in 0..1000 {
        let cand = if n == 0 { preferred.to_path_buf() } else { preferred.with_file_name(format!("{name}.{n}")) };
        if std::fs::symlink_metadata(&cand).is_err() {
            return Ok(cand);
        }
    }
    Err(format!("There is no free place in {} to set the installed database aside.", preferred.display()))
}

fn commit_dir(staged: &Path, dest: &Path, old: &Path, mv: impl Fn(&Path, &Path) -> std::io::Result<()>) -> Res<()> {
    let mut aside: Option<PathBuf> = None;
    if dest.exists() {
        let free = match free_aside(old) {
            Ok(p) => p,
            Err(e) => {
                let _ = std::fs::remove_dir_all(staged);
                return Err(e);
            }
        };
        mv(dest, &free).map_err(|e| {
            let _ = std::fs::remove_dir_all(staged);
            format!("Couldn't replace the old database: {e}. The installed one was kept.")
        })?;
        aside = Some(free);
    }
    if let Err(e) = mv(staged, dest) {
        let _ = std::fs::remove_dir_all(staged);
        return Err(match &aside {
            None => format!("Couldn't install the database: {e}. Nothing was written."),
            Some(free) if mv(free, dest).is_ok() => {
                format!("Couldn't install the database: {e}. The installed one was kept.")
            }
            Some(free) => format!(
                "Couldn't install the database: {e}. The database you had could not be put back; it is still in {}.",
                free.display()
            ),
        });
    }
    if let Some(free) = aside {
        let _ = std::fs::remove_dir_all(&free);
    }
    Ok(())
}

pub fn extract_zip(bytes: &[u8], dest: &Path) -> Res<usize> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(err)?;
    let mut n = 0;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(err)?;
        let Some(rel) = f.enclosed_name() else { continue };
        let out = dest.join(rel);
        if f.is_dir() {
            std::fs::create_dir_all(&out).map_err(err)?;
            continue;
        }
        std::fs::create_dir_all(out.parent().unwrap()).map_err(err)?;
        let mut w = std::fs::File::create(&out).map_err(err)?;
        std::io::copy(&mut f, &mut w).map_err(err)?;
        n += 1;
    }
    Ok(n)
}

/// Download, verify the sha256, unpack beside the target, then move into place.
pub fn install_db_update(p: &Paths, info: &DbInfo, dev: bool) -> Res<PathBuf> {
    let root = p.databases_dir(dev);
    let dest = version_dir(&root, &info.db_version)?;
    let want = if dev { "The Dev Database download was damaged. Try again." } else { "The database download was damaged. It will try again next time." };
    let bytes = get_bytes(&info.url).map_err(|e| format!("Couldn't download the database: {e}"))?;
    if sha256_hex(&bytes) != info.sha256.to_ascii_lowercase() {
        return Err(want.into());
    }
    let tag = staging_tag();
    let staging = root.join(format!(".{}.new-{}", info.db_version, tag));
    let old = root.join(format!(".{}.old-{}", info.db_version, tag));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(err)?;
    let res = extract_zip(&bytes, &staging).and_then(|_| {
        if staging.join("manifest.json").is_file() { Ok(()) } else { Err("The downloaded database is incomplete. It will try again next time.".into()) }
    });
    if let Err(e) = res {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }
    // the unpacked files must match the manifest they came with, before anything replaces the working copy
    if !database_intact(&staging)? {
        let _ = std::fs::remove_dir_all(&staging);
        return Err("The downloaded database didn't match its own checksums. It will try again next time.".into());
    }
    commit_dir(&staging, &dest, &old, move_dir)?;
    Ok(dest)
}

// ---- vehicle pictures ----

pub const KINDS: [&str; 3] = ["ground", "air", "naval"];

#[derive(Serialize)]
pub struct PicturesStatus {
    pub dir: String,
    pub done: Vec<String>,
    pub running: bool,
}

#[derive(Serialize, Clone)]
pub struct PicEvent {
    pub state: &'static str,
    pub kind: String,
    pub progress: f64,
    pub message: String,
}

fn ev(state: &'static str, kind: &str, progress: f64, message: &str) -> PicEvent {
    PicEvent { state, kind: kind.into(), progress, message: message.into() }
}

pub fn pictures_status(p: &Paths, running: bool) -> PicturesStatus {
    let dir = p.previews_dir();
    let done = KINDS.iter().filter(|k| dir.join(format!("{k}.done")).is_file()).map(|k| k.to_string()).collect();
    PicturesStatus { dir: dir.to_string_lossy().into_owned(), done, running }
}

pub fn pictures_missing(p: &Paths, ids: &[String]) -> Vec<String> {
    let dir = p.previews_dir();
    ids.iter()
        .filter(|id| id.split('/').count() == 2 && !id.contains("..") && !dir.join(format!("{id}.png")).is_file())
        .cloned()
        .collect()
}

/// `download_to` from the first source that has the file (a 404 moves on to the next one).
fn download_asset(file: &str, dest: &Path, mut progress: impl FnMut(f64)) -> Res<()> {
    let mut last = String::from("no download source");
    for src in ASSET_SOURCES {
        match download_to(&format!("{src}{file}"), dest, &mut progress) {
            Ok(()) => return Ok(()),
            Err(e) if e.contains("404") => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

/// Resumable download into `<file>.part` (HTTP Range), reporting 0..1 progress.
fn download_to(url: &str, dest: &Path, mut progress: impl FnMut(f64)) -> Res<()> {
    let part = PathBuf::from(format!("{}.part", dest.display()));
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    let mut req = ureq::get(url).header("User-Agent", "empester-test-drive-linux");
    if have > 0 {
        req = req.header("Range", format!("bytes={have}-"));
    }
    let mut resp = req.call().map_err(err)?;
    let resumed = resp.status().as_u16() == 206;
    let len = resp.body().content_length().unwrap_or(0);
    let total = if resumed { have + len } else { len };
    let mut done = if resumed { have } else { 0 };
    let mut f = std::fs::OpenOptions::new().create(true).write(true).append(resumed).truncate(!resumed).open(&part).map_err(err)?;
    let mut r = resp.body_mut().as_reader();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = r.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n]).map_err(err)?;
        done += n as u64;
        if total > 0 {
            progress(done as f64 / total as f64);
        }
    }
    f.flush().map_err(err)?;
    if total > 0 && done < total {
        return Err("The download stopped early. It will carry on next time.".into());
    }
    std::fs::rename(&part, dest).map_err(err)
}

/// Unpack a picture zip straight from disk (never into RAM). Packs are flat (`<id>.png`) and go in
/// `<dest>/<kind>/`; the "new" pack already carries `<kind>/<id>.png` paths.
fn unpack_pack(zip_path: &Path, dest: &Path, kind: Option<&str>) -> Res<()> {
    let bad = || "The picture pack was damaged. It will download again next time.".to_string();
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip_path).map_err(err)?).map_err(|_| bad())?;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|_| bad())?;
        let Some(rel) = f.enclosed_name() else { continue };
        if f.is_dir() {
            continue;
        }
        let first = rel.components().next().and_then(|c| c.as_os_str().to_str()).unwrap_or("");
        let out = match kind {
            Some(k) if !KINDS.contains(&first) => dest.join(k).join(rel.file_name().unwrap_or_default()),
            _ => dest.join(&rel),
        };
        std::fs::create_dir_all(out.parent().unwrap()).map_err(err)?;
        let mut w = std::io::BufWriter::new(std::fs::File::create(&out).map_err(err)?);
        std::io::copy(&mut f, &mut w).map_err(|_| bad())?;
    }
    Ok(())
}

pub fn download_pictures(p: &Paths, emit: &dyn Fn(PicEvent)) -> Res<()> {
    let dir = p.previews_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let todo: Vec<&str> = KINDS.iter().copied().filter(|k| !dir.join(format!("{k}.done")).is_file()).collect();
    for (i, kind) in todo.iter().enumerate() {
        let zip = dir.join(format!("{kind}.zip"));
        let frac = |f: f64| (i as f64 + f) / todo.len() as f64;
        let r = download_asset(&format!("TestDrive3-Pictures-{kind}.zip"), &zip, |f| emit(ev("progress", kind, frac(f * 0.9), "")))
            .and_then(|_| unpack_pack(&zip, &dir, Some(kind)));
        if let Err(e) = r {
            if zip.exists() && e.contains("damaged") {
                let _ = std::fs::remove_file(&zip);
            }
            emit(ev("error", kind, frac(0.0), &e));
            return Err(e);
        }
        let _ = std::fs::remove_file(&zip);
        std::fs::write(dir.join(format!("{kind}.done")), b"").map_err(err)?;
        emit(ev("pack", kind, frac(1.0), ""));
    }
    emit(ev("done", "", 1.0, ""));
    Ok(())
}

pub fn download_new_pictures(p: &Paths, emit: &dyn Fn(PicEvent)) -> Res<()> {
    let dir = p.previews_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let zip = dir.join("new.zip");
    let r = download_asset("TestDrive3-Pictures-new.zip", &zip, |_| {}).and_then(|_| unpack_pack(&zip, &dir, None));
    let _ = std::fs::remove_file(&zip);
    match r {
        Ok(_) => {
            emit(ev("done", "new", 1.0, ""));
            Ok(())
        }
        Err(e) => {
            emit(ev("error", "new", 0.0, &e));
            Err(e)
        }
    }
}

/// Earlier Linux builds unpacked every pack flat into `Assets/Vehicle_Previews`, which the UI can't
/// read. Sort those files into `<kind>/` using the database's vehicle lists, and point the saved
/// setting at the new folder. Returns how many pictures were moved.
pub fn migrate_legacy_previews(p: &Paths) -> Res<usize> {
    #[derive(Deserialize)]
    struct Veh {
        id: String,
    }
    #[derive(Deserialize)]
    struct File {
        vehicles: Vec<Veh>,
    }
    let old = p.legacy_previews_dir();
    if !old.is_dir() {
        return Ok(0);
    }
    let Some(db) = find_database(p) else { return Ok(0) };
    let mut kind_of = std::collections::HashMap::<String, &'static str>::new();
    for (file, kind) in [("ground", "ground"), ("air", "air"), ("heli", "air"), ("naval", "naval")] {
        let Ok(f) = std::fs::File::open(db.join(format!("{file}.json"))) else { continue };
        let parsed: File = serde_json::from_reader(std::io::BufReader::new(f)).map_err(err)?;
        for v in parsed.vehicles {
            kind_of.entry(v.id).or_insert(kind);
        }
    }
    let new = p.previews_dir();
    let mut moved = 0;
    for e in std::fs::read_dir(&old).map_err(err)?.flatten() {
        let path = e.path();
        if path.extension().and_then(|x| x.to_str()) != Some("png") {
            continue;
        }
        let Some(kind) = path.file_stem().and_then(|s| s.to_str()).and_then(|id| kind_of.get(id)) else { continue };
        let dst = new.join(kind).join(e.file_name());
        std::fs::create_dir_all(dst.parent().unwrap()).map_err(err)?;
        if std::fs::rename(&path, &dst).is_ok() || std::fs::copy(&path, &dst).and_then(|_| std::fs::remove_file(&path)).is_ok() {
            moved += 1;
        }
    }
    for k in KINDS {
        if old.join(format!("{k}.done")).is_file() && new.join(k).is_dir() {
            let _ = std::fs::write(new.join(format!("{k}.done")), b"");
            let _ = std::fs::remove_file(old.join(format!("{k}.done")));
        }
    }
    // the saved setting still names the old folder
    if let Ok(mut s) = crate::load_settings(p) {
        if s["previewsDir"].as_str().is_some_and(|d| Path::new(d) == old) {
            s["previewsDir"] = serde_json::Value::String(new.to_string_lossy().into_owned());
            let _ = crate::save_settings(p, &s);
        }
    }
    // nothing but unknown leftovers? tidy up an emptied folder
    let _ = std::fs::remove_dir(&old);
    Ok(moved)
}

/// A newer release of this app on GitHub.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct AppUpdate {
    pub version: String,
    pub notes: String,
    pub url: String,
}

fn version_parts(v: &str) -> Vec<u64> {
    v.trim().trim_start_matches(['v', 'V']).split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
}

/// True when `remote` is a higher dotted version than `local` (`1.0` equals `1.0.0`).
pub fn newer_version(remote: &str, local: &str) -> bool {
    let (mut a, mut b) = (version_parts(remote), version_parts(local));
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    !a.is_empty() && a > b
}

/// Looks at the latest published release; `None` when it is not newer (or nothing is published yet).
pub fn check_app_update(current: &str) -> Res<Option<AppUpdate>> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let resp = match ureq::get(&url).header("User-Agent", "empester-test-drive-linux").header("Accept", "application/vnd.github+json").call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(e) => return Err(err(e)),
    };
    let v: serde_json::Value = serde_json::from_slice(&resp.into_body().with_config().limit(4 << 20).read_to_vec().map_err(err)?).map_err(err)?;
    let tag = v["tag_name"].as_str().unwrap_or_default();
    if v["prerelease"].as_bool() == Some(true) || !newer_version(tag, current) {
        return Ok(None);
    }
    Ok(Some(AppUpdate {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        notes: v["body"].as_str().unwrap_or_default().to_string(),
        url: v["html_url"].as_str().map(str::to_string).unwrap_or_else(|| format!("https://github.com/{REPO}/releases")),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_version_compares_dotted_numbers() {
        assert!(newer_version("v1.1", "1.0.0"));
        assert!(newer_version("1.0.1", "1.0"));
        assert!(!newer_version("v1.0", "1.0.0"));
        assert!(!newer_version("0.9.9", "1.0.0"));
        assert!(newer_version("2.0.0-beta.1", "1.9"));
        assert!(!newer_version("nightly", "1.0"));
    }

    #[test]
    fn db_info_parses_release_manifest() {
        let j = r#"{"dbVersion":"3.13","gameVersion":"2.61.0.9","schema":1,"sha256":"ab","url":"https://x/y.zip"}"#;
        let i: DbInfo = serde_json::from_str(j).unwrap();
        assert_eq!((i.db_version.as_str(), i.schema), ("3.13", 1));
        assert!(serde_json::to_string(&i).unwrap().contains("\"dbVersion\""));
    }

    #[test]
    fn picks_newest_database() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        for (dir, v) in [("exe/database", "3.11"), ("data/databases/3.13", "3.13"), ("data/databases/3.12", "3.12")] {
            let dd = d.path().join(dir);
            std::fs::create_dir_all(&dd).unwrap();
            std::fs::write(dd.join("manifest.json"), format!("{{\"dbVersion\":\"{v}\"}}")).unwrap();
        }
        assert!(find_database(&p).unwrap().ends_with("3.13"));
    }

    #[test]
    fn database_versions_are_compared_by_field_not_as_a_decimal() {
        // the case a parseFloat gets wrong: 3.14 is newer than 3.9, but both read as 3.1
        assert!(version_newer("3.14", "3.9"));
        assert!(!version_newer("3.9", "3.14"));
        assert!(version_newer("3.10", "3.9"));
        assert!(version_newer("4.0", "3.14"));
        assert!(version_newer("2.62.0.21", "2.61.0.64"));
        assert!(version_newer("dev-2.62.0.21", "2.61.0.64"));
        assert!(!version_newer("dev-2.62.0.21", "dev-2.62.0.21"));
        // a shorter version is not newer than its own extension, and a missing field is 0
        assert!(!version_newer("3.14", "3.14.0"));
        assert!(version_newer("3.14.1", "3.14"));
        assert!(!version_newer("", ""));
    }

    #[test]
    fn newest_database_folder_wins_numerically_not_by_folder_name() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        // folder names sort the wrong way as text ("3.9" > "3.14")
        for (dir, v) in [("exe/database", "3.9"), ("data/databases/3.14", "3.14"), ("data/databases/3.10", "3.10")] {
            let dd = d.path().join(dir);
            std::fs::create_dir_all(&dd).unwrap();
            std::fs::write(dd.join("manifest.json"), format!("{{\"dbVersion\":\"{v}\"}}")).unwrap();
        }
        assert!(find_database(&p).unwrap().ends_with("3.14"));
    }

    #[test]
    fn dev_database_is_picked_by_manifest_version() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        for (dir, v) in [("data/databases-dev/dev-2.9.0.1", "dev-2.9.0.1"), ("data/databases-dev/dev-2.62.0.21", "dev-2.62.0.21")] {
            let dd = d.path().join(dir);
            std::fs::create_dir_all(&dd).unwrap();
            std::fs::write(dd.join("manifest.json"), format!("{{\"dbVersion\":\"{v}\"}}")).unwrap();
        }
        assert!(find_dev_database(&p).unwrap().ends_with("dev-2.62.0.21"));
    }

    #[test]
    fn integrity_check_finds_missing_and_edited_files() {
        let d = tempfile::tempdir().unwrap();
        let db = d.path();
        let body = b"{\"a\":1}";
        let good = sha256_hex(body);
        std::fs::write(db.join("ground.json"), body).unwrap();
        std::fs::write(db.join("manifest.json"), format!("{{\"dbVersion\":\"3.14\",\"files\":{{\"ground.json\":{{\"sha256\":\"{good}\"}}}}}}")).unwrap();
        assert!(database_intact(db).unwrap());
        // edited file
        std::fs::write(db.join("ground.json"), b"{\"a\":2}").unwrap();
        assert!(!database_intact(db).unwrap());
        // missing file
        std::fs::remove_file(db.join("ground.json")).unwrap();
        assert!(!database_intact(db).unwrap());
        // a manifest that lists no hashes is trusted (older format)
        std::fs::write(db.join("manifest.json"), "{\"dbVersion\":\"3.14\"}").unwrap();
        assert!(database_intact(db).unwrap());
    }

    #[test]
    fn real_database_versions_are_safe_names() {
        for good in ["3.13", "2.60.0.24", "3.13.0", "dev-2.60.0.24", "dev_3", "v3"] {
            assert!(safe_name(good), "{good}");
            let root = Path::new("/data/databases");
            assert_eq!(version_dir(root, good).unwrap(), root.join(good), "{good}");
        }
    }

    #[test]
    fn path_special_versions_are_refused_before_any_download_or_deletion() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        std::fs::create_dir_all(p.databases_dir(false)).unwrap();
        let sentinel = p.data_dir.join("keep.txt");
        std::fs::write(&sentinel, b"mine").unwrap();
        for bad in [".", "..", "", "../..", "../../data", "/tmp/x", "a/b", "3.13/../..", ".hidden", "-x", "..\\x", "3.13\0"] {
            assert!(!safe_name(bad), "safe_name accepted {bad:?}");
            let info = DbInfo {
                db_version: bad.into(),
                game_version: "2.61.0.9".into(),
                schema: 1,
                sha256: "00".into(),
                url: "http://127.0.0.1:1/nothing.zip".into(),
                server: None,
            };
            for dev in [false, true] {
                let e = install_db_update(&p, &info, dev).unwrap_err();
                assert_eq!(e, "The database version isn't valid.", "{bad:?}");
                assert!(version_dir(&p.databases_dir(dev), bad).is_err(), "{bad:?}");
            }
            assert_eq!(std::fs::read(&sentinel).unwrap(), b"mine", "{bad:?}");
        }
        assert!(p.databases_dir(false).is_dir(), "nothing was deleted");
        assert_eq!(std::fs::read_dir(p.databases_dir(false)).unwrap().count(), 0);
    }

    #[test]
    fn failed_replacement_keeps_the_old_database() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("databases");
        let dest = root.join("3.13");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("manifest.json"), r#"{"dbVersion":"3.13","old":true}"#).unwrap();
        std::fs::write(dest.join("ground.json"), "old ground").unwrap();
        let staging = root.join(".3.13.new-test");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), r#"{"dbVersion":"3.13","old":false}"#).unwrap();
        std::fs::write(staging.join("ground.json"), "new ground").unwrap();
        let old = root.join(".3.13.old-test");

        let e = commit_dir(&staging, &dest, &old, |from, to| {
            if from == staging {
                Err(std::io::Error::other("simulated commit failure"))
            } else {
                std::fs::rename(from, to)
            }
        })
        .unwrap_err();
        assert!(e.contains("simulated commit failure") && e.contains("kept"), "{e}");
        assert_eq!(std::fs::read_to_string(dest.join("ground.json")).unwrap(), "old ground");
        assert!(std::fs::read_to_string(dest.join("manifest.json")).unwrap().contains("\"old\":true"));
        assert!(!staging.exists(), "the failed staging tree is cleaned up");
        assert!(!old.exists());
        assert_eq!(manifest_version(&dest).as_deref(), Some("3.13"));

        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        std::fs::write(staging.join("ground.json"), "new ground").unwrap();
        commit_dir(&staging, &dest, &old, move_dir).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("ground.json")).unwrap(), "new ground");
        assert!(!old.exists() && !staging.exists(), "no leftovers beside the database");
    }

    #[test]
    fn failed_setting_aside_leaves_the_old_database_in_place() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("databases");
        let dest = root.join("3.13");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        let staging = root.join(".3.13.new-test");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        let old = root.join(".3.13.old-test");
        let e = commit_dir(&staging, &dest, &old, |_, _| Err(std::io::Error::other("busy"))).unwrap_err();
        assert!(e.contains("busy"), "{e}");
        assert!(dest.join("manifest.json").is_file());
        assert!(!staging.exists());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    }

    #[test]
    fn commit_never_deletes_a_pre_existing_old_path() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("databases");
        let dest = root.join("3.13");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        std::fs::write(dest.join("ground.json"), "old ground").unwrap();
        let old = root.join(".3.13.old-test");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("manifest.json"), r#"{"dbVersion":"3.13","recovery":true}"#).unwrap();
        let staging = root.join(".3.13.new-test");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        std::fs::write(staging.join("ground.json"), "new ground").unwrap();

        commit_dir(&staging, &dest, &old, move_dir).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("ground.json")).unwrap(), "new ground");
        assert_eq!(std::fs::read_to_string(old.join("manifest.json")).unwrap(), r#"{"dbVersion":"3.13","recovery":true}"#, "the recovery copy is untouched");
        assert!(!staging.exists() && !old.with_file_name(".3.13.old-test.1").exists(), "this update's own staging and aside trees are gone");
    }

    #[test]
    fn failed_restore_reports_the_recovery_path_and_keeps_it() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("databases");
        let dest = root.join("3.13");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();
        std::fs::write(dest.join("ground.json"), "old ground").unwrap();
        let old = root.join(".3.13.old-test");
        let staging = root.join(".3.13.new-test");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), r#"{"dbVersion":"3.13"}"#).unwrap();

        let e = commit_dir(&staging, &dest, &old, |from, to| {
            if from == dest {
                std::fs::rename(from, to)
            } else {
                Err(std::io::Error::other("simulated move failure"))
            }
        })
        .unwrap_err();
        assert!(e.contains("simulated move failure"), "{e}");
        assert!(e.contains(&old.display().to_string()), "the error names the recovery path: {e}");
        assert!(!e.contains("was kept"), "it is not claimed to be at the destination: {e}");
        assert!(!e.contains("Nothing was written"), "the old tree did leave its place: {e}");
        assert!(!dest.join("ground.json").exists(), "the destination does not hold a database");
        assert_eq!(std::fs::read_to_string(old.join("ground.json")).unwrap(), "old ground", "the recovery copy survives");
        assert!(!staging.exists(), "only the new staging tree was cleaned up");
    }

    #[test]
    fn legacy_flat_previews_are_sorted_by_kind() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        let db = p.exe_dir.join("database");
        std::fs::create_dir_all(&db).unwrap();
        std::fs::write(db.join("manifest.json"), r#"{"dbVersion":"3.1"}"#).unwrap();
        for (f, id) in [("ground", "t_90m"), ("air", "ef_2000"), ("heli", "ah_64"), ("naval", "uk_bb")] {
            std::fs::write(db.join(format!("{f}.json")), format!(r#"{{"schema":1,"vehicles":[{{"id":"{id}","name":"x"}}]}}"#)).unwrap();
        }
        let old = p.legacy_previews_dir();
        std::fs::create_dir_all(&old).unwrap();
        for f in ["t_90m.png", "ef_2000.png", "ah_64.png", "uk_bb.png", "stranger.png", "ground.done", "air.done", "naval.done"] {
            std::fs::write(old.join(f), b"x").unwrap();
        }
        crate::save_settings(&p, &serde_json::json!({"previewsDir": old.to_string_lossy(), "lang": "en"})).unwrap();
        assert_eq!(migrate_legacy_previews(&p).unwrap(), 4);
        let new = p.previews_dir();
        for f in ["ground/t_90m.png", "air/ef_2000.png", "air/ah_64.png", "naval/uk_bb.png", "ground.done", "air.done", "naval.done"] {
            assert!(new.join(f).is_file(), "{f}");
        }
        assert!(old.join("stranger.png").is_file(), "unknown files stay put");
        assert_eq!(pictures_status(&p, false).done.len(), 3);
        let s = crate::load_settings(&p).unwrap();
        assert_eq!(s["previewsDir"], new.to_string_lossy().as_ref());
        assert_eq!(s["lang"], "en");
        assert_eq!(migrate_legacy_previews(&p).unwrap(), 0);
    }

    #[test]
    fn pack_zips_land_in_kind_folders() {
        let mut buf = vec![];
        {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let o = zip::write::SimpleFileOptions::default();
            for n in ["flat.png", "ground/prefixed.png"] {
                w.start_file(n, o).unwrap();
                w.write_all(b"x").unwrap();
            }
            w.finish().unwrap();
        }
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("p.zip");
        std::fs::write(&z, &buf).unwrap();
        unpack_pack(&z, d.path(), Some("air")).unwrap();
        assert!(d.path().join("air/flat.png").is_file() && d.path().join("ground/prefixed.png").is_file());
        unpack_pack(&z, d.path(), None).unwrap();
        assert!(d.path().join("flat.png").is_file());
    }

    #[test]
    fn zip_slip_is_ignored() {
        let mut buf = vec![];
        {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let o = zip::write::SimpleFileOptions::default();
            w.start_file("ground/a.png", o).unwrap();
            w.write_all(b"x").unwrap();
            w.start_file("../evil.txt", o).unwrap();
            w.write_all(b"x").unwrap();
            w.finish().unwrap();
        }
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("out");
        std::fs::create_dir(&dest).unwrap();
        assert_eq!(extract_zip(&buf, &dest).unwrap(), 1);
        assert!(dest.join("ground/a.png").is_file());
        assert!(!d.path().join("evil.txt").exists());
    }
}
