// The Rust import writer.

use super::has_word::has_word;
use super::import_name::ImportName;
use super::parse_rust_use::parse_rust_use;
use super::rust_insert_after::rust_insert_after;
use super::rust_old_use_edits::rust_old_use_edits;
use super::rust_use::RustUse;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

/// The Rust import writer: the line edits that make a Rust file import `item` from `new_module` instead of
/// `old_module`, or a refusal, and then nothing is edited. An import touches the item when its C2 names or its
/// text (as a whole word) name it, or it is a glob from `old_module`, braced or not; every touching import must be
/// a form parse_rust_use reads, and modules are compared by the path read from the text. Each import from
/// `old_module` loses the item, as rust_old_use_edits answers: the name it bound the item to stays bound, through
/// `new_module`, by exactly one use. New lines go after the last unindented import, or after the file's leading
/// inner block when it has none. With no import from `old_module`, `use <new_module>::<item>;` is added unless a
/// use of `new_module` already binds the item's name. A touching import, from any module, that binds a name the
/// item is bound by with an entry that is not the item itself is refused.
pub fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let uses = read_touching(item, old, imports)?;
    let olds: Vec<(RustUse, ImportName)> = (uses.iter())
        .filter(|(_, parsed)| parsed.module == old)
        .filter_map(|(_, parsed)| Some((parsed.clone(), parsed.names.iter().find(|n| n.name == item)?.clone())))
        .collect();
    let mut new_binds: Vec<String> = (uses.iter())
        .filter(|(_, parsed)| parsed.module == new)
        .flat_map(|(_, parsed)| parsed.names.iter().filter(|name| name.name == item).map(bound))
        .collect();
    refuse_clash(&uses, &olds, item, [old, new])?;
    let insert_at = insert_line(imports, leading_lines);
    let mut edits = rust_old_use_edits(&olds, new, &mut new_binds, insert_at);
    if olds.is_empty() && !new_binds.iter().any(|name| name == item) {
        edits.push(ImportEdit::InsertAfter {
            line: insert_at,
            text: format!("use {new}::{item};"),
        });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

// The touching imports, each read, with its line.
fn read_touching(item: &str, old: &str, imports: &[ImportLine]) -> Result<Vec<(usize, RustUse)>, ImportRefusal> {
    let glob = format!("{old}::*");
    imports
        .iter()
        .filter(|import| {
            import.names.iter().any(|name| name == item)
                || has_word(&import.text, item)
                || has_word(&import.text, &glob)
                || braced_glob(&import.text, &glob)
        })
        .map(|import| parse_rust_use(import).map(|parsed| (import.line, parsed)))
        .collect()
}

// Whether a group's entry, joined to the path before the group's brace, is `glob`: `use a::b::{*};` and
// `use a::{b::*, c};` both glob `a::b`.
fn braced_glob(text: &str, glob: &str) -> bool {
    text.split_once("::{").is_some_and(|(path, rest)| {
        let group = rest.split_once('}').map_or(rest, |(group, _)| group);
        group.split(',').any(|entry| has_word(&format!("{path}::{}", entry.trim()), glob))
    })
}

// The name an import entry binds: its alias, else its name.
fn bound(name: &ImportName) -> String {
    name.alias.clone().unwrap_or_else(|| name.name.clone())
}

// Refuses when a touching import binds a name the item is bound by (each old entry's alias or name, or the item
// itself when there is no old entry) with an entry that is not the item: any entry of a third module, or another
// item of the old or new module.
fn refuse_clash(
    uses: &[(usize, RustUse)],
    olds: &[(RustUse, ImportName)],
    item: &str,
    modules: [&str; 2],
) -> Result<(), ImportRefusal> {
    let mut binds: Vec<String> = olds.iter().map(|(_, entry)| bound(entry)).collect();
    if binds.is_empty() {
        binds.push(item.to_string());
    }
    let is_item = |parsed: &RustUse, name: &ImportName| name.name == item && modules.contains(&parsed.module.as_str());
    let clash = uses.iter().find(|(_, parsed)| {
        (parsed.names.iter()).any(|name| !is_item(parsed, name) && binds.contains(&bound(name)))
    });
    match clash {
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
