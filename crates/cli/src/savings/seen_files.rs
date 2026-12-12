use std::collections::BTreeSet;

use serde_json::Value;

/// The files already credited in `session`: every `files` entry of the savings log's lines for that session. A line
/// that does not parse, or lacks `session` or `files`, is skipped.
pub fn seen_files(log_text: &str, session: &str) -> BTreeSet<String> {
    log_text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|entry| entry.get("session").and_then(Value::as_str) == Some(session))
        .filter_map(|entry| entry.get("files").and_then(Value::as_array).cloned())
        .flatten()
        .filter_map(|file| file.as_str().map(str::to_string))
        .collect()
}
