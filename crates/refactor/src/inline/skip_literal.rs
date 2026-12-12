use super::language::Language;

pub(super) fn skip_literal(text: &[u8], at: usize, language: Language) -> Result<Option<usize>, ()> {
    let _ = (text, at, language);
    todo!()
}
