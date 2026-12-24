use super::{BlockEnd, LineKind, classify_line, closes_unopened, odd_count, typescript_block_end};
use crate::language::Language;
use crate::{SymbolLineRange, SymbolLinesRefusal};

pub(crate) fn run_range(
    lines: &[&str],
    start_line: usize,
    end_line: usize,
    language: Option<Language>,
) -> Result<SymbolLineRange, SymbolLinesRefusal> {
    let mut first = start_line;
    let mut line = start_line;
    while line > 1 {
        line -= 1;
        let (kind, top) = read_step(lines, line, first, language)?;
        match kind {
            LineKind::Run if line + 1 == first => {
                first = top;
                line = top;
            }
            LineKind::Blank | LineKind::Comment => continue,
            LineKind::Run if language == Some(Language::Go) => continue,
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

fn read_step(
    lines: &[&str],
    line: usize,
    first: usize,
    language: Option<Language>,
) -> Result<(LineKind, usize), SymbolLinesRefusal> {
    let text = lines[line - 1];
    let (kind, top) = match (language == Some(Language::TypeScript))
        .then(|| typescript_block_end(lines, line)).flatten()
    {
        Some(BlockEnd::Doc { first: top }) if line + 1 == first => (LineKind::Run, top),
        Some(BlockEnd::Several) => return Err(SymbolLinesRefusal::BlockComment { line }),
        Some(_) => return Err(SymbolLinesRefusal::PartedRun { line }),
        None => (classify_line(text, language), line),
    };
    if matches!(language, Some(Language::Go | Language::TypeScript))
        && matches!(kind, LineKind::Run | LineKind::Comment)
    {
        for line in (top..=line).rev() {
            if odd_count(lines[line - 1], "`") {
                return Err(SymbolLinesRefusal::Unreadable { line });
            }
        }
    }
    Ok((kind, top))
}

fn check_code(code: &str, language: Option<Language>, line: usize) -> Result<(), SymbolLinesRefusal> {
    match language {
        Some(Language::Rust) if code.starts_with("#[") => return Err(SymbolLinesRefusal::PartedRun { line }),
        Some(Language::Swift | Language::TypeScript) if code.starts_with('@') => {
            return Err(SymbolLinesRefusal::PartedRun { line });
        }
        Some(Language::Go) if code == ")" => return Ok(()),
        None if code.starts_with(['@', '[']) || code.starts_with("#[") => {
            return Err(SymbolLinesRefusal::Annotation { line });
        }
        _ => {}
    }
    if closes_unopened(code, language) == Some(true) {
        return Err(SymbolLinesRefusal::MultiLineAttribute { line });
    }
    Ok(())
}
