use crate::BaseHash;
use serde::Deserialize;

/// The arguments of `write` (SPEC-xiu-surface, Commands): put `content` in `path` whole. `base_hash` is the hash
/// the caller last saw or `absent` for a new file; it and `dry_run` may be left out: none and false.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WriteRequest {
    pub path: String,
    pub content: String,
    #[serde(default)]
    pub base_hash: Option<BaseHash>,
    #[serde(default)]
    pub dry_run: bool,
}
