// Classifies a ccting exit status. Exit 2 is a usage error (CLI-SPEC-codechi §4), which is what an unknown
// subcommand gives, so it marks a command this ccting does not have.
use crate::probe_exit::ProbeExit;

/// The kind of a probe's exit; `None` (killed by a signal) is `Other`.
pub(crate) fn classify_exit(code: Option<i32>) -> ProbeExit {
    match code {
        Some(0) => ProbeExit::Zero,
        Some(2) => ProbeExit::UnknownCommand,
        _ => ProbeExit::Other,
    }
}
