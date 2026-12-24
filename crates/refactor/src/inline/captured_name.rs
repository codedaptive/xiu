use super::bound_at::bound_at;
use super::form::Form;
use super::free_identifier_strings::free_identifier_strings;
use super::free_identifiers::free_identifiers;
use super::parameter_index::parameter_index;
use super::inline_language::InlineLanguage;
use ting::InlineParam;

pub(super) fn captured_name(
    body: &str, params: &[InlineParam], args: &[String], forms: &[Form], language: InlineLanguage,
) -> Result<Option<String>, String> {
    if forms.is_empty() {
        return Ok(None);
    }
    for span in free_identifiers(body, language)? {
        let Some(index) = parameter_index(body, &span, params, forms, language) else {
            continue;
        };
        let mut names = free_identifier_strings(&args[index], language)?.into_iter();
        if let Some(id) = names.find(|id| bound_at(forms, id, span.start)) {
            return Ok(Some(id));
        }
    }
    Ok(None)
}
