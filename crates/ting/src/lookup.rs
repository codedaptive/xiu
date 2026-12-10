// What a part B or C call answers for the symbol it was given: the answer, the candidates, not found, or not caught up.
use crate::completeness::Completeness;
use crate::symbol_place::SymbolPlace;

/// The symbol argument of a part B or C call matched one symbol (`Answered`, with Ting's answer), several
/// (`Ambiguous`), or none (`NotFound`, an exit-0 answer, not an error).
///
/// `Ambiguous` keeps every candidate in Ting's order, never deduplicated or narrowed to one. Candidates may repeat
/// an id, so each keeps its `start_line`.
///
/// `NotCaughtUp`: Ting's index is not caught up (or its query did not run), so it gave guidance in place of an
/// answer. A caller refuses it with exit 3 (Ting did not answer the question; SPEC-xiu-surface exit 3). `message` is
/// Ting's text, and `completeness` says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup<T> {
    Answered(T),
    Ambiguous(Vec<SymbolPlace>),
    NotFound { message: String },
    NotCaughtUp { message: String, completeness: Completeness },
}
