// codechi:test zut
use super::outside_walls;
use crate::record::{BatchRecord, BatchState, RecordFile, RecordOp};
use std::path::PathBuf;

#[test]
fn outside_walls_cases() {
    let cases = [
        ("inside", Some("inside"), vec![("inside/a", None)], false, vec![]),
        ("outside", Some("inside"), vec![("outside/a", None)], false, vec!["outside/a"]),
        ("destination", Some("inside"), vec![("inside/a", Some("outside/b"))], false, vec!["outside/b"]),
        ("ordered", Some("inside"), vec![("outside/a", None), ("elsewhere/b", None)], false, vec!["outside/a", "elsewhere/b"]),
        ("no walls", None, vec![("outside/a", None)], false, vec![]),
        ("empty walls", Some(""), vec![("outside/a", None)], false, vec![]),
        ("invalid absolute", Some("inside"), vec![("outside/a", None), ("/absolute", None)], false, vec![]),
        ("delete with destination", Some("inside"), vec![("outside/a", Some("outside/b"))], true, vec![]),
    ];
    for (name, walls, entries, delete, expected) in cases {
        let record = BatchRecord {
            batch_id: "p".into(), state: BatchState::Pending,
            files: entries.into_iter().map(|(path, destination)| RecordFile {
                op: if destination.is_some() && !delete { RecordOp::Move } else { RecordOp::Delete },
                path: path.into(), destination: destination.map(PathBuf::from),
                old_content: None, old_hash: None, new_hash: None, link: None,
            }).collect(),
        };
        assert_eq!(outside_walls(walls, &record), expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
    }
}
