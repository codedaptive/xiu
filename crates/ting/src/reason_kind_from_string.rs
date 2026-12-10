// A completeness reason's kind read from Ting's text.
use crate::reason_kind::ReasonKind;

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
