use crate::{Candidate, Outcome, RefusalCause};

#[derive(Debug)]
pub enum EditSymbolRefusal {
    Answer { cause: RefusalCause, outcome: Outcome, reason: String, candidates: Vec<Candidate> },
    Disk(files::FilesError),
}
