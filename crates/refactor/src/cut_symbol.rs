use crate::{CutSymbolRefusal, SymbolCut};

pub fn cut_symbol(
    content: &[u8],
    start_line: usize,
    end_line: usize,
    start_col: usize,
    end_col: usize,
    name: &str,
    language: &str,
) -> Result<SymbolCut, CutSymbolRefusal> {
    let text = String::from_utf8_lossy(content);
    let symbol = crate::symbol_lines(
        &text, start_line, end_line,
        lossy_column(content, start_line, start_col),
        lossy_column(content, end_line, end_col),
        language,
    ).map_err(CutSymbolRefusal::Lines)?;
    Ok(SymbolCut {
        symbol,
        removed: crate::remove_symbol_lines(content, symbol.start_line, end_line, name)
            .map_err(CutSymbolRefusal::Remove)?,
        text: crate::symbol_text(&text, symbol),
    })
}

fn lossy_column(content: &[u8], line: usize, column: usize) -> usize {
    let bytes = content.split(|&b| b == b'\n').nth(line.saturating_sub(1)).unwrap_or_default();
    String::from_utf8_lossy(&bytes[..column.min(bytes.len())]).len()
}
