use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use refactor::CascadeOutcome;

pub(super) fn delete_answer(mut answer: Answer, result: Result<CascadeOutcome, Box<Answer>>, dry_run: bool) -> Answer {
    match result {
        Err(mut failure) => {
            failure.removed = answer.removed;
            failure.chain = answer.chain;
            failure.files = answer.files;
            return *failure;
        }
        Ok(CascadeOutcome::Refused { reason }) => {
            return file_answer(Verb::Delete, Outcome::Refused, vec![], Some(reason));
        }
        Ok(CascadeOutcome::Previewed { chain }) => answer.chain = chain,
        Ok(CascadeOutcome::Stopped { at, reason, removed }) => {
            answer.removed = removed;
            answer.reason = Some(format!("the cascade stopped at {at}: {reason}"));
        }
        Ok(CascadeOutcome::Removed { removed }) => {
            answer.removed = if dry_run { vec![] } else { removed };
        }
    }
    answer
}
