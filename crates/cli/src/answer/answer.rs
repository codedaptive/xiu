use super::{FileChange, Kept, Outcome, Recovered, RefusalKind, Unverified};
use crate::args::Verb;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub verb: Verb,
    pub outcome: Outcome,
    pub files: Vec<FileChange>,
    pub batch_id: Option<String>,
    pub reason: Option<String>,
    pub candidates: Vec<edits::Candidate>,
    pub unverified: Vec<Unverified>,
    pub chain: Vec<String>,
    pub removed: Vec<String>,
    pub recovered: Vec<Recovered>,
    pub kept: Vec<Kept>,
    pub next: String,
    pub tokens_saved: u64,
    pub repeated: bool,
    pub kind: Option<RefusalKind>,
    pub ting_told: bool,
    pub parse_checked: bool,
}
