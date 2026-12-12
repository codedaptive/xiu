use super::inline_body::InlineBody;
use super::language::Language;

pub(super) fn read_body(body: &str, language: Language) -> Result<InlineBody, String> {
    let _ = (body, language);
    todo!()
}
