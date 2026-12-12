use super::move_error;
use crate::answer::{Answer, Outcome};
use crate::symbol_verbs::{incomplete_reason, name_only_alone};
use ting::ReferencesAnswer;

pub(super) fn move_completeness(refs: &ReferencesAnswer) -> Result<(), Box<Answer>> {
    if let Some(file) = refs.files.iter().find(|f| f.stale) {
        return Err(move_error(Outcome::Stale, format!("{}: stale index", file.file)));
    }
    if name_only_alone(&refs.completeness) {
        return Ok(());
    }
    if let Some(reason) = incomplete_reason(&refs.completeness) {
        return Err(move_error(Outcome::Refused, reason));
    }
    Ok(())
}
