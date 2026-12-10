/// A command line or arguments that cannot be read; ccxiu exits 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    /// What is wrong, for the caller.
    pub message: String,
}
