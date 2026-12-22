use crate::answer::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use refactor::CascadeOutcome;

pub(super) fn delete_answer(mut answer: Answer, result: Result<CascadeOutcome, Box<Answer>>) -> Answer {
    match result {
        Err(mut failure) => {
            if let Some(note) = answer.reason {
                failure.reason = Some(match failure.reason {
                    Some(reason) => format!("{reason}; {note}"),
                    None => note,
                });
            }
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
            answer.reason = Some(match answer.reason {
                Some(note) => format!("{stop}; {note}"),
                None => stop,
            });
        }
        Ok(CascadeOutcome::Removed { removed }) => answer.removed = removed,
    }
    answer
}
