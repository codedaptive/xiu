use crate::language::Language;
use crate::symbol_run::{LineKind, classify_line, closes_unopened};
use crate::{SymbolLineRange, SymbolLinesRefusal};

pub fn symbol_lines(
    text: &str,
    start_line: usize,
    end_line: usize,
    language: &str,
) -> Result<SymbolLineRange, SymbolLinesRefusal> {
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    if start_line == 0 || end_line < start_line || end_line > lines.len() {
        return Err(SymbolLinesRefusal::OutsideFile { start_line, end_line, line_count: lines.len() });
    }
    let language = match language {
        "rust" => Some(Language::Rust),
        "python" => Some(Language::Python),
        _ => None,
    };
    let mut first = start_line;
    for line in (1..start_line).rev() {
        let raw = lines[line - 1];
        let raw = raw.strip_suffix('\n').unwrap_or(raw);
        match classify_line(raw.strip_suffix('\r').unwrap_or(raw), language) {
            LineKind::Run if line + 1 == first => first = line,
            LineKind::Blank | LineKind::Comment => continue,
            LineKind::Run => return Err(SymbolLinesRefusal::PartedRun { line }),
            LineKind::BlockComment => return Err(SymbolLinesRefusal::BlockComment { line }),
            LineKind::Unreadable => return Err(SymbolLinesRefusal::Unreadable { line }),
            LineKind::Code(code) => {
                check_code(&code, language, line)?;
                break;
            }
        }
    }
    Ok(SymbolLineRange { start_line: first, end_line })
}

fn check_code(code: &str, language: Option<Language>, line: usize) -> Result<(), SymbolLinesRefusal> {
    match language {
        Some(Language::Rust) if code.starts_with("#[") => return Err(SymbolLinesRefusal::PartedRun { line }),
        None if code.starts_with(['@', '[']) || code.starts_with("#[") => {
            return Err(SymbolLinesRefusal::Annotation { line });
        }
        _ => {}
    }
    match closes_unopened(code, language) {
        Some(true) => Err(SymbolLinesRefusal::MultiLineAttribute { line }),
        None => Err(SymbolLinesRefusal::Unreadable { line }),
        Some(false) => Ok(()),
    }
}
