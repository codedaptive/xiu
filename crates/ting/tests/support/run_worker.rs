use std::ffi::OsStr;
use std::process::{Command, Output};
use std::time::Duration;

pub fn run_worker(name: &str, env: &[(&str, &OsStr)], bound: Duration) -> Result<Output, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
    let mut command = Command::new(exe);
    command.args([name, "--exact", "--nocapture", "--test-threads=1"]);
    command.envs(env.iter().copied());
    super::run_held(command, bound)
}
