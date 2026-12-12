// Classifies a ccting exit status. Exit 1 is what the installed ccting gives for an unknown command, option or missing
// argument, departing from CLI-SPEC-codechi §4's exit 2 for a usage error, so exit 1 marks a usage error here.
use crate::probe_exit::ProbeExit;

/// The kind of a probe's exit; `None` (killed by a signal) is `Other`.
pub(crate) fn classify_exit(code: Option<i32>) -> ProbeExit {
    match code {
        Some(0) => ProbeExit::Zero,
        Some(1) => ProbeExit::UnknownCommand,
        _ => ProbeExit::Other,
    }
}
