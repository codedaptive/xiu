#[cfg(windows)]
use super::tasklist_alive::tasklist_alive;
use std::process::Command;

#[cfg(unix)]
pub fn is_alive(pid: u32) -> Result<bool, String> {
    let output = Command::new("kill")
        .args(["-0", &pid.to_string()])
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .output()
        .map_err(|e| format!("run kill -0 {pid}: {e}"))?;
    if output.status.success() {
        return Ok(true);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.to_lowercase().contains("no such process") {
        return Ok(false);
    }
    Err(format!("kill -0 {pid} failed ({}): {}", output.status, stderr.trim()))
}

#[cfg(windows)]
pub fn is_alive(pid: u32) -> Result<bool, String> {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .map_err(|e| format!("run tasklist for process {pid}: {e}"))?;
    tasklist_alive(
        output.status.success(),
        &String::from_utf8_lossy(&output.stdout),
        &String::from_utf8_lossy(&output.stderr),
        pid,
    )
}
