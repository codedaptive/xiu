use super::word::word;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;
use std::collections::HashSet;

type MarkBindings = fn(bool, &[(&str, usize)], &mut [bool], &mut [bool]);

pub(super) fn scan(text: &str, language: Language, module_items: bool, mark: MarkBindings) -> Result<Vec<String>, String> {
    let tokens = tokenize(text, language)?;
    let mut bound = vec![false; tokens.len()];
    let mut explicit = vec![false; tokens.len()];
    mark(module_items, &tokens, &mut bound, &mut explicit);
    let mut seen = HashSet::new();
    let mut names = Vec::new();
    for (i, &(name, _)) in tokens.iter().enumerate() {
        if (explicit[i] || bound[i]) && identifier(&tokens, i, explicit[i]) && seen.insert(name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

fn identifier(tokens: &[(&str, usize)], i: usize, explicit: bool) -> bool {
    if explicit && tokens[i].0 == "*" {
        return true;
    }
    let first = tokens[i].0.as_bytes()[0];
    if !matches!(first, b'a'..=b'z' | b'A'..=b'Z' | b'_' | 128..) {
        return false;
    }
    explicit || !matches!(tokens.get(i.wrapping_sub(1)), Some(("." | "::" | "'", _)))
        && (!matches!(tokens.get(i + 1), Some(("(" | "{" | "::", _)))
            || matches!(tokens.get(i.wrapping_sub(1)), Some(("def" | "class", _))))
}

fn tokenize(text: &str, language: Language) -> Result<Vec<(&str, usize)>, String> {
    let mut tokens = Vec::new();
    let mut depth = 0usize;
    let mut at = 0;
    let mut start = true;
    while at < text.len() {
        let tail = &text[at..];
        if language == Language::Python && depth == 0 {
            if start && tail.starts_with([' ', '\t', '\x0c']) {
                tokens.push((" ", 0));
            }
            start = tail.starts_with('\n');
            if start {
                tokens.push(("\n", 0));
            }
        }
        if let Some(len) = trivia(tail, language) {
            at += len;
            continue;
        }
        match lexeme_at(text.as_bytes(), at, language) {
            Ok(Some(Lexeme::Literal(end))) => {
                tokens.push(("\"", depth));
                at = end;
                continue;
            }
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => {
                at = end;
                continue;
            }
            Err(Unclosed::BlockComment(_)) => break,
            Err(Unclosed::Literal) => return Err("an unclosed string".into()),
            Ok(None) => {}
        }
        let token = next_token(tail, language);
        if matches!(token, ")" | "]" | "}") {
            depth = depth.saturating_sub(1);
        }
        tokens.push((token, depth));
        depth += usize::from(matches!(token, "(" | "[" | "{"));
        at += token.len();
    }
    Ok(tokens)
}

fn next_token(tail: &str, language: Language) -> &str {
    let token = word(tail);
    if !token.is_empty() {
        return token;
    }
    let pair = match language {
        Language::Rust => ["::", "=>", "==", "->", ".."],
        Language::Python => [":=", "!=", "==", "<=", ">="],
    };
    if pair.iter().any(|op| tail.starts_with(op)) {
        return &tail[..2];
    }
    &tail[..1]
}

fn trivia(tail: &str, language: Language) -> Option<usize> {
    if tail.as_bytes()[0].is_ascii_whitespace() {
        return Some(1);
    }
    match language {
        Language::Python if tail.starts_with("\\\n") => Some(2),
        Language::Python if tail.starts_with("\\\r\n") => Some(3),
        _ => None,
    }
}
