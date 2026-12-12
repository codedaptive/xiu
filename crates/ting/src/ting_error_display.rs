// The one-line text of a TingError.
use crate::ting_error::TingError;
use std::fmt;

impl fmt::Display for TingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TingError::NotAvailable => f.write_str("Code Chi Ting is not available"),
            TingError::Failed { code: Some(code), stderr } => {
                write!(f, "ccting failed (exit {code}): {}", stderr.trim())
            }
            TingError::Failed { code: None, stderr } => write!(f, "ccting failed (exit signal): {}", stderr.trim()),
            TingError::Unreadable { detail } => write!(f, "ccting's answer could not be read: {detail}"),
            TingError::OutsideRepo { index } => {
                write!(f, "ccting answered from the index at {index}, not this repository's; refused")
            }
        }
    }
}
