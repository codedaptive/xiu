// The module path a file's items are named by, from Ting's C1 answer.

/// Ting's C1 answer: how other files name a file's items, e.g. crate::receipts::receipt (Rust) or pkg.mod (Python).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulePath(pub String);
