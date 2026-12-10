// The edits that take a moved name out of the file's Python imports of its old module.

use super::python_from::PythonFrom;
use super::{ImportEdit, ImportRefusal};

/// The edits for one import from the old module, starting at file line `start`, that names the moved item at `pos`
/// of its names. A sole name: the import is replaced by `new_line` (a one-line import's trailing comment kept), or
/// deleted when `have_new` says the file already imports the item from the new module; the other lines of a
/// multi-line import are deleted. A sole name's import is replaced where it stands rather than deleted with the new
/// line added after the last import: the file then imports the item from the new module, with fewer edits. With
/// other names: a one-line import is rewritten without the name, and a multi-line import loses the name's line,
/// refused as "a moved name sharing a line of a multi-line import" when another name or a parenthesis shares it.
/// Answers the edits and whether `new_line` was written.
pub(crate) fn python_old_import_edits(
    start: usize,
    from: &PythonFrom,
    pos: usize,
    have_new: bool,
    new_line: &str,
) -> Result<(Vec<ImportEdit>, bool), ImportRefusal> {
    let last = start + from.lines - 1;
    if from.names.len() == 1 {
        let first = match have_new {
            true => ImportEdit::Delete { line: start },
            false => ImportEdit::Replace {
                line: start,
                text: format!("{new_line}{}", from.comment.as_deref().unwrap_or("")),
            },
        };
        let rest = (start + 1..=last).map(|line| ImportEdit::Delete { line });
        return Ok((std::iter::once(first).chain(rest).collect(), !have_new));
    }
    if from.lines == 1 {
        return Ok((vec![ImportEdit::Replace { line: start, text: without(from, pos) }], false));
    }
    // Deleting the name's line is safe only when nothing else sits on it: no other name and no parenthesis.
    let line = from.names[pos].line;
    if line == start || line == last || from.names.iter().filter(|n| n.line == line).count() > 1 {
        return Err(ImportRefusal::UnsafeForm {
            line: start,
            form: "a moved name sharing a line of a multi-line import",
        });
    }
    Ok((vec![ImportEdit::Delete { line }], false))
}

/// The one-line import without the name at `pos`, parentheses and trailing comment kept.
fn without(from: &PythonFrom, pos: usize) -> String {
    let names: Vec<String> = (from.names.iter().enumerate())
        .filter(|(i, _)| *i != pos)
        .map(|(_, n)| match &n.alias {
            Some(alias) => format!("{} as {alias}", n.name),
            None => n.name.clone(),
        })
        .collect();
    let list = names.join(", ");
    let list = if from.parenthesized { format!("({list})") } else { list };
    format!("from {} import {list}{}", from.module, from.comment.as_deref().unwrap_or(""))
}
