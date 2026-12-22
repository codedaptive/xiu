use crate::{CutSymbolRefusal, SymbolCut};

pub fn cut_symbol(
    content: &[u8],
    start_line: usize,
    end_line: usize,
    name: &str,
    language: &str,
) -> Result<SymbolCut, CutSymbolRefusal> {
    let text = String::from_utf8_lossy(content);
    let symbol = crate::symbol_lines(&text, start_line, end_line, language).map_err(CutSymbolRefusal::Lines)?;
    Ok(SymbolCut {
        symbol,
        removed: crate::remove_symbol_lines(content, symbol.start_line, end_line, name)
            .map_err(CutSymbolRefusal::Remove)?,
        text: text
            .split_inclusive('\n')
            .take(symbol.end_line)
            .skip(symbol.start_line - 1)
            .collect::<String>(),
    })
}
