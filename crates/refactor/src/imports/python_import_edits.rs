// The Python import writer.

use super::code_part::code_part;
use super::has_word::has_word;
use super::import_text_at::import_text_at;
use super::parse_python_from::parse_python_from;
use super::python_from::PythonFrom;
use super::python_insert_after::python_insert_after;
use super::python_old_import_edits::python_old_import_edits;
use super::python_refuse_clash::python_refuse_clash;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

const FUTURE: &str = "__future__";

/// The Python import writer: the line edits that leave the file importing `item` from `new_module` and no longer
/// from `old_module`; or a refusal, and then nothing is edited. `imports` is Ting's C2 answer for the file, never a
/// stale one (the caller answers that as stale), and `file_lines` every line of the file, in order: each import's text
/// is read from the file's own lines at its line, as import_text_at answers, so its indentation and trailing comment
/// are the file's. Each import from `old_module` keeps its own binding, its alias else the item's name: when that name
/// is already bound, by an unindented `from <new_module>` import of the item or an earlier import from `old_module`, it
/// loses the item; else it is replaced in place by `from <new_module> import <item>` with its alias, or, when the item
/// shares it with other names, loses the item and that line is added after the last unindented import. With no import
/// from `old_module`, the line is added unless the item's name is already bound. Plain `import m` lines are never
/// edited, but count as imports when a line is placed. An import touches the item when its C2 names or its code (its
/// text before any `#` comment, as a whole word) name the item or a name an old import binds it to, or it is a glob
/// from `old_module`. Refused: an import whose line in the file does not match C2; an import touching the item in a
/// form it cannot rewrite safely (one it cannot read, a glob from `old_module`, a relative or `__future__` import, one
/// inside a block, a backslash continuation or a moved name sharing a line of a multi-line import); any import, plain
/// ones included, binding a name the item is bound by with an entry that is not the item itself; and, as UnsafeMove, a
/// move from or to `__future__`.
pub fn python_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let imports = (imports.iter().map(|import| import_text_at(import, file_lines))).collect::<Result<Vec<_>, _>>()?;
    let read: Vec<_> = (imports.iter().filter(|i| !is_plain(i))).map(|i| (i, parse_python_from(i))).collect();
    let froms: Vec<_> = read.iter().filter_map(|(i, parsed)| Some((*i, parsed.clone().ok()?))).collect();
    let olds: Vec<(usize, &PythonFrom, usize)> = (froms.iter().filter(|(_, f)| f.module == old))
        .filter_map(|(i, f)| Some((i.line, f, f.names.iter().position(|n| n.name == item)?)))
        .collect();
    let mut binds: Vec<&str> = olds.iter().map(|(_, f, pos)| f.names[*pos].alias.as_deref().unwrap_or(item)).collect();
    if binds.is_empty() {
        binds.push(item);
    }
    refuse_touching(&[&[item], &binds[..]].concat(), old, new, &read)?;
    if old == FUTURE || new == FUTURE {
        return Err(ImportRefusal::UnsafeMove { form: "a __future__ import" });
    }
    for name in &binds {
        python_refuse_clash(item, [old, new], name, &froms, imports.iter().filter(|i| is_plain(i)))?;
    }
    let mut bound: Vec<&str> = (froms.iter().filter(|(i, f)| f.module == new && !indented(i)))
        .flat_map(|(_, f)| f.names.iter().filter(|n| n.name == item).map(|n| n.alias.as_deref().unwrap_or(item)))
        .collect();
    let last = imports.iter().filter(|i| !indented(i)).map(|i| i.line + i.text.matches('\n').count()).max();
    let insert_at = last.unwrap_or_else(|| python_insert_after(file_lines));
    let mut edits = Vec::new();
    for (line, from, pos) in &olds {
        let alias = from.names[*pos].alias.as_deref();
        let new_line = format!("from {new} import {item}{}", alias.map(|a| format!(" as {a}")).unwrap_or_default());
        let name = alias.unwrap_or(item);
        let have = bound.contains(&name);
        let (old_edits, wrote) = python_old_import_edits(*line, from, *pos, have, &new_line)?;
        edits.extend(old_edits);
        if !have && !wrote {
            edits.push(ImportEdit::InsertAfter { line: insert_at, text: new_line });
        }
        bound.push(name);
    }
    if olds.is_empty() && !bound.contains(&item) {
        edits.push(ImportEdit::InsertAfter { line: insert_at, text: format!("from {new} import {item}") });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

/// A refusal for the first `from` import, in file order, that touches `words` or globs `old` in a form the writer
/// will not rewrite; `read` holds each `from` import with what parse_python_from answered for it.
fn refuse_touching(
    words: &[&str],
    old: &str,
    new: &str,
    read: &[(&ImportLine, Result<PythonFrom, ImportRefusal>)],
) -> Result<(), ImportRefusal> {
    for (import, parsed) in read {
        let code: Vec<&str> = import.text.split('\n').map(|line| code_part(line, "#")).collect();
        let code = code.join("\n");
        let by_name = words.iter().any(|w| import.names.iter().any(|n| n == w) || has_word(&code, w));
        if by_name || parsed.as_ref().is_ok_and(|f| f.module == old && is_glob(f)) {
            check_touching(import, parsed, old, new)?;
        }
    }
    Ok(())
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
