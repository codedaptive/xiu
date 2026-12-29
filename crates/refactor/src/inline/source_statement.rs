use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::lexeme_line_code::lexeme_line_code;
use super::body_error::BodyError;
use super::c3_statement::c3_statement;
use super::word::word;

pub(super) const UNREADABLE: &str = "a definition whose body cannot be read";
pub(super) const EMPTY: &str = "an empty body";

fn definition(mut source: &str, language: InlineLanguage) -> Result<&str, BodyError> {
    for line in source.split_inclusive('\n') {
        let prefix = line.trim_start();
        if prefix.starts_with('@') || prefix.starts_with("#[")
            || (language == InlineLanguage::Rust
                && lexeme_line_code(prefix, language.into()).is_some_and(|code| code.starts_with("#[")))
        {
            return Err(BodyError::Decorated);
        }
        if !prefix.starts_with("///") {
            break;
        }
        source = &source[line.len()..];
    }
    Ok(source)
}

pub(super) fn source_statement(source: &str, language: InlineLanguage) -> Result<bool, BodyError> {
    let tokens = tokens(definition(source, language)?.trim(), language).map_err(BodyError::Unreadable)?;
    match language {
        InlineLanguage::Rust => rust_body(&tokens).map_err(BodyError::Unreadable),
        InlineLanguage::Python => python_body(&tokens).map_err(BodyError::Unreadable),
        InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => c3_statement(&tokens, language),
    }
}

fn tokens(source: &str, language: InlineLanguage) -> Result<Vec<(usize, &str)>, String> {
    let mut brackets = Vec::new();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let start = at;
        at = token_end(source, at, language)?;
        let token = &source[start..at];
        if language == InlineLanguage::Rust && at == source.len() && token != "}" {
            return Err(UNREADABLE.into());
        }
        if significant(token, language) {
            tokens.push((brackets.len(), token));
            pair_bracket(&mut brackets, token)?;
        }
    }
    if !brackets.is_empty() {
        return Err(UNREADABLE.into());
    }
    Ok(tokens)
}

fn pair_bracket(stack: &mut Vec<&'static str>, token: &str) -> Result<(), String> {
    match token {
        "(" => stack.push(")"),
        "[" => stack.push("]"),
        "{" => stack.push("}"),
        ")" | "]" | "}" if stack.pop() != Some(token) => return Err(UNREADABLE.into()),
        _ => {}
    }
    Ok(())
}

fn significant(token: &str, language: InlineLanguage) -> bool {
    if matches!(
        lexeme_at(token.as_bytes(), 0, language.into()),
        Ok(Some(Lexeme::LineComment(_) | Lexeme::BlockComment(_)))
    ) {
        return false;
    }
    match language {
        InlineLanguage::Rust | InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => {
            !token.trim().is_empty()
        }
        InlineLanguage::Python if matches!(token, "\\\n" | "\\\r\n") => false,
        InlineLanguage::Python => matches!(token, "\n" | "\r") || !token.trim().is_empty(),
    }
}

fn token_end(source: &str, at: usize, language: InlineLanguage) -> Result<usize, String> {
    if let Some(lexeme) = lexeme_at(source.as_bytes(), at, language.into()).map_err(|_| UNREADABLE)? {
        return match lexeme {
            Lexeme::Literal(end) | Lexeme::LineComment(end) | Lexeme::BlockComment(end) => Ok(end),
        };
    }
    let rest = &source[at..];
    match (language, rest.as_bytes()) {
        (InlineLanguage::Python, [b'\\', b'\n', ..]) => Ok(at + 2),
        (InlineLanguage::Python, [b'\\', b'\r', b'\n', ..]) => Ok(at + 3),
        _ => Ok(at + word(rest).len().max(1)),
    }
}

fn rust_body(tokens: &[(usize, &str)]) -> Result<bool, String> {
    let [prefix @ .., (1, "}")] = tokens else {
        return Err(UNREADABLE.into());
    };
    let open = prefix.iter().rposition(|token| *token == (0, "{")).ok_or(UNREADABLE)?;
    let body = &prefix[open + 1..];
    let first = body.first().ok_or(EMPTY)?;
    Ok(first.1 != "return" && body.last() == Some(&(1, ";")))
}

fn python_body(tokens: &[(usize, &str)]) -> Result<bool, String> {
    let [(0, "def"), rest @ ..] = tokens else {
        return Err(UNREADABLE.into());
    };
    let colon = rest.iter().position(|token| *token == (0, ":")).ok_or(UNREADABLE)?;
    let mut first = None;
    let mut ended = false;
    for &(depth, token) in &rest[colon + 1..] {
        if depth != 0 {
            continue;
        }
        match token {
            "\r" | "\n" => ended = first.is_some(),
            _ if ended => return Err("more than one statement".into()),
            ";" if first.is_none() => return Err(EMPTY.into()),
            ";" => ended = true,
            _ => {
                first.get_or_insert(token);
            }
        }
    }
    Ok(first.ok_or(EMPTY)? != "return")
}
