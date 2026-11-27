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

fn manifest_version(dir: &Path) -> Option<f64> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).ok()?).ok()?;
    match &v["dbVersion"] {
        serde_json::Value::String(s) => s.parse().ok(),
        serde_json::Value::Number(n) => n.as_f64(),
        _ => None,
    }
}

/// Newest usable database: the shipped one or a downloaded one.
pub fn find_database(p: &Paths) -> Option<PathBuf> {
    let mut best: Option<(f64, PathBuf)> = None;
    let mut cands = vec![p.exe_dir.join("database")];
    if let Ok(rd) = std::fs::read_dir(p.databases_dir(false)) {
        cands.extend(rd.flatten().map(|e| e.path()));
    }
    for c in cands {
        if let Some(v) = manifest_version(&c) {
            if best.as_ref().is_none_or(|(bv, _)| v > *bv) {
                best = Some((v, c));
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
    dirs.sort();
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

pub fn check_db_update(p: &Paths) -> Res<Option<DbInfo>> {
    let info = fetch_info("database.json")?;
    let remote: f64 = info.db_version.parse().map_err(|_| "The database version isn't a number.".to_string())?;
    let local = find_database(p).and_then(|d| manifest_version(&d)).unwrap_or(-1.0);
    Ok((remote > local).then_some(info))
}

pub fn check_dev_db_update(p: &Paths) -> Res<Option<DbInfo>> {
    let info = fetch_info("database-dev.json")?;
    let have = p.databases_dir(true).join(&info.db_version).join("manifest.json").is_file();
    Ok((!have).then_some(info))
}

fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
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
    if !safe_name(&info.db_version) {
        return Err("The database version isn't valid.".into());
    }
    let want = if dev { "The Dev Database download was damaged. Try again." } else { "The database download was damaged. It will try again next time." };
    let bytes = get_bytes(&info.url).map_err(|e| format!("Couldn't download the database: {e}"))?;
    if sha256_hex(&bytes) != info.sha256.to_ascii_lowercase() {
        return Err(want.into());
    }
    let root = p.databases_dir(dev);
    let tmp = root.join(format!("{}.td3tmp", info.db_version));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(err)?;
    let res = extract_zip(&bytes, &tmp).and_then(|_| {
        if tmp.join("manifest.json").is_file() { Ok(()) } else { Err("The downloaded database is incomplete. It will try again next time.".into()) }
    });
    if let Err(e) = res {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    let dest = root.join(&info.db_version);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&tmp, &dest).map_err(err)?;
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
