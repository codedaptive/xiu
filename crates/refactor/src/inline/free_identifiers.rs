use std::ops::Range;
use super::language::Language;

pub(super) fn free_identifiers(text: &str, language: Language) -> Result<Vec<Range<usize>>, String> {
    let _ = (text, language);
    todo!()
}
