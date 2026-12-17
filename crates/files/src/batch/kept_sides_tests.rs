// codechi:test zit
//! kept_sides: one side per write and delete, source then destination per move, link carried to every side of a
//! link's file, all in record order.

use super::{kept_sides, KeptOp, KeptSide};
use crate::record::{BatchRecord, BatchState, RecordFile, RecordOp};
use std::path::PathBuf;

fn file(op: RecordOp, path: &str, destination: Option<&str>, link: Option<&str>) -> RecordFile {
    RecordFile {
        op,
        path: PathBuf::from(path),
        destination: destination.map(PathBuf::from),
        old_content: None,
        old_hash: Some("o".to_string()),
        new_hash: None,
        link: link.map(PathBuf::from),
    }
}

fn side(path: &str, link: bool, op: KeptOp) -> KeptSide {
    KeptSide { path: PathBuf::from(path), link, op }
}

#[test]
fn kept_sides_cases() {
    let cases = [
        ("write", vec![file(RecordOp::Write, "w.txt", None, None)], vec![side("w.txt", false, KeptOp::Write)]),
        ("delete", vec![file(RecordOp::Delete, "d.txt", None, None)], vec![side("d.txt", false, KeptOp::Delete)]),
        ("link delete", vec![file(RecordOp::Delete, "l", None, Some("../t"))], vec![side("l", true, KeptOp::Delete)]),
        (
            "move",
            vec![file(RecordOp::Move, "m.txt", Some("sub/m.txt"), None)],
            vec![side("m.txt", false, KeptOp::MoveSource), side("sub/m.txt", false, KeptOp::MoveDestination)],
        ),
        (
            "link move",
            vec![file(RecordOp::Move, "l", Some("sub/l"), Some("../t"))],
            vec![side("l", true, KeptOp::MoveSource), side("sub/l", true, KeptOp::MoveDestination)],
        ),
        (
            "mixed record in order",
            vec![
                file(RecordOp::Delete, "out/l", None, Some("t")),
                file(RecordOp::Write, "in/w.txt", None, None),
                file(RecordOp::Move, "in/m.txt", Some("out/m.txt"), None),
                file(RecordOp::Delete, "in/d.txt", None, None),
            ],
            vec![
                side("out/l", true, KeptOp::Delete),
                side("in/w.txt", false, KeptOp::Write),
                side("in/m.txt", false, KeptOp::MoveSource),
                side("out/m.txt", false, KeptOp::MoveDestination),
                side("in/d.txt", false, KeptOp::Delete),
            ],
        ),
    ];
    for (name, files, expected) in cases {
        let record = BatchRecord { batch_id: "a".repeat(64), state: BatchState::Pending, files };
        assert_eq!(kept_sides(&record), expected, "{name}");
    }
}
