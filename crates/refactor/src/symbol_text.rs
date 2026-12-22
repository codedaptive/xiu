use crate::SymbolLineRange;

pub fn symbol_text(text: &str, range: SymbolLineRange) -> String {
    text.split_inclusive('\n')
        .take(range.end_line)
        .skip(range.start_line.saturating_sub(1))
        .collect()
}
