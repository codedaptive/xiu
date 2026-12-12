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
    #[serde(default, deserialize_with = "crate::hash_only::hash_only")]
    pub base_hash: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}
