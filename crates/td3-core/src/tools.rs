//! The "Tools" dialog's backend: starting the game, managing installed skins, settings profiles,
//! noticing a game update, moving settings between machines and the bug-report bundle.
use crate::backup::{self, canon};
use crate::fsx::{resolve_ci, sha256_hex};
use crate::{err, Paths, Res};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- starting the game

/// Starts War Thunder's launcher (or the game itself) detached from this app, so closing the app never closes it.
pub fn launch_game(wt: &str) -> Res<String> {
    let root = Path::new(wt);
    for rel in ["launcher", "linux64/aces", "aces"] {
        let Ok(p) = resolve_ci(root, rel) else { continue };
        if p.is_file() {
            use std::os::unix::process::CommandExt;
            let mut c = std::process::Command::new(&p);
            c.current_dir(root).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            unsafe {
                c.pre_exec(|| {
                    libc::setsid();
                    Ok(())
                });
            }
            c.spawn().map_err(|e| format!("Couldn't start {}: {e}", p.display()))?;
            return Ok(rel.to_string());
        }
    }
    Err("No launcher found in the War Thunder folder.".into())
}

// ---------------------------------------------------------------- skins

#[derive(Serialize, Debug, PartialEq)]
pub struct SkinInfo {
    pub folder: String,
    pub mb: f64,
    pub files: usize,
    pub pic: Option<String>,
    pub enabled: bool,
}

fn dir_stats(d: &Path) -> (u64, usize) {
    let (mut bytes, mut n) = (0, 0);
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let Ok(m) = e.path().symlink_metadata() else { continue };
        if m.is_dir() {
            let (b, c) = dir_stats(&e.path());
            bytes += b;
            n += c;
        } else if m.is_file() {
            bytes += m.len();
            n += 1;
        }
    }
    (bytes, n)
}

fn disabled_dir(wt: &str) -> PathBuf {
    Path::new(wt).join("UserSkins_disabled")
}

fn valid_folder(f: &str) -> bool {
    !f.is_empty() && !f.starts_with('.') && !f.contains(['/', '\\']) && f != ".."
}

fn skin_infos(base: &Path, enabled: bool, out: &mut Vec<SkinInfo>) {
    for e in std::fs::read_dir(base).into_iter().flatten().flatten() {
        if !e.path().is_dir() {
            continue;
        }
        let (bytes, files) = dir_stats(&e.path());
        let pic = std::fs::read_dir(e.path()).ok().and_then(|rd| {
            rd.flatten().map(|f| f.path()).find(|p| {
                let n = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                let x = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                n == "preview" && ["png", "jpg", "jpeg", "webp"].contains(&x.as_str())
            })
        });
        out.push(SkinInfo { folder: e.file_name().to_string_lossy().into_owned(), mb: (bytes as f64 / 1_048_576.0 * 10.0).round() / 10.0, files, pic: pic.map(|p| p.to_string_lossy().into_owned()), enabled });
    }
}

pub fn skins_overview(wt: &str) -> Res<Vec<SkinInfo>> {
    let mut v = vec![];
    if let Ok(d) = crate::skins::skins_dir(wt) {
        skin_infos(&d, true, &mut v);
    }
    skin_infos(&disabled_dir(wt), false, &mut v);
    v.sort_by(|a, b| a.folder.to_lowercase().cmp(&b.folder.to_lowercase()));
    Ok(v)
}

/// A switched-off skin sits in `UserSkins_disabled` next to `UserSkins`, where the game does not look.
pub fn skin_enable(wt: &str, folder: &str, enable: bool) -> Res<()> {
    if !valid_folder(folder) {
        return Err(format!("Bad skin folder {folder}"));
    }
    let on = crate::skins::skins_dir(wt)?;
    let off = disabled_dir(wt);
    let (from, to) = if enable { (off.join(folder), on.join(folder)) } else { (on.join(folder), off.join(folder)) };
    if !from.is_dir() {
        return Err(format!("{folder} is not there."));
    }
    if to.exists() {
        return Err(format!("A skin called {folder} is already in the other place."));
    }
    std::fs::create_dir_all(to.parent().unwrap()).map_err(err)?;
    std::fs::rename(&from, &to).map_err(|e| format!("Couldn't move {folder}: {e}"))?;
    backup::sync_aliases(wt);
    Ok(())
}

