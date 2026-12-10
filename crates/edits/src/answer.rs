use crate::{FileEntry, Outcome};
use serde::Serialize;

/// A command's answer, in the spec's field order (SPEC-xiu-surface, Answer). Every key is always in the JSON; an
/// unset `batch_id`, `reason` or `candidates` is null. The caller fills `reason` on every refusal, one plain
/// sentence naming the cause (the struct does not enforce it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub verb: String,
    pub ok: bool,
    pub outcome: Outcome,
    pub files: Vec<FileEntry>,
    pub batch_id: Option<String>,
    pub reason: Option<String>,
    pub candidates: Option<Vec<String>>,
    pub next: String,
    pub tokens_saved: u64,
}
