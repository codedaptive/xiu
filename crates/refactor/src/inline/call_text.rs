#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CallText {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) args: Vec<std::ops::Range<usize>>,
    pub(super) statement: bool,
}
