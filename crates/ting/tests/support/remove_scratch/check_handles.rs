use std::fs;
use std::path::Path;
use std::process::Command;

pub fn check_handles(path: &Path) -> Result<(), String> {
    let unchecked =
        |e: std::io::Error| format!("open index handles not checked under {}: {e}; folder kept", path.display());
    let real = fs::canonicalize(path).map_err(unchecked)?;
    let output = Command::new("lsof").arg("+D").arg(real).output().map_err(unchecked)?;
    let text = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let open: Vec<&str> = text.lines().filter(|line| line.contains("/.ccting")).collect();
    if open.is_empty() {
        return Ok(());
    }
    Err(format!("open .ccting handle(s) under {}: {}; folder kept", path.display(), open.join("; ")))
}
