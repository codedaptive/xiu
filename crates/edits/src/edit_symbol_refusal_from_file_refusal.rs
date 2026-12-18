use crate::{EditSymbolRefusal, FileRefusal};

impl From<FileRefusal> for EditSymbolRefusal {
    fn from(refusal: FileRefusal) -> Self {
        Self::answer(refusal.outcome, refusal.reason, Vec::new())
    }
}
