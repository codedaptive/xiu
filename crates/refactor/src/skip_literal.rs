use crate::identifier_byte::identifier_byte;
use crate::language::Language;

pub(crate) fn skip_literal(text: &[u8], at: usize, language: Language) -> Result<Option<usize>, ()> {
    let Some(rest) = text.get(at..) else {
        return Ok(None);
    };
    let prefix = at == 0 || !identifier_byte(text[at - 1]);
    let end = match language {
        Language::Rust => rust_literal(rest, prefix),
        Language::Python => python_literal(rest, prefix),
        Language::Swift => swift_literal(rest),
        Language::TypeScript => match rest.first() {
            Some(b'\'' | b'"') => quoted(rest, 0, 1, false).map(Some),
            Some(b'`') => quoted(rest, 0, 1, true).map(Some),
            _ => Ok(None),
        },
        Language::Go => go_literal(rest),
    }?;
    Ok(end.map(|len| at + len))
}

fn swift_literal(text: &[u8]) -> Result<Option<usize>, ()> {
    match text {
        [b'"', b'"', b'"', ..] => quoted(text, 0, 3, true).map(Some),
        [b'"', ..] => quoted(text, 0, 1, false).map(Some),
        _ => Ok(None),
    }
}

fn rust_literal(text: &[u8], prefix: bool) -> Result<Option<usize>, ()> {
    let start = usize::from(prefix && text.starts_with(b"b"));
    match text.get(start) {
        Some(b'"') => quoted(text, start, 1, true).map(Some),
        Some(b'\'') => Ok(character(&text[start + 1..]).map(|len| start + len + 1)),
        Some(b'r') if prefix => {
            let hashes = text[start + 1..].iter().take_while(|b| **b == b'#').count();
            let quote = start + 1 + hashes;
            if text.get(quote) != Some(&b'"') {
                return Ok(None);
            }
            let tail = &text[quote + 1..];
            let end = tail.windows(hashes + 1).position(|w| {
                w[0] == b'"' && w[1..].iter().all(|b| *b == b'#')
            });
            Ok(Some(quote + 2 + end.ok_or(())? + hashes))
        }
        _ => Ok(None),
    }
}

fn character(text: &[u8]) -> Option<usize> {
    let len = match text {
        [b'\\', b'u', b'{', ..] => text.iter().position(|b| *b == b'}')? + 1,
        [b'\\', b'x', ..] => 4,
        [b'\\', ..] => 2,
        [b'\'' | b'\n' | b'\r', ..] | [] => return None,
        [0xc2..=0xdf, ..] => 2,
        [0xe0..=0xef, ..] => 3,
        [0xf0..=0xf4, ..] => 4,
        _ => 1,
    };
    (text.get(len) == Some(&b'\'')).then_some(len + 1)
}

fn python_literal(text: &[u8], prefix: bool) -> Result<Option<usize>, ()> {
    let start = text.iter().take(if prefix { 2 } else { 0 })
        .take_while(|b| matches!(b.to_ascii_lowercase(), b'r' | b'b' | b'f' | b'u')).count();
    let Some(&quote @ (b'\'' | b'"')) = text.get(start) else {
        return Ok(None);
    };
    let triple = text[start..].starts_with(&[quote; 3]);
    quoted(text, start, if triple { 3 } else { 1 }, triple).map(Some)
}

fn go_literal(text: &[u8]) -> Result<Option<usize>, ()> {
    match text {
        [b'"' | b'\'', ..] => quoted(text, 0, 1, false).map(Some),
        [b'`', rest @ ..] => rest.iter().position(|&b| b == b'`').map(|i| Some(i + 2)).ok_or(()),
        _ => Ok(None),
    }
}

fn quoted(text: &[u8], start: usize, width: usize, multiline: bool) -> Result<usize, ()> {
    let delimiter = &text[start..start + width];
    let mut at = start + width;
    while at < text.len() {
        if text[at..].starts_with(delimiter) {
            return Ok(at + width);
        }
        at += match text[at] {
            b'\\' if text[at..].starts_with(b"\\\r\n") => 3,
            b'\\' => 2,
            b'\n' | b'\r' if !multiline => return Err(()),
            _ => 1,
        };
    }
    Err(())
}
