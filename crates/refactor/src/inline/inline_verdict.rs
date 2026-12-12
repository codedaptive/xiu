use super::{InlineParam, InlineRefusalReason};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineVerdict {
    Inlinable {
        body: String,
        params: Vec<InlineParam>,
    },
    Refused {
        reason: InlineRefusalReason,
    },
}
