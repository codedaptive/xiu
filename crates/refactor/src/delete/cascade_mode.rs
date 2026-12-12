// How far delete goes past the symbol it was asked to delete (SPEC-xiu-surface `delete`, `cascade`).

/// The cascade mode of one delete call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeMode {
    /// Delete the root only.
    Off,
    /// Report the chain B3 finds from the root; remove nothing.
    Preview,
    /// Remove the chain one member at a time, checking each member after the root with B2 first.
    Apply,
}
