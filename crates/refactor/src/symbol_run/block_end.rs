#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockEnd {
    Doc { first: usize },
    DocAfterCode,
    Several,
}