pub fn skin_delete(wt: &str, folder: &str) -> Res<()> {
    if !valid_folder(folder) {
        return Err(format!("Bad skin folder {folder}"));
    }
    for base in [crate::skins::skins_dir(wt)?, disabled_dir(wt)] {
        let d = base.join(folder);
        if d.is_dir() && !d.is_symlink() {
            std::fs::remove_dir_all(&d).map_err(|e| format!("Couldn't delete {folder}: {e}"))?;
            backup::sync_aliases(wt);
            return Ok(());
        }
    }
    Err(format!("{folder} is not there."))
}

/// Windows-style skin paths and folder-case mismatches fixed in every installed skin; returns how many files changed.
pub fn skins_repair(wt: &str) -> usize {
    let n = backup::fix_skin_paths(wt);
    backup::sync_aliases(wt);
    n
}

// ---------------------------------------------------------------- settings profiles, export, import

/// Settings that describe this machine, never carried to another profile or computer.
const MACHINE_KEYS: [&str; 5] = ["wtDir", "devDir", "previewsDir", "backend", "applyLog"];

fn profile_name(name: &str) -> Res<String> {
    let n: String = name.trim().chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).take(40).collect();
    if n.trim().is_empty() { Err("Give the profile a name.".into()) } else { Ok(n.trim().to_string()) }
}

fn profiles_dir(p: &Paths) -> PathBuf {
    p.data_dir.join("profiles")
}

fn portable(settings: &Value) -> Value {
    let mut v = settings.clone();
    if let Some(o) = v.as_object_mut() {
        MACHINE_KEYS.iter().for_each(|k| {
            o.remove(*k);
        });
    }
    v
}

pub fn profiles_list(p: &Paths) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(profiles_dir(p))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json").map(str::to_owned))
        .collect();
    v.sort_by_key(|s| s.to_lowercase());
    v
}

pub fn profile_save(p: &Paths, name: &str) -> Res<String> {
    let n = profile_name(name)?;
    std::fs::create_dir_all(profiles_dir(p)).map_err(err)?;
    let body = serde_json::to_vec_pretty(&portable(&crate::load_settings(p)?)).map_err(err)?;
    std::fs::write(profiles_dir(p).join(format!("{n}.json")), body).map_err(err)?;
    Ok(n)
}

pub fn profile_apply(p: &Paths, name: &str) -> Res<()> {
    let n = profile_name(name)?;
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(profiles_dir(p).join(format!("{n}.json"))).map_err(|_| format!("No profile called {n}."))?).map_err(err)?;
    merge_settings(p, &saved)
}

pub fn profile_delete(p: &Paths, name: &str) -> Res<()> {
    let n = profile_name(name)?;
    std::fs::remove_file(profiles_dir(p).join(format!("{n}.json"))).map_err(|e| format!("Couldn't delete {n}: {e}"))
}

fn merge_settings(p: &Paths, incoming: &Value) -> Res<()> {
    let mut cur = crate::load_settings(p)?;
    let (Some(c), Some(i)) = (cur.as_object_mut(), portable(incoming).as_object().cloned()) else { return Err("Not a settings file.".into()) };
    for (k, v) in i {
        c.insert(k, v);
    }
    crate::save_settings(p, &cur)
}

