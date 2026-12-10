/// Why a file verb wrote nothing: `outcome` is `Refused` (exit 1) or `Stale` (exit 4), and `reason` is the
/// one-sentence reason for the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub outcome: edits::Outcome,
    pub reason: String,
}
