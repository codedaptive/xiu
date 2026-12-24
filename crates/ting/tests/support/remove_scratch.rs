use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

pub fn remove_scratch(root: &Path, created: &Path, path: &Path) -> Result<(), String> {
    check_contained(root, created, path)?;
    check_writer(path)?;
    if cfg!(unix) {
        check_handles(path)?;
    }
    fs::remove_dir_all(path).map_err(|e| format!("remove {}: {e}", path.display()))
}

fn check_contained(root: &Path, created: &Path, path: &Path) -> Result<(), String> {
    let refuse = |reason: String| Err(format!("refused to remove {}: {reason}", path.display()));
    if path != created {
        return refuse(format!("the folder created is {}", created.display()));
    }
    if path.parent() != Some(root) {
        return refuse(format!("not directly under {}", root.display()));
    }
    match fs::symlink_metadata(path) {
        Err(e) => refuse(e.to_string()),
        Ok(metadata) if metadata.is_symlink() => refuse("it is a symlink".into()),
        Ok(metadata) if !metadata.is_dir() => refuse("it is not a folder".into()),
        Ok(_) => Ok(()),
    }
}

fn check_writer(path: &Path) -> Result<(), String> {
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

fn is_alive(pid: u32) -> Result<bool, String> {
    let pid = pid.to_string();
    if cfg!(windows) {
        let filter = format!("PID eq {pid}");
        let output = Command::new("tasklist")
            .args(["/FI", &filter, "/NH"])
            .output()
            .map_err(|e| format!("run tasklist for process {pid}: {e}"))?;
        return Ok(String::from_utf8_lossy(&output.stdout).contains(&pid));
    }
    Command::new("kill")
        .args(["-0", &pid])
        .output()
        .map(|output| output.status.success())
        .map_err(|e| format!("run kill -0 {pid}: {e}"))
}

fn check_handles(path: &Path) -> Result<(), String> {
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
