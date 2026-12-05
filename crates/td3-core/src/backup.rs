//! Writing mission/flight-model files into the game folder, with undo.
//! Layout: `<data>/backups/<YYYY-mm-dd_HH-MM-SS>/{backup.json, files/<rel path>}`.
use crate::fsx::{resolve_ci, safe_rel, sha256_hex};
use crate::{err, Paths, Res};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

const KEEP_BACKUPS: usize = 50;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BackupFile {
    pub path: String,
    pub existed: bool,
    pub sha_after: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BackupInfo {
    pub id: String,
    pub wt: String,
    pub label: String,
    pub files: Vec<BackupFile>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Change {
    pub path: String,
    pub before: Option<String>,
    pub after: String,
}

/// The app only ever edits these roots inside a War Thunder folder.
fn check_allowed(path: &str) -> Res<()> {
    safe_rel(path)?;
    let l = path.replace('\\', "/").to_ascii_lowercase();
    if l.starts_with("content/pkg_local/") || l.starts_with("usermissions/") {
        Ok(())
    } else {
        Err(format!("Refusing to touch {path}"))
    }
}

/// War Thunder's engine asks for `content/pkg_local/gamedata/…` (lowercase `gamedata`), exactly as it
/// does for its vromf files. Windows doesn't care about case; on Linux a folder spelled `gameData`
/// is invisible to the game, which then reports e.g. `unknown subclass '' in 'tankModels/…'`.
pub(crate) fn canon(path: &str) -> String {
    let p = path.replace('\\', "/");
    let mut parts: Vec<&str> = p.split('/').collect();
    if parts.len() > 2 && parts[0].eq_ignore_ascii_case("content") && parts[1].eq_ignore_ascii_case("pkg_local") && parts[2].eq_ignore_ascii_case("gamedata") {
        parts[2] = "gamedata";
    }
    parts.join("/")
}

const CMP_CHUNK: usize = 64 << 10;

fn same_bytes(a: &Path, b: &Path) -> bool {
    let (Ok(ma), Ok(mb)) = (std::fs::metadata(a), std::fs::metadata(b)) else { return false };
    if ma.len() != mb.len() {
        return false;
    }
    let (Ok(fa), Ok(fb)) = (std::fs::File::open(a), std::fs::File::open(b)) else { return false };
    let mut ra = BufReader::with_capacity(CMP_CHUNK, fa);
    let mut rb = BufReader::with_capacity(CMP_CHUNK, fb);
    let mut ba = vec![0u8; CMP_CHUNK];
    let mut bb = vec![0u8; CMP_CHUNK];
    let mut left = ma.len();
    while left > 0 {
        let n = left.min(CMP_CHUNK as u64) as usize;
        if ra.read_exact(&mut ba[..n]).is_err() || rb.read_exact(&mut bb[..n]).is_err() || ba[..n] != bb[..n] {
            return false;
        }
        left -= n as u64;
    }
    true
}

fn park_conflict(dst: &Path, name: &std::ffi::OsStr) -> std::io::Result<PathBuf> {
    let name = name.to_string_lossy();
    for n in 1..1000 {
        let cand = dst.join(if n == 1 { format!("{name}.td3-conflict") } else { format!("{name}.{n}.td3-conflict") });
        if std::fs::symlink_metadata(&cand).is_err() {
            return Ok(cand);
        }
    }
    Err(std::io::Error::other(format!("no free conflict name for {name}")))
}

fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to).or_else(|_| std::fs::copy(from, to).and_then(|_| std::fs::remove_file(from)))
}

fn merge_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)?.flatten() {
        let to = dst.join(e.file_name());
        if e.file_type().is_ok_and(|t| t.is_symlink()) {
            std::fs::remove_file(e.path())?; // an alias link, never real data
        } else if e.path().is_dir() {
            merge_dir(&e.path(), &to)?;
        } else if !to.exists() {
            move_file(&e.path(), &to)?;
        } else if same_bytes(&e.path(), &to) {
            std::fs::remove_file(e.path())?; // the lowercase copy wins
        } else {
            let kept = park_conflict(dst, &e.file_name())?;
            move_file(&e.path(), &kept)?;
        }
    }
    std::fs::remove_dir(src)
}

/// Rename an older `content/pkg_local/gameData` (written by earlier builds) to `gamedata`,
/// merging if both exist. Returns true when something was moved.
pub fn fix_pkg_local_case(wt: &str) -> bool {
    let base = Path::new(wt).join("content").join("pkg_local");
    let Ok(rd) = std::fs::read_dir(&base) else { return false };
    let mut moved = false;
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        // a real folder spelled differently (a symlink is our own alias for it, see `sync_aliases`)
        let real = e.file_type().is_ok_and(|t| t.is_dir());
        if n != "gamedata" && n.eq_ignore_ascii_case("gamedata") && real {
            moved |= merge_dir(&e.path(), &base.join("gamedata")).is_ok();
        }
    }
    moved
}

