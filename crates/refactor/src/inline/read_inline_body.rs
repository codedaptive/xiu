use super::inline_language::InlineLanguage;
use super::body_error::BodyError;
use super::inline_body::InlineBody;
use super::read_body::read_body;
use super::source_statement::source_statement;

pub(super) fn read_inline_body(source: &str, body: &str, language: InlineLanguage) -> Result<InlineBody, BodyError> {
    let statement = source_statement(source, language)?;
    let text = read_body(body, language).map_err(BodyError::Unreadable)?;
    if statement {
        Ok(InlineBody::Statement(text))
    } else {
        Ok(InlineBody::Value(text))
    }
}
