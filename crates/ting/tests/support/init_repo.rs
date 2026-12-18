use std::process::Command;

pub fn init_repo(path: &std::path::Path) -> Result<(), String> {
    for (program, flag) in [("git", "-q"), ("ccting", "-y")] {
        let output = Command::new(program)
            .args(["init", flag])
            .arg(path)
            .output()
            .map_err(|e| format!("could not run {program}; it must be on PATH: {e}"))?;
        if !output.status.success() {
            return Err(format!("{program} init failed: {}", String::from_utf8_lossy(&output.stderr)));
        }
    }
    Ok(())
}
