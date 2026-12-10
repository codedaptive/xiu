// Whether a C3 `inline-check` function can be inlined.
use crate::inline_param::InlineParam;
use crate::raw_verdict::RawVerdict;
use crate::refusal_reason::RefusalReason;

/// The verdict of C3 `inline-check`: the function can be inlined, with its body expression and its parameters in
/// order, or it cannot, with the reason. An answer with `inlinable` true and no body, or false and no reason, is
/// not readable.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(try_from = "RawVerdict")]
pub enum InlineVerdict {
    Inlinable { body: String, params: Vec<InlineParam> },
    Refused { reason: RefusalReason },
}
