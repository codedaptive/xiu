// One file's input to a rename plan.
use crate::place::Place;

/// One file's input to a plan: its path, its exact bytes and its places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePlaces {
    pub path: String,
    pub content: Vec<u8>,
    pub places: Vec<Place>,
}
