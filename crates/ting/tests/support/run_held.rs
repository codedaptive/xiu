use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Capture(PathBuf);

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn capture(stream: &str) -> Result<(Capture, File), String> {
    let path = std::env::temp_dir().join(format!(
        "ting-{stream}-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let file = File::create_new(&path)
        .map_err(|e| format!("could not create {}: {e}", path.display()))?;
    Ok((Capture(path), file))
}

pub fn run_held(mut command: Command, bound: Duration) -> Result<Output, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (out, stdout) = capture("stdout")?;
    let (err, stderr) = capture("stderr")?;
    let child = command.stdin(Stdio::null()).stdout(stdout).stderr(stderr).spawn();
    drop(command);
    let child = child.map_err(|e| format!("could not start {program}; it must be on PATH: {e}"))?;
    let status = wait_held(child, bound, &program)?;
    let stdout = fs::read(&out.0).map_err(|e| format!("{program}: read stdout failed: {e}"))?;
    let stderr = fs::read(&err.0).map_err(|e| format!("{program}: read stderr failed: {e}"))?;
    Ok(Output { status, stdout, stderr })
}

fn wait_held(mut child: Child, bound: Duration, program: &str) -> Result<ExitStatus, String> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| format!("{program}: try_wait failed: {e}"))? {
            return Ok(status);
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
