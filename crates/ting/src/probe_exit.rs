// How one probe of ccting ended, classified so the availability rule reads a kind, not a raw exit status.

/// The kind of exit one `ccting` probe gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProbeExit {
    /// Exit 0.
    Zero,
    /// Exit 1: what the installed ccting gives for an unknown command, option or missing argument (CLI-SPEC-codechi
    /// §4 names exit 2 for a usage error).
    UnknownCommand,
    /// Any other exit, a kill by a signal, or a program that could not be started.
    Other,
}
