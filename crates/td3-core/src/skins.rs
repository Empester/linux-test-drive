//! War Thunder user skins: `<WT>/UserSkins/<folder>/…`. Installs downloaded archives
//! (zip / 7z / RAR), saves the post's preview picture beside the skin and lists skins per vehicle.
//! Layout inference: a skin folder applies to a vehicle when it holds `<vehicle id>.blk`
//! (the `replace_tex` / `set_tex` text the Skin card shows); the preview is `preview.<ext>`.
use crate::fsx::resolve_ci;
use crate::{err, Res};
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_PICTURE: u64 = 20 << 20;

#[derive(Serialize, Debug, PartialEq)]
pub struct Skin {
    pub folder: String,
    pub text: String,
    pub pic: Option<String>,
}

pub fn skins_dir(wt: &str) -> Res<PathBuf> {
    resolve_ci(Path::new(wt), "UserSkins")
}

/// Folder names currently in UserSkins (handed to the Skin Browser page).
pub fn folders(wt: &str) -> Vec<String> {
    let Ok(d) = skins_dir(wt) else { return vec![] };
    let mut v: Vec<String> = std::fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with(".td3"))
        .collect();
    v.sort();
    v
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

pub fn list_skins(wt: &str, id: &str) -> Res<Vec<Skin>> {
    if !valid_id(id) {
        return Err(format!("Bad vehicle id {id}"));
    }
    let base = skins_dir(wt)?;
    let mut out = vec![];
    for folder in folders(wt) {
        let dir = base.join(&folder);
        let Ok(blk) = resolve_ci(&dir, &format!("{id}.blk")) else { continue };
        let Ok(text) = std::fs::read_to_string(&blk) else { continue };
        let pic = ["png", "jpg", "jpeg", "webp"]
            .iter()
            .map(|e| dir.join(format!("preview.{e}")))
            .find(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned());
        out.push(Skin { folder, text, pic });
    }
    Ok(out)
}

fn clean_name(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ' | '(' | ')') { c } else { '_' }).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { "skin".into() } else { n }
}

enum Kind {
    Zip,
    SevenZ,
    Rar,
}

fn sniff(path: &Path) -> Res<Kind> {
    let mut head = [0u8; 8];
    let n = std::fs::File::open(path).and_then(|mut f| f.read(&mut head)).map_err(err)?;
    let h = &head[..n];
    if h.starts_with(b"PK\x03\x04") || h.starts_with(b"PK\x05\x06") {
        Ok(Kind::Zip)
    } else if h.starts_with(b"7z\xBC\xAF\x27\x1C") {
        Ok(Kind::SevenZ)
    } else if h.starts_with(b"Rar!") {
        Ok(Kind::Rar)
    } else {
        Err("This Is Not a Zip, 7z or RAR".into())
    }
}

fn unrar(path: &Path, dest: &Path) -> Result<(), unrar::error::UnrarError> {
    let mut ar = unrar::Archive::new(path).open_for_processing()?;
    while let Some(h) = ar.read_header()? {
        let name = h.entry().filename.clone();
        let bad = name.is_absolute() || name.components().any(|c| matches!(c, std::path::Component::ParentDir));
        ar = if h.entry().is_file() && !bad { h.extract_with_base(dest)? } else { h.skip()? };
    }
    Ok(())
}

fn work_dir(dir: &Path, tag: &str) -> PathBuf {
    dir.join(format!(".td3{}-{tag}", std::process::id()))
}

fn install_tag() -> String {
    // one folder per install: two skins finishing together must not unpack into each other
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed).to_string()
}

/// Unpack into a temp dir, then move into `UserSkins/<folder>`. Returns the folder name.
/// A lone top-level folder in the archive names the skin; otherwise the archive's file name does.
pub fn install_archive(wt: &str, archive: &Path, tmp_root: &Path) -> Res<String> {
    install_archive_with(wt, archive, tmp_root, commit_dir)
}

