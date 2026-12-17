use crate::language::Language;
use crate::skip_literal::skip_literal;

pub fn after_outer_attributes(line: &str) -> &str {
    let mut s = line.trim_start();
    while let Some(rest) = s.strip_prefix("#[") {
        match attribute_end(rest) {
            Some(end) => s = rest[end..].trim_start(),
            None => return s,
        }
    }
    s
}

fn attribute_end(rest: &str) -> Option<usize> {
    let text = rest.as_bytes();
    let (mut depth, mut i) = (1usize, 0);
    while let Some(&byte) = text.get(i) {
        if let Some(end) = skip_literal(text, i, Language::Rust).ok()? {
            i = end;
            continue;
        }
        match byte {
            b'[' => depth += 1,
            b']' if depth == 1 => return Some(i + 1),
            b']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    None
}
