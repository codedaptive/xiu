use super::free_identifiers::free_identifiers;
use super::known_name::known_name;
use super::language::Language;
use super::InlineParam;

pub(super) fn check_names(text: &str, params: &[InlineParam], language: Language, site: &str) -> Result<(), String> {
    for span in free_identifiers(text, language).map_err(|f| format!("cannot be read safely: {f}"))? {
        let tail = text[span.end..].trim_start();
        let macro_call = language == Language::Rust && tail.starts_with('!') && !tail.starts_with("!=");
        let id = &text[span];
        if !macro_call && params.iter().any(|p| p.name.as_deref() == Some(id)) {
            continue;
        }
        if !known_name(id, macro_call, language) {
            return Err(format!("names `{id}`, which may not be in scope at {site}"));
        }
    }
    Ok(())
}
