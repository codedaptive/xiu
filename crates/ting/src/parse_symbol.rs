// Reads ccting's A1 `symbol` answer text into a SymbolAnswer.
use crate::found_symbol::FoundSymbol;
use crate::parse_answer::parse_answer;
use crate::symbol_answer::SymbolAnswer;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

/// The keys that decide which answer the text is, read without reading any symbol's lines. Keys it does not name
/// (`indexState`, `staleFiles`) are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    not_found: Option<String>,
    candidates: Option<IgnoredAny>,
}

/// A stale answer: only the disk hash is read from it.
#[derive(serde::Deserialize)]
struct StaleHash {
    hash: String,
}

/// An ambiguous answer's candidates.
#[derive(serde::Deserialize)]
struct Candidates {
    candidates: Vec<SymbolPlace>,
}

/// `stale: true` is Stale (its hash required), decided first so a stale answer is never read for lines; then
/// `not_found` is NotFound, `candidates` is Ambiguous, and anything else is Found. Text that is not that JSON
/// is `Unreadable`.
pub(crate) fn parse_symbol(text: &str) -> Result<SymbolAnswer, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(SymbolAnswer::Stale { hash });
    }
    if let Some(message) = shape.not_found {
        return Ok(SymbolAnswer::NotFound { message });
    }
    match shape.candidates {
        Some(_) => Ok(SymbolAnswer::Ambiguous(parse_answer::<Candidates>(text)?.candidates)),
        None => Ok(SymbolAnswer::Found(parse_answer::<FoundSymbol>(text)?)),
    }
}
