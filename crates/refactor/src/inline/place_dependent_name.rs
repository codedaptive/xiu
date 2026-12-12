use super::language::Language;
use super::skip_literal::skip_literal;
use super::InlineParam;

const RUST: &[&str] = &["line", "column", "file", "module_path", "include", "include_str", "include_bytes"];
const PYTHON: &[&str] = &["dir", "eval", "exec", "globals", "locals", "super", "vars"];

fn python_builtin(word: &str, before: &str, after: &str, params: &[InlineParam]) -> bool {
    PYTHON.contains(&word)
        && !before.trim_end().ends_with('.')
        && !params.iter().any(|param| param.name.as_deref() == Some(word))
        && (!after.starts_with('=') || after.starts_with("=="))
}

pub(super) fn place_dependent_name(body: &str, params: &[InlineParam], language: Language) -> Option<String> {
    let mut at = 0;
    while at < body.len() {
        if let Some(end) = skip_literal(body.as_bytes(), at, language).ok()? {
            at = end;
            continue;
        }
        let rest = &body[at..];
        let tail = rest.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_');
        let word = &rest[..rest.len() - tail.len()];
        if word.is_empty() {
            at += rest.chars().next()?.len_utf8();
            continue;
        }
        match language {
            Language::Rust if RUST.contains(&word) => {
                let after = tail.trim_start();
                if after.starts_with('!') && !after.starts_with("!=") {
                    return Some(format!("{word}!"));
                }
            }
            Language::Python if python_builtin(word, &body[..at], tail.trim_start(), params) => {
                return Some(word.to_owned());
            }
            _ => {}
        }
        at += word.len();
    }
    None
}
