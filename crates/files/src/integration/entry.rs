use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Entry { Directory, File(Vec<u8>), Link(PathBuf) }
