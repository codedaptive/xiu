#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentFile {
    pub bytes: Vec<u8>,
    pub hash: String,
}