/// `"UserSkins\Name\file.dds"` -> `"UserSkins/Name/file.dds"` inside quoted strings only. The Windows app
/// wrote backslashes; on Linux they are part of a file name, so the skin's textures could never be found.
fn fix_skin_slashes(text: &str) -> Option<String> {
    if !text.contains("UserSkins\\") {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("\"UserSkins\\") {
        let (head, tail) = rest.split_at(i + 1); // keep the opening quote
        out.push_str(head);
        let end = tail.find(['"', '\n']).unwrap_or(tail.len());
        out.push_str(&tail[..end].replace('\\', "/"));
        rest = &tail[end..];
    }
    out.push_str(rest);
    (out != text).then_some(out)
}

/// Repair vehicle files an earlier build wrote with Windows skin paths. Returns the files fixed.
pub fn fix_skin_paths(wt: &str) -> usize {
    let mut files = vec![];
    collect_blk(&Path::new(wt).join("content").join("pkg_local"), 0, &mut files);
    collect_blk(&Path::new(wt).join("UserMissions"), 0, &mut files);
    let mut n = 0;
    for f in files {
        if !std::fs::metadata(&f).is_ok_and(|m| m.len() < 8 << 20) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&f) else { continue };
        let Ok(text) = String::from_utf8(bytes) else { continue };
        if let Some(fixed) = fix_skin_slashes(&text) {
            if write_atomic(&f, &fixed).is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// Every `gamedata/….blk` path found in a text, whatever the case of `gamedata` (also inside
/// `#/develop/gameBase/gamedata/…`), without the `.blk` extension check being case-sensitive.
fn blk_refs(text: &str, out: &mut std::collections::BTreeSet<String>) {
    let low = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = low[from..].find("gamedata/") {
        let start = from + i;
        let mut end = start;
        for (k, c) in text[start..].char_indices() {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-') {
                end = start + k + c.len_utf8();
            } else {
                break;
            }
        }
        let r = &text[start..end];
        if r.to_ascii_lowercase().ends_with(".blk") {
            out.insert(r.to_string());
        }
        from = end.max(start + 9);
    }
}

fn collect_blk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_symlink() {
            continue; // our own aliases: the real files are visited under their real names
        }
        if t.is_dir() {
            collect_blk(&e.path(), depth + 1, out);
        } else if e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("blk")) {
            out.push(e.path());
        }
    }
}

/// The real file for `rel` under `root` when any spelling of its folders leads to it (two folders that
/// differ only by case can exist side by side, so every match is tried, not just the first).
fn find_any_case(dir: &Path, comps: &[&str]) -> Option<PathBuf> {
    let (first, rest) = comps.split_first()?;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        if !e.file_name().to_string_lossy().eq_ignore_ascii_case(first) {
            continue;
        }
        let path = e.path();
        if rest.is_empty() {
            if path.is_file() {
                return Some(path);
            }
        } else if e.file_type().is_ok_and(|t| t.is_symlink()) {
            continue; // aliases lead to folders that are visited under their real names
        } else if path.is_dir() {
            if let Some(f) = find_any_case(&path, rest) {
                return Some(f);
            }
        }
    }
    None
}

/// Make `rel` (a path under `root`, written by the app inside a `.blk` file) resolve **exactly as
/// spelled**. The game opens the text it finds in the files verbatim and Linux is case-sensitive, so a
/// reference to `gameData/Weapons/…` is invisible when the folder is called `gamedata`; the game then
/// logs `invalid blk '…'` and dereferences the missing weapon. Returns true when a link was made.
#[cfg(unix)]
fn ensure_exact(root: &Path, rel: &str) -> bool {
    use std::os::unix::fs::symlink;
    let parts: Vec<&str> = rel.split('/').filter(|c| !c.is_empty()).collect();
    let Some(real) = find_any_case(root, &parts) else {
        return false; // not one of ours (a stock game file the vromf provides)
    };
    let exact = root.join(rel);
    if exact.is_file() {
        return false;
    }
    let mut cur = root.to_path_buf();
    let mut made = false;
    for (i, comp) in parts.iter().enumerate() {
        let want = cur.join(comp);
        if want.symlink_metadata().is_ok() {
            cur = want;
            continue;
        }
        let last = i + 1 == parts.len();
        let found = std::fs::read_dir(&cur).ok().and_then(|rd| rd.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(comp)));
        match found {
            // the folder exists under another spelling: the alias points at it
            Some(f) if !last => {
                if symlink(f.file_name(), &want).is_err() {
                    return made;
                }
                made = true;
                cur = want;
            }
            _ => {
                // the folder this spelling needs holds other files (two spellings of one folder
                // exist): link this one file to the real one
                if last {
                    return symlink(&real, &want).is_ok() || made;
                }
                if std::fs::create_dir(&want).is_err() {
                    return made;
                }
                made = true;
                cur = want;
            }
        }
    }
    made
}
#[cfg(not(unix))]
fn ensure_exact(_root: &Path, _rel: &str) -> bool {
    false
}

/// Keep every path the app wrote into the game's files resolvable under the exact spelling used (see
/// `ensure_exact`), and drop alias links whose target is gone. Cheap, idempotent. Returns links made.
pub fn sync_aliases(wt: &str) -> usize {
    let root = Path::new(wt).join("content").join("pkg_local");
    if !root.is_dir() {
        return 0;
    }
    // dangling aliases (the restore removed what they pointed at)
    for e in std::fs::read_dir(&root).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_symlink()) && !e.path().exists() {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let mut files = vec![];
    collect_blk(&root, 0, &mut files);
    collect_blk(&Path::new(wt).join("UserMissions"), 0, &mut files);
    let mut refs = std::collections::BTreeSet::new();
    for f in files {
        // only small text files: the app's own files are well under this
        if std::fs::metadata(&f).is_ok_and(|m| m.len() < 8 << 20) {
            if let Ok(t) = std::fs::read(&f) {
                blk_refs(&String::from_utf8_lossy(&t), &mut refs);
            }
        }
    }
    refs.iter().filter(|r| ensure_exact(&root, r)).count()
}

fn norm(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn write_atomic(target: &Path, data: &str) -> Res<()> {
    #[cfg(test)]
    {
        if inject::should_fail(target) {
            return Err(format!("Can't write {}: write failed (injected for the test)", target.display()));
        }
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(err)?;
    }
    let tmp = target.with_extension("td3tmp");
    std::fs::write(&tmp, data).map_err(|e| format!("Can't write {}: {e}", target.display()))?;
    std::fs::rename(&tmp, target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Can't write {}: {e}", target.display())
    })
}

