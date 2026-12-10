use super::BatchItemRequest;
use edits::EditFileRequest;
use serde_json::Value;

/// One `batch` item, already shape-checked by `check_batch_items`, read into its request. An `edit_file` item reads
/// as `edit-file`'s request with `dry_run` carried over: `replace_all` defaults to false, and a missing `base_hash`
/// means no hash check. Refused with the problem, for the caller's usage error: a `move_file` without
/// `destination`, or an `edit_file` the edits crate will not read (such as base_hash `absent`).
pub fn batch_item_from_json(item: &Value, dry_run: bool) -> Result<BatchItemRequest, String> {
    let text = |key: &str| item.get(key).and_then(Value::as_str).map(str::to_string);
    let path = text("path").unwrap_or_default();
    match item.get("op").and_then(Value::as_str) {
        Some("edit_file") => {
            let mut request = item.clone();
            if let Some(object) = request.as_object_mut() {
                object.insert("dry_run".to_string(), Value::Bool(dry_run));
            }
            serde_json::from_value::<EditFileRequest>(request)
                .map(BatchItemRequest::EditFile)
                .map_err(|error| error.to_string())
        }
        Some("move_file") => {
            let destination = text("destination").ok_or("`move_file` needs `destination`")?;
            Ok(BatchItemRequest::MoveFile { path, destination, expected_hash: text("expected_hash") })
        }
        Some("delete_file") => Ok(BatchItemRequest::DeleteFile { path, expected_hash: text("expected_hash") }),
        // check_batch_items let through only the four ops, so this is `edit`.
        _ => Ok(BatchItemRequest::Edit),
    }
}
