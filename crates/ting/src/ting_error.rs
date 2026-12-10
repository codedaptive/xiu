// Why a typed call to Ting gave no answer.

/// Why a call to `ccting` gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TingError {
    /// `ccting` is not on PATH or could not be started.
    NotAvailable,
    /// `ccting` exited non-zero (`code` is `None` when a signal killed it), with its stderr. The installed
    /// `ccting` exits 1 for a usage error and for a folder with no index. The cli is to map `Failed`
    /// and `NotAvailable` to exit 3 (docs/spec/SPEC-xiu-surface.md).
    Failed { code: Option<i32>, stderr: String },
    /// `ccting`'s answer could not be read: it exited 0 but its stdout was not the JSON answer expected, or its
    /// output could not be collected.
    Unreadable { detail: String },
}

impl std::error::Error for TingError {}
