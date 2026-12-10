/// A batch that a killed run left half-done, undone from its record before this call ran. The action is always
/// `undone`, so only the batch's id is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    /// The id of the batch that was undone.
    pub batch_id: String,
}
