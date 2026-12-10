/// One symbol a name matched, with where it starts, so the caller can tell candidates with the same id apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub id: String,
    pub file: String,
    pub start_line: u32,
}
