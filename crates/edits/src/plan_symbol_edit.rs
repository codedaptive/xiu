use crate::newlines_before::newlines_before;
use crate::{line_span, StringEditPlan, SymbolRefusal};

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
    if start_line.checked_sub(1) != Some(newlines_before(text.as_bytes(), start_byte)) {
        return Err(SymbolRefusal::SpanMismatch);
    }
    if span != old_source {
        return Err(SymbolRefusal::OldSourceNotFound);
    }
    let new_text = [&text[..start_byte], new_source, &text[end_byte..]].concat();
    Ok(StringEditPlan { lines_changed: line_span(&new_text, start_byte, start_byte + new_source.len()), new_text })
}
