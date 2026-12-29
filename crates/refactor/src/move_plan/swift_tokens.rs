use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::{lexeme::Lexeme, lexeme_at::lexeme_at};

pub(super) fn swift_tokens(text: &str) -> Vec<(&str, u32)> {
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut at = 0;
    while at < text.len() {
        let end = match lexeme_at(text.as_bytes(), at, Language::Swift) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => end,
            Ok(Some(Lexeme::Literal(end))) => {
                tokens.push(("\"", line));
                interpolations(&text[at..end], line, &mut tokens);
                end
            }
            Ok(None) => {
                let len = text[at..].bytes().take_while(|&b| identifier_byte(b)).count().max(1);
                let word = &text[at..at + len];
                if word != "`" && !word.trim().is_empty() { tokens.push((word, line)); }
                at + len
            }
            Err(_) => text.len(),
        };
        line += u32::try_from(text[at..end].matches('\n').count()).unwrap_or(u32::MAX);
        at = end;
    }
    tokens
}

fn interpolations<'a>(literal: &'a str, line: u32, tokens: &mut Vec<(&'a str, u32)>) {
    for (i, _) in literal.match_indices("\\(") {
        if literal[..i].bytes().rev().take_while(|&b| b == b'\\').count() % 2 != 0 { continue; }
        let mut depth = 0;
        for (word, _) in swift_tokens(&literal[i + 1..]) {
            tokens.push((word, line));
            match word { "(" => depth += 1, ")" => depth -= 1, _ => {} }
            if depth == 0 { break; }
        }
    }
}
