// The outcome of delete's refusal decision for one symbol.

/// Whether a symbol may be deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Nothing that matters reaches it: delete may go ahead.
    Allowed,
    /// Delete is refused; the sentence names the cause in plain words.
    Refused(String),
}
