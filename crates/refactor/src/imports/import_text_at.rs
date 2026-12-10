// An import's text as the file holds it, from Ting's C2 line.

use super::{ImportLine, ImportRefusal};

/// A copy of `import` whose `text` is the file's own lines at the import: from `line` through `line` plus the
/// number of '\n' in Ting's text, each with a trailing '\r' taken off, joined by '\n'. Ting's text runs from its
/// visibility (`pub`, `pub(crate)`) or keyword to its end (`;` in Rust, the closing `)` of a parenthesized Python
/// import) and carries no indentation or trailing comment; the file's whole lines carry both, so the writers read
/// those from here. `file_lines` are every line of the file, in order. Refused as "an attributed use" when the first
/// of those lines, its leading whitespace trimmed, starts with `#[`: an attribute on the use's own line, which the
/// writers' line edits would drop or keep wrongly. Refused as "an import that does not match the file" when those
/// lines are outside the file, or when the first of them, its leading whitespace trimmed, does not start with the
/// first line of Ting's text, trimmed.
pub(crate) fn import_text_at(import: &ImportLine, file_lines: &[&str]) -> Result<ImportLine, ImportRefusal> {
    let refuse = ImportRefusal::UnsafeForm {
        line: import.line,
        form: "an import that does not match the file",
    };
    let last = import.line + import.text.matches('\n').count();
    let start = import.line.checked_sub(1);
    let lines = start.and_then(|start| file_lines.get(start..last)).ok_or(refuse.clone())?;
    let lines: Vec<&str> = lines.iter().map(|line| line.strip_suffix('\r').unwrap_or(line)).collect();
    let ting_first = import.text.split('\n').next().unwrap_or_default().trim();
    if lines[0].trim_start().starts_with("#[") {
        return Err(ImportRefusal::UnsafeForm { line: import.line, form: "an attributed use" });
    }
    if !lines[0].trim_start().starts_with(ting_first) {
        return Err(refuse);
    }
    Ok(ImportLine {
        text: lines.join("\n"),
        ..import.clone()
    })
}
