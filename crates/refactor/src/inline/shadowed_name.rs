use super::bound_names::bound_names;
use super::free_identifiers::free_identifiers;
use super::language::Language;
use super::InlineParam;

pub(super) fn shadowed_name(
    body: &str,
    params: &[InlineParam],
    file_binds: &[String],
    language: Language,
) -> Result<Option<String>, String> {
    let local = bound_names(body, language, false)?;
    for span in free_identifiers(body, language)? {
        let tail = body[span.end..].trim_start();
        if language == Language::Rust && tail.starts_with('!') && !tail.starts_with("!=") {
            continue;
        }
        let id = &body[span];
        if params.iter().any(|p| p.name.as_deref() == Some(id)) || local.iter().any(|name| name == id) {
            continue;
        }
        if file_binds.iter().any(|name| name == id) {
            return Ok(Some(id.to_owned()));
        }
    }
    Ok(None)
}
