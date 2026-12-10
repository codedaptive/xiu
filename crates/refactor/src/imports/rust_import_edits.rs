// The Rust import writer.

use super::attribute_lines_above::attribute_lines_above;
use super::code_part::code_part;
use super::has_word::has_word;
use super::import_name::ImportName;
use super::import_text_at::import_text_at;
use super::parse_rust_use::parse_rust_use;
use super::rust_insert_after::rust_insert_after;
use super::rust_old_use_edits::rust_old_use_edits;
use super::rust_use::RustUse;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

/// The Rust import writer: the line edits that make a Rust file import `item` from `new_module` instead of
/// `old_module`, or a refusal, and then nothing is edited. `imports` is Ting's C2 answer for the file and
/// `file_lines` every line of the file, in order: each import's text is read from the file's own lines at its line,
/// as import_text_at answers, so its indentation and trailing comment are the file's. An import touches the item when
/// its C2 names or its code (its text before any `//` comment, as a whole word) name the item or a name an old entry
/// binds it to, or it is a glob from `old_module` at any brace depth; every touching import must be a form
/// parse_rust_use reads, and modules are compared by the path read from the text. Each import from `old_module`
/// loses the item, as rust_old_use_edits answers: a use that is deleted takes its attribute lines with it; one
/// rewritten in place keeps them. The name it bound the item to stays bound, through `new_module`, by exactly one
/// use. New lines go after the last unindented import, or after the file's leading inner block when it has none.
/// With no import from `old_module`, `use <new_module>::<item>;` is added unless a use of `new_module` already binds
/// the item's name. A use of `new_module` binding the item with attribute lines above it, as attribute_lines_above
/// reads them, is refused as "an attributed use of the new module": it binds the name only where its attributes
/// hold. A touching import, from any module, that binds a name the item is bound by with an entry that is not the
/// item itself is refused.
pub fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let imports = (imports.iter().map(|import| import_text_at(import, file_lines))).collect::<Result<Vec<_>, _>>()?;
    // A name an old entry binds the item to is itself touched: a third module's `use x::thing as r;` beside
    // `use old::item as r;` is found by `r`, though its text never names the item.
    let by_item = read_touching(&[item.to_string()], old, &imports)?;
    let words: Vec<String> = (std::iter::once(item.to_string()))
        .chain(old_entries(&by_item, item, old).iter().map(|(_, entry)| bound(entry)))
        .collect();
    let uses = read_touching(&words, old, &imports)?;
    let olds = old_entries(&uses, item, old);
    let mut new_binds = new_binds(&uses, item, new, file_lines)?;
    refuse_clash(&uses, &olds, item, [old, new])?;
    let insert_at = insert_line(&imports, file_lines);
    let mut edits = rust_old_use_edits(&olds, new, &mut new_binds, insert_at, file_lines)?;
    if olds.is_empty() && !new_binds.iter().any(|name| name == item) {
        edits.push(ImportEdit::InsertAfter {
            line: insert_at,
            text: format!("use {new}::{item};"),
        });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

// Each use of the old module that names the item, with its entry for it.
fn old_entries(uses: &[(usize, RustUse)], item: &str, old: &str) -> Vec<(RustUse, ImportName)> {
    (uses.iter().filter(|(_, parsed)| parsed.module == old))
        .filter_map(|(_, parsed)| Some((parsed.clone(), parsed.names.iter().find(|n| n.name == item)?.clone())))
        .collect()
}

// The names the uses of `new` bind the item to; refused at a use with attribute lines above it, directly or past
// blank and `//` lines: deleting the old use beside it would leave the item imported only where they hold.
fn new_binds(uses: &[(usize, RustUse)], item: &str, new: &str, lines: &[&str]) -> Result<Vec<String>, ImportRefusal> {
    let mut binds = Vec::new();
    for (line, parsed) in uses.iter().filter(|(_, parsed)| parsed.module == new) {
        for name in parsed.names.iter().filter(|name| name.name == item) {
            if !attribute_lines_above(*line, lines).is_ok_and(|above| above.is_empty()) {
                return Err(ImportRefusal::UnsafeForm { line: *line, form: "an attributed use of the new module" });
            }
            binds.push(bound(name));
        }
    }
    Ok(binds)
}

// The imports touching any of `words`, or globbing `old`, each read, with its line.
fn read_touching(words: &[String], old: &str, imports: &[ImportLine]) -> Result<Vec<(usize, RustUse)>, ImportRefusal> {
    let glob = format!("{old}::*");
    (imports.iter())
        .filter(|import| {
            let code: Vec<&str> = import.text.split('\n').map(|line| code_part(line, "//")).collect();
            let code = code.join("\n");
            words.iter().any(|word| import.names.contains(word) || has_word(&code, word)) || globs(&code, &glob)
        })
        .map(|import| parse_rust_use(import).map(|parsed| (import.line, parsed)))
        .collect()
}

// Whether the use in `code` brings in `glob`, braces at any depth expanded: `use a::b::*;`, `use a::{b::*, c};` and
// `use a::{b::{*}};` all glob `a::b`. An entry's full path joins the paths before its enclosing braces to its own.
fn globs(code: &str, glob: &str) -> bool {
    let Some((_, tree)) = code.split_once("use ") else { return false };
    let mut prefixes = vec![String::new()];
    let mut path = String::new();
    let chars = tree.chars().take_while(|c| *c != ';').filter(|c| !c.is_whitespace());
    for c in chars.chain([',']) {
        if !matches!(c, '{' | '}' | ',') {
            path.push(c);
            continue;
        }
        let full = format!("{}{path}", prefixes.last().map_or("", String::as_str));
        if c == '{' {
            prefixes.push(full);
        } else if full == glob {
            return true;
        } else if c == '}' {
            prefixes.pop();
        }
        path.clear();
    }
    false
}

// The name an import entry binds: its alias, else its name.
fn bound(name: &ImportName) -> String {
    name.alias.clone().unwrap_or_else(|| name.name.clone())
}

// Refuses when a touching import binds a name the item is bound by (each old entry's alias or name, or the item
// itself when there is no old entry) with an entry that is not the item: any entry of a third module, or another
// item of the old or new module.
fn refuse_clash(uses: &[(usize, RustUse)], olds: &[(RustUse, ImportName)], item: &str, modules: [&str; 2])
-> Result<(), ImportRefusal> {
    let mut binds: Vec<String> = olds.iter().map(|(_, entry)| bound(entry)).collect();
    if binds.is_empty() {
        binds.push(item.to_string());
    }
    let is_item = |parsed: &RustUse, name: &ImportName| name.name == item && modules.contains(&parsed.module.as_str());
    let clash = uses.iter().find(|(_, parsed)| {
        (parsed.names.iter()).any(|name| !is_item(parsed, name) && binds.contains(&bound(name)))
    });
    let form = "a different item of the same name";
    clash.map_or(Ok(()), |(line, _)| Err(ImportRefusal::UnsafeForm { line: *line, form }))
}

// The last line of the last unindented import, or the end of the file's leading inner block when there is none.
fn insert_line(imports: &[ImportLine], file_lines: &[&str]) -> usize {
    (imports.iter().filter(|import| !import.text.starts_with(char::is_whitespace)))
        .map(|import| import.line + import.text.matches('\n').count())
        .max()
        .unwrap_or_else(|| rust_insert_after(file_lines))
}
