use super::ends_in_closed_range::ends_in_closed_range;
use super::swift_tokens::swift_tokens;

pub fn has_swift_whole_name(text: &str, name: &str) -> bool {
    let tokens = swift_tokens(text);
    tokens.iter().enumerate().any(|(i, &(word, _))| {
        word == name && (i == 0 || tokens[i - 1].0 != "." || ends_in_closed_range(&tokens[..i]))
    })
}
