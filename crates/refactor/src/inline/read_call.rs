use super::call_text::CallText;
use super::inline_language::InlineLanguage;
use super::receiver_start::receiver_start;
use super::scan_args::scan_args;
use super::trailing_word_len::trailing_word_len;
use super::CallPlace;
use crate::identifier_byte::identifier_byte;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::matches_whole_name::matches_whole_name;

pub(super) fn read_call(
    content: &[u8],
    call: CallPlace,
    name: &str,
    language: InlineLanguage,
) -> Result<CallText, String> {
    let dollar = language == InlineLanguage::TypeScript;
    if !matches_whole_name(content, call.start_byte, call.end_byte, name, dollar) {
        return Err(format!("is not `{name}`"));
    }
    let mut start = match language {
        InlineLanguage::Rust => path_start(&content[..call.start_byte]),
        _ => call.start_byte,
    };
    let (code, receiver) = receiver_start(&content[..start], language)?;
    let open = next(content, call.end_byte);
    if content.get(open) != Some(&b'(') {
        return Err(format!("is not a call of `{name}`"));
    }
    let (end, mut args) = scan_args(content, open, name, language)?;
    if let Some(range) = receiver {
        start = range.start;
        args.insert(0, range);
    }
    let after = &content[next(content, end)..];
    let statement = is_statement(&content[..start], code, after, language);
    Ok(CallText { start, end, args, statement })
}

fn is_statement(before: &[u8], code: &[u8], after: &[u8], language: InlineLanguage) -> bool {
    if language == InlineLanguage::Rust {
        return matches!(code.last(), None | Some(b'{' | b'}' | b';')) && after.starts_with(b";");
    }
    let at_end = matches!(after.first(), None | Some(b'\n' | b'\r'))
        || matches!(lexeme_at(after, 0, language.into()), Ok(Some(Lexeme::LineComment(_))));
    if language == InlineLanguage::Python {
        return at_end && python_statement(before);
    }
    if !new_statement(before, code, language) {
        return false;
    }
    matches!(after.first(), Some(b';' | b'}')) || (at_end && !continues(after, language))
}

fn new_statement(before: &[u8], code: &[u8], language: InlineLanguage) -> bool {
    if let Some(left) = code.strip_suffix(b"{") {
        let prefix = left.trim_ascii_end();
        return language != InlineLanguage::TypeScript || prefix.ends_with(b"=>")
            || !matches!(prefix.last(), Some(b'=' | b'>'));
    }
    if matches!(code.last(), None | Some(b'}' | b';')) {
        return true;
    }
    code.last().is_some_and(|&b| identifier_byte(b) || matches!(b, b')' | b']' | b'"' | b'\'' | b'`'))
        && before[code.len()..].contains(&b'\n') && outside_brackets(before, language)
}

fn continues(after: &[u8], language: InlineLanguage) -> bool {
    if language == InlineLanguage::Go {
        return false;
    }
    let mut tail = after.trim_ascii_start();
    while let Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) = lexeme_at(tail, 0, language.into()) {
        tail = tail[end..].trim_ascii_start();
    }
    tail.first().is_some_and(|b| b".([?+-*/%&|^<>=`".contains(b))
}

fn python_statement(before: &[u8]) -> bool {
    let line = before.rsplit(|b| *b == b'\n').next().unwrap_or_default();
    if !line.iter().all(|b| matches!(b, b' ' | b'\t')) {
        return false;
    }
    let prefix = &before[..before.len() - line.len()];
    if prefix.ends_with(b"\\\n") || prefix.ends_with(b"\\\r\n") {
        return false;
    }
    outside_brackets(prefix, InlineLanguage::Python)
}

fn outside_brackets(bytes: &[u8], language: InlineLanguage) -> bool {
    let mut closes = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, language.into()) {
            Err(_) => return false,
            Ok(Some(Lexeme::Literal(end) | Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => {
                at = end;
                continue;
            }
            Ok(None) => {}
        }
        match bytes[at] {
            b'(' => closes.push(b')'),
            b'[' => closes.push(b']'),
            b'{' => closes.push(b'}'),
            close @ (b')' | b']' | b'}') if closes.pop() != Some(close) => return false,
            _ => {}
        }
        at += 1;
    }
    closes.is_empty() || (language != InlineLanguage::Python && closes.last() == Some(&b'}'))
}

fn next(bytes: &[u8], at: usize) -> usize {
    at + bytes[at..].iter().take_while(|b| matches!(b, b' ' | b'\t')).count()
}

fn path_start(mut prefix: &[u8]) -> usize {
    while let Some(left) = prefix.strip_suffix(b"::") {
        let len = trailing_word_len(left);
        let start = left.len() - len;
        if len == 0 || left[start].is_ascii_digit() {
            break;
        }
        prefix = &left[..start];
    }
    prefix.len()
}
