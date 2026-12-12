use std::path::Path;
use std::process::Command;

pub fn stop_scratch_server(home: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    if !private_server_running(home) {
        return problems;
    }
    match daemon(home).arg("--stop").output() {
        Err(e) => problems.push(format!("run ccting daemon --stop: {e}")),
        Ok(out) if !out.status.success() => {
            problems.push(format!("ccting daemon --stop {}: {}", out.status, String::from_utf8_lossy(&out.stderr)));
        }
        Ok(_) => {}
    }
    if private_server_running(home) {
        problems.push("private Ting server still running after stop".to_string());
    }
    problems
}

fn private_server_running(home: &Path) -> bool {
    let Ok(out) = daemon(home).output() else { return false };
    String::from_utf8_lossy(&out.stdout).lines().any(|line| {
        line.trim().strip_prefix("state dir:").is_some_and(|dir| Path::new(dir.trim()).starts_with(home))
    })
}

fn daemon(home: &Path) -> Command {
    let mut cmd = Command::new("ccting");
    super::scratch_env::scratch_env(&mut cmd, home);
    cmd.arg("daemon");
    cmd
}
