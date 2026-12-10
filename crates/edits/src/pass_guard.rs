use crate::{FileRefusal, GuardDecision, Outcome};

/// The hash guard's decision as the planners use it: `Proceed` goes on, `Stale` and `Refused` become the refusal
/// with the guard's reason. Shared by `plan_edit_file`, `plan_write` and `plan_found_symbol`, which each check the
/// guard first; their tests cover it.
pub(crate) fn pass_guard(decision: GuardDecision) -> Result<(), FileRefusal> {
    match decision {
        GuardDecision::Proceed => Ok(()),
        GuardDecision::Stale { reason } => Err(FileRefusal { outcome: Outcome::Stale, reason }),
        GuardDecision::Refused { reason } => Err(FileRefusal { outcome: Outcome::Refused, reason }),
    }
}
