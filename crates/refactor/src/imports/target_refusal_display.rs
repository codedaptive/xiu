// The one-line text of a TargetRefusal.

use super::target_refusal::TargetRefusal;
use std::fmt;

impl fmt::Display for TargetRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedLanguage { language } => write!(f, "not supported for {language} yet"),
            Self::ModClash { line, name } => {
                write!(f, "line {line}: the parent module already declares mod {name}; nothing was changed")
            }
            Self::CrateRoot => write!(
                f,
                "the target is a crate root, which has no parent module to declare it in; nothing was changed"
            ),
        }
    }
}
