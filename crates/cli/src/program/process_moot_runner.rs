use super::find_mootx01;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub struct ProcessMootRunner;

impl cli::MootRunner for ProcessMootRunner {
    fn locate(&self, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
        find_mootx01(env)
    }

    fn run(&self, program: &Path, args: &[String], deadline: Instant) -> bool {
        let Ok(mut child) = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        while Instant::now() < deadline {
            match child.try_wait() {
                Ok(Some(status)) => return status.success(),
                Ok(None) => std::thread::sleep(Duration::from_millis(10).min(deadline.saturating_duration_since(Instant::now()))),
                Err(_) => break,
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        false
    }
}
