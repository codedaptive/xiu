// Reads ccting's A3 `parse-check` answer text into a ParseCheckAnswer.
use crate::parse_answer::parse_answer;
use crate::parse_check_answer::ParseCheckAnswer;
use crate::syntax_error::SyntaxError;
use crate::ting_error::TingError;

/// The answer's keys; keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Wire {
    parses: bool,
    #[serde(default)]
    errors: Vec<SyntaxError>,
    unsupported: Option<String>,
}

/// `parses: true` is Parses; then `unsupported` is Unsupported, and anything else is Errors (none when the
/// answer lists none). Text that is not that JSON is `Unreadable`.
pub(crate) fn parse_parse_check(text: &str) -> Result<ParseCheckAnswer, TingError> {
    let wire: Wire = parse_answer(text)?;
    if wire.parses {
        return Ok(ParseCheckAnswer::Parses);
    }
    match wire.unsupported {
        Some(reason) => Ok(ParseCheckAnswer::Unsupported { reason }),
        None => Ok(ParseCheckAnswer::Errors(wire.errors)),
    }
}
