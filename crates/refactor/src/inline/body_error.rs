#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum BodyError {
    Decorated,
    Unreadable(String),
}
