use super::inline_body::InlineBody;
use super::language::Language;
use super::{DefinitionLines, InlineFile, InlineParam, InlineRefusal, InlineRewrite};

pub(super) fn rewrite_inline_file(
    file: &InlineFile,
    name: &str,
    body: &InlineBody,
    params: &[InlineParam],
    language: Language,
    is_definition_file: bool,
    delete: Option<DefinitionLines>,
) -> Result<InlineRewrite, InlineRefusal> {
    let _ = (file, name, body, params, language, is_definition_file, delete);
    todo!()
}
