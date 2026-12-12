use serde::de::{Deserializer, Error};
use serde::Deserialize;

/// Reads a request's `base_hash` as a hash only, shared by the edit-file and edit requests: `absent` belongs to
/// `write`, so here it fails to read (an argument error).
pub(crate) fn hash_only<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let base_hash = Option::<String>::deserialize(deserializer)?;
    if base_hash.as_deref() == Some("absent") {
        return Err(D::Error::custom("base_hash absent is only for write; this command takes the file's hash"));
    }
    Ok(base_hash)
}
