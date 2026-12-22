// codechi:test zut
//! BatchRecord's JSON, the contract's example: written in that shape and parsed back equal.

use super::{BatchRecord, BatchState, RecordFile, RecordOp};
use std::path::PathBuf;

#[test]
fn batch_record_json() {
    let id = "a".repeat(64);
    let record = BatchRecord {
        batch_id: id.clone(),
        state: BatchState::Pending,
        files: vec![RecordFile {
            op: RecordOp::Delete,
            path: PathBuf::from("a.txt"),
            destination: None,
            old_content: Some("6f6c640a".to_string()),
            old_hash: Some("cc".to_string()),
            new_hash: None,
            link: None,
        }],
    };
    let json = format!(
        r#"{{"batch_id":"{id}","state":"pending","files":[{{"op":"delete","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"cc","new_hash":null}}]}}"#
    );
    assert_eq!(serde_json::to_string(&record).unwrap(), json);
    assert_eq!(serde_json::from_str::<BatchRecord>(&json).unwrap(), record);
    let pretty = serde_json::to_string_pretty(&record).unwrap();
    assert_eq!(serde_json::from_str::<BatchRecord>(&pretty).unwrap(), record);
}
