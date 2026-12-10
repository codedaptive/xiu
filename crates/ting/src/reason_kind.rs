// Why a part B or C answer is not complete: the kind of one completeness reason.

/// The kind of one reason a part B or C answer is not complete. Ting may add kinds, so a kind this list does not name
/// is `Other` with Ting's text as given, never unreadable. Kinds are matched case-sensitively.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "String")]
pub enum ReasonKind {
    NotIndexed,
    Unresolved,
    NameOnly,
    Dynamic,
    Stale,
    Other(String),
}

impl From<String> for ReasonKind {
    fn from(text: String) -> Self {
        match text.as_str() {
            "not-indexed" => Self::NotIndexed,
            "unresolved" => Self::Unresolved,
            "name-only" => Self::NameOnly,
            "dynamic" => Self::Dynamic,
            "stale" => Self::Stale,
            _ => Self::Other(text),
        }
    }
}
