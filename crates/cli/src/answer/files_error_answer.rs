use super::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use files::FilesError;

pub fn files_error_answer(verb: Verb, error: FilesError) -> Answer {
    let (outcome, kind) = match error {
        FilesError::Stale { .. } => (Outcome::Stale, None),
        FilesError::Disk { .. } => (Outcome::Failed, None),
        FilesError::Exists { .. } => (Outcome::Refused, Some(RefusalKind::PathExists)),
        FilesError::Missing { .. } => (Outcome::Refused, Some(RefusalKind::PathMissing)),
        FilesError::Refused { .. } => (Outcome::Refused, Some(RefusalKind::PathRefused)),
    };
    Answer { kind, ..file_answer(verb, outcome, Vec::new(), Some(error.to_string())) }
}