/// One file with the settings and all profiles, to move to another machine.
pub fn export_all(p: &Paths) -> Res<PathBuf> {
    let mut profiles = serde_json::Map::new();
    for n in profiles_list(p) {
        if let Ok(t) = std::fs::read_to_string(profiles_dir(p).join(format!("{n}.json"))) {
            if let Ok(v) = serde_json::from_str::<Value>(&t) {
                profiles.insert(n, v);
            }
        }
    }
    let dir = p.data_dir.join("exports");
    std::fs::create_dir_all(&dir).map_err(err)?;
    let file = dir.join(format!("empester-settings-{}.json", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")));
    let body = json!({ "kind": "empester-test-drive-export", "version": 1, "settings": portable(&crate::load_settings(p)?), "profiles": profiles });
    std::fs::write(&file, serde_json::to_vec_pretty(&body).map_err(err)?).map_err(err)?;
    Ok(file)
}

/// Returns how many profiles came in. The settings overwrite the current ones except machine-specific ones.
pub fn import_all(p: &Paths, file: &Path) -> Res<usize> {
    if std::fs::metadata(file).map(|m| m.len()).unwrap_or(0) > 5 << 20 {
        return Err("That file is too big to be a settings export.".into());
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).map_err(err)?).map_err(|_| "That is not a settings export.".to_string())?;
    if v["kind"] != "empester-test-drive-export" {
        return Err("That is not an Empester Test Drive settings export.".into());
    }
    merge_settings(p, &v["settings"])?;
    let mut n = 0;
    if let Some(o) = v["profiles"].as_object() {
        std::fs::create_dir_all(profiles_dir(p)).map_err(err)?;
        for (name, body) in o {
            if let Ok(name) = profile_name(name) {
                std::fs::write(profiles_dir(p).join(format!("{name}.json")), serde_json::to_vec_pretty(&portable(body)).map_err(err)?).map_err(err)?;
                n += 1;
            }
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------- noticing a game update

#[derive(Serialize, Debug, PartialEq)]
pub struct AppliedStatus {
    /// files the app changed (newest backup of each)
    pub tracked: usize,
    /// of those, files that no longer hold what the app wrote (a game update puts the originals back)
    pub reverted: Vec<String>,
    /// the game's main data file is not the one seen when the app last changed something
    pub game_changed: bool,
}

fn game_stamp(wt: &str) -> String {
    resolve_ci(Path::new(wt), "aces.vromfs.bin")
        .and_then(|p| std::fs::metadata(p).map_err(err))
        .map(|m| format!("{}-{}", m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)))
        .unwrap_or_default()
}

fn stamp_file(p: &Paths) -> PathBuf {
    p.data_dir.join("game_stamp.json")
}

/// Called after the app wrote files: remembers which game build they were written for.
pub fn remember_game(p: &Paths, wt: &str) {
    let _ = std::fs::write(stamp_file(p), json!({ "wt": wt, "stamp": game_stamp(wt) }).to_string());
}

pub fn applied_status(p: &Paths, wt: &str) -> Res<AppliedStatus> {
    let mut seen = std::collections::HashSet::new();
    let (mut tracked, mut reverted) = (0, vec![]);
    for b in backup::list_backups(p)?.into_iter().filter(|b| b.wt == wt) {
        for f in b.files {
            if !seen.insert(f.path.to_lowercase()) {
                continue;
            }
            tracked += 1;
            let cur = resolve_ci(Path::new(wt), &canon(&f.path)).ok().and_then(|q| std::fs::read(q).ok());
            if cur.map(|c| sha256_hex(&c)) != Some(f.sha_after.clone()) {
                reverted.push(f.path);
            }
        }
    }
    let saved: Value = std::fs::read_to_string(stamp_file(p)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let game_changed = saved["wt"] == wt && saved["stamp"].as_str().is_some_and(|s| !s.is_empty() && s != game_stamp(wt));
    Ok(AppliedStatus { tracked, reverted, game_changed })
}

// ---------------------------------------------------------------- bug-report bundle

fn redact(s: &str) -> String {
    let mut s = s.to_string();
    if let Some(h) = std::env::var_os("HOME").map(|h| h.to_string_lossy().into_owned()).filter(|h| h.len() > 1) {
        s = s.replace(&h, "~");
    }
    if let Ok(u) = std::env::var("USER") {
        if u.len() > 2 {
            s = s.replace(&u, "user");
        }
    }
    s
}

fn run(cmd: &str, args: &[&str]) -> String {
    std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// One zip with what is needed to look into a problem. The user's name and home folder are blanked out.
pub fn diagnostics(p: &Paths, wt: &str, extra: &str) -> Res<PathBuf> {
    use std::io::Write;
    let dir = p.data_dir.join("diagnostics");
    std::fs::create_dir_all(&dir).map_err(err)?;
    let file = dir.join(format!("empester-report-{}.zip", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")));
    let mut z = zip::ZipWriter::new(std::fs::File::create(&file).map_err(err)?);
    let opt = zip::write::SimpleFileOptions::default();
    let mut add = |name: &str, body: String| -> Res<()> {
        z.start_file(name, opt).map_err(err)?;
        z.write_all(redact(&body).as_bytes()).map_err(err)
    };
    let mem = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    add("system.txt", format!(
        "app: Empester Test Drive 1.0 Linux\nkernel: {}\ndesktop: {} / {}\nbackend: {}\ncompositor session: {}\nwt folder exists: {}\ngame build stamp: {}\n\n{}\n",
        run("uname", &["-r"]).trim(),
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        std::env::var("GDK_BACKEND").unwrap_or_default(),
        std::env::var("WAYLAND_DISPLAY").unwrap_or_default(),
        Path::new(wt).is_dir(),
        game_stamp(wt),
        mem.lines().take(30).collect::<Vec<_>>().join("\n")
    ))?;
    add("memory-top.json", serde_json::to_string_pretty(&crate::mem::top_groups(Path::new("/proc"), unsafe { libc::getuid() }, std::process::id(), 12)).unwrap_or_default())?;
    add("settings.json", serde_json::to_string_pretty(&crate::load_settings(p)?).unwrap_or_default())?;
    add("skins.json", serde_json::to_string_pretty(&skins_overview(wt).unwrap_or_default()).unwrap_or_default())?;
    add("applied.json", serde_json::to_string_pretty(&applied_status(p, wt).map(|a| json!({ "tracked": a.tracked, "reverted": a.reverted, "game_changed": a.game_changed })).unwrap_or(Value::Null)).unwrap_or_default())?;
    add("backups.json", serde_json::to_string_pretty(&backup::list_backups(p).unwrap_or_default()).unwrap_or_default())?;
    add("game-crashes.txt", run("coredumpctl", &["list", "--no-pager", "-n", "8", "aces"]))?;
    add("memory-kills.txt", run("journalctl", &["--user", "-b", "--no-pager", "-g", "oom-kill", "-n", "20"]))?;
    if !extra.trim().is_empty() {
        add("note.txt", extra.to_string())?;
    }
    z.finish().map_err(err)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(t: &tempfile::TempDir) -> Paths {
        Paths { exe_dir: t.path().join("exe"), data_dir: t.path().join("data") }
    }

    #[test]
    fn skins_can_be_switched_off_and_on_and_deleted() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path().join("wt");
        std::fs::create_dir_all(wt.join("UserSkins/Foo")).unwrap();
        std::fs::write(wt.join("UserSkins/Foo/a.blk"), "x").unwrap();
        std::fs::write(wt.join("UserSkins/Foo/preview.png"), "p").unwrap();
        let w = wt.to_str().unwrap();
        let v = skins_overview(w).unwrap();
        assert_eq!((v[0].folder.as_str(), v[0].files, v[0].enabled, v[0].pic.is_some()), ("Foo", 2, true, true));
        skin_enable(w, "Foo", false).unwrap();
        assert!(!wt.join("UserSkins/Foo").exists() && wt.join("UserSkins_disabled/Foo/a.blk").exists());
        assert!(!skins_overview(w).unwrap()[0].enabled);
        skin_enable(w, "Foo", true).unwrap();
        assert!(wt.join("UserSkins/Foo/a.blk").exists());
        assert!(skin_delete(w, "../x").is_err() && skin_enable(w, ".hidden", true).is_err());
        skin_delete(w, "Foo").unwrap();
        assert!(skins_overview(w).unwrap().is_empty());
    }

    #[test]
    fn launcher_starts_detached() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        let l = wt.join("launcher");
        std::fs::write(&l, "#!/bin/sh\necho ok > started.txt\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&l, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(launch_game(wt.to_str().unwrap()).unwrap(), "launcher");
        for _ in 0..50 {
            if wt.join("started.txt").exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(wt.join("started.txt").exists());
        assert!(launch_game(t.path().to_str().unwrap()).is_err());
    }

    #[test]
    fn profiles_keep_look_not_machine_paths_and_export_round_trips() {
        let t = tempfile::tempdir().unwrap();
        let p = paths(&t);
        crate::save_settings(&p, &json!({ "skin": "graphite", "wtDir": "/games/wt", "lang": "en" })).unwrap();
        assert_eq!(profile_save(&p, " Air / arcade! ").unwrap(), "Air  arcade");
        crate::save_settings(&p, &json!({ "skin": "light", "wtDir": "/games/other" })).unwrap();
        profile_apply(&p, "Air  arcade").unwrap();
        let s = crate::load_settings(&p).unwrap();
        assert_eq!((s["skin"].as_str(), s["wtDir"].as_str(), s["lang"].as_str()), (Some("graphite"), Some("/games/other"), Some("en")));
        let f = export_all(&p).unwrap();
        profile_delete(&p, "Air  arcade").unwrap();
        assert!(profiles_list(&p).is_empty());
        assert_eq!(import_all(&p, &f).unwrap(), 1);
        assert_eq!(profiles_list(&p), ["Air  arcade"]);
        std::fs::write(&f, "{\"kind\":\"other\"}").unwrap();
        assert!(import_all(&p, &f).is_err());
    }

    #[test]
    fn update_check_follows_the_files() {
        let t = tempfile::tempdir().unwrap();
        let p = paths(&t);
        let wt = t.path().join("wt");
        let rel = "content/pkg_local/gamedata/units/tankmodels/x.blk";
        std::fs::create_dir_all(wt.join(rel).parent().unwrap()).unwrap();
        std::fs::write(wt.join(rel), "a\nold\nz\n").unwrap();
        std::fs::write(wt.join("aces.vromfs.bin"), "v1").unwrap();
        let w = wt.to_str().unwrap();
        backup::apply_changes(&p, w, "test", &[backup::Change { path: rel.into(), before: None, after: "a\nnew\nz\n".into() }]).unwrap();
        remember_game(&p, w);
        let s = applied_status(&p, w).unwrap();
        assert_eq!((s.tracked, s.reverted.len(), s.game_changed), (1, 0, false));
        // an update puts the original file back and replaces the data file
        std::fs::write(wt.join(rel), "a\nold\nz\n").unwrap();
        std::fs::write(wt.join("aces.vromfs.bin"), "version two").unwrap();
        let s = applied_status(&p, w).unwrap();
        assert_eq!((s.reverted.len(), s.game_changed), (1, true));
    }

    #[test]
    fn the_report_holds_no_home_folder() {
        let t = tempfile::tempdir().unwrap();
        let p = paths(&t);
        let f = diagnostics(&p, "/nonexistent/wt", "hi").unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(f).unwrap()).unwrap();
        let mut text = String::new();
        use std::io::Read;
        z.by_name("system.txt").unwrap().read_to_string(&mut text).unwrap();
        assert!(text.contains("kernel:"));
        if let Some(h) = std::env::var_os("HOME") {
            assert!(!text.contains(&*h.to_string_lossy()) || h.len() <= 1);
        }
    }
}
