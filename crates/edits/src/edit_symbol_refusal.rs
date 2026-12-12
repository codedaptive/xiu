use crate::{Candidate, Outcome};

/// Why `plan_edit_symbol` wrote nothing. `Answer`: `outcome` is `Refused` (exit 1), `Stale` (exit 4) or
/// `Unavailable` (exit 3), `reason` is the one-sentence reason for the answer, and `candidates` lists the symbols a
/// name matched when it matched more than one (else it is empty). `Disk`: the file could not be read (exit 5).
#[derive(Debug)]
pub enum EditSymbolRefusal {
    Answer { outcome: Outcome, reason: String, candidates: Vec<Candidate> },
    Disk(files::FilesError),
}
