// The Python import writer.

use super::has_word::has_word;
use super::parse_python_from::parse_python_from;
use super::python_from::PythonFrom;
use super::python_insert_after::python_insert_after;
use super::python_old_import_edits::python_old_import_edits;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

const FUTURE: &str = "__future__";

/// The Python import writer: the line edits that leave the file importing `item` with `from <new_module> import
/// <item>` (keeping an `as` alias the old import had) and no longer from `old_module`; or a refusal, and then nothing
/// is edited. A `from <new_module>` import of the item binding the same name counts as already there. Plain
/// `import m` lines are never edited, but count as imports when the new line is placed after the last unindented
/// import. Refused: an import touching the item in a form it cannot rewrite safely (a glob from `old_module`, a
/// relative or `__future__` import, one inside a block, a backslash continuation or a moved name sharing a line of a
/// multi-line import); any import, plain ones included, binding the name the new line binds with an entry that is
/// not the item itself; and, as UnsafeMove, a move from or to `__future__`.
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
        return Err(ImportRefusal::UnsafeMove { form: "a __future__ import" });
    }
    let olds = froms.iter().filter(|(_, f)| f.module == old);
    let entry = olds.clone().find_map(|(_, f)| f.names.iter().find(|n| n.name == item));
    let alias = entry.and_then(|n| n.alias.as_deref());
    let bound = alias.unwrap_or(item);
    refuse_clash(item, [old, new], bound, &froms, imports)?;
    let new_line = format!("from {new} import {item}{}", alias.map(|a| format!(" as {a}")).unwrap_or_default());
    // Already imported only when the new module's import binds the name the old import binds: `from new import
    // receipt` does not stand in for `from old import receipt as r`, whose uses name `r`.
    let already = froms.iter().any(|(i, f)| {
        f.module == new
            && !indented(i)
            && (f.names.iter()).any(|n| n.name == item && n.alias.as_deref().unwrap_or(item) == bound)
    });
    let mut edits = Vec::new();
    let mut replaced = false;
    for (import, from) in olds {
        if let Some(pos) = from.names.iter().position(|n| n.name == item) {
            let (old_edits, wrote_new) =
                python_old_import_edits(import.line, from, pos, already || replaced, &new_line)?;
            edits.extend(old_edits);
            replaced |= wrote_new;
        }
    }
    if !already && !replaced {
        let last = imports.iter().filter(|i| !indented(i)).map(|i| i.line + i.text.matches('\n').count()).max();
        let line = last.unwrap_or_else(|| python_insert_after(leading_lines));
        edits.push(ImportEdit::InsertAfter { line, text: new_line });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

/// Every `from` import read, with its C2 line; a refusal for the first touching one in a form it will not rewrite.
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

// Refuses an import that binds `bound`, the name the new line binds, with an entry that is not the item: any
// `from` entry other than the item from the old or new module, or a plain import's name.
fn refuse_clash(
    item: &str,
    modules: [&str; 2],
    bound: &str,
    froms: &[(&ImportLine, PythonFrom)],
    imports: &[ImportLine],
) -> Result<(), ImportRefusal> {
    let other_binds = |f: &PythonFrom| {
        let is_item = |name: &str| name == item && modules.contains(&f.module.as_str());
        f.names.iter().any(|n| !is_item(&n.name) && n.alias.as_deref().unwrap_or(&n.name) == bound)
    };
    let from_clash = froms.iter().find(|(_, f)| other_binds(f)).map(|(import, _)| *import);
    let plain_clash = || imports.iter().find(|i| is_plain(i) && plain_binds(i).any(|name| name == bound));
    from_clash.or_else(plain_clash).map_or(Ok(()), |i| Err(refuse(i.line, "a different item of the same name")))
}

fn is_plain(import: &ImportLine) -> bool {
    (import.text.trim_start().strip_prefix("import")).is_some_and(|r| r.starts_with(char::is_whitespace))
}

// The names a plain import binds: each entry's alias, else the first part of its dotted module path.
fn plain_binds(import: &ImportLine) -> impl Iterator<Item = &str> {
    let entries = import.text.trim_start()["import".len()..].split('#').next().unwrap_or_default();
    entries.split(',').filter_map(|entry| match entry.split_whitespace().collect::<Vec<_>>()[..] {
        [_, "as", alias] => Some(alias),
        [path] => path.split('.').next(),
        _ => None,
    })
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