fn install_archive_with(wt: &str, archive: &Path, tmp_root: &Path, commit: impl Fn(&Path, &Path, &Path) -> Res<()>) -> Res<String> {
    let kind = sniff(archive)?;
    let tag = install_tag();
    let tmp = work_dir(tmp_root, &tag);
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(err)?;
    let res = (|| -> Res<String> {
        match kind {
            Kind::Zip => {
                let f = std::fs::File::open(archive).map_err(err)?;
                let mut z = zip::ZipArchive::new(f).map_err(|_| "This Is Not a Zip, 7z or RAR".to_string())?;
                z.extract(&tmp).map_err(|e| format!("This zip could not be opened: {e}"))?;
            }
            Kind::SevenZ => sevenz_rust2::decompress_file(archive, &tmp).map_err(|_| "This 7z Could Not Be Opened".to_string())?,
            Kind::Rar => unrar(archive, &tmp).map_err(|_| "This RAR Could Not Be Opened".to_string())?,
        }
        let mut top: Vec<PathBuf> = std::fs::read_dir(&tmp).map_err(err)?.flatten().map(|e| e.path()).collect();
        if top.is_empty() {
            return Err("This Is Not a Skin".into());
        }
        let (src, name) = if top.len() == 1 && top[0].is_dir() {
            let p = top.remove(0);
            let n = p.file_name().unwrap().to_string_lossy().into_owned();
            (p, n)
        } else {
            (tmp.clone(), archive.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())
        };
        let base = skins_dir(wt)?;
        std::fs::create_dir_all(&base).map_err(err)?;
        let name = clean_name(&name);
        let staging = base.join(format!(".td3{}-{tag}", std::process::id()));
        let old = base.join(format!(".td3old{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&staging);
        stage_dir(&src, &staging)?;
        if let Err(e) = commit(&staging, &base.join(&name), &old) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
        Ok(name)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res
}

fn stage_dir(src: &Path, staging: &Path) -> Res<()> {
    if std::fs::rename(src, staging).is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(staging);
    let r = copy_dir(src, staging);
    if r.is_err() {
        let _ = std::fs::remove_dir_all(staging);
    }
    r
}

fn free_aside(preferred: &Path) -> Res<PathBuf> {
    let name = preferred.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for n in 0..1000 {
        let cand = if n == 0 { preferred.to_path_buf() } else { preferred.with_file_name(format!("{name}.{n}")) };
        if std::fs::symlink_metadata(&cand).is_err() {
            return Ok(cand);
        }
    }
    Err(format!("There is no free place in {} to set the old skin folder aside.", preferred.display()))
}

fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}

fn commit_dir(staging: &Path, dest: &Path, old: &Path) -> Res<()> {
    commit_dir_with(staging, dest, old, move_dir)
}

fn commit_dir_with(staging: &Path, dest: &Path, old: &Path, mv: impl Fn(&Path, &Path) -> std::io::Result<()>) -> Res<()> {
    let mut aside: Option<PathBuf> = None;
    if dest.exists() {
        let free = match free_aside(old) {
            Ok(p) => p,
            Err(e) => {
                let _ = std::fs::remove_dir_all(staging);
                return Err(e);
            }
        };
        mv(dest, &free).map_err(|e| {
            let _ = std::fs::remove_dir_all(staging);
            format!("Couldn't replace the old skin folder: {e}")
        })?;
        aside = Some(free);
    }
    if let Err(e) = mv(staging, dest) {
        let _ = std::fs::remove_dir_all(staging);
        return Err(match &aside {
            None => format!("Couldn't install the skin: {e}. Nothing was written."),
            Some(free) if mv(free, dest).is_ok() => {
                format!("Couldn't install the skin: {e}. The skin you had was kept.")
            }
            Some(free) => format!(
                "Couldn't install the skin: {e}. The skin you had could not be put back; it is still in {}.",
                free.display()
            ),
        });
    }
    if let Some(free) = aside {
        let _ = std::fs::remove_dir_all(&free);
    }
    Ok(())
}

fn copy_dir(src: &Path, dst: &Path) -> Res<()> {
    std::fs::create_dir_all(dst).map_err(err)?;
    for e in std::fs::read_dir(src).map_err(err)?.flatten() {
        let to = dst.join(e.file_name());
        if e.path().is_dir() { copy_dir(&e.path(), &to)? } else { std::fs::copy(e.path(), &to).map_err(err)?; }
    }
    Ok(())
}

/// Only War Thunder Live's own https hosts may supply the preview picture.
const MAX_SKIN: u64 = 3 << 30;

/// File name of a skin download: the server's `Content-Disposition` name if it sends one, otherwise the
/// last part of the final address (`Esport+F-14D+Piranha.zip` -> `Esport F-14D Piranha.zip`).
fn archive_name(disposition: &str, final_path: &str) -> String {
    let from_header = disposition.split(';').filter_map(|p| p.trim().strip_prefix("filename=")).next().map(|v| v.trim().trim_matches('"').to_string());
    let raw = from_header.unwrap_or_else(|| final_path.rsplit('/').find(|x| !x.is_empty()).unwrap_or("").to_string());
    let decoded = percent_encoding::percent_decode_str(&raw.replace('+', " ")).decode_utf8_lossy().into_owned();
    let n = clean_name(decoded.rsplit(['/', '\\']).next().unwrap_or(""));
    if n == "skin" || !n.contains('.') { format!("{n}.zip") } else { n }
}

/// Downloads a skin archive from War Thunder Live into `dir` with real progress: `progress(bytes so far,
/// total or 0, file name)`. `cookie` carries the Skin Browser's own sign-in, so skins that need a login work too.
/// Returns the path of the saved file (its name comes from the site).
pub fn fetch_archive(url: &str, dir: &Path, cookie: &str, progress: &dyn Fn(u64, u64, &str)) -> Res<PathBuf> {
    if !picture_url_ok(url) {
        return Err("Not a War Thunder Live link".into());
    }
    let mut req = ureq::get(url).header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) empester-test-drive-linux").header("Referer", "https://live.warthunder.com/");
    if !cookie.is_empty() {
        req = req.header("Cookie", cookie);
    }
    let mut resp = req.call().map_err(|e| match e {
        ureq::Error::StatusCode(401 | 403) => "The site wants you to log in first (Show Full Site)".to_string(),
        ureq::Error::StatusCode(404) => "The site no longer has this skin".to_string(),
        ureq::Error::StatusCode(c) => format!("The site answered with error {c}"),
        e => format!("Could not reach the site: {e}"),
    })?;
    // the final address may have moved to the file host: stay on War Thunder's own hosts
    use ureq::ResponseExt;
    let last = resp.get_uri().to_string();
    if !picture_url_ok(&last) {
        return Err("The download was sent somewhere that is not War Thunder Live".into());
    }
    let disp = resp.headers().get("content-disposition").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let name = archive_name(&disp, resp.get_uri().path());
    let total = resp.body().content_length().unwrap_or(0);
    std::fs::create_dir_all(dir).map_err(err)?;
    let dest = dir.join(&name);
    let mut f = std::io::BufWriter::new(std::fs::File::create(&dest).map_err(err)?);
    let mut r = resp.body_mut().with_config().limit(MAX_SKIN).reader();
    let mut buf = vec![0u8; 128 * 1024];
    let mut done = 0u64;
    progress(0, total, &name);
    loop {
        let n = r.read(&mut buf).map_err(|e| format!("The download stopped: {e}"))?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut f, &buf[..n]).map_err(err)?;
        done += n as u64;
        progress(done, total, &name);
    }
    std::io::Write::flush(&mut f).map_err(err)?;
    if total > 0 && done < total {
        return Err("The download stopped early".into());
    }
    Ok(dest)
}

pub fn picture_url_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").split('@').next_back().unwrap_or("");
    let host = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    ["warthunder.com", "gaijin.net"].iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

pub fn save_picture(wt: &str, folder: &str, url: &str) -> Res<()> {
    if folder.contains(['/', '\\']) || folder.contains("..") || folder.is_empty() {
        return Err("No such skin folder".into());
    }
    let dir = skins_dir(wt)?.join(folder);
    if !dir.is_dir() {
        return Err("No such skin folder".into());
    }
    if !picture_url_ok(url) {
        return Err("Not a War Thunder Live picture".into());
    }
    let mut resp = ureq::get(url).header("User-Agent", "empester-test-drive-linux").call().map_err(err)?;
    let bytes = resp.body_mut().with_config().limit(MAX_PICTURE).read_to_vec().map_err(err)?;
    // the file's own first bytes decide (the site labels its pictures `image/jpg`, which is no real type)
    let ext = if bytes.starts_with(b"\x89PNG") {
        "png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        return Err("Not a picture".into());
    };
    for e in ["png", "jpg", "jpeg", "webp"] {
        let _ = std::fs::remove_file(dir.join(format!("preview.{e}")));
    }
    std::fs::write(dir.join(format!("preview.{ext}")), bytes).map_err(err)
}

#[cfg(test)]
mod tests {
    #[test]
    fn archive_names() {
        assert_eq!(archive_name("", "/uploads/51/43/Esport+F-14D+Piranha.zip"), "Esport F-14D Piranha.zip");
        assert_eq!(archive_name("attachment; filename=\"My Skin.7z\"", "/dl/abc/"), "My Skin.7z");
        assert_eq!(archive_name("", "/dl/abcdef/"), "abcdef.zip");
        assert_eq!(archive_name("", "/x/%D0%9A%D0%B0%D0%BC%D1%83%D1%84%D0%BB%D1%8F%D0%B6.rar"), "Камуфляж.rar");
        assert_eq!(archive_name("attachment; filename=\"..\\..\\evil.zip\"", "/"), "evil.zip");
    }

    use super::*;
    use std::io::Write;

    fn zip_bytes(files: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = vec![];
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
        for (n, c) in files {
            w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(c.as_bytes()).unwrap();
        }
        w.finish().unwrap();
        buf
    }

    #[test]
    fn install_flattens_single_folder_and_lists_per_vehicle() {
        let d = tempfile::tempdir().unwrap();
        let wt = d.path().join("War Thunder");
        std::fs::create_dir_all(&wt).unwrap();
        let a = d.path().join("dl.zip");
        std::fs::write(&a, zip_bytes(&[("T90M Camo/t_90m.blk", "name:t=\"user\""), ("T90M Camo/x.dds", "d")])).unwrap();
        let f = install_archive(wt.to_str().unwrap(), &a, d.path()).unwrap();
        assert_eq!(f, "T90M Camo");
        let l = list_skins(wt.to_str().unwrap(), "t_90m").unwrap();
        assert_eq!(l, vec![Skin { folder: "T90M Camo".into(), text: "name:t=\"user\"".into(), pic: None }]);
        assert!(list_skins(wt.to_str().unwrap(), "other").unwrap().is_empty());
        assert_eq!(folders(wt.to_str().unwrap()), vec!["T90M Camo"]);
    }

    #[test]
    fn loose_files_use_archive_name_and_junk_is_rejected() {
        let d = tempfile::tempdir().unwrap();
        let wt = d.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        let a = d.path().join("My Skin.zip");
        std::fs::write(&a, zip_bytes(&[("a.dds", "d"), ("b.dds", "d")])).unwrap();
        assert_eq!(install_archive(wt.to_str().unwrap(), &a, d.path()).unwrap(), "My Skin");
        let j = d.path().join("junk.zip");
        std::fs::write(&j, b"<html>not an archive").unwrap();
        assert_eq!(install_archive(wt.to_str().unwrap(), &j, d.path()).unwrap_err(), "This Is Not a Zip, 7z or RAR");
    }

    fn wt_dir(d: &tempfile::TempDir) -> PathBuf {
        let wt = d.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        wt
    }

    #[test]
    fn failed_reinstall_keeps_the_original_skin() {
        let d = tempfile::tempdir().unwrap();
        let wt = wt_dir(&d);
        let base = wt.join("UserSkins");
        std::fs::create_dir_all(base.join("My Skin")).unwrap();
        std::fs::write(base.join("My Skin/t_90m.blk"), "original").unwrap();
        std::fs::write(base.join("My Skin/original.dds"), "orig dds").unwrap();
        let a = d.path().join("new.zip");
        std::fs::write(&a, zip_bytes(&[("My Skin/t_90m.blk", "replacement")])).unwrap();
        let e = install_archive_with(wt.to_str().unwrap(), &a, d.path(), |staging, dest, _old| {
            assert_eq!(std::fs::read_to_string(staging.join("t_90m.blk")).unwrap(), "replacement");
            assert_eq!(std::fs::read_to_string(dest.join("t_90m.blk")).unwrap(), "original");
            Err("simulated commit failure".to_string())
        })
        .unwrap_err();
        assert!(e.contains("simulated commit failure"), "{e}");
        assert_eq!(std::fs::read_to_string(base.join("My Skin/t_90m.blk")).unwrap(), "original");
        assert_eq!(std::fs::read_to_string(base.join("My Skin/original.dds")).unwrap(), "orig dds");
        assert_eq!(folders(wt.to_str().unwrap()), vec!["My Skin"], "no partial or leftover folder");
    }

    #[test]
    fn commit_restores_the_old_skin_when_the_move_fails() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("UserSkins");
        let dest = base.join("Skin");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("a.dds"), "old").unwrap();
        let old = base.join(".old");
        let staging = base.join(".stage");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("a.dds"), "new").unwrap();
        let e = commit_dir_with(&staging, &dest, &old, |from, to| {
            if from == staging { Err(std::io::Error::other("simulated commit failure")) } else { std::fs::rename(from, to) }
        })
        .unwrap_err();
        assert!(e.contains("simulated commit failure") && e.contains("The skin you had was kept"), "{e}");
        assert_eq!(std::fs::read_to_string(dest.join("a.dds")).unwrap(), "old", "the installed skin is back");
        assert!(!old.exists() && !staging.exists(), "the restored folder is the destination again");

        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("a.dds"), "new").unwrap();
        commit_dir(&staging, &dest, &old).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("a.dds")).unwrap(), "new");
        assert!(!old.exists() && !staging.exists(), "nothing left behind");
    }

    #[test]
    fn commit_never_deletes_a_pre_existing_old_path() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("UserSkins");
        let dest = base.join("Skin");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("a.dds"), "old").unwrap();
        let old = base.join(".td3old");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("a.dds"), "last good").unwrap();

        let staging = base.join(".stage");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("a.dds"), "new").unwrap();
        commit_dir(&staging, &dest, &old).unwrap();

        assert_eq!(std::fs::read_to_string(dest.join("a.dds")).unwrap(), "new", "the new skin is installed");
        assert_eq!(std::fs::read_to_string(old.join("a.dds")).unwrap(), "last good", "the stale recovery copy is untouched");
        assert!(!staging.exists());
        assert!(!old.with_file_name(".td3old.1").exists(), "this install's own aside copy is cleaned up");

        let staging = base.join(".stage");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("a.dds"), "newer").unwrap();
        std::fs::write(old.with_file_name(".td3old.1"), b"in the way").unwrap();
        commit_dir(&staging, &dest, &old).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("a.dds")).unwrap(), "newer");
        assert_eq!(std::fs::read_to_string(old.join("a.dds")).unwrap(), "last good");
        assert_eq!(std::fs::read(old.with_file_name(".td3old.1")).unwrap(), b"in the way");
    }

    #[test]
    fn failed_restore_reports_the_recovery_path_and_keeps_it() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("UserSkins");
        let dest = base.join("Skin");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("a.dds"), "old").unwrap();
        let old = base.join(".td3old");
        let staging = base.join(".stage");
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("a.dds"), "new").unwrap();

        let e = commit_dir_with(&staging, &dest, &old, |from, to| {
            if from == dest {
                std::fs::rename(from, to)
            } else {
                Err(std::io::Error::other("simulated move failure"))
            }
        })
        .unwrap_err();
        assert!(e.contains("simulated move failure"), "{e}");
        assert!(e.contains(&old.display().to_string()), "the error names the recovery path: {e}");
        assert!(e.contains("could not be put back"), "{e}");
        assert!(!e.contains("was kept"), "the old skin is not claimed to be at the destination: {e}");
        assert!(!e.contains("Nothing was written"), "the old skin did leave its place: {e}");
        assert!(!dest.exists(), "the destination is empty, not silently holding the old skin");
        assert_eq!(std::fs::read_to_string(old.join("a.dds")).unwrap(), "old", "the recovery copy survives");
        assert!(!staging.exists(), "only the new staging tree was cleaned up");
    }

    #[test]
    fn injected_commit_failure_cleans_only_the_staging_tree() {
        let d = tempfile::tempdir().unwrap();
        let wt = wt_dir(&d);
        let base = wt.join("UserSkins");
        std::fs::create_dir_all(base.join("My Skin")).unwrap();
        std::fs::write(base.join("My Skin/t_90m.blk"), "original").unwrap();
        let a = d.path().join("new.zip");
        std::fs::write(&a, zip_bytes(&[("My Skin/t_90m.blk", "replacement")])).unwrap();
        let recovery = std::cell::RefCell::new(PathBuf::new());
        let e = install_archive_with(wt.to_str().unwrap(), &a, d.path(), |_staging, _dest, old| {
            std::fs::create_dir_all(old).unwrap();
            std::fs::write(old.join("t_90m.blk"), "last good").unwrap();
            *recovery.borrow_mut() = old.to_path_buf();
            Err("simulated commit failure".to_string())
        })
        .unwrap_err();
        assert!(e.contains("simulated commit failure"), "{e}");
        assert_eq!(std::fs::read_to_string(base.join("My Skin/t_90m.blk")).unwrap(), "original");
        let recovery = recovery.into_inner();
        assert_eq!(std::fs::read_to_string(recovery.join("t_90m.blk")).unwrap(), "last good", "the recovery copy is not cleaned up");
        let names: Vec<String> = std::fs::read_dir(&base).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        let staging: Vec<&String> = names.iter().filter(|n| n.starts_with(".td3") && !n.starts_with(".td3old")).collect();
        assert!(staging.is_empty(), "no staging tree is left beside the skin: {names:?}");
    }

    #[test]
    fn reinstall_replaces_the_skin_and_leaves_nothing_behind() {
        let d = tempfile::tempdir().unwrap();
        let wt = wt_dir(&d);
        let a = d.path().join("one.zip");
        std::fs::write(&a, zip_bytes(&[("My Skin/t_90m.blk", "first"), ("My Skin/gone.dds", "x")])).unwrap();
        assert_eq!(install_archive(wt.to_str().unwrap(), &a, d.path()).unwrap(), "My Skin");
        let b = d.path().join("two.zip");
        std::fs::write(&b, zip_bytes(&[("My Skin/t_90m.blk", "second")])).unwrap();
        assert_eq!(install_archive(wt.to_str().unwrap(), &b, d.path()).unwrap(), "My Skin");
        let dir = wt.join("UserSkins/My Skin");
        assert_eq!(std::fs::read_to_string(dir.join("t_90m.blk")).unwrap(), "second");
        assert!(!dir.join("gone.dds").exists(), "the old copy is gone after a successful install");
        assert_eq!(folders(wt.to_str().unwrap()), vec!["My Skin"]);
    }

    #[test]
    fn folders_skips_internal_td3_staging_and_recovery_dirs() {
        let d = tempfile::tempdir().unwrap();
        let wt = wt_dir(&d);
        let base = wt.join("UserSkins");
        for n in ["My Skin", ".td3-42-7", ".td3old1234-7", ".hidden"] {
            std::fs::create_dir_all(base.join(n)).unwrap();
        }
        std::fs::write(base.join("My Skin/t_90m.blk"), "x").unwrap();
        assert_eq!(folders(wt.to_str().unwrap()), vec![".hidden", "My Skin"]);
        let listed: Vec<Skin> = list_skins(wt.to_str().unwrap(), "t_90m").unwrap();
        assert_eq!(listed, vec![Skin { folder: "My Skin".into(), text: "x".into(), pic: None }]);
    }

    #[test]
    fn picture_hosts() {
        assert!(picture_url_ok("https://live.warthunder.com/x.png"));
        assert!(picture_url_ok("https://warthunder.com/a"));
        for bad in ["http://live.warthunder.com/x", "https://evilwarthunder.com/x", "https://warthunder.com.evil.io/x", "https://user@evil.io/warthunder.com", "file:///etc/passwd"] {
            assert!(!picture_url_ok(bad), "{bad}");
        }
    }

    #[test]
    fn seven_zip_installs() {
        if std::process::Command::new("7z").arg("--help").output().is_err() {
            return; // no 7z on this machine
        }
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src/Cool Skin");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("t_90m.blk"), "x").unwrap();
        let a = d.path().join("s.7z");
        assert!(std::process::Command::new("7z").current_dir(d.path().join("src")).args(["a", a.to_str().unwrap(), "Cool Skin"]).output().unwrap().status.success());
        let wt = d.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        assert_eq!(install_archive(wt.to_str().unwrap(), &a, d.path()).unwrap(), "Cool Skin");
        assert!(wt.join("UserSkins/Cool Skin/t_90m.blk").is_file());
    }
}
