use super::word_len::word_len;

pub(super) fn word(text: &str) -> &str {
    &text[..word_len(text.as_bytes())]
}
