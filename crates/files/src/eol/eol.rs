//! Eol: a line ending, LF or CRLF; named "lf" or "crlf" in an answer, by as_str and by serde alike.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Eol {
    Lf,
    Crlf,
}
