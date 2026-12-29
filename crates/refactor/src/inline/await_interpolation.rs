use super::inline_language::InlineLanguage;
use super::raw_token::raw_token;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

#[derive(Clone, Copy)]
enum Frame {
    Literal { hashes: usize, quote: &'static [u8] },
    Code(u8),
}

enum Step {
    Next(usize),
    Push(usize, Frame),
    Pop(usize),
}

pub(super) fn await_interpolation(text: &str, language: InlineLanguage) -> Option<(usize, Vec<&str>)> {
    let bytes = text.as_bytes();
    let (literal, mut at) = opening(bytes, language)?;
    let mut stack = vec![literal];
    let mut tokens = Vec::new();
    let mut slices = Vec::new();
    let mut start = 0;
    while let Some(&frame) = stack.last() {
        let step = match frame {
            Frame::Literal { hashes, quote } => literal_step(bytes, at, hashes, quote)?,
            Frame::Code(close) => code_step(text, at, close, language, &mut tokens)?,
        };
        at = match step {
            Step::Next(next) => next,
            Step::Push(next, frame) => {
                if stack.len() == 1 {
                    start = next;
                }
                tokens.clear();
                stack.push(frame);
                next
            }
            Step::Pop(next) => {
                stack.pop();
                if stack.len() == 1 {
                    slices.push(&text[start..at]);
                }
                if language == InlineLanguage::TypeScript && matches!(stack.last(), Some(Frame::Code(_))) {
                    tokens.clear();
                    tokens.push(&text[at..next]);
                }
                next
            }
        };
    }
    Some((at, slices))
}

fn opening(tail: &[u8], language: InlineLanguage) -> Option<(Frame, usize)> {
    let (hashes, quote): (usize, &'static [u8]) = match language {
        InlineLanguage::Swift => {
            let hashes = tail.iter().take_while(|&&b| b == b'#').count();
            let rest = &tail[hashes..];
            let multiline = rest.starts_with(b"\"\"\"")
                && (hashes == 0 || matches!(rest.get(3), Some(b'\r' | b'\n')));
            (hashes, if multiline { b"\"\"\"" } else { b"\"" })
        }
        InlineLanguage::TypeScript => (0, b"`"),
        InlineLanguage::Rust | InlineLanguage::Python | InlineLanguage::Go => return None,
    };
    tail[hashes..]
        .starts_with(quote)
        .then_some((Frame::Literal { hashes, quote }, hashes + quote.len()))
}

fn literal_step(bytes: &[u8], at: usize, hashes: usize, quote: &[u8]) -> Option<Step> {
    let tail = bytes.get(at..)?;
    let hashed = |rest: &[u8]| rest.get(..hashes).is_some_and(|run| run.iter().all(|&b| b == b'#'));
    if tail.strip_prefix(quote).is_some_and(hashed) {
        return Some(Step::Pop(at + quote.len() + hashes));
    }
    let template = quote == b"`";
    let single_line = quote == b"\"";
    match tail {
        [] => None,
        [b'$', b'{', ..] if template => Some(Step::Push(at + 2, Frame::Code(b'}'))),
        [b'\\', rest @ ..] if hashed(rest) => match rest.get(hashes)? {
            b'(' if !template => Some(Step::Push(at + hashes + 2, Frame::Code(b')'))),
            b'\r' | b'\n' if single_line => None,
            _ => Some(Step::Next(at + hashes + 2)),
        },
        [b'\r' | b'\n', ..] if single_line => None,
        _ => Some(Step::Next(at + 1)),
    }
}

fn code_step<'a>(
    text: &'a str, at: usize, close: u8, language: InlineLanguage, tokens: &mut Vec<&'a str>,
) -> Option<Step> {
    let tail = text.as_bytes().get(at..)?;
    if let Some((literal, width)) = opening(tail, language) {
        return Some(Step::Push(at + width, literal));
    }
    match *tail.first()? {
        byte if byte == close => Some(Step::Pop(at + 1)),
        b'(' => Some(Step::Push(at + 1, Frame::Code(b')'))),
        b'[' => Some(Step::Push(at + 1, Frame::Code(b']'))),
        b'{' => Some(Step::Push(at + 1, Frame::Code(b'}'))),
        b')' | b']' | b'}' => None,
        _ => token_step(text, at, language, tokens),
    }
}

fn token_step<'a>(
    text: &'a str, at: usize, language: InlineLanguage, tokens: &mut Vec<&'a str>,
) -> Option<Step> {
    let end = match lexeme_at(text.as_bytes(), at, language.into()).ok()? {
        Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end)) => return Some(Step::Next(end)),
        Some(Lexeme::Literal(end)) => end,
        None if language == InlineLanguage::Swift => return Some(Step::Next(at + 1)),
        None => at + raw_token(&text[at..], tokens, language).len(),
    };
    let token = &text[at..end];
    if !token.trim().is_empty() {
        tokens.push(token);
    }
    Some(Step::Next(end))
}
