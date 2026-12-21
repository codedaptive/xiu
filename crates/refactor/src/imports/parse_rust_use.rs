use super::import_name::ImportName;
use super::rust_use::RustUse;
use super::{ImportLine, ImportRefusal};
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

const UNREADABLE: &str = "a use form the writer does not read";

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
    if text.starts_with("pub ") || text.starts_with("pub(") {
        return Err(refuse("a re-export"));
    }
    let (body, trailing) = text
        .strip_prefix("use ")
        .and_then(|rest| rest.split_once(';'))
        .ok_or(refuse(UNREADABLE))?;
    let trailing = trailing.trim_end();
    let comment = trailing.trim_start();
    if !(comment.is_empty()
        || matches!(
            lexeme_at(comment.as_bytes(), 0, Language::Rust),
            Ok(Some(Lexeme::LineComment(_) | Lexeme::BlockComment(_))) | Err(Unclosed::BlockComment(_))
        ))
    {
        return Err(refuse("two statements on one line"));
    }
    let body = body.trim();
    if body.starts_with("self::") || body.starts_with("super::") {
        return Err(refuse("a relative use"));
    }
    if body.starts_with("::") {
        return Err(refuse("a use with a leading ::"));
    }
    if body.contains('*') {
        return Err(refuse("a glob import"));
    }
    if body.matches('{').count() > 1 {
        return Err(refuse("a use with nested braces"));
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
// empty.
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

// One entry, `x` or `x as y`; the refusal's phrase when the entry is `self` or not a plain name.
fn read_name(entry: &str, line: usize) -> Result<ImportName, &'static str> {
    let words: Vec<&str> = entry.split_whitespace().collect();
    let (name, alias) = match words.as_slice() {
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
