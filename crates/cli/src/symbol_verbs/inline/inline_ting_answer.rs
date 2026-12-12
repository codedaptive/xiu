use super::{inline_error, unverified_calls};
use crate::answer::{Answer, Outcome, Unverified};
use crate::args::Verb;
use crate::symbol_verbs::{incomplete_reason, lookup_refusal};
use ting::{InlineCheckAnswer, InlineCheckLookup, ReasonKind, TingError};

pub(super) fn inline_ting_answer(
    id: &str,
    file: &str,
    result: Result<InlineCheckLookup, TingError>,
    unverified: &mut Vec<Unverified>,
) -> Result<InlineCheckAnswer, Box<Answer>> {
    let lookup = match result {
        Err(error) => Err(error),
        Ok(InlineCheckLookup::Checked(lookup)) => Ok(lookup),
        Ok(InlineCheckLookup::Stale { .. }) => {
            return Err(inline_error(Outcome::Stale, format!("{file}: stale index")));
        }
        Ok(InlineCheckLookup::Unsupported { id, reason }) => {
            let outcome = if id.is_some() { Outcome::Refused } else { Outcome::Unavailable };
            return Err(inline_error(outcome, reason));
        }
    };
    let answer = lookup_refusal(Verb::Inline, id, lookup)?;
    *unverified = unverified_calls(&answer);
    if let Some(entry) = answer.files.iter().find(|f| f.stale) {
        return Err(inline_error(Outcome::Stale, format!("{}: stale index", entry.file)));
    }
    if let Some(status) = &answer.completeness {
        let reasons = &status.reasons;
        if !reasons.is_empty() && reasons.iter().all(|r| r.kind == ReasonKind::NameOnly) {
            return Ok(answer);
        }
        if let Some(reason) = incomplete_reason(status) {
            return Err(inline_error(Outcome::Refused, reason));
        }
    }
    Ok(answer)
}
