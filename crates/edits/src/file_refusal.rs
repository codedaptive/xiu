use crate::{Outcome, RefusalCause};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefusal {
    pub cause: RefusalCause,
    pub outcome: Outcome,
    pub reason: String,
}
