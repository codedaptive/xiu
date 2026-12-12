// One entry of the `by` list in Ting's B2 answer.
use crate::delete::caller_kind::CallerKind;

/// One caller that reaches the symbol: its id, where it is, and how it reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// The caller's symbol id.
    pub id: String,
    /// The file the caller is in.
    pub file: String,
    /// The line of the reach in that file.
    pub line: u32,
    /// How the caller reaches the symbol.
    pub kind: CallerKind,
}
