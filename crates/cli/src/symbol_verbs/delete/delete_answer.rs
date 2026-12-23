use crate::answer::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use refactor::CascadeOutcome;

pub(super) fn delete_answer(mut answer: Answer, result: Result<CascadeOutcome, Box<Answer>>) -> Answer {
    match result {
        Err(mut failure) => {
            failure.reason = edits::join_notes(failure.reason.take().into_iter().chain(answer.reason));
            failure.parse_checked &= answer.parse_checked;
            failure.ting_told &= answer.ting_told;
            failure.removed = answer.removed;
            failure.chain = answer.chain;
            failure.files = answer.files;
            return *failure;
        }
        Ok(CascadeOutcome::Refused { reason }) => {
            return Answer {
                kind: Some(RefusalKind::CascadeRefused),
                unverified: answer.unverified,
                ..file_answer(Verb::Delete, Outcome::Refused, vec![], Some(reason))
            };
        }
        Ok(CascadeOutcome::Previewed { chain }) => answer.chain = chain,
        Ok(CascadeOutcome::Stopped { at, reason, removed }) => {
            answer.removed = removed;
            let stop = format!("the cascade stopped at {at}: {reason}");
            answer.reason = edits::join_notes([stop].into_iter().chain(answer.reason.take()));
        }
        Ok(CascadeOutcome::Removed { removed }) => answer.removed = removed,
    }
    answer
}
