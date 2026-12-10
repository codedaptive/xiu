// Reads ccting's C3 `inline-check` answer text into an InlineCheckLookup.
use crate::inline_check_answer::InlineCheckAnswer;
use crate::inline_check_lookup::InlineCheckLookup;
use crate::parse_answer::parse_answer;
use crate::parse_lookup::parse_lookup;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

/// The key that decides whether the text is an unsupported answer. Keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    unsupported: Option<IgnoredAny>,
}

/// An unsupported answer's keys.
#[derive(serde::Deserialize)]
struct Unsupported {
    id: String,
    unsupported: String,
}

/// `unsupported` is Unsupported; anything else is Checked, read as part B reads a lookup. Text that is not that
/// JSON is `Unreadable`.
pub(crate) fn parse_inline_check(text: &str) -> Result<InlineCheckLookup, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.unsupported.is_none() {
        return Ok(InlineCheckLookup::Checked(parse_lookup::<InlineCheckAnswer>(text)?));
    }
    let unsupported: Unsupported = parse_answer(text)?;
    Ok(InlineCheckLookup::Unsupported { id: unsupported.id, reason: unsupported.unsupported })
}
