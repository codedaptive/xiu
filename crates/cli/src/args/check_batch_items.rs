use serde_json::{Map, Value};

use super::UsageError;

/// Each batch op and the keys it needs.
const OPS: [(&str, &[&str]); 4] = [
    ("edit", &["symbol", "old_source", "new_source"]),
    ("edit_file", &["path", "old_string", "new_string"]),
    ("move_file", &["path", "destination"]),
    ("delete_file", &["path"]),
];

/// Keys an item may carry beyond its op's needed ones; when present they must be strings.
const OPTIONAL_TEXT: [&str; 2] = ["base_hash", "expected_hash"];

/// Checks a batch's `items`: a non-empty JSON array of objects, each with a known `op` and the keys that op needs.
pub fn check_batch_items(items: &Value) -> Result<(), UsageError> {
    let Some(list) = items.as_array() else {
        return Err(UsageError { message: "`items` must be an array of items".to_string() });
    };
    if list.is_empty() {
        return Err(UsageError { message: "`items` must hold at least one item".to_string() });
    }
    list.iter()
        .enumerate()
        .try_for_each(|(index, item)| check_item(item).map_err(|problem| UsageError { message: format!("item {index}: {problem}") }))
}

/// The problem with one item, if any.
fn check_item(item: &Value) -> Result<(), String> {
    let Some(item) = item.as_object() else {
        return Err("must be an object".to_string());
    };
    let op = item.get("op").and_then(Value::as_str).unwrap_or_default();
    let Some((op, needed)) = OPS.into_iter().find(|(name, _)| *name == op) else {
        return Err("`op` must be one of edit, edit_file, move_file, delete_file".to_string());
    };
    if let Some(key) = needed.iter().find(|key| !item.contains_key(**key)) {
        return Err(format!("`{op}` needs `{key}`"));
    }
    if let Some(key) = needed.iter().chain(OPTIONAL_TEXT.iter()).find(|key| not_string(item, key)) {
        return Err(format!("`{key}` must be a string"));
    }
    match item.get("replace_all") {
        Some(value) if !value.is_boolean() => Err("`replace_all` must be true or false".to_string()),
        _ => Ok(()),
    }
}

/// Whether the item holds `key` with a value that is not a string.
fn not_string(item: &Map<String, Value>, key: &str) -> bool {
    item.get(key).is_some_and(|value| !value.is_string())
}
