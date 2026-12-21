#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GuardDecision {
    Proceed,
    Stale { reason: String },
    Refused { reason: String },
}
