use crate::identifier_byte::identifier_byte;

pub(super) fn trailing_word_len(bytes: &[u8]) -> usize {
    bytes.iter().rev().take_while(|b| identifier_byte(**b)).count()
}
