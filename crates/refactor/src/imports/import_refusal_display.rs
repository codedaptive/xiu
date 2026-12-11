// The one-line text of an ImportRefusal.

use super::import_refusal::ImportRefusal;
use std::fmt;

impl fmt::Display for ImportRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedLanguage { language } => write!(f, "not supported for {language} yet"),
            Self::UnsafeForm { line, form } => {
                write!(f, "line {line}: {form} cannot be rewritten safely; nothing was changed")
            }
            Self::UnsafeMove { form } => write!(f, "{form} cannot be rewritten safely; nothing was changed"),
        }
    }
}
