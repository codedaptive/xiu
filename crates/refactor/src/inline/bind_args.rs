use super::language::Language;
use super::InlineParam;

pub(super) fn bind_args(
    args: &[&str],
    params: &[InlineParam],
    language: Language,
) -> Result<Vec<String>, String> {
    let _ = (args, params, language);
    todo!()
}