#[cfg(test)]
mod inject {
    use std::cell::{Cell, RefCell};
    thread_local! {
        static FAIL_AT: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
        static CALLS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn fail_writes_at(ordinals: &[usize]) {
        CALLS.with(|c| c.set(0));
        FAIL_AT.with(|f| *f.borrow_mut() = ordinals.to_vec());
    }

    pub(super) fn clear() {
        CALLS.with(|c| c.set(0));
        FAIL_AT.with(|f| f.borrow_mut().clear());
    }

    pub(super) fn should_fail(_target: &std::path::Path) -> bool {
        let n = CALLS.with(|c| {
            let n = c.get() + 1;
            c.set(n);
            n
        });
        FAIL_AT.with(|f| f.borrow().contains(&n))
    }
}

fn backup_root(p: &Paths) -> PathBuf {
    p.backups_dir()
}

fn reserve_dir(root: &Path) -> Res<(String, PathBuf)> {
    let base = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let mut n = 1;
    loop {
        let id = if n == 1 { base.clone() } else { format!("{base}_{n}") };
        let dir = root.join(&id);
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok((id, dir)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                n += 1;
                if n > 9999 {
                    return Err(format!("Can't pick a backup id in {}", root.display()));
                }
            }
            Err(e) => return Err(format!("Can't create {}: {e}", dir.display())),
        }
    }
}

pub fn apply_changes(p: &Paths, wt: &str, label: &str, changes: &[Change]) -> Res<String> {
    apply_changes_with_snapshot(p, wt, label, changes, None)
}
pub fn apply_changes_with_snapshot(p: &Paths, wt: &str, label: &str, changes: &[Change], snapshot: Option<&Value>) -> Res<String> {
    let wt_dir = Path::new(wt);
    fix_pkg_local_case(wt);
    let mut targets = vec![];
    for c in changes {
        check_allowed(&c.path)?;
        let t = resolve_ci(wt_dir, &canon(&c.path))?;
        let cur = std::fs::read(&t).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
        if let Some(before) = &c.before {
            if cur.as_deref().map(norm) != Some(norm(before)) {
                return Err(format!(
                    "{} changed since the app read it (was the mission editor open?). Nothing was written.",
                    c.path
                ));
            }
        }
        targets.push((t, cur));
    }

    let root = backup_root(p);
    std::fs::create_dir_all(&root).map_err(err)?;
    let (id, dir) = reserve_dir(&root)?;
    let run_path = p.data_dir.join("lab/runs").join(format!("{id}.json.zst"));
    let files_dir = dir.join("files");
    let setup: Res<()> = (|| {
        let mut files = vec![];
        for (c, (_, cur)) in changes.iter().zip(&targets) {
            if let Some(old) = cur {
                let b = files_dir.join(safe_rel(&c.path)?);
                std::fs::create_dir_all(b.parent().unwrap()).map_err(err)?;
                std::fs::write(&b, old).map_err(err)?;
            }
            files.push(BackupFile {
                path: c.path.clone(),
                existed: cur.is_some(),
                sha_after: sha256_hex(c.after.as_bytes()),
            });
        }
        let info = BackupInfo { id: id.clone(), wt: wt.to_string(), label: label.to_string(), files };
        std::fs::write(dir.join("backup.json"), serde_json::to_vec_pretty(&info).map_err(err)?).map_err(err)?;
        if let Some(snapshot) = snapshot {
            let after: Vec<_> = changes.iter().map(|c| serde_json::json!({"path":c.path,"text":c.after,"sha256":sha256_hex(c.after.as_bytes())})).collect();
            let run = serde_json::json!({"format":1,"id":id,"wt":wt,"label":label,"snapshot":snapshot,"after":after});
            let encoded = serde_json::to_vec(&run).map_err(err)?;
            let compressed = zstd::encode_all(encoded.as_slice(), 3).map_err(err)?;
            std::fs::write(dir.join("run.json.zst"),&compressed).map_err(err)?;
            std::fs::create_dir_all(run_path.parent().unwrap()).map_err(err)?;
            std::fs::write(&run_path,compressed).map_err(err)?;
        }
        Ok(())
    })();
    if let Err(e) = setup {
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&run_path);
        return Err(e);
    }

    let rollback = |upto: usize| -> Vec<(String, String)> {
        let mut failed = vec![];
        for (i, (t, cur)) in targets.iter().enumerate().take(upto) {
            let res = match cur {
                Some(old) => write_atomic(t, old),
                None => match std::fs::remove_file(t) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(format!("Can't remove {}: {e}", t.display())),
                },
            };
            if let Err(e) = res {
                failed.push((changes[i].path.clone(), e));
            }
        }
        failed
    };
    for (i, (c, (t, _))) in changes.iter().zip(&targets).enumerate() {
        let res = write_atomic(t, &c.after).and_then(|_| {
            let back = std::fs::read_to_string(t).map_err(err)?;
            if back == c.after {
                Ok(())
            } else {
                Err(format!("{} didn't read back correctly.", c.path))
            }
        });
        let Err(e) = res else { continue };
        let not_put_back = rollback(i + 1);
        if not_put_back.is_empty() {
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::remove_file(&run_path);
            return Err(format!("{e} All files were put back as they were."));
        }
        let list = not_put_back.iter().map(|(path, why)| format!("{path} ({why})")).collect::<Vec<_>>().join("; ");
        return Err(format!(
            "{e} Putting the earlier files back failed too, so the backup was kept: undo it with backup {id} ({}). Files not put back: {list}",
            dir.display()
        ));
    }
    sync_aliases(wt);
    Ok(id)
}

pub fn list_backups(p: &Paths) -> Res<Vec<BackupInfo>> {
    let mut v: Vec<BackupInfo> = vec![];
    if let Ok(rd) = std::fs::read_dir(backup_root(p)) {
        for e in rd.flatten() {
            if let Ok(s) = std::fs::read_to_string(e.path().join("backup.json")) {
                if let Ok(i) = serde_json::from_str::<BackupInfo>(&s) {
                    v.push(i);
                }
            }
        }
    }
    v.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(v)
}

