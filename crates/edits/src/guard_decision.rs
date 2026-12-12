/// What the hash guard decides before a write. `Stale` answers with exit 4 and `Refused` with exit 1
/// (SPEC-xiu-surface, Exit codes); each carries the one-sentence reason for the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardDecision {
    Proceed,
    Stale { reason: String },
    Refused { reason: String },
}
