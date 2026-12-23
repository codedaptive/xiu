use super::PathForm;
use crate::place_span;
use ting::ReferencePlace;

pub(crate) fn path_use(text: &str, place: &ReferencePlace) -> Option<PathForm> {
    let (end, _) = place_span(text.as_bytes(), place.line, place.col, place.end_col)?;
    let mut before = text[..end].rsplit('\n').next()?;
    if before.ends_with('.') {
        return Some(PathForm::Dotted);
    }
    let line_start = end - before.len();
    let mut segments = Vec::new();
    while let Some(left) = before.strip_suffix("::") {
        before = left.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');
        let segment = &left[before.len()..];
        if segment.is_empty() || segment.starts_with(char::is_numeric) {
            return Some(PathForm::Unread);
        }
        segments.push(segment.to_owned());
    }
    if follows_separator(before) {
        return Some(PathForm::Unread);
    }
    match segments.last().map(String::as_str) {
        None => Some(PathForm::Bare),
        Some("self" | "super" | "Self") => Some(PathForm::Unread),
        Some(_) => {
            segments.reverse();
            Some(PathForm::Path { start: line_start + before.len(), end, segments })
        }
    }
}

fn follows_separator(mut before: &str) -> bool {
    before = before.trim_end();
    while let Some(comment) = before.strip_suffix("*/") {
        let Some((left, _)) = comment.rsplit_once("/*") else { break };
        before = left.trim_end();
    }
    before.ends_with("::")
}
