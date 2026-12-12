use super::move_error;
use crate::answer::{Answer, Outcome};
use crate::symbol_verbs::incomplete_reason;
use ting::{ReasonKind, ReferencesAnswer};

pub(super) fn move_completeness(refs: &ReferencesAnswer) -> Result<(), Box<Answer>> {
    if let Some(file) = refs.files.iter().find(|f| f.stale) {
        return Err(move_error(Outcome::Stale, format!("{}: stale index", file.file)));
    }
    let reasons = &refs.completeness.reasons;
    if !reasons.is_empty() && reasons.iter().all(|r| r.kind == ReasonKind::NameOnly) {
        return Ok(());
    }
    if let Some(reason) = incomplete_reason(&refs.completeness) {
        return Err(move_error(Outcome::Refused, reason));
    }
    Ok(())
}
