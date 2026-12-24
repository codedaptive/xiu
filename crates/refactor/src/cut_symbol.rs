use crate::dollar_language::dollar_language;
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
    let symbol = crate::symbol_lines(content, start_line, end_line, start_col, end_col, language)
        .map_err(CutSymbolRefusal::Lines)?;
    Ok(SymbolCut {
        symbol,
        removed: crate::remove_symbol_lines(content, symbol.start_line, end_line, name, dollar_language(language))
            .map_err(CutSymbolRefusal::Remove)?,
        text: crate::symbol_text(&text, symbol),
    })
}
