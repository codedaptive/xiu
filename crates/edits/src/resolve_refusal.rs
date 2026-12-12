use crate::{EditSymbolRefusal, Outcome};
use files::FilesError;

pub(crate) fn resolve_refusal(error: FilesError) -> EditSymbolRefusal {
    match error {
        FilesError::Refused { .. } => EditSymbolRefusal::Answer {
            outcome: Outcome::Refused,
            reason: error.to_string(),
            candidates: vec![],
        },
        other => EditSymbolRefusal::Disk(other),
    }
}
