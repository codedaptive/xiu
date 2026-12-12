use super::InlineRefusalReason;
use std::fmt;

impl fmt::Display for InlineRefusalReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Defer => "defer",
            Self::Spawn => "spawn",
            Self::Captures => "captures",
            Self::MultiReturn => "multi-return",
            Self::SideEffectArg => "side-effect-arg",
            Self::NotSingleStatement => "not-single-statement",
            Self::Other(text) => text,
        })
    }
}
