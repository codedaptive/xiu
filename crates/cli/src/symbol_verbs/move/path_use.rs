use crate::symbol_verbs::rename::place_span;
use ting::ReferencePlace;

pub(super) fn path_use(text: &str, place: &ReferencePlace) -> Option<bool> {
    let (start, _) = place_span(text.as_bytes(), place.line, place.col, place.end_col)?;
    let before = &text[..start];
    Some(before.ends_with("::") || before.ends_with('.'))
}
