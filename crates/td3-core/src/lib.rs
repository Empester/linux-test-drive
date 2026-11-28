//! Linux-native backend for Empester Test Drive 1.0 Linux, rebuilt from the Windows build's
//! observable behaviour (see ../../NOTES.md). Pure Rust, no GUI dependencies, so it builds
//! and tests without WebKit.

pub mod accessories;
pub mod backup;
pub mod decorations;
pub mod customization;
pub mod installation;
pub mod lab;
pub mod course;
pub mod fsx;
pub mod game;
pub mod legacy;
pub mod mem;
pub mod tools;
pub mod net;
pub mod skins;
pub mod terrain;
pub mod wt;

use std::path::{Path, PathBuf};

pub type Res<T> = Result<T, String>;

pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Where the app keeps things. `exe_dir` holds the shipped `database/` and `maps/`.
#[derive(Clone, Debug)]
pub struct Paths {
    pub exe_dir: PathBuf,
    pub data_dir: PathBuf,
}

impl Paths {
    pub fn settings_file(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }
    pub fn backups_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
    /// `<dir>/<ground|air|naval>/<vehicle id>.png`. The name must not end in `Vehicle_Previews`:
    /// the UI treats such a folder as War Thunder's own (`Tank_Previews/` …) layout.
    pub fn previews_dir(&self) -> PathBuf {
        self.data_dir.join("Assets").join("previews")
    }
    /// Where earlier Linux builds put the pictures (flat, one folder).
    pub fn legacy_previews_dir(&self) -> PathBuf {
        self.data_dir.join("Assets").join("Vehicle_Previews")
    }
    pub fn databases_dir(&self, dev: bool) -> PathBuf {
        self.data_dir.join(if dev { "databases-dev" } else { "databases" })
    }
}

/// The folder the app lives in: the AppImage's folder when run as one (the image itself is read-only),
/// otherwise the folder holding the executable.
pub fn app_home(exe_dir: &Path) -> PathBuf {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .and_then(|a| a.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| exe_dir.to_path_buf())
}

/// Everything the app saves (settings, backups, pictures, databases, the web view's cache) goes in
/// `data/` beside the app, so nothing is spread around the system. If that folder can't be written
/// (the app sits in a read-only place such as `/usr`), `~/.local/share/empester-test-drive` is used.
pub fn default_data_dir(exe_dir: &Path) -> PathBuf {
    let beside = app_home(exe_dir).join("data");
    if std::fs::create_dir_all(&beside).is_ok() && writable(&beside) {
        return beside;
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("empester-test-drive")
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".write-test");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

// ---- settings: the frontend owns the schema, we only persist the JSON object ----

pub fn load_settings(p: &Paths) -> Res<serde_json::Value> {
    match std::fs::read_to_string(p.settings_file()) {
        Ok(s) => Ok(serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({}))),
        Err(_) => Ok(serde_json::json!({})),
    }
}

pub fn save_settings(p: &Paths, v: &serde_json::Value) -> Res<()> {
    std::fs::create_dir_all(&p.data_dir).map_err(err)?;
    let tmp = p.data_dir.join("settings.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).map_err(err)?).map_err(err)?;
    std::fs::rename(&tmp, p.settings_file()).map_err(err)
}

// ---- backgrounds ----

const BG_STEM: &str = "__background";

pub fn remove_background(p: &Paths) -> Res<()> {
    if let Ok(rd) = std::fs::read_dir(&p.data_dir) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(BG_STEM) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(())
}

/// Copies a picture/video into the data dir and returns its new path.
pub fn copy_background(p: &Paths, src: &str) -> Res<String> {
    let ext = Path::new(src)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !["png", "jpg", "jpeg", "webp", "mp4", "webm"].contains(&ext.as_str()) {
        return Err("Pick a PNG, JPG or WebP picture, or an MP4 or WebM video.".into());
    }
    remove_background(p)?;
    std::fs::create_dir_all(&p.data_dir).map_err(err)?;
    let dst = p.data_dir.join(format!("{BG_STEM}.{ext}"));
    std::fs::copy(src, &dst).map_err(err)?;
    Ok(dst.to_string_lossy().into_owned())
}

pub fn open_path(path: &str) -> Res<()> {
    // folders open in Dolphin when it is installed (KDE's file manager), otherwise in whatever the desktop uses
    let dolphin = std::path::Path::new(path).is_dir()
        && std::env::var("PATH").map(|p| p.split(':').any(|d| std::path::Path::new(d).join("dolphin").is_file())).unwrap_or(false)
        && std::env::var("XDG_CURRENT_DESKTOP").map(|d| d.to_uppercase().contains("KDE")).unwrap_or(false);
    std::process::Command::new(if dolphin { "dolphin" } else { "xdg-open" })
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't open {path}: {e}"))
}
