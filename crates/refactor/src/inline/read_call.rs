use super::call_text::CallText;
use super::language::Language;
use super::scan_args::scan_args;
use super::skip_literal::skip_literal;
use super::CallPlace;
use crate::matches_whole_name::matches_whole_name;

pub(super) fn read_call(
    content: &[u8],
    call: CallPlace,
    name: &str,
    language: Language,
) -> Result<CallText, String> {
    if !matches_whole_name(content, call.start_byte, call.end_byte, name) {
        return Err(format!("is not `{name}`"));
    }
    let start = match language {
        Language::Rust => path_start(&content[..call.start_byte]),
        Language::Python => call.start_byte,
    };
    let before = &content[..start];
    let code = through_last_code(before, language);
    if code.ends_with(b".") && !code.ends_with(b"..") {
        return Err("is a method call, which is not supported yet".into());
    }
    let open = next(content, call.end_byte);
    if content.get(open) != Some(&b'(') {
        return Err(format!("is not a call of `{name}`"));
    }
    let (end, args) = scan_args(content, open, name, language)?;
    let after = content.get(next(content, end));
    let statement = match language {
        Language::Rust => after == Some(&b';') && matches!(code.last(), None | Some(b'{' | b'}' | b';')),
        Language::Python => matches!(after, None | Some(b'\n' | b'\r' | b'#')) && python_statement(before),
    };
    Ok(CallText { start, end, args, statement })
}

fn through_last_code(bytes: &[u8], language: Language) -> &[u8] {
    let mut at = 0;
    let mut last = 0;
    while at < bytes.len() {
        match (language, &bytes[at..]) {
            (Language::Rust, [b'/', b'/', ..]) | (Language::Python, [b'#', ..]) => {
                at += bytes[at..].iter().take_while(|b| **b != b'\n').count();
                continue;
            }
            (Language::Rust, [b'/', b'*', ..]) => {
                at = block_end(bytes, at + 2);
                continue;
            }
            _ => {}
        }
        match skip_literal(bytes, at, language) {
            Ok(Some(end)) => at = end,
            Err(()) => return &bytes[..=at],
            Ok(None) if bytes[at].is_ascii_whitespace() => {
                at += 1;
                continue;
            }
            Ok(None) => at += 1,
        }
        last = at;
    }
    &bytes[..last]
}

fn block_end(bytes: &[u8], mut at: usize) -> usize {
    let mut depth = 1;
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

fn python_statement(before: &[u8]) -> bool {
    let line = before.rsplit(|b| *b == b'\n').next().unwrap_or_default();
    if !line.iter().all(|b| matches!(b, b' ' | b'\t')) {
        return false;
    }
    let prefix = &before[..before.len() - line.len()];
    if prefix.ends_with(b"\\\n") || prefix.ends_with(b"\\\r\n") {
        return false;
    }
    outside_brackets(prefix)
}

fn outside_brackets(bytes: &[u8]) -> bool {
    let mut closes = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match skip_literal(bytes, at, Language::Python) {
            Err(()) => return false,
            Ok(Some(end)) => {
                at = end;
                continue;
            }
            Ok(None) => {}
        }
        match bytes[at] {
            b'#' => at += bytes[at..].iter().take_while(|b| **b != b'\n').count(),
            b'(' => closes.push(b')'),
            b'[' => closes.push(b']'),
            b'{' => closes.push(b'}'),
            close @ (b')' | b']' | b'}') if closes.pop() != Some(close) => return false,
            _ => {}
        }
        at += 1;
    }
    closes.is_empty()
}

fn next(bytes: &[u8], at: usize) -> usize {
    at + bytes[at..].iter().take_while(|b| matches!(b, b' ' | b'\t')).count()
}

fn path_start(mut prefix: &[u8]) -> usize {
    while let Some(left) = prefix.strip_suffix(b"::") {
        let len = left.iter().rev().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_' || **b >= 128).count();
        let start = left.len() - len;
        if len == 0 || left[start].is_ascii_digit() {
            break;
        }
        prefix = &left[..start];
    }
    prefix.len()
}
