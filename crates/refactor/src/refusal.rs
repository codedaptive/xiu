// A refusal of one file's rewrite, naming the place and why.
use crate::place::Place;

/// A refusal of one file's rewrite: the place refused, the 1-based line of its start in the input, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub place: Place,
    pub line: usize,
    pub reason: String,
}
