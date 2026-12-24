use super::bound_at::bound_at;
use super::form::Form;
use super::inline_language::InlineLanguage;
use super::free_identifiers::free_identifiers;
use super::known_name::known_name;
use ting::InlineParam;

pub(super) fn check_names(
    text: &str, params: &[InlineParam], forms: &[Form], language: InlineLanguage, site: &str,
) -> Result<(), String> {
    for span in free_identifiers(text, language).map_err(|f| format!("cannot be read safely: {f}"))? {
        let tail = text[span.end..].trim_start();
        let macro_call = language == InlineLanguage::Rust && tail.starts_with('!') && !tail.starts_with("!=");
        let id = &text[span.clone()];
        if bound_at(forms, id, span.start) {
            continue;
        }
        if !macro_call && params.iter().any(|p| p.name.as_deref() == Some(id)) {
            continue;
        }
        if !known_name(id, macro_call, language) {
            return Err(format!("names `{id}`, which may not be in scope at {site}"));
        }
    }
    Ok(())
}
