use super::{InlineRefusalReason, InlineVerdict};

impl Default for InlineVerdict {
    fn default() -> Self {
        Self::Refused { reason: InlineRefusalReason::Other(String::new()) }
    }
}
