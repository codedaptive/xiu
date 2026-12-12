use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;

pub(super) fn inline_error(outcome: Outcome, reason: impl Into<String>) -> Box<Answer> {
    Box::new(file_answer(Verb::Inline, outcome, vec![], Some(reason.into())))
}
