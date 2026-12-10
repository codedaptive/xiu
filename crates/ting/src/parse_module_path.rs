// Reads ccting's C1 `module-path` answer text into a ModulePathAnswer.
use crate::module_path_answer::ModulePathAnswer;
use crate::parse_answer::parse_answer;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

/// The keys that decide which answer the text is. Keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    unsupported: Option<String>,
    not_found: Option<IgnoredAny>,
}

/// A not-found answer's keys.
#[derive(serde::Deserialize)]
struct Missing {
    file: String,
    hash: Option<String>,
    language: String,
    not_found: String,
}

/// `unsupported` is Unsupported; then `not_found` is NotFound, and anything else is Found. Text that is not that
/// JSON is `Unreadable`.
pub(crate) fn parse_module_path(text: &str) -> Result<ModulePathAnswer, TingError> {
    let shape: Shape = parse_answer(text)?;
    if let Some(reason) = shape.unsupported {
        return Ok(ModulePathAnswer::Unsupported { reason });
    }
    if shape.not_found.is_none() {
        return Ok(ModulePathAnswer::Found(parse_answer(text)?));
    }
    let missing: Missing = parse_answer(text)?;
    Ok(ModulePathAnswer::NotFound {
        file: missing.file,
        hash: missing.hash,
        language: missing.language,
        message: missing.not_found,
    })
}
