// One reason a part B answer is not complete.
use crate::reason_kind::ReasonKind;

/// One reason a part B answer may miss places or callers: its kind and Ting's detail text, as given.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct CompletenessReason {
    pub kind: ReasonKind,
    pub detail: String,
}
