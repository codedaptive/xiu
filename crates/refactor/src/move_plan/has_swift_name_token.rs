use super::swift_tokens::swift_tokens;

pub fn has_swift_name_token(text: &str, name: &str) -> bool {
    swift_tokens(text).iter().any(|&(word, _)| word == name)
}
