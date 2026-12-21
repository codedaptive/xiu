use super::{next_step, Answer, FileChange, Outcome};
use crate::args::Verb;

pub fn file_answer(verb: Verb, outcome: Outcome, files: Vec<FileChange>, reason: Option<String>) -> Answer {
    Answer {
        verb,
        outcome,
        files,
        batch_id: None,
        reason,
        candidates: Vec::new(),
        unverified: Vec::new(),
        chain: Vec::new(),
        removed: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: next_step(outcome).to_string(),
        tokens_saved: 0,
        repeated: false,
        kind: None,
        ting_told: true,
        parse_checked: true,
    }
}
