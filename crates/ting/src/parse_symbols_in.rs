// Reads ccting's A2 `symbols-in` answer text into a SymbolsInAnswer.
use crate::file_symbols::FileSymbols;
use crate::parse_answer::parse_answer;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;

/// The keys that decide which answer the text is. Keys it does not name (`indexState`, `staleFiles`) are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    not_found: Option<String>,
}

/// A stale answer: only the disk hash is read from it.
#[derive(serde::Deserialize)]
struct StaleHash {
    hash: String,
}

/// `stale: true` is Stale (its hash required), checked first so a stale answer is never read for lines; then
/// `not_found` is NotFound, and anything else is Found. Text that is not that JSON is `Unreadable`.
pub(crate) fn parse_symbols_in(text: &str) -> Result<SymbolsInAnswer, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(SymbolsInAnswer::Stale { hash });
    }
    match shape.not_found {
        Some(message) => Ok(SymbolsInAnswer::NotFound { message }),
        None => Ok(SymbolsInAnswer::Found(parse_answer::<FileSymbols>(text)?)),
    }
}
