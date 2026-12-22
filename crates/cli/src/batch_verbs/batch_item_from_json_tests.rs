// codechi:test zut
use super::{batch_item_from_json, BatchItemRequest};
use edits::EditFileRequest;
use serde_json::json;

fn edit_file(replace_all: bool, base_hash: Option<&str>, dry_run: bool) -> Result<BatchItemRequest, String> {
    Ok(BatchItemRequest::EditFile(EditFileRequest {
        path: "a.txt".to_string(),
        old_string: "old".to_string(),
        new_string: "new".to_string(),
        replace_all,
        base_hash: base_hash.map(str::to_string),
        dry_run,
    }))
}

#[test]
fn batch_item_from_json_reads_each_op_into_its_request() {
    let hash = "a".repeat(64);
    let rows = [
        (json!({"op": "edit", "symbol": "lib.rs::f", "old_source": "x", "new_source": "y"}), false,
         Ok(BatchItemRequest::Edit(edits::EditSymbolRequest {
             symbol: "lib.rs::f".into(), old_source: "x".into(), new_source: "y".into(), base_hash: None, dry_run: false,
         }))),
        (json!({"op":"edit", "symbol":"f", "old_source":"a", "new_source":"b", "base_hash":hash}), true,
         Ok(BatchItemRequest::Edit(edits::EditSymbolRequest {
             symbol: "f".into(), old_source: "a".into(), new_source: "b".into(), base_hash: Some(hash.clone()), dry_run: true,
         }))),
        (json!({"op":"edit", "symbol":"f", "old_source":"a", "new_source":"b", "base_hash":"absent"}), false,
         Err("base_hash absent is only for write; this command takes the file's hash".into())),
        (json!({"op":"edit", "symbol":"f", "old_source":"a"}), false, Err("missing field `new_source`".into())),
        (json!({"op": "edit_file", "path": "a.txt", "old_string": "old", "new_string": "new"}), false,
         edit_file(false, None, false)),
        (json!({"op": "edit_file", "path": "a.txt", "old_string": "old", "new_string": "new", "replace_all": true,
                "base_hash": hash}), true,
         edit_file(true, Some(&hash), true)),
        (json!({"op": "move_file", "path": "b.txt", "destination": "moved/b.txt"}), false,
         Ok(BatchItemRequest::MoveFile {
             path: "b.txt".to_string(), destination: "moved/b.txt".to_string(), expected_hash: None })),
        (json!({"op": "move_file", "path": "b.txt", "destination": "c.txt", "expected_hash": "h1"}), false,
         Ok(BatchItemRequest::MoveFile {
             path: "b.txt".to_string(), destination: "c.txt".to_string(), expected_hash: Some("h1".to_string()) })),
        (json!({"op": "move_file", "path": "b.txt"}), false, Err("`move_file` needs `destination`".to_string())),
        (json!({"op": "delete_file", "path": "c.txt"}), false,
         Ok(BatchItemRequest::DeleteFile { path: "c.txt".to_string(), expected_hash: None })),
        (json!({"op": "delete_file", "path": "c.txt", "expected_hash": "h2"}), false,
         Ok(BatchItemRequest::DeleteFile { path: "c.txt".to_string(), expected_hash: Some("h2".to_string()) })),
    ];
    for (item, dry_run, want) in rows {
        assert_eq!(batch_item_from_json(&item, dry_run), want, "{item}");
    }
    let absent =
        json!({"op": "edit_file", "path": "a.txt", "old_string": "o", "new_string": "n", "base_hash": "absent"});
    assert!(batch_item_from_json(&absent, false).is_err(), "base_hash absent on an edit_file item");
}
