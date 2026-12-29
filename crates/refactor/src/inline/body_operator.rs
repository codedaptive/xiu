use super::inline_language::InlineLanguage;

pub(super) fn body_operator(
    text: &str, previous: &str, language: InlineLanguage, depth: usize, pattern: &mut Option<usize>,
) -> Result<usize, String> {
    let rest = text.as_bytes();
    match (language, rest) {
        (InlineLanguage::Python, [b'\\', b'\n', ..]) => Ok(2),
        (InlineLanguage::Python, [b'\\', b'\r', b'\n', ..]) => Ok(3),
        (_, [b';', ..]) | (InlineLanguage::Python, [b'\r' | b'\n', ..]) if depth == 0 => Err("more than one statement".into()),
        (InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript, [b'\r' | b'\n', ..])
            if depth == 0 && !continued(previous, text) => Err("more than one statement".into()),
        (InlineLanguage::Rust, [b'?', ..]) => Err("an early return".into()),
        (InlineLanguage::Python, [b':', b'=', ..]) | (InlineLanguage::Rust, [b'&', b'&', ..]) => Ok(2),
        (InlineLanguage::Rust, [b'=', ..]) if *pattern == Some(depth) && !rest.starts_with(b"==") => {
            *pattern = None;
            Ok(1)
        }
        _ => operator_width(rest, language),
    }
}

fn continued(previous: &str, rest: &str) -> bool {
    previous.ends_with(['+', '-', '*', '/', '%', '&', '|', '^', '=', '<', '>', '.', ',', '?', ':'])
        || rest.trim_start().starts_with(['.', '&', '|', '?', ':'])
}

fn operator_width(rest: &[u8], language: InlineLanguage) -> Result<usize, String> {
    match (language, rest) {
        (_, [b'<', b'<', b'=', ..] | [b'>', b'>', b'=', ..] | [b'|', b'=', ..])
        | (InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript, [b'+', b'+', ..] | [b'-', b'-', ..]) => {
            Err("an assignment".into())
        }
        (InlineLanguage::Swift | InlineLanguage::TypeScript, [b'=' | b'!', b'=', b'=', ..]) => Ok(3),
        (_, [b'=' | b'!' | b'<' | b'>', b'=', ..]) | (_, [b'=', b'>', ..]) | (InlineLanguage::Rust, [b'|', b'|', ..]) => Ok(2),
        (InlineLanguage::Rust, [b'.', b'.', b'=', ..]) => Ok(3),
        (_, [b'=', ..]) => Err("an assignment".into()),
        _ => Ok(1),
    }
}
