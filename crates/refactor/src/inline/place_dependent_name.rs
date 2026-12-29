use super::bound_at::bound_at;
use super::form::Form;
use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::skip_literal::skip_literal;
use ting::InlineParam;

const RUST: &[&str] = &[
    "line", "column", "file", "module_path", "include", "include_str", "include_bytes",
    "panic", "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne",
    "todo", "unimplemented", "unreachable", "dbg",
];
const PYTHON: &[&str] = &["dir", "eval", "exec", "globals", "locals", "super", "vars"];

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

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

fn code_tokens(body: &str, language: InlineLanguage) -> Option<Vec<&str>> {
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < body.len() {
        match lexeme_at(body.as_bytes(), at, language.into()).ok()? {
            Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end)) => at = end,
            Some(Lexeme::Literal(end)) => {
                tokens.push(&body[at..end]);
                at = end;
            }
            None => {
                let rest = &body[at..];
                let tail = rest.trim_start_matches(|c| word_char(c) || matches!(c, '$' | '#'));
                let len = match rest.len() - tail.len() {
                    0 => rest.chars().next()?.len_utf8(),
                    len => len,
                };
                if !rest[..len].trim().is_empty() {
                    tokens.push(&rest[..len]);
                }
                at += len;
            }
        }
    }
    Some(tokens)
}

fn bare_await(tokens: &[&str]) -> bool {
    tokens.iter().enumerate().any(|(i, &token)| {
        let (before, after) = (&tokens[..i], &tokens[i + 1..]);
        let member = before.ends_with(&["."]) && !before.ends_with(&[".", "."]);
        let escaped = before.ends_with(&["`"]) && after.starts_with(&["`"]);
        token == "await" && !member && !escaped && !matches!(after, [":", ..] | ["?", ":", ..])
    })
}

pub(super) fn place_dependent_name(
    body: &str, params: &[InlineParam], forms: &[Form], language: InlineLanguage,
) -> Option<String> {
    match language {
        InlineLanguage::Go => return None,
        InlineLanguage::Swift | InlineLanguage::TypeScript => {
            return bare_await(&code_tokens(body, language)?).then(|| "await".to_owned());
        }
        InlineLanguage::Rust | InlineLanguage::Python => {}
    }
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
