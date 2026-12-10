/// The numbers of one tokens-saved line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Savings {
    /// How many changed files were credited.
    pub files: usize,
    /// The tokens of reading the credited files whole.
    pub baseline_tokens: u64,
    /// The tokens of this answer's output.
    pub output_tokens: u64,
    /// Baseline minus output, floored at 0.
    pub saved: u64,
    /// Saved as a whole percentage of the baseline; 0 when the baseline is 0.
    pub percent: u64,
}
