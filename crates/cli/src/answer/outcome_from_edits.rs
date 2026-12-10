use super::Outcome;

impl From<edits::Outcome> for Outcome {
    /// The edits crate's outcome as the answer's: one to one. `Failed` has no edits counterpart; only the cli
    /// gives it, when the disk fails.
    fn from(outcome: edits::Outcome) -> Self {
        match outcome {
            edits::Outcome::Written => Outcome::Written,
            edits::Outcome::Planned => Outcome::Planned,
            edits::Outcome::Refused => Outcome::Refused,
            edits::Outcome::Stale => Outcome::Stale,
            edits::Outcome::Unavailable => Outcome::Unavailable,
        }
    }
}
