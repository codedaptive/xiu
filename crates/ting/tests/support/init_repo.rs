use super::{run_held, CALL_BOUND};
use std::process::Command;

pub fn init_repo(path: &std::path::Path) -> Result<(), String> {
    for (program, flag) in [("git", "-q"), ("ccting", "-y")] {
        let mut command = Command::new(program);
        command.args(["init", flag]).arg(path);
        let output = run_held(command, CALL_BOUND)?;
        if !output.status.success() {
            return Err(format!(
                "{program} init failed: status {}; stdout: {}; stderr: {}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    Ok(())
}
