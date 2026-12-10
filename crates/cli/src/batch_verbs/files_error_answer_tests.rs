use super::files_error_answer;
use crate::answer::Outcome;
use crate::args::Verb;
use files::FilesError;
use std::io;
use std::path::{Path, PathBuf};

#[test]
fn files_error_answer_maps_each_error_to_its_outcome_with_paths_relative_to_the_repo() {
    let record = || PathBuf::from("/r/repo/.xiu/batches/b1.json");
    let rows = [
        (
            FilesError::Stale {
                path: PathBuf::from("/r/repo/a.txt"),
                expected: Some("h0".to_string()),
                found: None,
            },
            Outcome::Stale,
            "a.txt has changed: expected h0, found absent",
        ),
        (
            FilesError::Disk { path: record(), action: "write", source: io::Error::other("disk full") },
            Outcome::Failed,
            "could not write .xiu/batches/b1.json: disk full",
        ),
        (FilesError::Exists { path: PathBuf::from("/r/repo/new.txt") }, Outcome::Refused, "new.txt already exists"),
        (FilesError::Missing { path: record() }, Outcome::Refused, ".xiu/batches/b1.json does not exist"),
        (
            FilesError::Refused {
                path: PathBuf::from("/r/repo/k1.txt"),
                reason: "matches neither side of batch record /r/repo/.xiu/batches/b1.json; nothing in that batch \
                         was touched"
                    .to_string(),
            },
            Outcome::Refused,
            "k1.txt: matches neither side of batch record .xiu/batches/b1.json; nothing in that batch was touched",
        ),
        (
            FilesError::Refused { path: PathBuf::from("src/a.rs"), reason: "no such batch".to_string() },
            Outcome::Refused,
            "src/a.rs: no such batch",
        ),
    ];
    for (error, outcome, reason) in rows {
        let row = format!("{error:?}");
        let answer = files_error_answer(Verb::Batch, Path::new("/r/repo"), error);
        assert_eq!(answer.outcome, outcome, "{row}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{row}");
    }
}
