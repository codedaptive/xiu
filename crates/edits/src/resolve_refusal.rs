use crate::{EditSymbolRefusal, Outcome, RefusalCause};
use files::FilesError;

pub(crate) fn resolve_refusal(error: FilesError) -> EditSymbolRefusal {
    match error {
        FilesError::Refused { .. } => EditSymbolRefusal::Answer {
            cause: RefusalCause::PathRefused,
            outcome: Outcome::Refused,
            reason: error.to_string(),
            candidates: vec![],
        },
        other => EditSymbolRefusal::Disk(other),
    }
}
