// Runs one ccting probe with no input and its output discarded: only how it exits is read.
use crate::classify_exit::classify_exit;
use crate::probe_exit::ProbeExit;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs `ccting` with `args` and classifies its exit; a program that cannot be started is `Other`.
pub(crate) fn run_probe(ccting: &Path, args: &[&str]) -> ProbeExit {
    Command::new(ccting)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_or(ProbeExit::Other, |status| classify_exit(status.code()))
}
