// How a caller in Ting's B2 answer reaches the symbol: the `kind` field of one `by` entry.

/// The kind of one B2 caller: a call, a reference, or a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallerKind {
    /// The caller calls the symbol.
    Call,
    /// The caller names the symbol without calling it.
    Reference,
    /// The caller is a test; `allow_test_callers` lets delete go ahead over these alone.
    Test,
}
