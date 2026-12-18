use crate::identifier_byte::identifier_byte;

pub(super) fn word_len(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|b| identifier_byte(**b)).count()
}
