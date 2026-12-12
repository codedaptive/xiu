use serde::Deserialize;

/// The arguments of `edit` (SPEC-xiu-surface, Commands): replace the source of `symbol`, checked against
/// `old_source`, with `new_source`. `base_hash` and `dry_run` may be left out: none and false. `base_hash` is a hash
/// only: `absent` belongs to `write`, so on edit it fails to read (an argument error).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EditSymbolRequest {
    pub symbol: String,
    pub old_source: String,
    pub new_source: String,
    #[serde(default, deserialize_with = "crate::hash_only::hash_only")]
    pub base_hash: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}
