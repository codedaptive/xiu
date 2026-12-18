use crate::language::Language;
use crate::skip_literal::skip_literal;

const UNREADABLE: &str = "a definition whose body cannot be read";
const EMPTY: &str = "an empty body";

fn definition(mut source: &str) -> Result<&str, String> {
    for line in source.split_inclusive('\n') {
        let prefix = line.trim_start();
        if prefix.starts_with('@') || prefix.starts_with("#[") {
            return Err(UNREADABLE.into());
        }
        if !prefix.starts_with("///") {
            break;
        }
        source = &source[line.len()..];
    }
    Ok(source)
}

pub(super) fn source_statement(source: &str, language: Language) -> Result<bool, String> {
    let source = definition(source)?.trim();
    let mut brackets = Vec::new();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let start = at;
        at = token_end(source, at, language)?;
        let token = &source[start..at];
        if language == Language::Rust && at == source.len() && token != "}" {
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
    match language {
        Language::Rust => rust_body(&tokens),
        Language::Python => python_body(&tokens),
    }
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

fn significant(token: &str, language: Language) -> bool {
    match language {
        Language::Rust => !token.starts_with("//") && !token.starts_with("/*") && !token.trim().is_empty(),
        Language::Python => !token.starts_with('#') && (matches!(token, "\n" | "\r") || !token.trim().is_empty()),
    }
}

fn token_end(source: &str, at: usize, language: Language) -> Result<usize, String> {
    if let Some(end) = skip_literal(source.as_bytes(), at, language).map_err(|_| UNREADABLE)? {
        return Ok(end);
    }
    let rest = &source[at..];
    match (language, rest.as_bytes()) {
        (Language::Rust, [b'/', b'/', ..]) | (Language::Python, [b'#', ..]) => {
            Ok(at + rest.find(['\r', '\n']).unwrap_or(rest.len()))
        }
        (Language::Rust, [b'/', b'*', ..]) => Ok(at + block_end(rest.as_bytes())?),
        _ => {
            let word = rest.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b >= 128).count();
            Ok(at + word.max(1))
        }
    }
}

fn block_end(bytes: &[u8]) -> Result<usize, String> {
    let mut depth = 1;
    let mut at = 2;
    while at < bytes.len() {
        match &bytes[at..] {
            [b'/', b'*', ..] => depth += 1,
            [b'*', b'/', ..] => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return Ok(at);
        }
    }
    Err(UNREADABLE.into())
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
            ";" if first.is_some() && !ended => ended = true,
            _ if ended || token == ";" => return Err("more than one statement".into()),
            _ => {
                first.get_or_insert(token);
            }
        }
    }
    Ok(first.ok_or(EMPTY)? != "return")
}
