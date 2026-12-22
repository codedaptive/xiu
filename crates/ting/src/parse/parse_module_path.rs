use crate::module_path_answer::ModulePathAnswer;
use crate::parse::parse_answer;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

#[derive(serde::Deserialize)]
struct Shape {
    unsupported: Option<String>,
    not_found: Option<IgnoredAny>,
}

#[derive(serde::Deserialize)]
struct Missing {
    file: String,
    hash: Option<String>,
    language: String,
    not_found: String,
}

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
