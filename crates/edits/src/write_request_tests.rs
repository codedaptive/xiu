// codechi:test zut
use crate::{BaseHash, WriteRequest};
use serde_json::json;

#[test]
fn write_request_reads_base_hash_forms() {
    let rows = [
        (json!({"path": "a.rs", "content": "c", "base_hash": "absent"}), Some(BaseHash::Absent), false),
        (
            json!({"path": "a.rs", "content": "c", "base_hash": "ab12", "dry_run": true}),
            Some(BaseHash::Hash("ab12".to_string())),
            true,
        ),
        (json!({"path": "a.rs", "content": "c"}), None, false),
    ];
    for (input, base_hash, dry_run) in rows {
        let want = WriteRequest { path: "a.rs".to_string(), content: "c".to_string(), base_hash, dry_run };
        assert_eq!(serde_json::from_value::<WriteRequest>(input).unwrap(), want);
    }
}
