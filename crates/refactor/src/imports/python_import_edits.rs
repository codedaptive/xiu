// The Python import writer.

use super::parse_python_from::parse_python_from;
use super::python_from::PythonFrom;
use super::python_insert_after::python_insert_after;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

const FUTURE: &str = "__future__";

/// The Python import writer: the line edits that leave the file importing `item` with `from <new_module> import
/// <item>` (keeping an `as` alias the old import had) and no longer from `old_module`; or a refusal, and then nothing
/// is edited. Plain `import m` lines are never edited, but count as imports when the new line is placed after the
/// last unindented import. An import touching the item in a form it cannot rewrite safely is refused: a glob from
/// `old_module`, a relative or `__future__` import, one inside a block, a backslash continuation or a moved name
/// sharing a line of a multi-line import, and an import from another module binding the name the new line binds.
pub fn python_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let froms = read_froms(item, old, new, imports)?;
    if old == FUTURE || new == FUTURE {
        return Err(refuse(0, "a __future__ import"));
    }
    let entry = froms
        .iter()
        .filter(|(_, f)| f.module == old)
        .find_map(|(_, f)| f.names.iter().find(|n| n.name == item));
    let alias = entry.and_then(|n| n.alias.as_deref());
    let bound = alias.unwrap_or(item);
    let clash = froms.iter().find(|(_, f)| {
        f.module != old
            && f.module != new
            && f.names.iter().any(|n| n.alias.as_deref().unwrap_or(&n.name) == bound)
    });
    if let Some((import, _)) = clash {
        return Err(refuse(import.line, "a different item of the same name"));
    }
    let new_line = match alias {
        Some(alias) => format!("from {new} import {item} as {alias}"),
        None => format!("from {new} import {item}"),
    };
    let already = froms.iter().any(|(i, f)| {
        f.module == new && !indented(i) && f.names.iter().any(|n| n.name == item)
    });
    let mut edits = Vec::new();
    let mut replaced = false;
    for (import, from) in froms.iter().filter(|(_, f)| f.module == old) {
        if let Some(pos) = from.names.iter().position(|n| n.name == item) {
            let have_new = already || replaced;
            replaced |= old_import_edits(import.line, from, pos, have_new, &new_line, &mut edits)?;
        }
    }
    if !already && !replaced {
        let line = imports
            .iter()
            .filter(|i| !indented(i))
            .map(|i| i.line + i.text.matches('\n').count())
            .max()
            .unwrap_or_else(|| python_insert_after(leading_lines));
        edits.push(ImportEdit::InsertAfter { line, text: new_line });
    }
    edits.sort_by_key(|e| match e {
        ImportEdit::Replace { line, .. } | ImportEdit::Delete { line } => (*line, 0),
        ImportEdit::InsertAfter { line, .. } => (*line, 1),
    });
    Ok(edits)
}

/// Every `from` import the writer can read, each with its C2 line; a refusal for the first touching import in a
/// form the writer will not rewrite.
fn read_froms<'a>(
    item: &str,
    old: &str,
    new: &str,
    imports: &'a [ImportLine],
) -> Result<Vec<(&'a ImportLine, PythonFrom)>, ImportRefusal> {
    let mut froms = Vec::new();
    for import in imports.iter().filter(|i| !is_plain(i)) {
        let parsed = parse_python_from(import);
        let by_name = import.names.iter().any(|n| n == item) || has_word(&import.text, item);
        if by_name || parsed.as_ref().is_ok_and(|f| f.module == old && is_glob(f)) {
            check_touching(import, &parsed, old, new)?;
        }
        if let Ok(from) = parsed {
            froms.push((import, from));
        }
    }
    Ok(froms)
}

fn check_touching(
    import: &ImportLine,
    parsed: &Result<PythonFrom, ImportRefusal>,
    old: &str,
    new: &str,
) -> Result<(), ImportRefusal> {
    if indented(import) {
        return Err(refuse(import.line, "an import inside a block"));
    }
    let from = parsed.as_ref().map_err(Clone::clone)?;
    let form = if from.module.starts_with('.') {
        "a relative import"
    } else if [from.module.as_str(), old, new].contains(&FUTURE) {
        "a __future__ import"
    } else if from.module == old && is_glob(from) {
        "a glob import"
    } else {
        return Ok(());
    };
    Err(refuse(import.line, form))
}

/// The edits for one import from the old module naming the item at `pos`, starting at line `start`. A sole name is
/// replaced by `new_line`, or deleted when the file already has it; answers whether it was replaced.
fn old_import_edits(
    start: usize,
    from: &PythonFrom,
    pos: usize,
    have_new: bool,
    new_line: &str,
    edits: &mut Vec<ImportEdit>,
) -> Result<bool, ImportRefusal> {
    let last = start + from.lines - 1;
    if from.names.len() == 1 {
        edits.push(match have_new {
            true => ImportEdit::Delete { line: start },
            false => ImportEdit::Replace {
                line: start,
                text: format!("{new_line}{}", from.comment.as_deref().unwrap_or("")),
            },
        });
        edits.extend((start + 1..=last).map(|line| ImportEdit::Delete { line }));
        return Ok(!have_new);
    }
    if from.lines == 1 {
        edits.push(ImportEdit::Replace { line: start, text: without(from, pos) });
        return Ok(false);
    }
    // Deleting the name's line is safe only when nothing else sits on it: no other name and no parenthesis.
    let line = from.names[pos].line;
    if line == start || line == last || from.names.iter().filter(|n| n.line == line).count() > 1 {
        return Err(refuse(start, "an import form the writer does not read"));
    }
    edits.push(ImportEdit::Delete { line });
    Ok(false)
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

fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(ident)
            && !text[i + word.len()..].chars().next().is_some_and(ident)
    })
}

fn is_plain(import: &ImportLine) -> bool {
    (import.text.trim_start().strip_prefix("import")).is_some_and(|r| r.starts_with(char::is_whitespace))
}

fn indented(import: &ImportLine) -> bool {
    import.text.starts_with(char::is_whitespace)
}

fn is_glob(from: &PythonFrom) -> bool {
    from.names.iter().any(|n| n.name == "*")
}

fn refuse(line: usize, form: &'static str) -> ImportRefusal {
    ImportRefusal::UnsafeForm { line, form }
}
