// One place a B1 `references` answer gives.
use crate::place_kind::PlaceKind;

/// One place that names the symbol (B1): its file (relative to the repository), its line (1-based), and `col` to
/// `end_col`, the name's bounds in UTF-16 units from 0. `verified` is false for a place matched by name only.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ReferencePlace {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub end_col: u32,
    pub kind: PlaceKind,
    pub verified: bool,
}
