use crate::{line_span, StringEditPlan, SymbolRefusal};

/// Plans an `edit` change in memory: replaces the symbol's span `text[start_byte..end_byte]` with `new_source`,
/// leaving every byte outside the span as it was. `text` is the file's on-disk text and the byte offsets and
/// 1-based `start_line` are Ting's over it, unconverted (CRLF counts as two bytes). `old_source` and `new_source`
/// come in the file's own line endings (the caller converts them); the planner does no line-ending work. Refused
/// when the span lies outside the text, does not fall on character boundaries or start on `start_line`, or its
/// text differs from `old_source`. The changed lines are those `new_source` covers in the new text.
pub fn plan_symbol_edit(
    text: &str,
    start_line: usize,
    start_byte: usize,
    end_byte: usize,
    old_source: &str,
    new_source: &str,
) -> Result<StringEditPlan, SymbolRefusal> {
    if start_byte > end_byte || end_byte > text.len() {
        return Err(SymbolRefusal::SpanOutsideText);
    }
    let Some(span) = text.get(start_byte..end_byte) else {
        return Err(SymbolRefusal::SpanMismatch);
    };
    let newlines_before = text.as_bytes()[..start_byte].iter().filter(|&&b| b == b'\n').count();
    // start_line 0 names no line, so checked_sub turns it into a mismatch rather than an underflow.
    if start_line.checked_sub(1) != Some(newlines_before) {
        return Err(SymbolRefusal::SpanMismatch);
    }
    if span != old_source {
        return Err(SymbolRefusal::OldSourceNotFound);
    }
    let new_text = [&text[..start_byte], new_source, &text[end_byte..]].concat();
    Ok(StringEditPlan { lines_changed: line_span(&new_text, start_byte, start_byte + new_source.len()), new_text })
}
