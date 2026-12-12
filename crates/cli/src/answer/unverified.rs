#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unverified {
    pub file: String,
    pub line: u32,
    pub column: u32,
}
