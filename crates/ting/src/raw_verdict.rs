// The verdict keys of a C3 `inline-check` answer, as Ting writes them.
use crate::inline_param::InlineParam;
use crate::refusal_reason::RefusalReason;

/// The keys an InlineVerdict is read from. Which of them Ting gives depends on `inlinable`.
#[derive(serde::Deserialize)]
pub(crate) struct RawVerdict {
    pub(crate) inlinable: bool,
    pub(crate) body: Option<String>,
    pub(crate) params: Option<Vec<InlineParam>>,
    pub(crate) reason: Option<RefusalReason>,
}
