//! Read the installed decoration from KDE's own configuration; never copy personal theme files into the project.
use crate::Res;
pub fn theme() -> Res<serde_json::Value> {
    let output=std::process::Command::new("python3")
        .args(["-I","-c",include_str!("../../../scripts/kde_decorations.py")])
        .stdin(std::process::Stdio::null()).output()
        .map_err(|e|format!("Could not read KDE decorations: {e}"))?;
    if !output.status.success(){return Err("Could not read the installed KDE decoration.".into());}
    serde_json::from_slice(&output.stdout).map_err(crate::err)
}
