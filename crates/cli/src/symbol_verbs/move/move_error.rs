use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;

pub(super) fn move_error(outcome: Outcome, reason: impl Into<String>) -> Box<Answer> {
    Box::new(file_answer(Verb::Move, outcome, vec![], Some(reason.into())))
}
