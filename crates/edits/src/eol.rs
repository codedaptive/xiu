use serde::Serialize;

/// A file's line endings as the answer reports them. A label only: detecting and converting endings is the files
/// crate's job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Eol {
    Lf,
    Crlf,
}
