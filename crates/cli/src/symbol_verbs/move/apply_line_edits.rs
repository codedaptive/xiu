use files::Eol;
use refactor::ImportEdit::{self, Delete, InsertAfter, Replace};

pub(super) fn apply_line_edits(
    content: &str, mut edits: Vec<ImportEdit>, eol: Eol,
) -> Result<String, String> {
    let ending = match eol { Eol::Lf => "\n", Eol::Crlf => "\r\n" };
    let mut lines: Vec<_> = std::iter::once(String::new())
        .chain(content.split_inclusive('\n').map(String::from)).collect();
    edits.sort_by_key(|edit| match edit {
        InsertAfter { line, .. } => (*line, true),
        Replace { line, .. } | Delete { line } => (*line, false),
    });
    let mut changed = None;
    let mut inserts = vec![Vec::new(); lines.len()];
    for edit in edits.into_iter().rev() {
        let (line, text) = match edit {
            InsertAfter { line, text } => {
                inserts.get_mut(line).ok_or_else(|| format!("invalid insertion at {line}"))?.push(text);
                continue;
            }
            Delete { line } => (line, String::new()),
            Replace { line, text } => (line, text + ending),
        };
        if changed == Some(line) { return Err(format!("conflicting edits on line {line}")); }
        if line == 0 || line >= lines.len() { return Err(format!("invalid line {line}")); }
        lines[line] = text;
        changed = Some(line);
    }
    let mut output = String::new();
    for (line, additions) in lines.into_iter().zip(inserts) {
        output.push_str(&line);
        for text in additions.into_iter().rev() {
            if !output.is_empty() && !output.ends_with('\n') { output.push_str(ending); }
            output.push_str(&text);
            output.push_str(ending);
        }
    }
    Ok(output)
}
