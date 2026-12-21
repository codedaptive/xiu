use crate::{FileRefusal, GuardDecision, Outcome, RefusalCause};

pub(crate) fn pass_guard(decision: GuardDecision) -> Result<(), FileRefusal> {
    match decision {
        GuardDecision::Proceed => Ok(()),
        GuardDecision::Stale { reason } => Err(FileRefusal::caused(RefusalCause::StaleHash, Outcome::Stale, reason)),
        GuardDecision::Refused { reason } => Err(FileRefusal::caused(RefusalCause::FileExists, Outcome::Refused, reason)),
    }
}
