// What a part B call answers for the symbol it was given: the answer, the candidates, or not found.
use crate::symbol_place::SymbolPlace;

/// The symbol argument of a part B call matched one symbol (`Answered`, with Ting's answer), several
/// (`Ambiguous`), or none (`NotFound`, an exit-0 answer, not an error).
///
/// `Ambiguous` keeps every candidate in Ting's order, never deduplicated or narrowed to one. Candidates may repeat
/// an id because of a Ting defect, and callers refuse when they do, so each keeps its `start_line`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup<T> {
    Answered(T),
    Ambiguous(Vec<SymbolPlace>),
    NotFound { message: String },
}
