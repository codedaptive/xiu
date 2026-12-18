use crate::imports_answer::ImportsAnswer;
use crate::parse::parse_answer;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

#[derive(serde::Deserialize)]
struct Shape {
    unsupported: Option<String>,
    not_found: Option<IgnoredAny>,
    #[serde(default)]
    stale: bool,
}

#[derive(serde::Deserialize)]
struct StaleFile {
    file: String,
    hash: Option<String>,
}

#[derive(serde::Deserialize)]
struct Missing {
    file: String,
    hash: Option<String>,
    not_found: String,
}

pub(crate) fn parse_imports(text: &str) -> Result<ImportsAnswer, TingError> {
    let shape: Shape = parse_answer(text)?;
    if let Some(reason) = shape.unsupported {
        return Ok(ImportsAnswer::Unsupported { reason });
    }
    if shape.not_found.is_some() {
        let missing: Missing = parse_answer(text)?;
        return Ok(ImportsAnswer::NotFound { file: missing.file, hash: missing.hash, message: missing.not_found });
    }
    if shape.stale {
        let StaleFile { file, hash } = parse_answer(text)?;
        return Ok(ImportsAnswer::Stale { file, hash });
    }
    Ok(ImportsAnswer::Found(parse_answer(text)?))
}
