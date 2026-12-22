use crate::answer::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use refactor::PlanRefusal;

pub(super) fn rewrite_refusal(verb: Verb, stop: &PlanRefusal) -> Box<Answer> {
    let reason = format!("{}:{}: {}", stop.path, stop.refusal.line, stop.refusal.reason);
    let mut answer = file_answer(verb, Outcome::Refused, vec![], Some(reason));
    answer.kind = Some(RefusalKind::RewriteRefused);
    Box::new(answer)
}
