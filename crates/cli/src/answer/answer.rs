use super::{FileChange, Outcome, Recovered};
use crate::args::Verb;

/// One command's answer, printed as text or JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The command that answered.
    pub verb: Verb,
    /// What the command did.
    pub outcome: Outcome,
    /// The files changed, or that would change on a dry run.
    pub files: Vec<FileChange>,
    /// The batch record's id, when the change was written as a batch.
    pub batch_id: Option<String>,
    /// Why the command did not write, or, on a written or planned answer, the check it could not run and why.
    pub reason: Option<String>,
    /// Names the caller may have meant, when a name was ambiguous or not found.
    pub candidates: Vec<String>,
    /// The batch a killed run left half-done, undone before this call ran.
    pub recovered: Option<Recovered>,
    /// The next step for the caller, printed last.
    pub next: String,
    /// The tokens this answer saved against reading the changed files.
    pub tokens_saved: u64,
}
