// Ting's B2 answer as this crate takes it. The ting client's types are mapped onto it by the caller, so this crate
// stays free of the client and its tests are given the answer as data.
use crate::delete::caller::Caller;

/// Ting's B2 answer for one symbol: whether it is reached, by whom, and whether a caller is outside this repository.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reachability {
    /// True when anything reaches the symbol.
    pub reached: bool,
    /// The callers that reach it.
    pub by: Vec<Caller>,
    /// True when a caller is outside this repository's working folder or across a workspace boundary Ting knows.
    pub from_outside: bool,
}
