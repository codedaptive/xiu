/// A pending batch record that walled recovery left whole because it names paths outside the zone walls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// The id of the batch whose record was kept.
    pub batch_id: String,
    /// The record's paths outside the walls, relative to the repository with `/`, in record order.
    pub paths: Vec<String>,
}
