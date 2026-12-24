use super::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;

pub fn not_indexed_answer(verb: Verb, file: &str) -> Answer {
    Answer {
        kind: Some(RefusalKind::NotIndexed),
        next: format!("change {file} with edit-file, which needs no symbol answer"),
        ..file_answer(verb, Outcome::Unavailable, vec![], Some(format!("{file} is not in Ting's index")))
    }
}
