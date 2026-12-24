use crate::found_symbol::FoundSymbol;
use crate::parse::not_found_or_candidates;
use crate::parse::parse_answer;
use crate::stale_hash::StaleHash;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;

#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    #[serde(default)]
    not_indexed: serde_json::Value,
}

#[derive(serde::Deserialize)]
struct NotIndexed {
    id: String,
    file: String,
    hash: String,
}

pub(crate) fn parse_symbol(text: &str) -> Result<SymbolAnswer, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(SymbolAnswer::Stale { hash });
    }
    if matches!(shape.not_indexed, serde_json::Value::Bool(true) | serde_json::Value::String(_)) {
        let NotIndexed { id, file, hash } = parse_answer(text)?;
        return Ok(SymbolAnswer::NotIndexed { id, file, hash });
    }
    if let Some(answer) =
        not_found_or_candidates(text, |message| SymbolAnswer::NotFound { message }, SymbolAnswer::Ambiguous)?
    {
        return Ok(answer);
    }
    Ok(SymbolAnswer::Found(parse_answer::<FoundSymbol>(text)?))
}
