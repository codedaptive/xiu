// codechi:test zut

use super::{record_sides, BatchRecord, BatchState, RecordFile, RecordOp, Side};
use crate::FilesError;
use crate::RefusedWhy;
use std::path::PathBuf;

fn file(op: RecordOp, path: &str, destination: Option<&str>, old: Option<&str>, hashes: [Option<&str>; 2]) -> RecordFile {
    RecordFile {
        op,
        path: PathBuf::from(path),
        destination: destination.map(PathBuf::from),
        old_content: old.map(str::to_string),
        old_hash: hashes[0].map(str::to_string),
        new_hash: hashes[1].map(str::to_string),
        link: None,
    }
}

fn side(path: &str, old_hash: Option<&str>, new_hash: Option<&str>, old_bytes: Option<&[u8]>) -> Side {
    Side {
        path: PathBuf::from(path),
        old_hash: old_hash.map(str::to_string),
        new_hash: new_hash.map(str::to_string),
        old_bytes: old_bytes.map(<[u8]>::to_vec),
        link: None,
        link_hashed: false,
    }
}

#[test]
fn record_sides_cases() {
    let link_file = |op, old, text: &str, destination| {
        let mut f = file(op, "link", destination, old, [Some("hash"), None]);
        f.link = Some(text.into());
        f
    };
    let link_side = |path, old, new, text: Option<&str>| {
        let mut s = side(path, old, new, None);
        s.link = text.map(PathBuf::from);
        s.link_hashed = true;
        s
    };
    let cases = [
        ("delete link", vec![link_file(RecordOp::Delete, None, "../target", None)],
            Ok(vec![link_side("link", Some("hash"), None, Some("../target"))])),
        ("move link", vec![link_file(RecordOp::Move, None, "../target", Some("dest"))],
            Ok(vec![link_side("link", Some("hash"), None, Some("../target")), link_side("dest", None, Some("hash"), None)])),
        ("write link", vec![link_file(RecordOp::Write, None, "target", None)], Err(("link", RefusedWhy::Record))),
        ("link with content", vec![link_file(RecordOp::Delete, Some("61"), "target", None)], Err(("link", RefusedWhy::Record))),
        ("empty link", vec![link_file(RecordOp::Delete, None, "", None)], Err(("link", RefusedWhy::Record))),
        (
            "write, create, delete, move",
            vec![
                file(RecordOp::Write, "w.txt", None, Some("6f6c640a"), [Some("o"), Some("n")]),
                file(RecordOp::Write, "c.txt", None, None, [None, Some("n")]),
                file(RecordOp::Delete, "d.txt", None, Some("00ff"), [Some("o"), None]),
                file(RecordOp::Move, "m.txt", Some("sub/m.txt"), Some("6f6c640a"), [Some("o"), None]),
            ],
            Ok(vec![
                side("w.txt", Some("o"), Some("n"), Some(b"old\n")),
                side("c.txt", None, Some("n"), None),
                side("d.txt", Some("o"), None, Some(&[0x00, 0xff])),
                side("m.txt", Some("o"), None, Some(b"old\n")),
                side("sub/m.txt", None, Some("o"), None),
            ]),
        ),
        (
            "bad hex",
            vec![file(RecordOp::Write, "w.txt", None, Some("6g"), [Some("o"), Some("n")])],
            Err(("w.txt", RefusedWhy::Record)),
        ),
        ("move with no destination", vec![file(RecordOp::Move, "m.txt", None, Some(""), [Some("o"), None])], Err(("m.txt", RefusedWhy::Record))),
        ("write outside the repository", vec![file(RecordOp::Write, "../w.txt", None, None, [None, Some("n")])], Err(("../w.txt", RefusedWhy::RecordPath))),
        (
            "move to an absolute destination",
            vec![file(RecordOp::Move, "m.txt", Some("/abs/m.txt"), Some(""), [Some("o"), None])],
            Err(("/abs/m.txt", RefusedWhy::RecordPath)),
        ),
        (
            "write naming an absolute destination",
            vec![file(RecordOp::Write, "w.txt", Some("/abs/dir/x"), None, [None, Some("n")])],
            Err(("/abs/dir/x", RefusedWhy::RecordPath)),
        ),
        ("write naming a destination", vec![file(RecordOp::Write, "w.txt", Some("sub/x"), None, [None, Some("n")])], Err(("w.txt", RefusedWhy::Record))),
        (
            "delete naming a destination",
            vec![file(RecordOp::Delete, "d.txt", Some("sub/x"), Some("00ff"), [Some("o"), None])],
            Err(("d.txt", RefusedWhy::Record)),
        ),
    ];
    for (name, files, expected) in cases {
        let record = BatchRecord { batch_id: "a".repeat(64), state: BatchState::Done, files };
        let outcome = record_sides(&record).map_err(|error| match error {
            FilesError::Refused { path, reason, why } => {
                if ["write link", "link with content", "empty link"].contains(&name) {
                    assert_eq!(reason, "unreadable batch record", "{name}");
                }
                (path, why)
            },
            other => panic!("{name}: {other:?}"),
        });
        assert_eq!(outcome, expected.map_err(|(path, why)| (PathBuf::from(path), why)), "{name}");
    }
}
