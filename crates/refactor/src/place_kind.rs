// The kind of a place in Ting's B1 answer.

/// The kind of a place in Ting's B1 answer (docs/spec/SPEC-ting-xiu.md B1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceKind {
    /// Where the symbol is defined.
    Definition,
    /// Where the symbol is used.
    Use,
    /// Where the symbol is imported.
    Import,
    /// A test function's name that carries the symbol's name as a word.
    TestName,
}
