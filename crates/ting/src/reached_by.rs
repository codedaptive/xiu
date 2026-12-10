// One place that reaches a symbol, in a B2 `reachable` answer.
use crate::reach_kind::ReachKind;

/// One place that reaches the symbol (B2): the id of the symbol it is in (none for a use at file level), its
/// file (relative to the repository), its line (1-based) and how it reaches.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ReachedBy {
    pub id: Option<String>,
    pub file: String,
    pub line: u32,
    pub kind: ReachKind,
}
