use super::scratch::Scratch;
use std::process::Command;

pub fn check(s: &Scratch, args: &[&str]) {
    let (program, rest) = args.split_first().unwrap();
    let output = Command::new(program)
        .args(rest)
        .current_dir(s.repo())
        .env("CARGO_TARGET_DIR", s.empty_dir("cargo-target"))
        .env("CARGO_NET_OFFLINE", "true")
        .env("PYTHONPYCACHEPREFIX", s.empty_dir("pycache"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{program} {rest:?}: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
