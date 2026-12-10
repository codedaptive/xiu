/// The numbers of one counted call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Savings {
    /// The tokens of reading the credited files whole.
    pub baseline_tokens: u64,
    /// The tokens of this answer's output.
    pub output_tokens: u64,
    /// Baseline minus output, floored at 0.
    pub saved: u64,
}
