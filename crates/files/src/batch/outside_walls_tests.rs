use super::outside_walls;
use crate::record::{BatchRecord, BatchState, RecordFile, RecordOp};
use std::path::PathBuf;

#[test]
fn outside_walls_cases() {
    let cases = [
        ("inside", Some("inside"), vec![("inside/a", None)], vec![]),
        ("outside", Some("inside"), vec![("outside/a", None)], vec!["outside/a"]),
        ("destination", Some("inside"), vec![("inside/a", Some("outside/b"))], vec!["outside/b"]),
        ("ordered", Some("inside"), vec![("outside/a", None), ("elsewhere/b", None)], vec!["outside/a", "elsewhere/b"]),
        ("no walls", None, vec![("outside/a", None)], vec![]),
        ("empty walls", Some(""), vec![("outside/a", None)], vec![]),
        ("invalid absolute", Some("inside"), vec![("outside/a", None), ("/absolute", None)], vec![]),
    ];
    for (name, walls, entries, expected) in cases {
        let record = BatchRecord {
            batch_id: "p".into(), state: BatchState::Pending,
            files: entries.into_iter().map(|(path, destination)| RecordFile {
                op: if destination.is_some() { RecordOp::Move } else { RecordOp::Delete },
                path: path.into(), destination: destination.map(PathBuf::from),
                old_content: None, old_hash: None, new_hash: None, link: None,
            }).collect(),
        };
        assert_eq!(outside_walls(walls, &record), expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
    }
}
