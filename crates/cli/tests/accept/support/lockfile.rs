use super::scratch::Scratch;
use std::process::Command;

pub fn lockfile(s: &Scratch) {
    let output = Command::new("cargo").args(["generate-lockfile", "--offline"]).current_dir(s.repo()).output().unwrap();
    assert!(output.status.success(), "cargo generate-lockfile: {}", String::from_utf8_lossy(&output.stderr));
}
