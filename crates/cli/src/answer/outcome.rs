/// What a command did: the outcome word of an answer, which also decides its exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The change was written.
    Written,
    /// A dry run: the change was worked out and nothing was written.
    Planned,
    /// The change was refused; nothing was written.
    Refused,
    /// The file changed since the caller read it (its hash no longer matches); nothing was written.
    Stale,
    /// A service the command needs (Code Chi Ting) is not available; nothing was written.
    Unavailable,
    /// The disk or file system failed; nothing is left half-written. The outcome for exit 5 in SPEC-xiu-surface's
    /// exit code table.
    Failed,
}
