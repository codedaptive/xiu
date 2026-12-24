use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn after_swift_attributes(line: &str) -> &str {
    let mut rest = line.trim_start();
    while let Some(name) = rest.strip_prefix('@') {
        let len = name.bytes().take_while(|&b| identifier_byte(b)).count();
        if len == 0 {
            break;
        }
        let tail = &name[len..];
        rest = if tail.starts_with('(') {
            let Some(end) = arguments_end(tail.as_bytes()) else { break };
            tail[end..].trim_start()
        } else {
            tail.trim_start()
        };
    }
    rest
}

fn arguments_end(bytes: &[u8]) -> Option<usize> {
    let mut depth = 1;
    let mut at = 1;
    while at < bytes.len() {
        if let Some(end) = skip_literal(bytes, at, Language::Swift).ok()? {
            at = end;
            continue;
        }
        match bytes[at] {
            b'(' => depth += 1,
            b')' if depth == 1 => return Some(at + 1),
            b')' => depth -= 1,
            _ => {}
        }
        at += 1;
    }
    None
}
