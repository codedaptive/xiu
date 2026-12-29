use super::{MoveOutcome, MoveRefusal, MoveRefusalKind};
use crate::ImportRefusal;

pub(super) fn refusal(path: &str, error: ImportRefusal) -> MoveRefusal {
    let (outcome, kind) = match error {
        ImportRefusal::UnsupportedLanguage { .. } => (MoveOutcome::Unavailable, None),
        _ => (MoveOutcome::Refused, Some(MoveRefusalKind::ImportRefused)),
    };
    MoveRefusal { outcome, kind, policy: None, reason: format!("{path}: {error}") }
}
