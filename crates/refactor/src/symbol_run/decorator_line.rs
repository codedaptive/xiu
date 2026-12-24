use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn decorator_line(mut code: &str) -> bool {
    while let Some(name) = code.strip_prefix('@') {
        let Some(rest) = after_decorator(name) else { return false };
        if rest.is_empty() {
            return true;
        }
        if !rest.starts_with(char::is_whitespace) {
            return false;
        }
        code = rest.trim_start();
        if code.is_empty() {
            return true;
        }
    }
    false
}

fn after_decorator(name: &str) -> Option<&str> {
    if !identifier_byte(*name.as_bytes().first()?) {
        return None;
    }
    let end = name.bytes().take_while(|&b| identifier_byte(b) || b == b'.').count();
    let rest = &name[end..];
    if !rest.starts_with('(') {
        return Some(rest);
    }
    after_arguments(rest)
}

fn after_arguments(rest: &str) -> Option<&str> {
    let bytes = rest.as_bytes();
    let mut stack = vec![b')'];
    let mut at = 1;
    while let Some(&byte) = bytes.get(at) {
        if let Some(end) = skip_literal(bytes, at, Language::TypeScript).ok()? {
            at = end;
            continue;
        }
        at += 1;
        match byte {
            b'(' => stack.push(b')'),
            b'[' => stack.push(b']'),
            b'{' => stack.push(b'}'),
            b')' | b']' | b'}' => {
                if stack.pop() != Some(byte) { return None; }
                if stack.is_empty() { return Some(&rest[at..]); }
            }
            _ => {}
        }
    }
    None
}
