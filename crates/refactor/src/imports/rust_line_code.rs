use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn rust_line_code(line: &str) -> Option<String> {
    let mut code = String::new();
    let mut at = 0;
    while let Some(c) = line[at..].chars().next() {
        let rest = &line[at..];
        if rest.starts_with("//") {
            break;
        }
        if let Some(after) = rest.strip_prefix("/*") {
            at += 2 + after.find("*/")? + 2;
            continue;
        }
        if rest.starts_with("*/") {
            return None;
        }
        let end = match skip_literal(line.as_bytes(), at, Language::Rust) {
            Ok(Some(end)) => end,
            Ok(None) => at + c.len_utf8(),
            Err(()) => line.len(),
        };
        code.push_str(&line[at..end]);
        at = end;
    }
    Some(code.trim().to_string())
}
