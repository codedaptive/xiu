use std::fs::{self, File};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub fn run_held(mut command: Command, bound: Duration) -> Result<Output, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let path = std::env::temp_dir().join(format!(
        "ting-stderr-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let stderr = File::create_new(&path)
        .map_err(|e| format!("could not create {}: {e}", path.display()))?;
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr)
        .spawn();
    drop(command);
    let result = child
        .map_err(|e| format!("could not start {program}; it must be on PATH: {e}"))
        .and_then(|child| wait_held(child, &path, bound, &program));
    let _ = fs::remove_file(path);
    result
}

fn wait_held(mut child: Child, path: &Path, bound: Duration, program: &str) -> Result<Output, String> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| format!("{program}: try_wait failed: {e}"))? {
            let stderr = fs::read(path).map_err(|e| format!("{program}: read stderr failed: {e}"))?;
            return Ok(Output { status, stdout: vec![], stderr });
        }
        let remaining = bound.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            child.kill().map_err(|e| format!("{program}: kill failed: {e}"))?;
            child.wait().map_err(|e| format!("{program}: wait failed: {e}"))?;
            return Err(format!("{program} did not answer within {bound:?}; killed it"));
        }
        std::thread::sleep(remaining.min(Duration::from_millis(50)));
    }
}
