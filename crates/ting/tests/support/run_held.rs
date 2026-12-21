use super::CALL_BOUND;
use std::fs::{self, File};
use std::io;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub fn run_held(command: &mut Command) -> io::Result<Option<Output>> {
    let path = std::env::temp_dir().join(format!(
        "ting-stderr-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create_new(&path)?)
        .spawn();
    command.stderr(Stdio::null());
    let result = child.and_then(|child| wait_held(child, &path));
    let _ = fs::remove_file(path);
    result
}

fn wait_held(mut child: Child, path: &std::path::Path) -> io::Result<Option<Output>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(Output { status, stdout: vec![], stderr: fs::read(path)? }));
        }
        let remaining = CALL_BOUND.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(remaining.min(Duration::from_millis(50)));
    }
}
