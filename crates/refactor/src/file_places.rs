use crate::place::Place;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePlaces {
    pub path: String,
    pub language: String,
    pub content: Vec<u8>,
    pub places: Vec<Place>,
}
