use super::{Answer, Outcome};
use crate::args::Verb;

/// The answer a symbol command gives while Code Chi Ting cannot be reached: unavailable, nothing written.
pub fn ting_unavailable(verb: Verb) -> Answer {
    Answer {
        verb,
        outcome: Outcome::Unavailable,
        files: Vec::new(),
        batch_id: None,
        reason: Some(format!(
            "Code Chi Ting is not available to ccxiu yet, so `{}` cannot find the symbol; nothing was written.",
            verb.cli_name()
        )),
        candidates: Vec::new(),
        recovered: None,
        next: "retry once ccxiu reaches Code Chi Ting; nothing was written".to_string(),
        tokens_saved: 0,
    }
}
