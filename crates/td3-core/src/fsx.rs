//! Case-insensitive path handling. The Windows app relied on NTFS ignoring case
//! (`gameData` vs `gamedata`, `UserMissions`...); Linux needs it done by hand.
use std::path::{Component, Path, PathBuf};

/// Reject absolute paths and `..`; War Thunder-relative paths only.
pub fn safe_rel(rel: &str) -> Result<PathBuf, String> {
    let p = Path::new(rel);
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(s) => out.push(s),
            Component::CurDir => {}
            _ => return Err(format!("Refusing to touch {rel}")),
        }
    }
    if out.as_os_str().is_empty() {
        return Err(format!("Refusing to touch {rel}"));
    }
    Ok(out)
}

/// Resolve `rel` under `root`, matching each existing component ignoring ASCII case.
/// Components that don't exist yet keep the case given by the caller.
pub fn resolve_ci(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = safe_rel(rel)?;
    let mut cur = root.to_path_buf();
    let mut missing = false;
    for c in rel.components() {
        let name = c.as_os_str();
        if !missing {
            let exact = cur.join(name);
            if exact.symlink_metadata().is_ok() {
                cur = exact;
                continue;
            }
            let found = std::fs::read_dir(&cur).ok().and_then(|rd| {
                rd.flatten().find(|e| {
                    e.file_name().to_string_lossy().eq_ignore_ascii_case(&name.to_string_lossy())
                })
            });
            if let Some(e) = found {
                cur = e.path();
                continue;
            }
            missing = true;
        }
        cur.push(name);
    }
    Ok(cur)
}

pub fn read_ci(root: &Path, rel: &str) -> Result<Option<String>, String> {
    let p = resolve_ci(root, rel)?;
    match std::fs::read(&p) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Can't read {rel}: {e}")),
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}
