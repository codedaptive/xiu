use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn closes_unopened(code: &str, language: Option<Language>) -> Option<bool> {
    let bytes = code.as_bytes();
    if !matches!(bytes.last(), Some(b')' | b']')) {
        return Some(false);
    }
    let mut stack = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if let Some(lang) = language {
            if let Some(end) = skip_literal(bytes, at, lang).ok()? {
                at = end;
                continue;
            }
        }
        let byte = bytes[at];
        at += 1;
        match byte {
            b'(' => stack.push(b')'),
            b'[' => stack.push(b']'),
            b'{' => stack.push(b'}'),
            b')' | b']' if at == bytes.len() => return Some(stack.last() != Some(&byte)),
            _ if stack.last() == Some(&byte) => {
                stack.pop();
            }
            _ => {}
        }
    }
    Some(false)
}
