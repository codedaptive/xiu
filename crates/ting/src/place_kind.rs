// What a place in a B1 `references` answer is.

/// What one place that names a symbol is (B1): its definition, a use, an import, or a test function whose own
/// name contains the symbol's name as a whole word. The list is closed in the spec, so another kind is unreadable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlaceKind {
    Definition,
    Use,
    Import,
    TestName,
}
