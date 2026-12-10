// Reads a RefusalReason from Ting's reason text.
use crate::refusal_reason::RefusalReason;

/// The named kind for its text, or `Other` with the text as given.
impl From<String> for RefusalReason {
    fn from(text: String) -> Self {
        match text.as_str() {
            "defer" => Self::Defer,
            "spawn" => Self::Spawn,
            "captures" => Self::Captures,
            "multi-return" => Self::MultiReturn,
            "side-effect-arg" => Self::SideEffectArg,
            "not-single-statement" => Self::NotSingleStatement,
            _ => Self::Other(text),
        }
    }
}
