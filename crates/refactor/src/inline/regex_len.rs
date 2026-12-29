use super::inline_language::InlineLanguage;

const BEFORE_REGEX: &[&str] = &[
    "(", "[", "{", ",", ";", ":", "=", "?", "&", "|", "^", "~", "+", "-", "*", "%", "/",
    "return", "typeof", "void", "delete", "throw", "case", "in", "instanceof",
];

pub(super) fn regex_len(rest: &str, tokens: &[&str], language: InlineLanguage) -> Option<usize> {
    if !rest.starts_with('/') || !starts_regex(tokens) {
        return None;
    }
    let mut class = false;
    let mut chars = rest.char_indices().skip(1);
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next()?;
            }
            '[' => class = true,
            ']' => class = false,
            '/' if !class => {
                let text = &rest[1..at];
                return (language != InlineLanguage::Swift || text.trim() == text).then_some(at + 1);
            }
            '\n' | '\r' => return None,
            _ => {}
        }
    }
    None
}

fn starts_regex(tokens: &[&str]) -> bool {
    match tokens {
        [] | [.., "=", ">"] => true,
        [.., "+", "+"] | [.., "-", "-"] => false,
        [rest @ .., "!"] => starts_regex(rest),
        [.., ".", word] if word.starts_with(char::is_alphabetic) => false,
        [.., last] => BEFORE_REGEX.contains(last),
    }
}
