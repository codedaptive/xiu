use super::{Answer, FileChange, Kept, Recovered};
use serde_json::{json, Map, Value};

/// The answer as the JSON object `--json` and MCP print. Optional keys appear only when they hold something;
/// `files` is always there, each file's `lines_changed` as `[first, last]` or `[]` and its `eol` as "lf" or "crlf".
/// `recovered`, when set, is a list of `{batch_id, action}`, the action "undone", or "would be undone" under
/// `--dry-run`. `kept`, when set, is a list of `{batch_id, paths}`: each pending record left whole under the walls,
/// with its paths outside them.
pub fn answer_json(answer: &Answer) -> Value {
    let mut object = Map::new();
    object.insert("verb".into(), json!(answer.verb.cli_name()));
    object.insert("ok".into(), json!(answer.ok()));
    object.insert("outcome".into(), json!(answer.outcome.name()));
    object.insert("files".into(), answer.files.iter().map(file_json).collect());
    insert_some(&mut object, "batch_id", &answer.batch_id);
    insert_some(&mut object, "reason", &answer.reason);
    if !answer.candidates.is_empty() {
        object.insert("candidates".into(), json!(answer.candidates));
    }
    if !answer.recovered.is_empty() {
        object.insert("recovered".into(), answer.recovered.iter().map(recovered_json).collect());
    }
    if !answer.kept.is_empty() {
        object.insert("kept".into(), answer.kept.iter().map(kept_json).collect());
    }
    object.insert("next".into(), json!(answer.next));
    object.insert("tokens_saved".into(), json!(answer.tokens_saved));
    Value::Object(object)
}

fn recovered_json(recovered: &Recovered) -> Value {
    let action = if recovered.planned { "would be undone" } else { "undone" };
    json!({"batch_id": recovered.batch_id, "action": action})
}

fn kept_json(kept: &Kept) -> Value {
    json!({"batch_id": kept.batch_id, "paths": kept.paths})
}

fn file_json(file: &FileChange) -> Value {
    let mut object = Map::new();
    object.insert("path".into(), json!(file.path));
    insert_some(&mut object, "old_hash", &file.old_hash);
    insert_some(&mut object, "new_hash", &file.new_hash);
    object.insert("lines_changed".into(), json!(file.lines_changed));
    if let Some(eol) = file.eol {
        object.insert("eol".into(), json!(eol));
    }
    Value::Object(object)
}

fn insert_some(object: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        object.insert(key.into(), json!(value));
    }
}
