use super::{next_step, Answer, Outcome};
use crate::args::Verb;

/// The answer a symbol command gives when Code Chi Ting is not available or does not answer the part of its
/// contract the command needs: unavailable, nothing written.
pub fn ting_unavailable(verb: Verb) -> Answer {
    Answer {
        verb,
        outcome: Outcome::Unavailable,
        files: Vec::new(),
        batch_id: None,
        reason: Some(format!(
            "Code Chi Ting is not available, or does not answer what `{}` needs, so it cannot find the symbol; \
             nothing was written.",
            verb.cli_name()
        )),
        candidates: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: next_step(Outcome::Unavailable).to_string(),
        tokens_saved: 0,
        repeated: false,
    }
}
