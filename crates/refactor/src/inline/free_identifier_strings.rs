use super::inline_language::InlineLanguage;
use super::free_identifiers::free_identifiers;

pub(super) fn free_identifier_strings(text: &str, language: InlineLanguage) -> Result<Vec<String>, String> {
    free_identifiers(text, language).map(|spans| spans.into_iter().map(|span| text[span].to_owned()).collect())
}
