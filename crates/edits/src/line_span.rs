use crate::newlines_before::newlines_before;
use crate::LinesChanged;

pub fn line_span(new_text: &str, start: usize, end: usize) -> LinesChanged {
    if new_text.is_empty() {
        return LinesChanged(None);
    }
    let bytes = new_text.as_bytes();
    let lines = newlines_before(bytes, bytes.len()) + usize::from(!new_text.ends_with('\n'));
    let start = start.min(bytes.len());
    let end = end.min(bytes.len()).max(start);
    let first = (1 + newlines_before(bytes, start)).min(lines);
    let last = if end > start { (1 + newlines_before(bytes, end - 1)).min(lines) } else { first };
    LinesChanged(Some((first, last)))
}
