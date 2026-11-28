//! Resolve the optional Qt shell without starting GTK or keeping both toolkits alive.
use std::path::{Path,PathBuf};
use serde_json::{json,Value};
fn root() -> PathBuf {
    let here=std::env::current_exe().ok().and_then(|p|p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let candidates=[std::env::var_os("TD3_SHELL_DIR").map(PathBuf::from).unwrap_or_default(),here,
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist/Empester-Test-Drive-1.0-Linux")];
    candidates.into_iter().find(|p|!p.as_os_str().is_empty()&&p.join("empester-qt").is_file()&&p.join("td3-host").is_file()).unwrap_or_default()
}
fn qt_ready(root:&Path)->bool {
    !root.as_os_str().is_empty() && root.join("frontend/index.html").is_file()
        && ["bridge.js","folders.js","browser.js"].iter().all(|n|root.join("native-qt").join(n).is_file())
        && std::process::Command::new(root.join("empester-qt")).arg("--check")
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s|s.success())
}
#[tauri::command]
pub fn runtime_info()->Value {json!({"active":"gtk","gtk":true,"qt":qt_ready(&root())})}
pub fn maybe_start_qt(data:&Path) {
    let selected=std::env::var("TD3_SHELL").ok().or_else(||std::fs::read_to_string(data.join("settings.json")).ok()
        .and_then(|s|serde_json::from_str::<Value>(&s).ok()).and_then(|s|s["shell"].as_str().map(str::to_owned))).unwrap_or_else(||"gtk".into());
    if selected!="qt"{return;}
    let root=root();
    if !qt_ready(&root){eprintln!("Qt shell is unavailable; starting GTK. Install the Qt 6 WebEngine runtime or reinstall the dual-shell package.");return;}
    use std::os::unix::process::CommandExt;
    let error=std::process::Command::new(root.join("empester-qt"))
        .env("TD3_DATA_DIR",data).env("TD3_EXE_DIR",&root)
        .env("TD3_LAUNCHER",std::env::current_exe().unwrap_or_else(|_|root.join("empester-test-drive")))
        .exec();
    eprintln!("Could not start Qt ({error}); starting GTK.");
}

/// System mode reuses the desktop's installed button artwork inside the existing app title bar.
pub fn decoration_style(data: &Path) -> String {
    std::fs::read_to_string(data.join("settings.json")).ok()
        .and_then(|s|serde_json::from_str::<Value>(&s).ok())
        .and_then(|s|s["windowFrame"].as_str().map(str::to_owned))
        .filter(|s|s=="app").unwrap_or_else(||"system".into())
}
