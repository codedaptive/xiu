use crate::candidates::Candidates;
use crate::parse_answer::parse_answer;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

#[derive(serde::Deserialize)]
struct Shape {
    not_found: Option<String>,
    candidates: Option<IgnoredAny>,
}

pub(crate) fn not_found_or_candidates<A>(
    text: &str,
    not_found: impl FnOnce(String) -> A,
    ambiguous: impl FnOnce(Vec<SymbolPlace>) -> A,
) -> Result<Option<A>, TingError> {
    let shape: Shape = parse_answer(text)?;
    if let Some(message) = shape.not_found {
        return Ok(Some(not_found(message)));
    }
    if shape.candidates.is_some() {
        return Ok(Some(ambiguous(parse_answer::<Candidates>(text)?.candidates)));
    }
    Ok(None)
}
