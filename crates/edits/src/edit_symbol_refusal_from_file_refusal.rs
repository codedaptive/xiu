use crate::{EditSymbolRefusal, FileRefusal};

impl From<FileRefusal> for EditSymbolRefusal {
    fn from(refusal: FileRefusal) -> Self {
        Self::caused(refusal.cause, refusal.outcome, refusal.reason, Vec::new())
    }
}
