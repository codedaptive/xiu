use super::Refusal;
use edits::{GuardDecision, Outcome};

/// The hash guard's decision as the planners use it: `Proceed` goes on, `Stale` and `Refused` become the refusal
/// with the guard's reason. Shared by `plan_edit_file` and `plan_write`, which both check the guard first; their
/// tests cover it.
pub(super) fn pass_guard(decision: GuardDecision) -> Result<(), Refusal> {
    match decision {
        GuardDecision::Proceed => Ok(()),
        GuardDecision::Stale { reason } => Err(Refusal { outcome: Outcome::Stale, reason }),
        GuardDecision::Refused { reason } => Err(Refusal { outcome: Outcome::Refused, reason }),
    }
}
