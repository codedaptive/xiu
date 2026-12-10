// One path Ting would not take in its `changed` answer.

/// A path Ting refused in its `changed` answer, and why.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct RefusedPath {
    pub path: String,
    pub reason: String,
}
