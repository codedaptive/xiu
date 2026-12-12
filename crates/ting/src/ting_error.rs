// Why a typed call to Ting gave no answer.

/// Why a call to `ccting` gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TingError {
    /// `ccting` is not on PATH or cannot be started, or the repo folder does not exist (or is not a folder).
    NotAvailable,
    /// `ccting` exited non-zero (`code` is `None` when a signal killed it), with its stderr. The installed
    /// `ccting` exits 1 for a usage error and for a folder with no index at or above it. The cli is to map
    /// `Failed`, `NotAvailable` and `Unreadable` to exit 3 (docs/spec/SPEC-xiu-surface.md).
    Failed { code: Option<i32>, stderr: String },
    /// `ccting`'s answer could not be read: it exited 0 but its stdout was not the JSON answer expected, or its
    /// output could not be collected.
    Unreadable { detail: String },
    /// `ccting` answered from the index at `index`, a folder that is not the repository asked about (for example
    /// a parent folder's index, since ccting answers from the nearest index at or above `--path`). The answer is
    /// refused so no write follows it. The cli is to map `OutsideRepo` to exit 1 (refused).
    OutsideRepo { index: String },
}

impl std::error::Error for TingError {}
