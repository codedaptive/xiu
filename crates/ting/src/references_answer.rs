// Ting's answer to B1 `references`.
use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::reference_place::ReferencePlace;

/// Ting's answer to `references` (B1): the symbol's id, every place that names it, the hash of each file, and
/// whether the answer is complete. A stale file is listed in `files` with `stale` true, and Ting leaves its places
/// out. Keys this type does not name (`staleFiles`, `indexState`) are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ReferencesAnswer {
    pub id: String,
    pub places: Vec<ReferencePlace>,
    pub files: Vec<FileHash>,
    pub completeness: Completeness,
}
