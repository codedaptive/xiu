use crate::inline_param::InlineParam;
use crate::refusal_reason::RefusalReason;

#[derive(serde::Deserialize)]
pub(crate) struct RawVerdict {
    pub(crate) inlinable: bool,
    pub(crate) body: Option<String>,
    pub(crate) params: Option<Vec<InlineParam>>,
    pub(crate) reason: Option<RefusalReason>,
}