pub fn clear_old_backups(p: &Paths) -> Res<usize> {
    let all = list_backups(p)?;
    let mut n = 0;
    for old in all.iter().skip(KEEP_BACKUPS) {
        if std::fs::remove_dir_all(backup_root(p).join(&old.id)).is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

pub fn restore_backup(p: &Paths, id: &str) -> Res<usize> {
    if id.is_empty() || id.contains(['/', '\\']) || id.contains("..") {
        return Err(format!("Bad backup id {id}"));
    }
    let dir = backup_root(p).join(id);
    let info: BackupInfo = serde_json::from_str(
        &std::fs::read_to_string(dir.join("backup.json")).map_err(|_| format!("Backup {id} not found"))?,
    )
    .map_err(err)?;
    let wt = Path::new(&info.wt);
    fix_pkg_local_case(&info.wt);
    for f in &info.files {
        check_allowed(&f.path)?;
        let t = resolve_ci(wt, &canon(&f.path))?;
        if f.existed {
            let old = std::fs::read_to_string(dir.join("files").join(safe_rel(&f.path)?)).map_err(err)?;
            write_atomic(&t, &old)?;
        } else {
            let _ = std::fs::remove_file(&t);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    sync_aliases(&info.wt);
    Ok(info.files.len())
}

/// Write files that don't exist yet; returns the paths written.
pub fn install_missing(wt: &str, files: &[Change]) -> Res<Vec<String>> {
    let mut out = vec![];
    fix_pkg_local_case(wt);
    for f in files {
        check_allowed(&f.path)?;
        let t = resolve_ci(Path::new(wt), &canon(&f.path))?;
        if !t.exists() {
            write_atomic(&t, &f.after)?;
            out.push(f.path.clone());
        }
    }
    sync_aliases(wt);
    Ok(out)
}

/// Shipped custom-map files worth installing: the level (`.bin`), its descriptor (`.blk`) and the
/// minimap picture the descriptors point at (`.png`).
fn is_map_file(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    name.starts_with("Empester_Testdrive") && [".bin", ".blk", ".png"].iter().any(|e| l.ends_with(e))
}

/// The descriptors say `levels\Name_map.png`; the backslash is part of the file name on Linux.
fn fix_slashes(blk: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(blk.len());
    let mut i = 0;
    while i < blk.len() {
        if blk[i] == b'\\' && out.ends_with(b"levels") {
            out.push(b'/');
        } else {
            out.push(blk[i]);
        }
        i += 1;
    }
    out
}

/// Repair descriptors an earlier build copied verbatim. Returns how many were rewritten.
pub fn fix_level_paths(wt: &str) -> usize {
    let Ok(dir) = resolve_ci(Path::new(wt), "content/pkg_local/levels") else { return 0 };
    let mut n = 0;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !(is_map_file(&name) && name.ends_with(".blk")) {
            continue;
        }
        if let Ok(b) = std::fs::read(e.path()) {
            let fixed = fix_slashes(&b);
            if fixed != b && std::fs::write(e.path(), fixed).is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// Startup repair for installs made by earlier builds: moves files written under the old name to the
/// Empester names, adds missing map files and fixes paths. Nothing is overwritten, and the map is only
/// touched when a custom test-drive map is already installed.
pub fn heal_install(p: &Paths, wt: &str) -> Vec<String> {
    let mut did = vec![];
    if fix_pkg_local_case(wt) {
        did.push("renamed gameData -> gamedata".to_string());
    }
    for line in crate::legacy::migrate_game_files(wt) {
        did.push(format!("moved to the Empester names: {line}"));
    }
    let n = fix_skin_paths(wt);
    if n > 0 {
        did.push(format!("fixed user-skin texture paths in {n} file(s)"));
    }
    let n = sync_aliases(wt);
    if n > 0 {
        did.push(format!("made {n} path spelling(s) resolve exactly as the game files write them"));
    }
    let installed = resolve_ci(Path::new(wt), "content/pkg_local/levels/Empester_Testdrive.blk").map(|f| f.exists()).unwrap_or(false);
    if installed {
        let n = fix_level_paths(wt);
        if n > 0 {
            did.push(format!("fixed picture paths in {n} level file(s)"));
        }
        match install_map(p, wt, false) {
            Ok(v) if !v.is_empty() => did.push(format!("installed missing map files: {}", v.join(", "))),
            Ok(_) => {}
            Err(e) => did.push(format!("map files not installed: {e}")),
        }
    }
    did
}

/// The Naval and Air test drives ship only a `.blk`; their level data is the game's own stock level,
/// which the app copies (War Thunder's files can't be redistributed) under the custom name.
const STOCK_LEVELS: [(&str, &str); 2] = [("Empester_Testdrive_Naval", "iwo_jima"), ("Empester_Testdrive_Air", "air_denmark")];

/// Install the custom-map files into `content/pkg_local/levels`.
pub fn install_map(p: &Paths, wt: &str, repair: bool) -> Res<Vec<String>> {
    let src_dir = p.exe_dir.join("maps");
    fix_pkg_local_case(wt);
    crate::legacy::migrate_game_files(wt);
    let level = |name: &str| resolve_ci(Path::new(wt), &format!("content/pkg_local/levels/{name}"));

    // Check every stock level first so a missing one fails before anything is written.
    let mut stock_jobs = vec![];
    for (custom, stock) in STOCK_LEVELS {
        let name = format!("{custom}.bin");
        let t = level(&name)?;
        if !repair && t.exists() {
            continue;
        }
        let src = resolve_ci(Path::new(wt), &format!("levels/{stock}.bin"))?;
        if !src.is_file() {
            return Err(format!("Can't read levels/{stock}.bin"));
        }
        stock_jobs.push((src, t, name));
    }

    let mut out = vec![];
    let mut shipped: Vec<String> = std::fs::read_dir(&src_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| is_map_file(n))
        .collect();
    shipped.sort();
    for name in shipped {
        let t = level(&name)?;
        if repair || !t.exists() {
            std::fs::create_dir_all(t.parent().unwrap()).map_err(err)?;
            let src = src_dir.join(&name);
            let res = if name.ends_with(".blk") {
                std::fs::read(&src).and_then(|b| std::fs::write(&t, fix_slashes(&b)))
            } else {
                std::fs::copy(&src, &t).map(|_| ())
            };
            res.map_err(|e| format!("Can't write {}: {e}", t.display()))?;
            out.push(name);
        }
    }
    for (src, t, name) in stock_jobs {
        std::fs::create_dir_all(t.parent().unwrap()).map_err(err)?;
        let tmp = t.with_extension("td3tmp");
        std::fs::copy(&src, &tmp).and_then(|_| std::fs::rename(&tmp, &t)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Can't write {}: {e}", t.display())
        })?;
        out.push(name);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Paths, String) {
        let d = tempfile::tempdir().unwrap();
        let wt = d.path().join("wt");
        std::fs::create_dir_all(wt.join("UserMissions/Empester")).unwrap();
        let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
        (d, p, wt.to_string_lossy().into_owned())
    }
    fn ch(path: &str, before: Option<&str>, after: &str) -> Change {
        Change { path: path.into(), before: before.map(Into::into), after: after.into() }
    }

    #[test]
    fn apply_restore_roundtrip_is_case_insensitive() {
        let (_d, p, wt) = setup();
        std::fs::write(Path::new(&wt).join("UserMissions/Empester/a.blk"), "old").unwrap();
        let id = apply_changes(
            &p, &wt, "t",
            &[ch("usermissions/empester/a.blk", Some("old"), "new"), ch("UserMissions/Empester/b.blk", None, "fresh")],
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(Path::new(&wt).join("UserMissions/Empester/a.blk")).unwrap(), "new");
        assert_eq!(list_backups(&p).unwrap()[0].id, id);
        assert_eq!(restore_backup(&p, &id).unwrap(), 2);
        assert_eq!(std::fs::read_to_string(Path::new(&wt).join("UserMissions/Empester/a.blk")).unwrap(), "old");
        assert!(!Path::new(&wt).join("UserMissions/Empester/b.blk").exists());
        assert!(list_backups(&p).unwrap().is_empty());
    }

    #[test]
    fn stale_before_writes_nothing() {
        let (_d, p, wt) = setup();
        std::fs::write(Path::new(&wt).join("UserMissions/Empester/a.blk"), "edited elsewhere").unwrap();
        let e = apply_changes(&p, &wt, "t", &[ch("UserMissions/Empester/a.blk", Some("old"), "new")]).unwrap_err();
        assert!(e.contains("Nothing was written"));
        assert_eq!(std::fs::read_to_string(Path::new(&wt).join("UserMissions/Empester/a.blk")).unwrap(), "edited elsewhere");
        assert!(list_backups(&p).unwrap().is_empty());
    }

    #[test]
    fn refuses_escapes_and_foreign_roots() {
        let (_d, p, wt) = setup();
        for bad in ["../x.blk", "/etc/passwd", "UserMissions/../../x", "config/x.blk", "aces.vromfs.bin"] {
            assert!(apply_changes(&p, &wt, "t", &[ch(bad, None, "x")]).is_err(), "{bad}");
        }
    }

    #[test]
    fn install_missing_skips_existing() {
        let (_d, _p, wt) = setup();
        let f = [ch("content/pkg_local/gameData/a.blk", None, "1")];
        assert_eq!(install_missing(&wt, &f).unwrap().len(), 1);
        assert_eq!(install_missing(&wt, &f).unwrap().len(), 0);
    }

    #[test]
    fn install_map_copies_stock_levels_for_air_and_naval() {
        let (d, p, wt) = setup();
        let maps = d.path().join("exe/maps");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::write(maps.join("Empester_Testdrive_Air.blk"), "air").unwrap();
        std::fs::create_dir_all(Path::new(&wt).join("levels")).unwrap();
        // stock levels missing: say which one
        assert_eq!(install_map(&p, &wt, false).unwrap_err(), "Can't read levels/iwo_jima.bin");
        assert!(!Path::new(&wt).join("content/pkg_local/levels/Empester_Testdrive_Air.blk").exists(), "a failed install must write nothing");
        std::fs::write(Path::new(&wt).join("levels/iwo_jima.bin"), "island").unwrap();
        std::fs::write(Path::new(&wt).join("levels/air_denmark.bin"), "sky").unwrap();
        let done = install_map(&p, &wt, false).unwrap();
        assert!(done.contains(&"Empester_Testdrive_Air.blk".to_string()));
        assert!(done.contains(&"Empester_Testdrive_Naval.bin".to_string()) && done.contains(&"Empester_Testdrive_Air.bin".to_string()));
        let lv = Path::new(&wt).join("content/pkg_local/levels");
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive_Naval.bin")).unwrap(), "island");
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive_Air.bin")).unwrap(), "sky");
        // already installed: nothing more to do; repair rewrites
        assert!(install_map(&p, &wt, false).unwrap().is_empty());
        std::fs::write(lv.join("Empester_Testdrive_Air.bin"), "damaged").unwrap();
        assert!(install_map(&p, &wt, true).unwrap().contains(&"Empester_Testdrive_Air.bin".to_string()));
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive_Air.bin")).unwrap(), "sky");
    }

    /// The air crash: a unit file says `gameData/Weapons/empester/…` (capital D), the game opens that
    /// exact text and Linux can't find it under `gamedata`, so the game logs `invalid blk` and crashes.
    #[test]
    fn paths_written_inside_files_resolve_exactly_as_spelled() {
        let (_d, p, wt) = setup();
        let pk = Path::new(&wt).join("content/pkg_local");
        let unit = "weapons {\n  blk:t = \"gameData/Weapons/empester/empester_light_0.blk\"\n  blk:t = \"gameData/Weapons/rocketGuns/empester/empester_cm_0.blk\"\n  gun:t = \"gameData/weapons/empester/empester_ground_gun.blk\"\n  stock:t = \"gamedata/weapons/rocketGuns/su_r_73.blk\"\n}\ninclude \"#/develop/gameBase/gamedata/Weapons/empester/empester_nuke_cannon.blk\"\n";
        apply_changes(&p, &wt, "air", &[
            ch("content/pkg_local/gameData/flightModels/empester_air_player.blk", None, unit),
            ch("content/pkg_local/gameData/Weapons/empester/empester_light_0.blk", None, "light"),
            ch("content/pkg_local/gameData/Weapons/rocketGuns/empester/empester_cm_0.blk", None, "cm"),
            ch("content/pkg_local/gameData/weapons/empester/empester_ground_gun.blk", None, "gun"),
            ch("content/pkg_local/gameData/Weapons/empester/empester_nuke_cannon.blk", None, "nuke"),
        ])
        .unwrap();
        // every spelling the files use opens a file, byte for byte what was written
        for (rel, want) in [
            ("gameData/Weapons/empester/empester_light_0.blk", "light"),
            ("gameData/Weapons/rocketGuns/empester/empester_cm_0.blk", "cm"),
            ("gameData/weapons/empester/empester_ground_gun.blk", "gun"),
            ("gamedata/Weapons/empester/empester_nuke_cannon.blk", "nuke"),
            ("gamedata/flightModels/empester_air_player.blk", unit),
        ] {
            assert_eq!(std::fs::read_to_string(pk.join(rel)).unwrap(), want, "{rel}");
        }
        // a stock game file (not ours) gets no link
        assert!(!pk.join("gamedata/weapons/rocketGuns").exists());
        // running it again, and the startup repair, change nothing and never delete real files
        assert_eq!(sync_aliases(&wt), 0);
        assert!(fix_pkg_local_case(&wt) == false);
        assert_eq!(std::fs::read_to_string(pk.join("gamedata/Weapons/empester/empester_light_0.blk")).unwrap(), "light");
        let _ = heal_install(&p, &wt);
        assert_eq!(std::fs::read_to_string(pk.join("gameData/Weapons/empester/empester_light_0.blk")).unwrap(), "light");
        assert_eq!(std::fs::read_to_string(pk.join("gamedata/weapons/empester/empester_ground_gun.blk")).unwrap(), "gun");
    }

    #[test]
    fn two_spellings_of_one_folder_both_resolve() {
        let (_d, _p, wt) = setup();
        let pk = Path::new(&wt).join("content/pkg_local");
        // an install that ended up with `weapons` and `Weapons` side by side
        std::fs::create_dir_all(pk.join("gamedata/weapons/empester")).unwrap();
        std::fs::create_dir_all(pk.join("gamedata/Weapons/empester")).unwrap();
        std::fs::write(pk.join("gamedata/weapons/empester/ground.blk"), "g").unwrap();
        std::fs::write(pk.join("gamedata/Weapons/empester/light.blk"), "l").unwrap();
        std::fs::write(pk.join("gamedata/flightModels.blk"), "x").unwrap();
        std::fs::write(
            pk.join("gamedata/unit.blk"),
            "a:t=\"gameData/Weapons/empester/ground.blk\"\nb:t=\"gameData/weapons/empester/light.blk\"\n",
        )
        .unwrap();
        assert!(sync_aliases(&wt) >= 2);
        assert_eq!(std::fs::read_to_string(pk.join("gameData/Weapons/empester/ground.blk")).unwrap(), "g");
        assert_eq!(std::fs::read_to_string(pk.join("gameData/weapons/empester/light.blk")).unwrap(), "l");
        assert_eq!(sync_aliases(&wt), 0);
    }

    #[test]
    fn dangling_alias_is_dropped_after_restore() {
        let (_d, p, wt) = setup();
        let pk = Path::new(&wt).join("content/pkg_local");
        let id = apply_changes(&p, &wt, "t", &[
            ch("content/pkg_local/gameData/units/u.blk", None, "x:t=\"gameData/units/u.blk\""),
        ])
        .unwrap();
        assert!(pk.join("gameData/units/u.blk").is_file());
        restore_backup(&p, &id).unwrap();
        assert!(!pk.join("gameData/units/u.blk").exists());
    }

    #[test]
    fn windows_skin_paths_become_forward_slashes() {
        let (_d, _p, wt) = setup();
        let f = Path::new(&wt).join("content/pkg_local/gamedata/units/tankModels/u.blk");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let before = "skin {\n\treplace_tex {\n\t\tfrom:t = \"a*\"\n\t\tto:t = \"UserSkins\\T-90M Arena Green\\a.dds\"\n\t}\n}\n// a note with UserSkins\\ outside quotes\nto:t = \"UserSkins/Fine/b.dds\"\npath:t = \"C:\\keep\\this\"\n";
        std::fs::write(&f, before).unwrap();
        assert_eq!(fix_skin_paths(&wt), 1);
        let after = std::fs::read_to_string(&f).unwrap();
        assert!(after.contains("to:t = \"UserSkins/T-90M Arena Green/a.dds\""), "{after}");
        assert!(after.contains("// a note with UserSkins\\ outside quotes"), "unquoted text is left alone");
        assert!(after.contains("to:t = \"UserSkins/Fine/b.dds\"") && after.contains("C:\\keep\\this"));
        assert_eq!(fix_skin_paths(&wt), 0, "second run changes nothing");
    }

    #[test]
    fn game_data_is_written_lowercase_and_old_folders_are_merged() {
        let (_d, p, wt) = setup();
        let pk = Path::new(&wt).join("content/pkg_local");
        // an install from an earlier build: capital-D folder holding two files
        std::fs::create_dir_all(pk.join("gameData/units/tankModels")).unwrap();
        std::fs::write(pk.join("gameData/units/tankModels/old.blk"), "old").unwrap();
        std::fs::write(pk.join("gameData/units/tankModels/same.blk"), "stale").unwrap();
        std::fs::create_dir_all(pk.join("gamedata/units/tankModels")).unwrap();
        std::fs::write(pk.join("gamedata/units/tankModels/same.blk"), "fresh").unwrap();

        // the frontend still says gameData; the file must land where the engine looks
        let id = apply_changes(&p, &wt, "t", &[ch("content/pkg_local/gameData/units/tankModels/empester_ground_player.blk", None, "tank")]).unwrap();
        let names: Vec<String> = std::fs::read_dir(&pk).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(names.contains(&"gamedata".to_string()) && !names.contains(&"gameData".to_string()), "{names:?}");
        let tm = pk.join("gamedata/units/tankModels");
        assert_eq!(std::fs::read_to_string(tm.join("empester_ground_player.blk")).unwrap(), "tank");
        assert_eq!(std::fs::read_to_string(tm.join("old.blk")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(tm.join("same.blk")).unwrap(), "fresh");

        // reading with either spelling finds it, and undo removes the right file
        assert_eq!(crate::fsx::read_ci(Path::new(&wt), "content/pkg_local/gameData/units/tankModels/empester_ground_player.blk").unwrap().as_deref(), Some("tank"));
        assert_eq!(restore_backup(&p, &id).unwrap(), 1);
        assert!(!tm.join("empester_ground_player.blk").exists());
        // install_missing too
        assert_eq!(install_missing(&wt, &[ch("content/pkg_local/gameData/flightModels/a.blk", None, "x")]).unwrap().len(), 1);
        assert!(pk.join("gamedata/flightModels/a.blk").is_file() && !pk.join("gameData").exists());
    }

    #[test]
    fn map_png_is_installed_and_descriptor_paths_use_forward_slashes() {
        let (d, p, wt) = setup();
        let maps = d.path().join("exe/maps");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::write(maps.join("Empester_Testdrive.blk"), "customLevelMap:t=\"levels\\Empester_Testdrive_map.png\"\nother:t=\"a\\b\"").unwrap();
        std::fs::write(maps.join("Empester_Testdrive_map.png"), "PNGDATA").unwrap();
        std::fs::write(maps.join("Empester_Testdrive.bin"), "BIN").unwrap();
        std::fs::write(maps.join("readme.txt"), "not a map file").unwrap();
        std::fs::create_dir_all(Path::new(&wt).join("levels")).unwrap();
        std::fs::write(Path::new(&wt).join("levels/iwo_jima.bin"), "i").unwrap();
        std::fs::write(Path::new(&wt).join("levels/air_denmark.bin"), "a").unwrap();
        let done = install_map(&p, &wt, false).unwrap();
        assert!(done.contains(&"Empester_Testdrive_map.png".to_string()) && !done.contains(&"readme.txt".to_string()), "{done:?}");
        let lv = Path::new(&wt).join("content/pkg_local/levels");
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive_map.png")).unwrap(), "PNGDATA");
        // only the levels\ path separator changes, other backslashes are left alone
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive.blk")).unwrap(), "customLevelMap:t=\"levels/Empester_Testdrive_map.png\"\nother:t=\"a\\b\"");
    }

    #[test]
    fn heal_repairs_an_install_from_an_earlier_build_without_overwriting() {
        let (d, p, wt) = setup();
        let maps = d.path().join("exe/maps");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::write(maps.join("Empester_Testdrive.blk"), "x").unwrap();
        std::fs::write(maps.join("Empester_Testdrive_map.png"), "PNG").unwrap();
        std::fs::create_dir_all(Path::new(&wt).join("levels")).unwrap();
        std::fs::write(Path::new(&wt).join("levels/iwo_jima.bin"), "i").unwrap();
        std::fs::write(Path::new(&wt).join("levels/air_denmark.bin"), "a").unwrap();
        // not installed yet: a fresh machine is left alone
        assert!(heal_install(&p, &wt).is_empty());
        assert!(!Path::new(&wt).join("content").exists());
        // installed by an old build: capital-D folder, backslash descriptor, no png
        let lv = Path::new(&wt).join("content/pkg_local/levels");
        std::fs::create_dir_all(&lv).unwrap();
        std::fs::create_dir_all(Path::new(&wt).join("content/pkg_local/gameData")).unwrap();
        std::fs::write(lv.join("Empester_Testdrive.blk"), "customLevelMap:t=\"levels\\m.png\" // mine").unwrap();
        let did = heal_install(&p, &wt);
        assert_eq!(did.len(), 3, "{did:?}");
        assert!(lv.join("Empester_Testdrive_map.png").is_file());
        assert_eq!(std::fs::read_to_string(lv.join("Empester_Testdrive.blk")).unwrap(), "customLevelMap:t=\"levels/m.png\" // mine");
        assert!(Path::new(&wt).join("content/pkg_local/gamedata").is_dir());
        assert!(heal_install(&p, &wt).is_empty(), "second run changes nothing");
    }

    #[test]
    fn merge_keeps_a_conflicting_file_instead_of_deleting_it() {
        let (_d, _p, wt) = setup();
        let pk = Path::new(&wt).join("content/pkg_local");
        std::fs::create_dir_all(pk.join("gameData/units/tankModels")).unwrap();
        std::fs::write(pk.join("gameData/units/tankModels/same.blk"), "the older contents").unwrap();
        std::fs::create_dir_all(pk.join("gamedata/units/tankModels")).unwrap();
        std::fs::write(pk.join("gamedata/units/tankModels/same.blk"), "the newer contents").unwrap();

        assert!(fix_pkg_local_case(&wt));
        let names: Vec<String> = std::fs::read_dir(&pk).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(names.contains(&"gamedata".to_string()) && !names.contains(&"gameData".to_string()), "{names:?}");
        let tm = pk.join("gamedata/units/tankModels");
        assert_eq!(std::fs::read_to_string(tm.join("same.blk")).unwrap(), "the newer contents");
        let kept = tm.join("same.blk.td3-conflict");
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "the older contents", "the conflicting file must survive");
        let mut blk = vec![];
        collect_blk(&pk, 0, &mut blk);
        assert!(!blk.contains(&kept) && blk.iter().filter(|f| f.ends_with("same.blk")).count() == 1, "{blk:?}");
        assert_eq!(
            crate::fsx::read_ci(Path::new(&wt), "content/pkg_local/gameData/units/tankModels/same.blk").unwrap().as_deref(),
            Some("the newer contents")
        );
        std::fs::create_dir_all(pk.join("gameData/units/tankModels")).unwrap();
        std::fs::write(pk.join("gameData/units/tankModels/same.blk"), "an even older copy").unwrap();
        assert!(fix_pkg_local_case(&wt));
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "the older contents");
        assert_eq!(std::fs::read_to_string(tm.join("same.blk.2.td3-conflict")).unwrap(), "an even older copy");
        assert_eq!(std::fs::read_to_string(tm.join("same.blk")).unwrap(), "the newer contents");
    }

    #[derive(Clone, Copy)]
    struct Fail {
        forward: &'static [usize],
        restore: &'static [usize],
    }
    fn apply_with_failures(p: &Paths, wt: &str, changes: &[Change], f: Fail) -> Res<String> {
        inject::fail_writes_at(&[f.forward, f.restore].concat());
        let out = apply_changes(p, wt, "t", changes);
        inject::clear();
        out
    }

    const THREE_FILES: [(&str, Option<&str>); 3] = [
        ("UserMissions/Empester/a.blk", Some("a-old")),
        ("UserMissions/Empester/b.blk", Some("b-old")),
        ("UserMissions/Empester/c.blk", None),
    ];

    fn three_changes() -> [Change; 3] {
        [ch(THREE_FILES[0].0, THREE_FILES[0].1, "a-new"), ch(THREE_FILES[1].0, THREE_FILES[1].1, "b-new"), ch(THREE_FILES[2].0, THREE_FILES[2].1, "c-new")]
    }

    fn seed_three(wt: &str) {
        for (rel, before) in THREE_FILES {
            if let Some(b) = before {
                std::fs::write(Path::new(wt).join(rel), b).unwrap();
            }
        }
    }

    fn read_three(wt: &str) -> (Option<String>, Option<String>, Option<String>) {
        let r = |rel: &str| std::fs::read_to_string(Path::new(wt).join(rel)).ok();
        (r(THREE_FILES[0].0), r(THREE_FILES[1].0), r(THREE_FILES[2].0))
    }

    #[test]
    fn failed_restore_keeps_the_backup_and_reports_the_files() {
        let (_d, p, wt) = setup();
        seed_three(&wt);
        let e = apply_with_failures(&p, &wt, &three_changes(), Fail { forward: &[2], restore: &[3] }).unwrap_err();
        assert!(e.contains("b.blk"), "says which write failed: {e}");
        assert!(e.contains("backup was kept"), "{e}");
        assert!(e.contains("UserMissions/Empester/a.blk"), "says which file is still changed: {e}");
        let listed = list_backups(&p).unwrap();
        assert_eq!(listed.len(), 1, "{e}");
        let id = listed[0].id.clone();
        assert!(e.contains(&id) && e.contains(&p.backups_dir().join(&id).display().to_string()), "{e}");
        assert_eq!(std::fs::read_to_string(Path::new(&wt).join("UserMissions/Empester/a.blk")).unwrap(), "a-new");
        assert_eq!(restore_backup(&p, &id).unwrap(), 3);
        assert_eq!(read_three(&wt), (Some("a-old".into()), Some("b-old".into()), None));
        assert!(list_backups(&p).unwrap().is_empty());
    }

    #[test]
    fn failed_forward_write_with_a_good_undo_removes_everything() {
        let (d, p, wt) = setup();
        seed_three(&wt);
        let e = apply_with_failures(&p, &wt, &three_changes(), Fail { forward: &[2], restore: &[] }).unwrap_err();
        assert!(e.contains("All files were put back as they were"), "{e}");
        assert_eq!(read_three(&wt), (Some("a-old".into()), Some("b-old".into()), None));
        assert!(list_backups(&p).unwrap().is_empty(), "nothing to undo: no backup left behind");
        assert!(!p.backups_dir().read_dir().unwrap().flatten().any(|e| e.path().is_dir()), "and no empty reserved dir");
        assert!(!d.path().join("data/lab/runs").exists(), "nor a run record");
    }

    #[test]
    fn failed_record_write_cleans_the_reserved_dir() {
        let (d, p, wt) = setup();
        seed_three(&wt);
        std::fs::create_dir_all(&p.data_dir).unwrap();
        std::fs::write(p.data_dir.join("lab"), "not a folder").unwrap();
        let changes = three_changes();
        let e = apply_changes_with_snapshot(&p, &wt, "t", &changes, Some(&serde_json::json!({"format":1}))).unwrap_err();
        assert!(!e.is_empty());
        assert_eq!(read_three(&wt), (Some("a-old".into()), Some("b-old".into()), None), "no game file changed");
        assert!(list_backups(&p).unwrap().is_empty(), "the reserved backup was cleaned up");
        let left: Vec<_> = p.backups_dir().read_dir().map(|rd| rd.flatten().map(|e| e.file_name()).collect()).unwrap_or_default();
        assert!(left.is_empty(), "no reserved artifacts left: {left:?}");
        assert!(!d.path().join("data/lab/runs").exists());
    }

    #[test]
    fn concurrent_runs_reserve_distinct_ids_and_write_complete_records() {
        let (_d, p, wt) = setup();
        let wt = std::sync::Arc::new(wt);
        let mut ids = vec![];
        std::thread::scope(|s| {
            let handles: Vec<_> = (0..6)
                .map(|n| {
                    let p = p.clone();
                    let wt = wt.clone();
                    s.spawn(move || {
                        apply_changes(&p, &wt, &format!("run {n}"), &[ch(&format!("UserMissions/Empester/run{n}.blk"), None, &format!("run {n}"))])
                    })
                })
                .collect();
            for h in handles {
                ids.push(h.join().unwrap().unwrap());
            }
        });
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "ids must be distinct: {ids:?}");

        let listed = list_backups(&p).unwrap();
        assert_eq!(listed.len(), ids.len());
        for (n, id) in ids.iter().enumerate() {
            let dir = p.backups_dir().join(id);
            let info: BackupInfo = serde_json::from_str(&std::fs::read_to_string(dir.join("backup.json")).unwrap()).unwrap();
            assert_eq!(info.id, *id);
            assert!(info.label.starts_with("run "), "{}", info.label);
            let run = info.label["run ".len()..].parse::<usize>().unwrap();
            assert_eq!(info.files.len(), 1);
            assert_eq!(info.files[0].path, format!("UserMissions/Empester/run{run}.blk"));
            assert_eq!(info.files[0].sha_after, sha256_hex(format!("run {run}").as_bytes()));
            assert!(n < ids.len());
        }
        for id in &ids {
            restore_backup(&p, id).unwrap();
        }
        assert!(list_backups(&p).unwrap().is_empty());
        for n in 0..6 {
            assert!(!Path::new(&*wt).join(format!("UserMissions/Empester/run{n}.blk")).exists(), "run{n}.blk");
        }
    }
}
