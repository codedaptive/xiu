use crate::file_symbols::FileSymbols;
use crate::parse_answer::parse_answer;
use crate::stale_hash::StaleHash;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;

#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    not_found: Option<String>,
}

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
