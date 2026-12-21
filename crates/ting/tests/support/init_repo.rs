use super::{run_held::run_held, CALL_BOUND};
use std::process::Command;

pub fn init_repo(path: &std::path::Path) -> Result<(), String> {
    for (program, flag) in [("git", "-q"), ("ccting", "-y")] {
        let output = run_held(Command::new(program).args(["init", flag]).arg(path))
            .map_err(|e| format!("could not run {program}; it must be on PATH: {e}"))?
            .ok_or_else(|| format!("{program} init did not answer within {} s; killed it", CALL_BOUND.as_secs()))?;
        if !output.status.success() {
            return Err(format!("{program} init failed: {}", String::from_utf8_lossy(&output.stderr)));
        }
    }
    Ok(())
}
