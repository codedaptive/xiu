use crate::{Outcome, RefusalCause};

pub(crate) fn cause_for_outcome(outcome: Outcome) -> RefusalCause {
    match outcome {
        Outcome::Stale => RefusalCause::StaleHash,
        Outcome::Unavailable => RefusalCause::TingUnavailable,
        Outcome::Written | Outcome::Planned | Outcome::Refused => RefusalCause::PathRefused,
    }
}
