use crate::has_whole_name::has_whole_name;
use crate::{RemoveRefusal, RemovedSymbol};

pub fn remove_symbol_lines(
    content: &[u8],
    start_line: usize,
    end_line: usize,
    name: &str,
    dollar: bool,
) -> Result<RemovedSymbol, RemoveRefusal> {
    if end_line < start_line {
        return Err(RemoveRefusal::EmptyRange { start_line, end_line });
    }
    let lines: Vec<&[u8]> = content.split_inclusive(|b| *b == b'\n').collect();
    if start_line == 0 || end_line > lines.len() {
        return Err(RemoveRefusal::OutsideFile {
            start_line,
            end_line,
            line_count: lines.len(),
        });
    }
    let before: usize = lines[..start_line - 1].iter().map(|l| l.len()).sum();
    let removed: usize = lines[start_line - 1..end_line].iter().map(|l| l.len()).sum();
    let after = before + removed;
    if !has_whole_name(&content[before..after], name, dollar) {
        return Err(RemoveRefusal::NameNotInRange {
            name: name.to_string(),
            start_line,
            end_line,
        });
    }
    let mut kept = content[..before].to_vec();
    kept.extend_from_slice(&content[after..]);
    Ok(RemovedSymbol {
        content: kept,
        start_line,
        end_line,
        offset: before,
    })
}
