// Ting's answer to B3 `orphaned-by`.
use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::orphan::Orphan;

/// Ting's answer to `orphaned-by` (B3): the ids it was given, the further symbols reached by nothing once those
/// are deleted, the hash of each file, and whether the answer is complete. A stale file's entries are kept. Keys
/// this type does not name are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct OrphanedByAnswer {
    pub ids: Vec<String>,
    pub orphaned: Vec<Orphan>,
    pub files: Vec<FileHash>,
    pub completeness: Completeness,
}
