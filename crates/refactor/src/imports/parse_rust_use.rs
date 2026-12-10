// Reads one Rust use line into its module path, names and trailing comment.

use super::import_name::ImportName;
use super::rust_use::RustUse;
use super::{ImportLine, ImportRefusal};

const UNREADABLE: &str = "a use form the writer does not read";

/// Reads the forms the Rust writer rewrites: `use a::b::x;`, `use a::b::x as y;` and one-line
/// `use a::b::{x, y as z};`, each optionally followed by a comment after `;`. Any other form is refused with the
/// short phrase naming it, at the import's line.
pub(crate) fn parse_rust_use(import: &ImportLine) -> Result<RustUse, ImportRefusal> {
    let refuse = |form| ImportRefusal::UnsafeForm {
        line: import.line,
        form,
    };
    let text = import.text.strip_suffix('\r').unwrap_or(&import.text);
    if text.contains('\n') {
        return Err(refuse("a use over several lines"));
    }
    if text.starts_with(char::is_whitespace) {
        return Err(refuse("a use inside a block"));
    }
    if text.starts_with("pub ") || text.starts_with("pub(") || text.starts_with('#') {
        return Err(refuse("a re-export or attributed use"));
    }
    let (body, trailing) = text
        .strip_prefix("use ")
        .and_then(|rest| rest.split_once(';'))
        .ok_or(refuse(UNREADABLE))?;
    let trailing = trailing.trim_end();
    let comment = trailing.trim_start();
    if !(comment.is_empty() || comment.starts_with("//") || comment.starts_with("/*")) {
        return Err(refuse(UNREADABLE));
    }
    let body = body.trim();
    if body.starts_with("self::") || body.starts_with("super::") {
        return Err(refuse("a relative use"));
    }
    let (module, entries) = split_path(body).ok_or(refuse(UNREADABLE))?;
    let names = entries
        .into_iter()
        .map(|entry| read_name(entry, import.line).map_err(refuse))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(RustUse {
        module: module.to_string(),
        names,
        trailing: if comment.is_empty() { String::new() } else { trailing.to_string() },
    })
}

// The module path and the name entries of a use body; None when the module is not a plain path or a group is
// empty. A leading `::` gives an empty first segment and so reads as None.
fn split_path(body: &str) -> Option<(&str, Vec<&str>)> {
    let (module, entries) = match body.strip_suffix('}') {
        Some(open) => {
            let (module, inner) = open.split_once("::{")?;
            let entries = inner.split(',').map(str::trim).filter(|e| !e.is_empty());
            (module, entries.collect())
        }
        None => {
            let (module, last) = body.rsplit_once("::")?;
            (module, vec![last])
        }
    };
    (!entries.is_empty() && module.split("::").all(is_ident)).then_some((module, entries))
}

// One entry, `x` or `x as y`; the refusal's phrase when the entry is a glob, `self`, or not a plain name.
fn read_name(entry: &str, line: usize) -> Result<ImportName, &'static str> {
    let words: Vec<&str> = entry.split_whitespace().collect();
    let (name, alias) = match words.as_slice() {
        ["*"] => return Err("a glob import"),
        ["self", ..] => return Err("a group with self"),
        [name] => (*name, None),
        [name, "as", alias] => (*name, Some(*alias)),
        _ => return Err(UNREADABLE),
    };
    if !is_ident(name) || !alias.is_none_or(is_ident) {
        return Err(UNREADABLE);
    }
    Ok(ImportName {
        name: name.to_string(),
        alias: alias.map(str::to_string),
        line,
    })
}

fn is_ident(word: &str) -> bool {
    word.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && word.chars().all(|c| c.is_alphanumeric() || c == '_')
}
