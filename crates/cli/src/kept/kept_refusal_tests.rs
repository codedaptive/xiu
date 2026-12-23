// codechi:test zut
use super::kept_refusal;
use crate::answer::{Outcome, RefusalKind};
use crate::args::Verb;
use std::path::PathBuf;

#[test]
fn kept_refusal_names_the_path_the_batch_and_the_kept_paths() {
    let side = |path: &str| files::KeptSide { path: PathBuf::from(path), link: false, op: files::KeptOp::Write };
    let record = |paths: Vec<PathBuf>| files::Kept {
        batch_id: "1".repeat(64),
        paths,
        sides: vec![side("out/x.txt"), side("in/y.txt")],
    };
    let nested: PathBuf = ["out", "sub", "x.txt"].iter().collect();
    let rows = vec![
        (
            "one held path",
            Verb::Write,
            record(vec![PathBuf::from("out.txt")]),
            "in/y.txt",
            format!("`in/y.txt` overlaps batch {}, kept pending because it names paths outside the walls: out.txt", "1".repeat(64)),
        ),
        (
            "nested held paths, joined with a slash",
            Verb::Batch,
            record(vec![nested, PathBuf::from("b.txt")]),
            "./in",
            format!(
                "`./in` overlaps batch {}, kept pending because it names paths outside the walls: out/sub/x.txt, b.txt",
                "1".repeat(64)
            ),
        ),
    ];
    for (row, verb, record, path, reason) in rows {
        let answer = kept_refusal(verb, &record, path);
        assert_eq!(answer.reason.as_deref(), Some(reason.as_str()), "{row}");
        assert_eq!(answer.outcome, Outcome::Refused, "{row}");
        assert_eq!(answer.kind, Some(RefusalKind::KeptRecord), "{row}");
        assert_eq!(answer.next, "", "{row}");
        assert!(answer.files.is_empty(), "{row}");
    }
}
