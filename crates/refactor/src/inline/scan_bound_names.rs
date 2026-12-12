use super::language::Language;
use super::skip_literal::skip_literal;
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
        if let Some(end) = skip_literal(text.as_bytes(), at, language).map_err(|_| "an unclosed string")? {
            tokens.push(("\"", depth));
            at = end;
            continue;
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
    let len = tail.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b >= 128).count();
    if len > 0 {
        return &tail[..len];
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
        Language::Rust if tail.starts_with("/*") => Some(block_end(tail.as_bytes())),
        Language::Rust if tail.starts_with("//") => Some(tail.find('\n').unwrap_or(tail.len())),
        Language::Python if tail.starts_with('#') => Some(tail.find('\n').unwrap_or(tail.len())),
        Language::Python if tail.starts_with("\\\n") => Some(2),
        Language::Python if tail.starts_with("\\\r\n") => Some(3),
        _ => None,
    }
}

fn block_end(bytes: &[u8]) -> usize {
    let mut depth = 1;
    let mut at = 2;
    while at < bytes.len() && depth > 0 {
        match &bytes[at..] {
            [b'/', b'*', ..] => depth += 1,
            [b'*', b'/', ..] => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
    }
    at
}
