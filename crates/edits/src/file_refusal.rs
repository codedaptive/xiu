use crate::Outcome;

/// Why `plan_edit_file` or `plan_write` wrote nothing: `outcome` is `Refused` (exit 1) or `Stale` (exit 4), and
/// `reason` is the one-sentence reason for the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefusal {
    pub outcome: Outcome,
    pub reason: String,
}
