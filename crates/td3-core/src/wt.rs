//! Finding War Thunder on Linux (Steam native or Proton) and detecting a running game.
use crate::fsx::resolve_ci;
use std::path::{Path, PathBuf};

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// A usable install has `aces.vromfs.bin` at its root.
pub fn check_wt(dir: &str) -> bool {
    resolve_ci(Path::new(dir), "aces.vromfs.bin").map(|p| p.is_file()).unwrap_or(false)
}

/// Accept the install folder itself, or any folder inside it (e.g. `linux64`, `win64`).
pub fn resolve_wt(path: &str) -> Result<String, String> {
    let mut cur = Some(Path::new(path));
    for _ in 0..4 {
        let Some(c) = cur else { break };
        if c.join("aces.vromfs.bin").is_file() {
            return Ok(c.to_string_lossy().into_owned());
        }
        cur = c.parent();
    }
    Err("Not a full War Thunder install (no aces.vromfs.bin).".into())
}

pub fn steam_roots() -> Vec<PathBuf> {
    let Some(h) = home() else { return vec![] };
    [
        ".local/share/Steam",
        ".steam/steam",
        ".steam/root",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        "snap/steam/common/.local/share/Steam",
    ]
    .iter()
    .map(|r| h.join(r))
    .filter(|p| p.is_dir())
    .collect()
}

/// Extract every `"path"  "<dir>"` from a libraryfolders.vdf.
pub fn parse_library_paths(vdf: &str) -> Vec<String> {
    vdf.lines()
        .filter_map(|l| {
            let mut q = l.trim().split('"').filter(|s| !s.trim().is_empty());
            (q.next()? == "path").then(|| q.next().map(|v| v.replace("\\\\", "\\")))?
        })
        .collect()
}

pub fn find_wt() -> Vec<String> {
    let mut libs: Vec<PathBuf> = vec![];
    for root in steam_roots() {
        libs.push(root.clone());
        if let Ok(v) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            libs.extend(parse_library_paths(&v).into_iter().map(PathBuf::from));
        }
    }
    let mut out: Vec<String> = vec![];
    for l in libs {
        let d = l.join("steamapps/common/War Thunder");
        let s = d.to_string_lossy().into_owned();
        if check_wt(&s) && !out.iter().any(|o| std::fs::canonicalize(o).ok() == std::fs::canonicalize(&d).ok()) {
            out.push(s);
        }
    }
    out
}

pub fn find_dev_server() -> Vec<String> {
    let Some(h) = home() else { return vec![] };
    ["Games/War Thunder Dev", "Games/WarThunderDev", ".local/share/WarThunderDev", "WarThunderDev", "War Thunder Dev"]
        .iter()
        .map(|r| h.join(r).to_string_lossy().into_owned())
        .chain(steam_roots().into_iter().map(|r| r.join("steamapps/common/War Thunder Dev").to_string_lossy().into_owned()))
        .filter(|d| check_wt(d))
        .collect()
}

/// Paths of running War Thunder executables: native `aces`, or `aces.exe` under Proton/Wine.
pub fn running_games() -> Vec<String> {
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir("/proc") else { return out };
    for e in rd.flatten() {
        if !e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let exe = e.path().join("exe");
        if let Ok(t) = std::fs::read_link(&exe) {
            if t.file_name().is_some_and(|n| n == "aces") {
                out.push(t.to_string_lossy().into_owned());
                continue;
            }
        }
        if let Ok(cmd) = std::fs::read(e.path().join("cmdline")) {
            for arg in cmd.split(|b| *b == 0) {
                let a = String::from_utf8_lossy(arg);
                if a.to_ascii_lowercase().ends_with("aces.exe") {
                    out.push(wine_to_unix(&a));
                    break;
                }
            }
        }
    }
    out
}

fn wine_to_unix(p: &str) -> String {
    let p = p.replace('\\', "/");
    match p.strip_prefix("Z:").or_else(|| p.strip_prefix("z:")) {
        Some(rest) => rest.to_string(),
        None => p,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vdf() {
        let v = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/home/u/.local/share/Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/games/SteamLibrary\"\n\t}\n}";
        assert_eq!(parse_library_paths(v), vec!["/home/u/.local/share/Steam", "/mnt/games/SteamLibrary"]);
    }
    #[test]
    fn wine() {
        assert_eq!(wine_to_unix("Z:\\home\\u\\War Thunder\\win64\\aces.exe"), "/home/u/War Thunder/win64/aces.exe");
    }
    #[test]
    fn resolve_climbs() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("aces.vromfs.bin"), b"x").unwrap();
        std::fs::create_dir(d.path().join("linux64")).unwrap();
        let sub = d.path().join("linux64");
        assert_eq!(resolve_wt(sub.to_str().unwrap()).unwrap(), d.path().to_str().unwrap());
        assert!(resolve_wt("/tmp/definitely-not-wt").is_err());
        assert!(check_wt(d.path().to_str().unwrap()));
    }
}
