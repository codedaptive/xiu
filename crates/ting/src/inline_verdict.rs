use crate::inline_param::InlineParam;
use crate::parse::RawVerdict;
use crate::refusal_reason::RefusalReason;

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(try_from = "RawVerdict")]
pub enum InlineVerdict {
    Inlinable { body: String, params: Vec<InlineParam> },
    Refused { reason: RefusalReason },
}
