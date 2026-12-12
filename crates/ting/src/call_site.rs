// One call site in a C3 `inline-check` answer.
use crate::place_kind::PlaceKind;

/// One call of the function: its file (relative to the repository), its line (1-based), and `col` to `end_col`,
/// the span of the called name (not the whole call) in UTF-16 units from 0. `verified` is false for a call matched
/// by name only; `side_effects` is true when any argument at this call has side effects. `kind` is what the place
/// is, as in B1; it is none until Ting sends it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct CallSite {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub end_col: u32,
    pub verified: bool,
    pub side_effects: bool,
    #[serde(default)]
    pub kind: Option<PlaceKind>,
}
