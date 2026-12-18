use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn attribute_close(text: &str, mut depth: usize) -> Result<usize, usize> {
    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if let Some(end) = skip_literal(bytes, at, Language::Rust).map_err(|_| depth)? {
            at = end;
            continue;
        }
        match byte {
            b'[' => depth += 1,
            b']' if depth == 1 => return Ok(at + 1),
            b']' => depth -= 1,
            _ => {}
        }
        at += 1;
    }
    Err(depth)
}
