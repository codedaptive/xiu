/// A batch that a killed run left half-done, undone from its record before this call ran, or, under `--dry-run`,
/// one whose record would be undone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    /// The id of the batch that was undone.
    pub batch_id: String,
    /// True under `--dry-run`: the record would be undone and nothing was written.
    pub planned: bool,
}
