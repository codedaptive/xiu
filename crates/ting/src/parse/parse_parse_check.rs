use crate::parse::parse_answer;
use crate::parse_check_answer::ParseCheckAnswer;
use crate::syntax_error::SyntaxError;
use crate::ting_error::TingError;

#[derive(serde::Deserialize)]
struct Wire {
    parses: bool,
    #[serde(default)]
    errors: Vec<SyntaxError>,
    unsupported: Option<String>,
}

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
