// How one probe of ccting ended, classified so the availability rule reads a kind, not a raw exit status.

/// The kind of exit one `ccting` probe gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProbeExit {
    /// Exit 0.
    Zero,
    /// Exit 2, a usage error: what an unknown subcommand gives.
    UnknownCommand,
    /// Any other exit, a kill by a signal, or a program that could not be started.
    Other,
}
