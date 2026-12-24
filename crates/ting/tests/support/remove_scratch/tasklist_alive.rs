use super::pid_listed::pid_listed;

pub fn tasklist_alive(success: bool, stdout: &str, stderr: &str, pid: u32) -> Result<bool, String> {
    if !success {
        return Err(format!("tasklist for process {pid} failed: {}", stderr.trim()));
    }
    Ok(pid_listed(stdout, pid))
}
