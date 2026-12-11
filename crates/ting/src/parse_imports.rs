// Reads ccting's C2 `imports` answer text into an ImportsAnswer.
use crate::imports_answer::ImportsAnswer;
use crate::parse_answer::parse_answer;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

/// The keys that decide which answer the text is. Keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    unsupported: Option<String>,
    not_found: Option<IgnoredAny>,
    #[serde(default)]
    stale: bool,
}

/// A stale answer: only the file and its disk hash are read from it.
#[derive(serde::Deserialize)]
struct StaleFile {
    file: String,
    hash: Option<String>,
}

/// A not-found answer's keys.
#[derive(serde::Deserialize)]
struct Missing {
    file: String,
    hash: Option<String>,
    not_found: String,
}

/// `unsupported` is Unsupported; then `not_found` is NotFound; then `stale: true` is Stale, so a stale answer is never
/// read for imports; anything else is Found. Text that is not that JSON is `Unreadable`.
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
