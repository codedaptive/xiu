use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Form {
    pub(super) names: Vec<String>,
    pub(super) scopes: Vec<Range<usize>>,
    pub(super) call_site: bool,
}
