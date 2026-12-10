// One symbol a B3 `orphaned-by` answer says would be reached by nothing.

/// One symbol that would be reached by nothing once the given set is deleted (B3): its id, name, kind, file
/// (relative to the repository) and its lines (1-based, inclusive).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Orphan {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub file: String,
    pub start_line: u32,
    pub end_line: u32,
}
