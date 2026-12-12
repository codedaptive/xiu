use super::inline_body::InlineBody;
use super::language::Language;
use super::skip_literal::skip_literal;

pub(super) fn read_body(body: &str, language: Language) -> Result<InlineBody, String> {
    let body = body.trim();
    let returns = word(body) == "return";
    let text = if returns { body[6..].trim() } else { body };
    let statement = !returns && (language == Language::Python || text.ends_with(';'));
    let text = if returns || language == Language::Rust {
        text.strip_suffix(';').unwrap_or(text).trim_end()
    } else {
        text
    };
    if text.is_empty() {
        return Err("an empty body".into());
    }
    if declaration(word(text), language) {
        return Err("a declaration or control statement".into());
    }
    validate(text, language)?;
    if statement {
        Ok(InlineBody::Statement(text.into()))
    } else {
        Ok(InlineBody::Value(text.into()))
    }
}

fn word(text: &str) -> &str {
    let len = text.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b >= 128).count();
    &text[..len]
}

fn declaration(first: &str, language: Language) -> bool {
    match language {
        Language::Rust => matches!(
            first,
            "let" | "const" | "static" | "fn" | "use" | "struct" | "enum" | "impl" | "mod" | "type" | "trait"
        ),
        Language::Python => matches!(
            first,
            "pass" | "raise" | "del" | "import" | "from" | "assert" | "global" | "nonlocal" | "break"
                | "continue" | "if" | "for" | "while" | "with" | "def" | "class" | "try"
        ),
    }
}

fn validate(text: &str, language: Language) -> Result<(), String> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut depth = 0usize;
    while at < bytes.len() {
        if let Some(end) = skip_literal(bytes, at, language).map_err(|_| "an unclosed string")? {
            at = end;
            continue;
        }
        let token = word(&text[at..]);
        if !token.is_empty() {
            check_word(token, language)?;
            at += token.len();
            if language == Language::Python && depth > 0 && !token.as_bytes()[0].is_ascii_digit() {
                at += keyword_separator(&text[at..]);
            }
            continue;
        }
        match bytes[at] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += operator(&bytes[at..], language, depth)?;
    }
    Ok(())
}

fn check_word(token: &str, language: Language) -> Result<(), String> {
    match (language, token) {
        (_, "return") | (Language::Python, "yield") => Err("an early return".into()),
        (Language::Rust, "loop" | "while" | "for") => Err("a loop".into()),
        (Language::Rust, "let" | "match") | (Language::Python, "lambda" | "for") => {
            Err("a binding form".into())
        }
        _ => Ok(()),
    }
}

fn keyword_separator(rest: &str) -> usize {
    let after = rest.trim_start();
    if after.starts_with('=') && !after.starts_with("==") {
        rest.len() - after.len() + 1
    } else {
        0
    }
}

fn operator(rest: &[u8], language: Language, depth: usize) -> Result<usize, String> {
    match (language, rest) {
        (Language::Rust, [b'/', b'/' | b'*', ..]) | (Language::Python, [b'#', ..]) => Err("a comment".into()),
        (_, [b';', ..]) | (Language::Python, [b'\r' | b'\n', ..]) if depth == 0 => Err("more than one statement".into()),
        (Language::Rust, [b'?', ..]) => Err("an early return".into()),
        (Language::Python, [b':', b'=', ..]) => Err("a binding form".into()),
        _ => operator_width(rest, language),
    }
}

fn operator_width(rest: &[u8], language: Language) -> Result<usize, String> {
    match (language, rest) {
        (_, [b'<', b'<', b'=', ..] | [b'>', b'>', b'=', ..] | [b'|', b'=', ..]) => Err("an assignment".into()),
        (_, [b'=' | b'!' | b'<' | b'>', b'=', ..]) | (_, [b'=', b'>', ..]) | (Language::Rust, [b'|', b'|', ..]) => Ok(2),
        (Language::Rust, [b'.', b'.', b'=', ..]) => Ok(3),
        (Language::Rust, [b'|', ..]) => Err("a binding form".into()),
        (_, [b'=', ..]) => Err("an assignment".into()),
        _ => Ok(1),
    }
}
