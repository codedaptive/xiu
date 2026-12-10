// The edits that take a moved name out of the file's Rust uses of its old module.

use super::ImportEdit;
use super::import_name::ImportName;
use super::rust_use::RustUse;

/// The edits for the file's uses of the old module that name the moved item: each `olds` pair is one such use and
/// its entry for the item, in file order. `bound` holds the names the file's uses of `new_module` already bind the
/// item to (the alias, else the item's name); each entry binds its own alias, else the item's name, and every name
/// this answers a new import for is added to `bound`. A sole entry is replaced in place by
/// `use <new_module>::<entry>;` with the old trailing comment, or deleted when its name is already bound, so no two
/// uses bind one name (E0252). An entry in a group leaves the rest of the group, without braces when one name is
/// left, and `use <new_module>::<entry>;` is inserted after line `insert_at` when its name is not yet bound.
/// A sole entry is replaced where it stands rather than deleted with the new line added after the last import:
/// the file then imports the item from the new module, with fewer edits.
pub(crate) fn rust_old_use_edits(
    olds: &[(RustUse, ImportName)],
    new_module: &str,
    bound: &mut Vec<String>,
    insert_at: usize,
) -> Vec<ImportEdit> {
    let mut edits = Vec::new();
    for (parsed, entry) in olds {
        let binds = entry.alias.as_ref().unwrap_or(&entry.name);
        let already = bound.contains(binds);
        if !already {
            bound.push(binds.clone());
        }
        let rest: Vec<String> = parsed
            .names
            .iter()
            .filter(|name| name.name != entry.name)
            .map(entry_text)
            .collect();
        let line = entry.line;
        let new_line = |trailing: &str| use_line(new_module, &entry_text(entry), trailing);
        match rest.as_slice() {
            [] if already => edits.push(ImportEdit::Delete { line }),
            [] => edits.push(ImportEdit::Replace { line, text: new_line(&parsed.trailing) }),
            rest => {
                edits.push(ImportEdit::Replace { line, text: group_line(parsed, rest) });
                if !already {
                    edits.push(ImportEdit::InsertAfter { line: insert_at, text: new_line("") });
                }
            }
        }
    }
    edits
}

// The old use's line keeping only `rest`, its other entries.
fn group_line(parsed: &RustUse, rest: &[String]) -> String {
    match rest {
        [one] => use_line(&parsed.module, one, &parsed.trailing),
        several => use_line(&parsed.module, &format!("{{{}}}", several.join(", ")), &parsed.trailing),
    }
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
