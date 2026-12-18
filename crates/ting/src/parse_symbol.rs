use crate::found_symbol::FoundSymbol;
use crate::not_found_or_candidates::not_found_or_candidates;
use crate::parse_answer::parse_answer;
use crate::stale_hash::StaleHash;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;

#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
}

pub(crate) fn parse_symbol(text: &str) -> Result<SymbolAnswer, TingError> {
    if parse_answer::<Shape>(text)?.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(SymbolAnswer::Stale { hash });
    }
    if let Some(answer) =
        not_found_or_candidates(text, |message| SymbolAnswer::NotFound { message }, SymbolAnswer::Ambiguous)?
    {
        return Ok(answer);
    }
    Ok(SymbolAnswer::Found(parse_answer::<FoundSymbol>(text)?))
}
