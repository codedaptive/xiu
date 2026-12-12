#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum InlineBody {
    Value(String),
    Statement(String),
}
