use crate::inline_check_answer::InlineCheckAnswer;
use crate::inline_check_lookup::InlineCheckLookup;
use crate::lookup::Lookup;
use crate::parse::parse_answer;
use crate::stale_hash::StaleHash;
use crate::ting_error::TingError;
use serde::de::IgnoredAny;

#[derive(serde::Deserialize)]
struct Shape {
    #[serde(default)]
    stale: bool,
    unsupported: Option<IgnoredAny>,
}

#[derive(serde::Deserialize)]
struct Unsupported {
    id: Option<String>,
    unsupported: String,
}

pub(crate) fn parse_inline_check(
    text: &str,
    checked: impl FnOnce(&str) -> Result<Lookup<InlineCheckAnswer>, TingError>,
) -> Result<InlineCheckLookup, TingError> {
    let shape: Shape = parse_answer(text)?;
    if shape.stale {
        let StaleHash { hash } = parse_answer(text)?;
        return Ok(InlineCheckLookup::Stale { hash });
    }
    if shape.unsupported.is_none() {
        return checked(text).map(InlineCheckLookup::Checked);
    }
    let unsupported: Unsupported = parse_answer(text)?;
    Ok(InlineCheckLookup::Unsupported { id: unsupported.id, reason: unsupported.unsupported })
}
