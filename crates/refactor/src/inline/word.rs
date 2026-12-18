use crate::identifier_byte::identifier_byte;

pub(super) fn word(text: &str) -> &str {
    &text[..text.bytes().take_while(|&b| identifier_byte(b)).count()]
}
