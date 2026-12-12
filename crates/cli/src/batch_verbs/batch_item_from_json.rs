use super::BatchItemRequest;
use serde_json::Value;

pub fn batch_item_from_json(item: &Value, dry_run: bool) -> Result<BatchItemRequest, String> {
    let text = |key: &str| item.get(key).and_then(Value::as_str).map(str::to_string);
    let path = text("path").unwrap_or_default();
    let edit_request = || {
        let mut request = item.clone();
        request["dry_run"] = Value::Bool(dry_run);
        request
    };
    match item.get("op").and_then(Value::as_str) {
        Some("edit_file") => serde_json::from_value(edit_request())
            .map(BatchItemRequest::EditFile)
            .map_err(|error| error.to_string()),
        Some("move_file") => {
            let destination = text("destination").ok_or("`move_file` needs `destination`")?;
            Ok(BatchItemRequest::MoveFile { path, destination, expected_hash: text("expected_hash") })
        }
        Some("delete_file") => Ok(BatchItemRequest::DeleteFile { path, expected_hash: text("expected_hash") }),
        _ => serde_json::from_value(edit_request()).map(BatchItemRequest::Edit).map_err(|error| error.to_string()),
    }
}
