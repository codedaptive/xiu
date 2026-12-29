use super::{MoveOutcome, MoveRefusalKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveRefusal {
    pub outcome: MoveOutcome,
    pub kind: Option<MoveRefusalKind>,
    pub policy: Option<crate::TsPolicy>,
    pub reason: String,
}
