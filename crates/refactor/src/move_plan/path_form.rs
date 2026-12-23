#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathForm {
    Bare,
    Dotted,
    Unread,
    Path { start: usize, end: usize, segments: Vec<String> },
}
