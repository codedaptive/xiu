use super::await_operator::await_operator;
use super::bound_at::bound_at;
use super::form::Form;
use super::inline_language::InlineLanguage;
use super::word_char::word_char;
use crate::skip_literal::skip_literal;
use ting::InlineParam;

const RUST: &[&str] = &[
    "line", "column", "file", "module_path", "include", "include_str", "include_bytes",
    "panic", "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne",
    "todo", "unimplemented", "unreachable", "dbg",
];
const PYTHON: &[&str] = &["dir", "eval", "exec", "globals", "locals", "super", "vars"];

fn rust_name(word: &str, after: &str) -> Option<String> {
    if RUST.contains(&word) && after.starts_with('!') && !after.starts_with("!=") {
        return Some(format!("{word}!"));
    }
    if word == "Location" {
        let tail = after.strip_prefix("::")?.trim_start().strip_prefix("caller")?;
        if !tail.starts_with(word_char) {
            return Some("Location::caller".to_owned());
        }
    }
    None
}

fn python_builtin(word: &str, before: &str, after: &str, params: &[InlineParam]) -> bool {
    PYTHON.contains(&word)
        && !before.trim_end().ends_with('.')
        && !params.iter().any(|param| param.name.as_deref() == Some(word))
        && (!after.starts_with('=') || after.starts_with("=="))
}

pub(super) fn place_dependent_name(
    body: &str, params: &[InlineParam], forms: &[Form], language: InlineLanguage,
) -> Option<String> {
    match language {
        InlineLanguage::Go => None,
        InlineLanguage::Swift | InlineLanguage::TypeScript => {
            let mut pending = vec![body];
            while let Some(expression) = pending.pop() {
                if await_operator(expression, language, &mut pending)? {
                    return Some("await".to_owned());
                }
            }
            None
        }
        InlineLanguage::Rust | InlineLanguage::Python => rust_or_python_name(body, params, forms, language),
    }
}

fn rust_or_python_name(
    body: &str, params: &[InlineParam], forms: &[Form], language: InlineLanguage,
) -> Option<String> {
    let mut at = 0;
    while at < body.len() {
        if let Some(end) = skip_literal(body.as_bytes(), at, language.into()).ok()? {
            at = end;
            continue;
        }
        let rest = &body[at..];
        let tail = rest.trim_start_matches(word_char);
        let word = &rest[..rest.len() - tail.len()];
        if word.is_empty() {
            at += rest.chars().next()?.len_utf8();
            continue;
        }
        let after = tail.trim_start();
        let found = match (language, word) {
            (_, "await") => Some(word.to_owned()),
            (InlineLanguage::Rust, _) => rust_name(word, after),
            _ => (python_builtin(word, &body[..at], after, params) && !bound_at(forms, word, at))
                .then(|| word.to_owned()),
        };
        if found.is_some() {
            return found;
        }
        at += word.len();
    }
    None
}
