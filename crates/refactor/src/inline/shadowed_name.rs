use super::inline_language::InlineLanguage;
use super::bound_at::bound_at;
use super::form::Form;
use super::free_identifiers::free_identifiers;
use ting::InlineParam;

pub(super) fn shadowed_name(
    body: &str,
    params: &[InlineParam],
    forms: &[Form],
    file_binds: &[String],
    language: InlineLanguage,
) -> Result<Option<String>, String> {
    for span in free_identifiers(body, language)? {
        let id = &body[span.clone()];
        if params.iter().any(|p| p.name.as_deref() == Some(id)) || bound_at(forms, id, span.start) {
            continue;
        }
        if file_binds.iter().any(|name| name == id || name == "*") {
            return Ok(Some(id.to_owned()));
        }
    }
    Ok(None)
}
