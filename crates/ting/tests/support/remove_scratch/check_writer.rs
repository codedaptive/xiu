use super::is_alive::is_alive;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub fn check_writer(path: &Path) -> Result<(), String> {
    let marker = path.join(".ccting/writer.pid");
    let kept = |reason: String| format!("{}: {reason}; folder kept: {}", marker.display(), path.display());
    let text = match fs::read_to_string(&marker) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(kept(e.to_string())),
    };
    let pid: u32 = text.trim().parse().map_err(|e| kept(format!("unreadable pid {text:?}: {e}")))?;
    if is_alive(pid).map_err(kept)? {
        return Err(kept(format!("process {pid} is alive")));
    }
    Ok(())
}
