//! Moves everything an earlier build wrote under the old `Ask3lad` name over to the Empester names, so
//! a player who already had the test drive set up keeps their missions and settings, and War Thunder
//! doesn't list the same test drive twice.
//!
//! * game files: `UserMissions/Ask3lad/ask3lad_*.blk`, `content/pkg_local/**/ask3lad*` (unit, weapon,
//!   sensor and flight-model files the missions include) and `levels/Ask3lad_Testdrive*`
//! * app data: the old `~/.local/share/com.ask3lad.testdrive3` folder, folded into the app's `data/`
use crate::fsx::resolve_ci;
use crate::{err, Paths, Res};
use std::path::{Path, PathBuf};

const OLD: &str = "ask3lad";
const NEW: &str = "empester";

/// Replace every `ask3lad` in a name, keeping its capitalisation (`Ask3lad` -> `Empester`).
pub fn rename_token(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let lower = s.to_ascii_lowercase();
    let mut i = 0;
    while let Some(at) = lower[i..].find(OLD) {
        let at = i + at;
        out.push_str(&s[i..at]);
        let seen = &s[at..at + OLD.len()];
        out.push_str(&if seen == "ASK3LAD" {
            NEW.to_ascii_uppercase()
        } else if seen.starts_with('A') {
            "Empester".to_string()
        } else {
            NEW.to_string()
        });
        i = at + OLD.len();
    }
    out.push_str(&s[i..]);
    out
}

/// The same rewrite the app's own mission text went through.
pub fn rename_text(s: &str) -> String {
    let s = s
        .replace("Ask3lad Test Drive 3.0", "Empester Test Drive 1.0 Linux")
        .replace("@Ask3lad on Discord with a Screenshot if you died LOL ", "Email mail@empester.com with a Screenshot if you died LOL ");
    // the promo comment in the ship template (watch the video / join the Discord / YouTube) becomes the contact line
    let s = drop_promo_comment(&s);
    // the promo line in `locDesc` (a YouTube membership appeal) is not carried over
    let mut out = String::with_capacity(s.len());
    for line in s.split_inclusive('\n') {
        if line.trim_start().starts_with("locDesc:t=\"If you like these Test Drives") {
            let indent = &line[..line.len() - line.trim_start().len()];
            let eol = &line[line.trim_end_matches(['\r', '\n']).len()..];
            out.push_str(&format!("{indent}locDesc:t=\"Empester Test Drive 1.0 Linux. Questions or bugs: mail@empester.com\"{eol}"));
        } else {
            out.push_str(line);
        }
    }
    rename_token(&out)
}

fn drop_promo_comment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut skipping = false;
    for line in s.split_inclusive('\n') {
        let l = line.trim_end_matches(['\r', '\n']);
        let promo = l.starts_with("//For more information watch the video")
            || l.starts_with("//If you like these Test Drives")
            || l.starts_with("//https://www.youtube.com/@Ask3lad");
        if promo {
            if !skipping {
                out.push_str("//Questions or bugs: mail@empester.com");
                out.push_str(&line[l.len()..]);
            }
            skipping = true;
        } else {
            skipping = false;
            out.push_str(line);
        }
    }
    out
}

