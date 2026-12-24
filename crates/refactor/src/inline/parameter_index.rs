use super::bound_at::bound_at;
use super::form::Form;
use super::inline_language::InlineLanguage;
use std::ops::Range;
use ting::InlineParam;

pub(super) fn parameter_index(
    body: &str, span: &Range<usize>, params: &[InlineParam], forms: &[Form], language: InlineLanguage,
) -> Option<usize> {
    let tail = body[span.end..].trim_start();
    if language == InlineLanguage::Rust && tail.starts_with('!') && !tail.starts_with("!=") {
        return None;
    }
    let name = &body[span.clone()];
    if bound_at(forms, name, span.start) {
        return None;
    }
    params.iter().position(|p| p.name.as_deref() == Some(name))
}
