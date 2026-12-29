use super::inline_language::InlineLanguage;
use crate::name_byte::name_byte;

pub(super) fn identifier_len<'a>(bytes: impl IntoIterator<Item = &'a u8>, language: InlineLanguage) -> usize {
    let dollar = language == InlineLanguage::TypeScript;
    bytes.into_iter().take_while(|&&byte| name_byte(byte, dollar)).count()
}