/// Files the app wrote without the old name in them (`userVehicles/us_pt6.blk`) but with its promo text.
fn scrub_promo_files(wt: &Path) -> Vec<String> {
    let mut did = vec![];
    let Ok(root) = resolve_ci(wt, "content/pkg_local") else { return did };
    let mut files = vec![];
    walk(&root, &mut files);
    for f in files {
        let in_user_vehicles = f.parent().and_then(|p| p.file_name()).is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("userVehicles"));
        if !in_user_vehicles || !f.extension().is_some_and(|e| e.eq_ignore_ascii_case("blk")) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        if !text.contains("youtube.com/@Ask3lad") {
            continue;
        }
        let tmp = f.with_extension("td3tmp");
        if std::fs::write(&tmp, rename_text(&text)).and_then(|_| std::fs::rename(&tmp, &f)).is_ok() {
            did.push(f.strip_prefix(wt).unwrap_or(&f).to_string_lossy().into_owned());
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    did
}

fn has_old(name: &str) -> bool {
    name.to_ascii_lowercase().contains(OLD)
}

fn is_text(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l.ends_with(".blk") || l.ends_with(".txt")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = e.path();
        if e.file_type().is_ok_and(|t| t.is_symlink()) {
            continue; // an alias link made by `backup::sync_aliases`: its real folder is walked under its own name
        }
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn prune_empty(mut dir: PathBuf, stop: &Path) {
    while dir != stop && dir.starts_with(stop) && std::fs::remove_dir(&dir).is_ok() {
        if !dir.pop() {
            break;
        }
    }
}

/// Move one old game file to its Empester name. Never overwrites a file that is already there
/// (the old one is simply dropped then, the new one wins).
fn move_game_file(root: &Path, old: &Path) -> Res<Option<PathBuf>> {
    let rel = old.strip_prefix(root).map_err(err)?;
    let mut new = root.to_path_buf();
    for c in rel.components() {
        new.push(rename_token(&c.as_os_str().to_string_lossy()));
    }
    // `Weapons/` and `weapons/` may both exist on a case-sensitive disk: follow what is there
    let rel_new = new.strip_prefix(root).map_err(err)?.to_string_lossy().into_owned();
    let new = resolve_ci(root, &rel_new)?;
    if let Some(dir) = new.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    if new.exists() {
        std::fs::remove_file(old).map_err(err)?;
        return Ok(None);
    }
    let name = new.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if is_text(&name) {
        match std::fs::read(old).ok().and_then(|b| String::from_utf8(b).ok()) {
            Some(text) => {
                let tmp = new.with_extension("td3tmp");
                std::fs::write(&tmp, rename_text(&text)).and_then(|_| std::fs::rename(&tmp, &new)).map_err(|e| {
                    let _ = std::fs::remove_file(&tmp);
                    format!("Can't write {}: {e}", new.display())
                })?;
                std::fs::remove_file(old).map_err(err)?;
            }
            None => std::fs::rename(old, &new).map_err(err)?,
        }
    } else {
        std::fs::rename(old, &new).map_err(err)?;
    }
    Ok(Some(new))
}

/// Rename the test drive's files in a War Thunder folder. Returns what was moved (relative paths).
pub fn migrate_game_files(wt: &str) -> Vec<String> {
    let wt = Path::new(wt);
    let mut roots = vec![];
    for rel in ["UserMissions", "content/pkg_local"] {
        if let Ok(r) = resolve_ci(wt, rel) {
            if r.is_dir() {
                roots.push(r);
            }
        }
    }
    let mut did = vec![];
    for root in roots {
        let mut files = vec![];
        walk(&root, &mut files);
        files.retain(|f| f.strip_prefix(&root).is_ok_and(|r| r.components().any(|c| has_old(&c.as_os_str().to_string_lossy()))));
        files.sort();
        for f in files {
            let shown = f.strip_prefix(wt).unwrap_or(&f).to_string_lossy().into_owned();
            match move_game_file(&root, &f) {
                Ok(Some(_)) => did.push(shown),
                Ok(None) => did.push(format!("{shown} (already there)")),
                Err(e) => did.push(format!("{shown}: {e}")),
            }
            if let Some(dir) = f.parent() {
                prune_empty(dir.to_path_buf(), &root);
            }
        }
    }
    did.extend(scrub_promo_files(wt));
    did
}

// ---- the app's own data folder ----

/// Move `src` to `dst`. A folder that already exists at `dst` is merged (children that aren't there yet are
/// moved in); a file that already exists at `dst` stays where it is, so nothing at `dst` is ever overwritten.
fn merge_move(src: &Path, dst: &Path) -> Res<()> {
    if !dst.exists() {
        if std::fs::rename(src, dst).is_ok() {
            return Ok(());
        }
        // other filesystem: copy, then drop the original
        if src.is_dir() {
            std::fs::create_dir_all(dst).map_err(err)?;
        } else {
            std::fs::copy(src, dst).map_err(err)?;
            return std::fs::remove_file(src).map_err(err);
        }
    }
    if src.is_dir() && dst.is_dir() {
        for e in std::fs::read_dir(src).map_err(err)?.flatten() {
            merge_move(&e.path(), &dst.join(e.file_name()))?;
        }
        let _ = std::fs::remove_dir(src);
    }
    Ok(())
}

fn rebase_strings(v: &mut serde_json::Value, from: &str, to: &str) {
    match v {
        serde_json::Value::String(s) => {
            if let Some(rest) = s.strip_prefix(from) {
                *s = format!("{to}{rest}");
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| rebase_strings(x, from, to)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| rebase_strings(x, from, to)),
        _ => {}
    }
}

/// Settings that name the old theme (`"skin": "ask3lad"`) follow the rename.
pub fn rename_settings(p: &Paths) -> Res<bool> {
    if !p.settings_file().is_file() {
        return Ok(false);
    }
    fn walk(v: &mut serde_json::Value) -> bool {
        match v {
            serde_json::Value::String(s) if s.eq_ignore_ascii_case(OLD) => {
                *s = NEW.to_string();
                true
            }
            serde_json::Value::Array(a) => a.iter_mut().fold(false, |c, x| walk(x) || c),
            serde_json::Value::Object(o) => o.values_mut().fold(false, |c, x| walk(x) || c),
            _ => false,
        }
    }
    let mut s = crate::load_settings(p)?;
    let changed = walk(&mut s);
    if changed {
        crate::save_settings(p, &s)?;
    }
    Ok(changed)
}

/// Where earlier builds kept their data.
pub fn old_data_dirs() -> Vec<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    base.map(|b| vec![b.join("com.ask3lad.testdrive3")]).unwrap_or_default()
}

/// Fold an old data folder into `p.data_dir` (settings, backups, pictures, databases, background),
/// point the saved paths at the new place, and delete what is left (the old web-view cache).
pub fn migrate_data_dir(p: &Paths, old: &Path) -> Res<Vec<String>> {
    let mut did = vec![];
    if !old.is_dir() || old == p.data_dir || old.file_name().is_none_or(|n| n != "com.ask3lad.testdrive3") {
        return Ok(did);
    }
    std::fs::create_dir_all(&p.data_dir).map_err(err)?;
    for e in std::fs::read_dir(old).map_err(err)?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let keep = ["settings.json", "backups", "Assets", "databases", "databases-dev"].contains(&name.as_str()) || name.starts_with("__background");
        if keep {
            merge_move(&e.path(), &p.data_dir.join(&name))?;
            did.push(format!("moved {name}"));
        }
    }
    if p.settings_file().is_file() {
        if let Ok(mut s) = crate::load_settings(p) {
            rebase_strings(&mut s, &old.to_string_lossy(), &p.data_dir.to_string_lossy());
            crate::save_settings(p, &s)?;
        }
    }
    // what is left is the web view's cache, unless something couldn't be moved (a file that exists in both
    // places): then the old folder stays so nothing is lost
    let kept: Vec<String> = std::fs::read_dir(old)
        .map_err(err)?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| ["settings.json", "backups", "Assets", "databases", "databases-dev"].contains(&n.as_str()) || n.starts_with("__background"))
        .collect();
    if kept.is_empty() {
        std::fs::remove_dir_all(old).map_err(err)?;
        did.push(format!("removed {}", old.display()));
    } else {
        did.push(format!("kept {} ({} still has files the new folder already has)", old.display(), kept.join(", ")));
    }
    Ok(did)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_keeps_capitalisation() {
        assert_eq!(rename_token("Ask3lad_Testdrive_Air.bin"), "Empester_Testdrive_Air.bin");
        assert_eq!(rename_token("gameData/weapons/ask3lad/ask3lad_ground_gun.blk"), "gameData/weapons/empester/empester_ground_gun.blk");
        assert_eq!(rename_token("ASK3LAD"), "EMPESTER");
        assert_eq!(rename_token("nothing here"), "nothing here");
    }

    #[test]
    fn text_drops_the_promo_and_renames_the_product() {
        let t = "    locName:t=\"Ask3lad Test Drive 3.0 - Ground\"\r\n    locDesc:t=\"If you like these Test Drives and want to help out - https://www.youtube.com/@Ask3lad/join\"\r\n    campaign:t=\"Ask3lad\"\r\n    unit_class:t=\"ask3lad_ground_player\"\n";
        let r = rename_text(t);
        assert!(r.contains("locName:t=\"Empester Test Drive 1.0 Linux - Ground\"\r\n"), "{r}");
        assert!(r.contains("locDesc:t=\"Empester Test Drive 1.0 Linux. Questions or bugs: mail@empester.com\"\r\n"), "{r}");
        assert!(r.contains("campaign:t=\"Empester\"") && r.contains("unit_class:t=\"empester_ground_player\""));
        assert!(!r.to_ascii_lowercase().contains("ask3lad") && !r.contains("youtube"));
    }

    fn put(root: &Path, rel: &str, body: &str) {
        let f = root.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, body).unwrap();
    }

    #[test]
    fn game_files_move_to_the_new_names_keeping_their_content() {
        let wt = tempfile::tempdir().unwrap();
        let w = wt.path();
        put(w, "UserMissions/Ask3lad/ask3lad_testdrive.blk", "unit_class:t=\"ask3lad_ground_player\"\nlevel:t=\"levels/Ask3lad_Testdrive.bin\"");
        put(w, "content/pkg_local/gamedata/units/tankModels/ask3lad_ground_player.blk", "// Ask3lad Test Drive 3.0 player: us_pt6\ninclude \"gameData/weapons/ask3lad/ask3lad_ground_gun.blk\"");
        put(w, "content/pkg_local/gamedata/Weapons/ask3lad/ask3lad_light_0.blk", "a");
        put(w, "content/pkg_local/gamedata/weapons/ask3lad/ask3lad_ground_gun.blk", "g");
        put(w, "content/pkg_local/levels/Ask3lad_Testdrive.bin", "MAPBYTES");
        put(w, "content/pkg_local/levels/Ask3lad_Testdrive.blk", "x:t=\"levels\\Ask3lad_Testdrive_map.png\"");
        put(w, "content/pkg_local/gamedata/units/tankModels/userVehicles/us_pt6.blk", "not ours");
        put(w, "content/pkg_local/gamedata/units/ships/userVehicles/us_pt6.blk", "include \"x\"\n//For more information watch the video or join the Discord.\n//If you like these Test Drives and want to help out\n//https://www.youtube.com/@Ask3lad/join\n");
        let did = migrate_game_files(&w.to_string_lossy());
        assert_eq!(did.len(), 7, "{did:?}");
        assert_eq!(std::fs::read_to_string(w.join("content/pkg_local/gamedata/units/ships/userVehicles/us_pt6.blk")).unwrap(), "include \"x\"\n//Questions or bugs: mail@empester.com\n");
        let read = |r: &str| std::fs::read_to_string(w.join(r)).unwrap();
        assert_eq!(read("UserMissions/Empester/empester_testdrive.blk"), "unit_class:t=\"empester_ground_player\"\nlevel:t=\"levels/Empester_Testdrive.bin\"");
        assert_eq!(read("content/pkg_local/gamedata/units/tankModels/empester_ground_player.blk"), "// Empester Test Drive 1.0 Linux player: us_pt6\ninclude \"gameData/weapons/empester/empester_ground_gun.blk\"");
        assert_eq!(read("content/pkg_local/gamedata/Weapons/empester/empester_light_0.blk"), "a");
        assert_eq!(read("content/pkg_local/gamedata/weapons/empester/empester_ground_gun.blk"), "g");
        assert_eq!(read("content/pkg_local/levels/Empester_Testdrive.bin"), "MAPBYTES");
        assert_eq!(read("content/pkg_local/gamedata/units/tankModels/userVehicles/us_pt6.blk"), "not ours");
        // the old ones are gone, folders included
        assert!(!w.join("UserMissions/Ask3lad").exists() && !w.join("content/pkg_local/gamedata/Weapons/ask3lad").exists());
        assert!(!w.join("content/pkg_local/levels/Ask3lad_Testdrive.bin").exists());
        // a second run has nothing left to do
        assert!(migrate_game_files(&w.to_string_lossy()).is_empty());
    }

    #[test]
    fn an_existing_new_file_is_never_overwritten() {
        let wt = tempfile::tempdir().unwrap();
        let w = wt.path();
        put(w, "UserMissions/Ask3lad/ask3lad_testdrive.blk", "old");
        put(w, "UserMissions/Empester/empester_testdrive.blk", "new, edited by the user");
        migrate_game_files(&w.to_string_lossy());
        assert_eq!(std::fs::read_to_string(w.join("UserMissions/Empester/empester_testdrive.blk")).unwrap(), "new, edited by the user");
        assert!(!w.join("UserMissions/Ask3lad").exists());
    }

    #[test]
    fn old_data_folder_is_folded_in_and_paths_follow() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("com.ask3lad.testdrive3");
        let p = Paths { exe_dir: root.path().join("app"), data_dir: root.path().join("app/data") };
        put(&old, "Assets/previews/ground/a.png", "png");
        put(&old, "backups/x/backup.json", "{}");
        put(&old, "WebKitCache/junk", "junk");
        put(&old, "__background.png", "bg");
        let settings = serde_json::json!({"wtDir": "/games/wt", "previewsDir": old.join("Assets/previews").to_string_lossy(), "background": old.join("__background.png").to_string_lossy(), "lang": "en"});
        std::fs::write(old.join("settings.json"), settings.to_string()).unwrap();
        let did = migrate_data_dir(&p, &old).unwrap();
        assert!(did.iter().any(|d| d == "moved settings.json"), "{did:?}");
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(p.data_dir.join("Assets/previews/ground/a.png")).unwrap(), "png");
        assert!(p.data_dir.join("backups/x/backup.json").is_file() && !p.data_dir.join("WebKitCache").exists());
        let s = crate::load_settings(&p).unwrap();
        assert_eq!(s["previewsDir"], p.data_dir.join("Assets/previews").to_string_lossy().as_ref());
        assert_eq!(s["background"], p.data_dir.join("__background.png").to_string_lossy().as_ref());
        assert_eq!(s["wtDir"], "/games/wt");
    }

    #[test]
    fn the_old_theme_name_in_settings_follows_the_rename() {
        let root = tempfile::tempdir().unwrap();
        let p = Paths { exe_dir: root.path().join("app"), data_dir: root.path().join("data") };
        crate::save_settings(&p, &serde_json::json!({"skin": "ask3lad", "lang": "en", "wtDir": "/games/ask3lad-stuff"})).unwrap();
        assert!(rename_settings(&p).unwrap());
        let s = crate::load_settings(&p).unwrap();
        assert_eq!(s["skin"], "empester");
        assert_eq!(s["wtDir"], "/games/ask3lad-stuff", "only whole values are renamed");
        assert!(!rename_settings(&p).unwrap());
    }

    #[test]
    fn nothing_in_an_existing_data_folder_is_overwritten_or_lost() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("com.ask3lad.testdrive3");
        let p = Paths { exe_dir: root.path().join("app"), data_dir: root.path().join("app/data") };
        put(&old, "settings.json", "{\"lang\":\"old\"}");
        put(&old, "backups/2026-01-01/backup.json", "old backup");
        put(&old, "backups/shared/backup.json", "OLD");
        put(&old, "Assets/previews/ground/a.png", "old a");
        put(&p.data_dir, "settings.json", "{\"lang\":\"new\"}");
        put(&p.data_dir, "backups/shared/backup.json", "NEW");
        put(&p.data_dir, "Assets/previews/ground/b.png", "new b");
        let did = migrate_data_dir(&p, &old).unwrap();
        let read = |r: &str| std::fs::read_to_string(p.data_dir.join(r)).unwrap();
        assert_eq!(crate::load_settings(&p).unwrap()["lang"], "new");
        assert_eq!(read("backups/shared/backup.json"), "NEW");
        assert_eq!(read("backups/2026-01-01/backup.json"), "old backup", "folders merge");
        assert_eq!((read("Assets/previews/ground/a.png"), read("Assets/previews/ground/b.png")), ("old a".into(), "new b".into()));
        // the clashing files stay in the old folder, which is therefore kept
        assert!(old.join("settings.json").is_file() && old.join("backups/shared/backup.json").is_file(), "{did:?}");
        assert!(did.iter().any(|d| d.starts_with("kept ")), "{did:?}");
    }

    #[test]
    fn a_folder_with_another_name_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        let other = root.path().join("my-documents");
        std::fs::create_dir_all(&other).unwrap();
        let p = Paths { exe_dir: root.path().join("app"), data_dir: root.path().join("app/data") };
        assert!(migrate_data_dir(&p, &other).unwrap().is_empty());
        assert!(other.exists());
    }
}
