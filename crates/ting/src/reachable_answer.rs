// Ting's answer to B2 `reachable`.
use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::reached_by::ReachedBy;

/// Ting's answer to `reachable` (B2): the symbol's id, whether anything reaches it and what, whether a caller is
/// outside this repository's working folder or across a workspace boundary Ting knows (`from_outside`), the hash
/// of each file, and whether the answer is complete. A stale file's entries are kept. Keys this type does not name
/// are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ReachableAnswer {
    pub id: String,
    pub reached: bool,
    pub by: Vec<ReachedBy>,
    pub from_outside: bool,
    pub files: Vec<FileHash>,
    pub completeness: Completeness,
}
