// One file's hash in a part B or C answer's `files` list.

/// One file a part B or C answer names, with the SHA-256 (lowercase hex) of its bytes on disk, or none when the file is
/// deleted. `stale` is true when Ting's index for the file is behind the disk. It is given per file, not per place.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FileHash {
    pub file: String,
    pub hash: Option<String>,
    pub stale: bool,
}
