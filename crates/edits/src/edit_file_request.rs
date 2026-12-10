use serde::de::{Deserializer, Error};
use serde::Deserialize;

/// The arguments of `edit-file` (SPEC-xiu-surface, Commands): replace `old_string` with `new_string` in `path`.
/// `replace_all`, `base_hash` and `dry_run` may be left out: false, none and false. `base_hash` is a hash only:
/// `absent` belongs to `write`, so on edit-file it fails to read (an argument error, exit 2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EditFileRequest {
    pub path: String,
    pub old_string: String,
    pub new_string: String,
    #[serde(default)]
    pub replace_all: bool,
    #[serde(default, deserialize_with = "hash_only")]
    pub base_hash: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}

fn hash_only<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let base_hash = Option::<String>::deserialize(deserializer)?;
    if base_hash.as_deref() == Some("absent") {
        return Err(D::Error::custom("base_hash absent is only for write; edit-file takes the file's hash"));
    }
    Ok(base_hash)
}
