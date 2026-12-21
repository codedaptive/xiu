use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CurrentSide {
    pub(crate) bytes: Option<Vec<u8>>,
    pub(crate) link: Option<PathBuf>,
    pub(crate) hash: Option<String>,
}
