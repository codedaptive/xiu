use crate::name_byte::name_byte;
use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;
use std::ops::Range;

type Tokens<'a> = (Vec<(&'a str, usize)>, Vec<Range<usize>>);

pub(super) fn tokenize(text: &str, language: InlineLanguage) -> Result<Tokens<'_>, String> {
    let mut tokens = Vec::new();
    let mut spans = Vec::new();
    let mut depth = 0usize;
    let mut at = 0;
    let mut start = true;
    while at < text.len() {
        let tail = &text[at..];
        if language == InlineLanguage::Python && depth == 0 {
            if let Some(marker) = python_marker(tail, start) {
                tokens.push((marker, 0));
                spans.push(at..at);
            }
            start = tail.starts_with('\n');
        }
        if let Some(len) = trivia(tail, language) {
            at += len;
            continue;
        }
        match lexeme_at(text.as_bytes(), at, language.into()) {
            Ok(Some(Lexeme::Literal(end))) => {
                tokens.push(("\"", depth));
                spans.push(at..end);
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
        spans.push(at..at + token.len());
        at += token.len();
    }
    Ok((tokens, spans))
}

fn python_marker(tail: &str, start: bool) -> Option<&'static str> {
    match tail.as_bytes()[0] {
        b' ' | b'\t' | b'\x0c' if start => Some(" "),
        b'\n' => Some("\n"),
        _ => None,
    }
}

fn next_token(tail: &str, language: InlineLanguage) -> &str {
    let dollar = language == InlineLanguage::TypeScript;
    let len = tail.bytes().take_while(|&byte| name_byte(byte, dollar)).count();
    if len > 0 {
        return &tail[..len];
    }
    let pair = match language {
        InlineLanguage::Rust => ["::", "=>", "==", "->", ".."],
        InlineLanguage::Python | InlineLanguage::Go => [":=", "!=", "==", "<=", ">="],
        InlineLanguage::Swift => ["->", "!=", "==", "<=", ">="],
        InlineLanguage::TypeScript => ["=>", "!=", "==", "<=", ">="],
    };
    if pair.iter().any(|op| tail.starts_with(op)) {
        return &tail[..2];
    }
    &tail[..1]
}

fn trivia(tail: &str, language: InlineLanguage) -> Option<usize> {
    if tail.as_bytes()[0].is_ascii_whitespace() {
        return Some(1);
    }
    match language {
        InlineLanguage::Python if tail.starts_with("\\\n") => Some(2),
        InlineLanguage::Python if tail.starts_with("\\\r\n") => Some(3),
        _ => None,
    }
}
