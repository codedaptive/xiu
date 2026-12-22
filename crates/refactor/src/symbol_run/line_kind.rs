#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LineKind {
    Blank,
    Comment,
    Run,
    Code(String),
    BlockComment,
    Unreadable,
}
