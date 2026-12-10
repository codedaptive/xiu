// Reads a part B or C answer text into a Lookup of its typed answer.
use crate::completeness::Completeness;
use crate::lookup::Lookup;
use crate::parse_answer::parse_answer;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;
use serde::de::{DeserializeOwned, IgnoredAny};

/// The keys that decide which answer the text is. Keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    not_found: Option<String>,
    candidates: Option<IgnoredAny>,
    message: Option<IgnoredAny>,
}

/// An ambiguous answer's candidates.
#[derive(serde::Deserialize)]
struct Candidates {
    candidates: Vec<SymbolPlace>,
}

/// Ting's guidance when its index is not caught up or its query did not run. Its `indexState` and `staleFiles` are
/// ignored.
#[derive(serde::Deserialize)]
struct Guidance {
    message: String,
    completeness: Completeness,
}

/// `not_found` is NotFound, decided first because Ting's not-found answer also carries an empty `candidates`;
/// then `candidates` is Ambiguous; then a top-level `message` is NotCaughtUp, which needs both `message` and
/// `completeness`; anything else is Answered as `T`. Text that is not that JSON is `Unreadable`.
pub(crate) fn parse_lookup<T: DeserializeOwned>(text: &str) -> Result<Lookup<T>, TingError> {
    let shape: Shape = parse_answer(text)?;
    if let Some(message) = shape.not_found {
        return Ok(Lookup::NotFound { message });
    }
    if shape.candidates.is_some() {
        return Ok(Lookup::Ambiguous(parse_answer::<Candidates>(text)?.candidates));
    }
    if shape.message.is_some() {
        let Guidance { message, completeness } = parse_answer(text)?;
        return Ok(Lookup::NotCaughtUp { message, completeness });
    }
    Ok(Lookup::Answered(parse_answer(text)?))
}
