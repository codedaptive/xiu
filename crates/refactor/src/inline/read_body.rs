use super::body_operator::body_operator;
use super::inline_language::InlineLanguage;
use super::word::word;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(super) fn read_body(body: &str, language: InlineLanguage) -> Result<String, String> {
    let body = body.trim();
    let returns = word(body) == "return";
    let text = if returns { body[6..].trim() } else { body };
    let text = if returns || language != InlineLanguage::Python {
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
    Ok(text.into())
}

fn declaration(first: &str, language: InlineLanguage) -> bool {
    match language {
        InlineLanguage::Rust => matches!(
            first,
            "let" | "const" | "static" | "fn" | "use" | "struct" | "enum" | "impl" | "mod" | "type" | "trait"
        ),
        InlineLanguage::Python => matches!(
            first,
            "pass" | "raise" | "del" | "import" | "from" | "assert" | "global" | "nonlocal" | "break"
                | "continue" | "if" | "for" | "while" | "with" | "def" | "class" | "try"
        ),
        InlineLanguage::Go => matches!(
            first,
            "var" | "const" | "type" | "if" | "for" | "switch" | "select" | "goto" | "break" | "continue"
                | "fallthrough" | "go" | "defer"
        ),
        InlineLanguage::Swift => matches!(
            first,
            "let" | "var" | "func" | "struct" | "class" | "enum" | "typealias" | "import" | "guard" | "if"
                | "switch" | "for" | "while" | "repeat" | "do" | "throw" | "defer" | "break" | "continue"
                | "fallthrough"
        ),
        InlineLanguage::TypeScript => matches!(
            first,
            "var" | "let" | "const" | "function" | "class" | "enum" | "if" | "for" | "while" | "do"
                | "switch" | "throw" | "try" | "break" | "continue" | "with" | "debugger"
        ),
    }
}

fn validate(text: &str, language: InlineLanguage) -> Result<(), String> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut depth = 0usize;
    let mut previous = "";
    let mut pattern = None;
    let mut lambdas = 0usize;
    while at < bytes.len() {
        if let Some(end) = literal_end(bytes, at, language)? {
            previous = &text[at..end];
            at = end;
            continue;
        }
        let token = word(&text[at..]);
        if !token.is_empty() {
            check_word(token, language, depth, previous)?;
            match (language, token, depth) {
                (InlineLanguage::Rust, "let", _) => pattern = Some(depth),
                (InlineLanguage::Python, "lambda", 0) => lambdas += 1,
                _ => {}
            }
            previous = token;
            at += token.len();
            if language == InlineLanguage::Python {
                at += keyword_separator(token, &text[at..], depth, lambdas);
            }
            continue;
        }
        depth = nesting_depth(bytes[at], depth);
        let width = body_operator(&text[at..], previous, language, depth, &mut pattern)?;
        if !bytes[at].is_ascii_whitespace() {
            previous = &text[at..at + width];
            if (previous, depth) == (":", 0) {
                lambdas = lambdas.saturating_sub(1);
            }
        }
        at += width;
    }
    Ok(())
}

fn literal_end(bytes: &[u8], at: usize, language: InlineLanguage) -> Result<Option<usize>, String> {
    match lexeme_at(bytes, at, language.into()) {
        Ok(Some(Lexeme::Literal(end))) => Ok(Some(end)),
        Ok(Some(_)) | Err(Unclosed::BlockComment(_)) => Err("a comment".into()),
        Err(Unclosed::Literal) => Err("an unclosed string".into()),
        Ok(None) => Ok(None),
    }
}

fn nesting_depth(byte: u8, depth: usize) -> usize {
    match byte {
        b'(' | b'[' | b'{' => depth + 1,
        b')' | b']' | b'}' => depth.saturating_sub(1),
        _ => depth,
    }
}

fn check_word(token: &str, language: InlineLanguage, depth: usize, previous: &str) -> Result<(), String> {
    match (language, token, depth) {
        (_, "return", _) | (InlineLanguage::Python, "yield", _) => Err("an early return".into()),
        (InlineLanguage::Rust, "loop" | "while" | "for", _) | (InlineLanguage::Python, "for", 0) => Err("a loop".into()),
        (InlineLanguage::Rust, "let", _) if !matches!(previous, "if" | "&&") => {
            Err("a declaration or control statement".into())
        }
        _ => Ok(()),
    }
}

fn keyword_separator(token: &str, rest: &str, depth: usize, lambdas: usize) -> usize {
    if token.as_bytes()[0].is_ascii_digit() || (depth == 0 && lambdas == 0) {
        return 0;
    }
    let after = if depth == 0 { rest.trim_start_matches([' ', '\t']) } else { rest.trim_start() };
    if after.starts_with('=') && !after.starts_with("==") {
        rest.len() - after.len() + 1
    } else {
        0
    }
}
