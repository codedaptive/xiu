// The module path a file's items are named by, from Ting's C1 answer.

/// C1's path as Ting gives it, e.g. crate::receipts::receipt (Rust) or pkg.mod (Python); in Rust it names the crate
/// as `crate`, and the Rust writer spells it for a file of another crate with ModuleCrates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulePath(pub String);
