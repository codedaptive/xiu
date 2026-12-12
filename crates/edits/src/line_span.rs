use crate::LinesChanged;

/// The lines of `new_text` that the byte span `[start, end)` touches, as one 1-based inclusive `[first, last]`
/// pair (one pair over the new file's lines: a whole-file `write` is `[1, n]`, or `[]` when the file is empty;
/// `replace_all` runs from the first to the last changed line). An empty span (a deletion)
/// names the line it sits on. Both ends are clamped to the text; lines are counted by `\n` bytes, so LF and
/// CRLF both work; a CR-only text counts as one line.
pub fn line_span(new_text: &str, start: usize, end: usize) -> LinesChanged {
    if new_text.is_empty() {
        return LinesChanged(None);
    }
    let bytes = new_text.as_bytes();
    let newlines_before = |at: usize| bytes[..at].iter().filter(|&&b| b == b'\n').count();
    let lines = newlines_before(bytes.len()) + usize::from(!new_text.ends_with('\n'));
    let start = start.min(bytes.len());
    let end = end.min(bytes.len()).max(start);
    let first = (1 + newlines_before(start)).min(lines);
    let last = if end > start { (1 + newlines_before(end - 1)).min(lines) } else { first };
    LinesChanged(Some((first, last)))
}
