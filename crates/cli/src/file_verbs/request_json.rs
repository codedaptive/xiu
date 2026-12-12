use crate::VerbCall;
use serde_json::Value;

/// The call's arguments as one JSON object with `dry_run` put back from `VerbCall::dry_run`, ready to read as
/// `edits::EditFileRequest` or `edits::WriteRequest` with `serde_json::from_value`.
pub fn request_json(call: &VerbCall) -> Value {
    let mut args = call.args.clone();
    args.insert("dry_run".to_string(), Value::Bool(call.dry_run));
    Value::Object(args)
}
