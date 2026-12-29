use super::code_tokens::code_tokens;
use super::inline_language::InlineLanguage;

const MODIFIERS: &[&str] = &["async", "static", "get", "set", "*", "public", "private", "protected", "override"];

fn past_group<'t, 'a>(tokens: &'t [&'a str], open: &str, close: &str) -> Option<&'t [&'a str]> {
    if tokens.first() != Some(&open) {
        return None;
    }
    let mut depth = 0;
    for (i, &token) in tokens.iter().enumerate() {
        if token == open {
            depth += 1;
        } else if token == close {
            depth -= 1;
            if depth == 0 {
                return Some(&tokens[i + 1..]);
            }
        }
    }
    None
}

fn method_name(before: &[&str], after: &[&str], language: InlineLanguage) -> bool {
    let modifiers = before.iter().rev().take_while(|token| MODIFIERS.contains(token)).count();
    let member_place = matches!(before[..before.len() - modifiers].last(), Some(&("{" | "," | ";" | "}")));
    if language != InlineLanguage::TypeScript || !member_place {
        return false;
    }
    let after = past_group(after, "<", ">").unwrap_or(after);
    matches!(past_group(after, "(", ")"), Some(["{" | ":", ..]))
}

pub(super) fn await_operator<'a>(body: &'a str, language: InlineLanguage, pending: &mut Vec<&'a str>) -> Option<bool> {
    let tokens = code_tokens(body, language, pending)?;
    Some(tokens.iter().enumerate().any(|(i, &token)| {
        let (before, after) = (&tokens[..i], &tokens[i + 1..]);
        let member = before.ends_with(&["."]) && !before.ends_with(&[".", "."]);
        let escaped = before.ends_with(&["`"]) && after.starts_with(&["`"]);
        token == "await"
            && !member
            && !escaped
            && !matches!(after, [":", ..] | ["?", ":", ..])
            && !method_name(before, after, language)
    }))
}
