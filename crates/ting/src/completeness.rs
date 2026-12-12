// Whether a part B or C answer is complete, as Ting says.
use crate::completeness_reason::CompletenessReason;

/// Whether Ting holds a part B or C answer complete, and the reasons when it does not. The client carries it as given;
/// what a caller does with an incomplete answer is the caller's decision.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Completeness {
    pub complete: bool,
    #[serde(default)]
    pub reasons: Vec<CompletenessReason>,
}
