// Reads ccting's C3 `inline-check` answer text into an InlineCheckLookup.
use crate::inline_check_answer::InlineCheckAnswer;
use crate::inline_check_lookup::InlineCheckLookup;
use crate::parse_answer::parse_answer;
use crate::parse_lookup::parse_lookup;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

/// The keys that decide which answer the text is. Keys it does not name are ignored.
#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    unsupported: Option<IgnoredAny>,
}

/// A stale answer: only the disk hash is read from it.
#[derive(serde::Deserialize)]
struct StaleHash {
    hash: String,
}

/// An unsupported answer's keys: `id` is absent when the language is unsupported.
#[derive(serde::Deserialize)]
struct Unsupported {
    id: Option<String>,
    unsupported: String,
}

/// `stale: true` is Stale (its hash required), decided first so a stale answer is never read for a verdict; then
/// `unsupported` is Unsupported, and anything else is Checked, read as part B reads a lookup. Text that is not that
/// JSON is `Unreadable`.
pub(crate) fn parse_inline_check(text: &str) -> Result<InlineCheckLookup, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(InlineCheckLookup::Stale { hash });
    }
    if shape.unsupported.is_none() {
        return Ok(InlineCheckLookup::Checked(parse_lookup::<InlineCheckAnswer>(text)?));
    }
    let unsupported: Unsupported = parse_answer(text)?;
    Ok(InlineCheckLookup::Unsupported { id: unsupported.id, reason: unsupported.unsupported })
}
