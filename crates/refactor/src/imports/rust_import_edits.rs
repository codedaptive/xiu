// The Rust import writer.

use super::import_name::ImportName;
use super::parse_rust_use::parse_rust_use;
use super::rust_insert_after::rust_insert_after;
use super::rust_old_use_edits::rust_old_use_edits;
use super::rust_use::RustUse;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

/// The Rust import writer: the line edits that make a Rust file import `item` from `new_module` instead of
/// `old_module`, or a refusal, and then nothing is edited. An import touches the item when its C2 names or its
/// text (as a whole word) name it, or it is a glob from `old_module`; every touching import must be a form
/// parse_rust_use reads, and modules are compared by the path read from the text. Each import from `old_module`
/// loses the item, as rust_old_use_edits answers: the name it bound the item to stays bound, through
/// `new_module`, by exactly one use. New lines go after the last unindented import, or after the file's leading
/// inner block when it has none. With no import from `old_module`, `use <new_module>::<item>;` is added unless a
/// use of `new_module` already binds the item's name. An import from a third module that binds a name the item is
/// bound by is refused.
pub fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let new = new_module.0.as_str();
    let mut found = read_touching(item, &old_module.0, new, imports)?;
    refuse_clash(&found, item)?;
    let insert_at = insert_line(imports, leading_lines);
    let mut edits = rust_old_use_edits(&found.olds, new, &mut found.new_binds, insert_at);
    if found.olds.is_empty() && !found.new_binds.iter().any(|name| name == item) {
        edits.push(ImportEdit::InsertAfter {
            line: insert_at,
            text: format!("use {new}::{item};"),
        });
    }
    edits.sort_by_key(|edit| match edit {
        ImportEdit::Replace { line, .. } | ImportEdit::Delete { line } => (*line, 0),
        ImportEdit::InsertAfter { line, .. } => (*line, 1),
    });
    Ok(edits)
}

// The touching imports, read: those from the old module that name the item (with that entry), those from any
// other module (with the import's line), and the names the new module's imports bind the item to.
struct Touching {
    olds: Vec<(RustUse, ImportName)>,
    others: Vec<(usize, RustUse)>,
    new_binds: Vec<String>,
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
        new_binds: Vec::new(),
    };
    let touching = imports.iter().filter(|import| {
        import.names.iter().any(|name| name == item)
            || has_word(&import.text, item)
            || has_word(&import.text, &glob)
    });
    for import in touching {
        let parsed = parse_rust_use(import)?;
        let mut entries = parsed.names.iter().filter(|name| name.name == item);
        match entries.next().cloned() {
            Some(entry) if parsed.module == old => found.olds.push((parsed, entry)),
            first if parsed.module == new => {
                found.new_binds.extend(first.iter().chain(entries).map(bound));
            }
            _ => found.others.push((import.line, parsed)),
        }
    }
    Ok(found)
}

// The name an import entry binds: its alias, else its name.
fn bound(name: &ImportName) -> String {
    name.alias.clone().unwrap_or_else(|| name.name.clone())
}

// Refuses when a third module's import binds a name the item is bound by: each old entry's alias or name, or the
// item itself when there is no old entry.
fn refuse_clash(found: &Touching, item: &str) -> Result<(), ImportRefusal> {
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

// The last line of the last unindented import, or the end of the file's leading inner block when there is none.
fn insert_line(imports: &[ImportLine], leading_lines: &[&str]) -> usize {
    imports
        .iter()
        .filter(|import| !import.text.starts_with(char::is_whitespace))
        .map(|import| import.line + import.text.matches('\n').count())
        .max()
        .unwrap_or_else(|| rust_insert_after(leading_lines))
}

// Whether `word` occurs in `text` with no identifier character directly before or after it.
fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(ident)
            && !text[at + word.len()..].chars().next().is_some_and(ident)
    })
}
