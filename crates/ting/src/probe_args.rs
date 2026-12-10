// The one replaceable piece saying which ccting command runs with which flags. The spec names no probe for a part, so
// the probe is kept here alone.

/// The arguments of a probe: `--version` for availability, `<command> --help` for one command of a part.
pub(crate) fn probe_args(command: Option<&str>) -> Vec<&str> {
    match command {
        None => vec!["--version"],
        Some(command) => vec![command, "--help"],
    }
}
