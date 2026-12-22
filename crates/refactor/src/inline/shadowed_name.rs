use crate::language::Language;
use super::bound_names::bound_names;
use super::free_identifier_strings::free_identifier_strings;
use super::InlineParam;

pub(super) fn shadowed_name(
    body: &str,
    params: &[InlineParam],
    file_binds: &[String],
    language: Language,
) -> Result<Option<String>, String> {
    let local = bound_names(body, language, false)?;
    for id in free_identifier_strings(body, language)? {
        if params.iter().any(|p| p.name.as_deref() == Some(id.as_str())) || local.contains(&id) {
            continue;
        }
        if file_binds.iter().any(|name| name == &id || name == "*") {
            return Ok(Some(id));
        }
    }
    Ok(None)
}
