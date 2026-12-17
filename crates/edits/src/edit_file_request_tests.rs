// codechi:test zut
use crate::EditFileRequest;
use serde_json::json;

#[test]
fn edit_file_request_reads_with_and_without_optional_fields() {
    let rows = [
        (
            json!({"path": "a.rs", "old_string": "x", "new_string": "y"}),
            (false, None, false),
        ),
        (
            json!({"path": "a.rs", "old_string": "x", "new_string": "y",
                   "replace_all": true, "base_hash": "ab12", "dry_run": true}),
            (true, Some("ab12".to_string()), true),
        ),
    ];
    for (input, (replace_all, base_hash, dry_run)) in rows {
        let want = EditFileRequest {
            path: "a.rs".to_string(),
            old_string: "x".to_string(),
            new_string: "y".to_string(),
            replace_all,
            base_hash,
            dry_run,
        };
        assert_eq!(serde_json::from_value::<EditFileRequest>(input).unwrap(), want);
    }
    let absent = json!({"path": "a.rs", "old_string": "x", "new_string": "y", "base_hash": "absent"});
    assert!(serde_json::from_value::<EditFileRequest>(absent).is_err(), "absent is only for write");
}
