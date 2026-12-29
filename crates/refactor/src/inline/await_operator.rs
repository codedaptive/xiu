use super::code_tokens::code_tokens;
use super::inline_language::InlineLanguage;

const MODIFIERS: &[&str] = &["async", "static", "get", "set", "*", "public", "private", "protected", "override"];
const BEFORE_OBJECT: &[&str] = &["(", "[", ",", "=", "?", "&", "|", "!", ".", "+", "-", "*", "/", "return", "yield", "throw", "default"];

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

fn declares_members(head: &[&str]) -> bool {
    let Some(at) = head.iter().rposition(|&token| matches!(token, "class" | "interface")) else {
        return false;
    };
    let mut rest = &head[at + 1..];
    while let Some(&token) = rest.first() {
        let next = match token {
            "(" => past_group(rest, "(", ")"),
            "<" => past_group(rest, "<", ">"),
            "{" | ";" | "}" => None,
            _ => Some(&rest[1..]),
        };
        let Some(next) = next else {
            return false;
        };
        rest = next;
    }
    true
}

fn opens_object(head: &[&str]) -> bool {
    match head {
        [.., ";" | "}", _, ":"] | [_, ":"] => false,
        [.., ":"] => {
            let start = head.iter().rposition(|&token| matches!(token, "{" | ";" | "}")).map_or(0, |at| at + 1);
            !matches!(&head[start..], ["case", second, ..] if *second != ":")
        }
        [.., last] => BEFORE_OBJECT.contains(last),
        [] => false,
    }
}

fn opens_members(mut head: &[&str]) -> bool {
    loop {
        head = match head {
            [outer @ .., "{", _, ":"] => outer,
            [.., ":", _, ":"] => &head[..head.len() - 2],
            _ => break,
        };
    }
    declares_members(head) || opens_object(head)
}

fn in_member_body(before: &[&str]) -> bool {
    let mut closed = 0;
    let brace = before.iter().rposition(|&token| match token {
        "{" if closed == 0 => true,
        "{" => {
            closed -= 1;
            false
        }
        "}" => {
            closed += 1;
            false
        }
        _ => false,
    });
    brace.is_some_and(|at| opens_members(&before[..at]))
}

fn method_name(before: &[&str], after: &[&str], language: InlineLanguage) -> bool {
    let modifiers = before.iter().rev().take_while(|token| MODIFIERS.contains(token)).count();
    let member_place = matches!(before[..before.len() - modifiers].last(), Some(&("{" | "," | ";" | "}")));
    if language != InlineLanguage::TypeScript || !member_place || !in_member_body(before) {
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
