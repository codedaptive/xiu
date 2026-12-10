// The Rust import writer.

use super::import_name::ImportName;
use super::parse_rust_use::parse_rust_use;
use super::rust_insert_after::rust_insert_after;
use super::rust_use::RustUse;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

/// The Rust import writer: the line edits that make a Rust file import `item` from `new_module` instead of
/// `old_module`, or a refusal, and then nothing is edited. An import touches the item when its C2 names or its
/// text (as a whole word) name it, or it is a glob from `old_module`; every touching import must be a form
/// parse_rust_use reads, and modules are compared by the path read from the text. Each import from `old_module`
/// loses the item: a sole name is replaced in place by the new line (deleted when `new_module` already imports
/// the item), a name in a group leaves the rest of the group. The new line, `use <new_module>::<item>;` with the
/// old alias if any, goes after the last unindented import, or after the file's leading inner block when it has
/// none; it is not added when the item is already imported or a line was replaced in place. An import from a third
/// module that binds the name the item is bound by is refused.
pub fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let new = new_module.0.as_str();
    let found = read_touching(item, &old_module.0, new, imports)?;
    refuse_clash(&found, item)?;
    let mut edits: Vec<ImportEdit> = found
        .olds
        .iter()
        .map(|(parsed, entry)| old_edit(parsed, entry, new, found.already))
        .collect();
    let replaced = found
        .olds
        .iter()
        .any(|(parsed, _)| parsed.names.iter().all(|name| name.name == item));
    if !found.already && !replaced {
        let entry = found.olds.first().map_or(item.to_string(), |(_, entry)| entry_text(entry));
        edits.push(ImportEdit::InsertAfter {
            line: insert_line(imports, leading_lines),
            text: use_line(new, &entry, ""),
        });
    }
    edits.sort_by_key(|edit| match edit {
        ImportEdit::Replace { line, .. } | ImportEdit::Delete { line } => (*line, 0),
        ImportEdit::InsertAfter { line, .. } => (*line, 1),
    });
    Ok(edits)
}

// The touching imports, read: those from the old module that name the item (with that entry), those from any
// third module (with the import's line), and whether the new module already imports the item.
struct Touching {
    olds: Vec<(RustUse, ImportName)>,
    others: Vec<(usize, RustUse)>,
    already: bool,
}

fn read_touching(
    item: &str,
    old: &str,
    new: &str,
    imports: &[ImportLine],
) -> Result<Touching, ImportRefusal> {
    let glob = format!("{old}::*");
    let mut found = Touching {
        olds: Vec::new(),
        others: Vec::new(),
        already: false,
    };
    let touching = imports.iter().filter(|import| {
        import.names.iter().any(|name| name == item)
            || has_word(&import.text, item)
            || has_word(&import.text, &glob)
    });
    for import in touching {
        let parsed = parse_rust_use(import)?;
        let entry = parsed.names.iter().find(|name| name.name == item).cloned();
        match entry {
            Some(entry) if parsed.module == old => found.olds.push((parsed, entry)),
            entry if parsed.module == new => found.already |= entry.is_some(),
            _ => found.others.push((import.line, parsed)),
        }
    }
    Ok(found)
}

// Refuses when a third module's import binds a name the item is bound by: each old entry's alias or name, or the
// item itself when there is no old entry.
fn refuse_clash(found: &Touching, item: &str) -> Result<(), ImportRefusal> {
    let bound = |name: &ImportName| name.alias.clone().unwrap_or_else(|| name.name.clone());
    let mut binds: Vec<String> = found.olds.iter().map(|(_, entry)| bound(entry)).collect();
    if binds.is_empty() {
        binds.push(item.to_string());
    }
    match found
        .others
        .iter()
        .find(|(_, parsed)| parsed.names.iter().any(|name| binds.contains(&bound(name))))
    {
        Some((line, _)) => Err(ImportRefusal::UnsafeForm {
            line: *line,
            form: "a different item of the same name",
        }),
        None => Ok(()),
    }
}

// The edit for one old import whose `entry` names the item.
fn old_edit(parsed: &RustUse, entry: &ImportName, new: &str, already: bool) -> ImportEdit {
    let rest: Vec<String> = parsed
        .names
        .iter()
        .filter(|name| name.name != entry.name)
        .map(entry_text)
        .collect();
    let line = entry.line;
    let text = match rest.as_slice() {
        [] if already => return ImportEdit::Delete { line },
        [] => use_line(new, &entry_text(entry), &parsed.trailing),
        [one] => use_line(&parsed.module, one, &parsed.trailing),
        several => {
            let group = format!("{{{}}}", several.join(", "));
            use_line(&parsed.module, &group, &parsed.trailing)
        }
    };
    ImportEdit::Replace { line, text }
}

// The last line of the last unindented import, or the end of the file's leading inner block when there is none.
fn insert_line(imports: &[ImportLine], leading_lines: &[&str]) -> usize {
    imports
        .iter()
        .filter(|import| !import.text.starts_with(char::is_whitespace))
        .map(|import| import.line + import.text.matches('\n').count())
        .max()
        .unwrap_or_else(|| rust_insert_after(leading_lines))
}

fn use_line(module: &str, names: &str, trailing: &str) -> String {
    format!("use {module}::{names};{trailing}")
}

fn entry_text(name: &ImportName) -> String {
    match &name.alias {
        Some(alias) => format!("{} as {alias}", name.name),
        None => name.name.clone(),
    }
}

// Whether `word` occurs in `text` with no identifier character directly before or after it.
fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(ident)
            && !text[at + word.len()..].chars().next().is_some_and(ident)
    })
}
