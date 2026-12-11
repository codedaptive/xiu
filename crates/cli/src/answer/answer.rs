use super::{FileChange, Kept, Outcome, Recovered};
use crate::args::Verb;

/// One command's answer, printed as text or JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The command that answered.
    pub verb: Verb,
    /// What the command did.
    pub outcome: Outcome,
    /// The files changed, or that would change on a dry run; a repeated batch lists the files its done record names.
    pub files: Vec<FileChange>,
    /// The batch record's id, when the change was written as a batch.
    pub batch_id: Option<String>,
    /// Why the command did not write, or, on a written or planned answer, the edits crate's note: a check not run,
    /// or Ting not told of the change, and why.
    pub reason: Option<String>,
    /// Names the caller may have meant, when a name was ambiguous or not found.
    pub candidates: Vec<String>,
    /// Every batch a killed run left half-done, undone before this call ran (or, under `--dry-run`, that would be
    /// undone); empty when there was none.
    pub recovered: Vec<Recovered>,
    /// Every pending batch left whole under the walls (empty when none).
    pub kept: Vec<Kept>,
    /// The next step for the caller, printed last.
    pub next: String,
    /// The tokens this answer saved against reading the changed files.
    pub tokens_saved: u64,
    /// True when a real run repeats a finished batch, which changed nothing (a dry run never sets it). Never
    /// printed, in text or JSON; the savings count credits no files for it.
    pub repeated: bool,
}
