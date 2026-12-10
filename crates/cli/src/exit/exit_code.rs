/// ccxiu's exit codes, one per kind of ending (docs/spec/SPEC-xiu-surface.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    /// The command did what was asked (written, or planned on a dry run).
    Done,
    /// The change was refused.
    Refused,
    /// The command line could not be read.
    Usage,
    /// A service the command needs is not available.
    Unavailable,
    /// A file changed since the caller read it.
    Stale,
    /// The disk or file system failed.
    DiskFailed,
}
