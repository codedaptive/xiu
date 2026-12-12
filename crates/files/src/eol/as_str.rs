//! Eol::as_str: the line ending's name in an answer, "lf" or "crlf".

use super::Eol;

impl Eol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "lf",
            Self::Crlf => "crlf",
        }
    }
}
