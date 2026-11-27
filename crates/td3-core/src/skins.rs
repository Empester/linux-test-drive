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

/// Unpack into a temp dir, then move into `UserSkins/<folder>`. Returns the folder name.
/// A lone top-level folder in the archive names the skin; otherwise the archive's file name does.
pub fn install_archive(wt: &str, archive: &Path, tmp_root: &Path) -> Res<String> {
    let kind = sniff(archive)?;
    let tmp = tmp_root.join(format!("skin-{}", std::process::id()));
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
        let dest = base.join(&name);
        let _ = std::fs::remove_dir_all(&dest);
        if std::fs::rename(&src, &dest).is_err() {
            copy_dir(&src, &dest)?;
        }
        Ok(name)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res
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
    let ext = match resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("") {
        t if t.starts_with("image/png") => "png",
        t if t.starts_with("image/jpeg") => "jpg",
        t if t.starts_with("image/webp") => "webp",
        _ => return Err("Not a picture".into()),
    };
    let bytes = resp.body_mut().with_config().limit(MAX_PICTURE).read_to_vec().map_err(err)?;
    for e in ["png", "jpg", "jpeg", "webp"] {
        let _ = std::fs::remove_file(dir.join(format!("preview.{e}")));
    }
    std::fs::write(dir.join(format!("preview.{ext}")), bytes).map_err(err)
}

#[cfg(test)]
mod tests {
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
