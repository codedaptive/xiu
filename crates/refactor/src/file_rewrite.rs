// One file's rewrite: the new content, the lines changed and the places left untouched.
use crate::place::Place;

/// One file's rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRewrite {
    /// The new content; every byte outside the changed spans is kept as it was.
    pub content: Vec<u8>,
    /// The 1-based lines of the input that changed, ascending and unique.
    pub lines_changed: Vec<usize>,
    /// The unverified places, left untouched, ascending by start_byte.
    pub unverified: Vec<Place>,
}
