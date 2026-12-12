use super::language::Language;
use super::InlineParam;

pub(super) fn substitute(
    body: &str,
    params: &[InlineParam],
    args: &[String],
    language: Language,
) -> Result<String, String> {
    let _ = (body, params, args, language);
    todo!()
}
