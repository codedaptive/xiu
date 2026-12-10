// Removes one symbol's lines from a file's content, after checking the range and the name against it.

use crate::{RemoveRefusal, RemovedSymbol};

/// Removes lines `start_line..=end_line` of `content`, each with its own line ending (LF or CRLF), and keeps
/// every other byte. `start_line` and `end_line` are 1-based and both included, as Ting gives them (Ting's
/// SPEC-codegraph-server-2026-10-30.md rule 33; SPEC-ting-xiu A1 `symbol`). A last line with no final newline is
/// a line. Checking that `name` is a whole identifier in the range is the name half of the target check
/// (CHARTER-xiu "What is always true" 3); the caller passes the bytes it read from disk. Refuses, changing nothing, on an empty or inverted
/// range, a range outside the file, or a name not in the range.
pub fn remove_symbol_lines(
    content: &[u8],
    start_line: usize,
    end_line: usize,
    name: &str,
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
    if !has_whole_identifier(&content[before..after], name.as_bytes()) {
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
    })
}

/// Whether `name` occurs in `text` with no identifier byte joined to either side. An empty name is never found.
fn has_whole_identifier(text: &[u8], name: &[u8]) -> bool {
    if name.is_empty() || name.len() > text.len() {
        return false;
    }
    (0..=text.len() - name.len()).any(|at| {
        text[at..].starts_with(name)
            && (at == 0 || !is_identifier_byte(text[at - 1]))
            && text.get(at + name.len()).is_none_or(|b| !is_identifier_byte(*b))
    })
}

/// A byte that may be part of an identifier. A byte of 0x80 or more may belong to a Unicode identifier, so it
/// counts as joined: the check refuses rather than match inside a longer name.
fn is_identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}
