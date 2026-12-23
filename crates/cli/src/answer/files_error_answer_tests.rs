// codechi:test zut
use super::{files_error_answer, Outcome, RefusalKind};
use crate::args::Verb;
use files::FilesError;
use std::io;
use std::path::{Path, PathBuf};

#[test]
fn files_error_answer_maps_each_error_to_its_outcome() {
    let record = || PathBuf::from(".xiu/batches/b1.json");
    let rows = [
        (
            FilesError::Stale { path: PathBuf::from("a.txt"), expected: Some("h0".to_string()), found: None },
            Outcome::Stale, None,
            "a.txt has changed: expected h0, found absent",
        ),
        (
            FilesError::Disk { path: record(), action: "write", source: io::Error::other("disk full") },
            Outcome::Failed, None,
            "could not write .xiu/batches/b1.json: disk full",
        ),
        (FilesError::exists(PathBuf::from("new.txt")), Outcome::Refused, Some(RefusalKind::PathExists), "new.txt already exists"),
        (FilesError::Missing { path: record() }, Outcome::Refused, Some(RefusalKind::PathMissing), ".xiu/batches/b1.json does not exist"),
        (
            FilesError::refused(
                Path::new("k1.txt"),
                "matches neither side of batch record .xiu/batches/b1.json; nothing in that batch was touched",
            ),
            Outcome::Refused, Some(RefusalKind::PathRefused),
            "k1.txt: matches neither side of batch record .xiu/batches/b1.json; nothing in that batch was touched",
        ),
    ];
    for (error, outcome, kind, reason) in rows {
        let row = format!("{error:?}");
        let answer = files_error_answer(Verb::Batch, error);
        assert_eq!(answer.kind, kind, "{row}");
        assert_eq!(answer.outcome, outcome, "{row}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{row}");
    }
}
