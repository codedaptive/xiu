use serde_json::Value;

/// One line of `~/.local/state/ccxiu/savings.jsonl`: a JSON object with its keys in the log's order, no newline.
pub fn savings_log_line(
    time: &str,
    folder: &str,
    verb: &str,
    output_tokens: u64,
    baseline_tokens: u64,
    session: &str,
    files: &[String],
) -> String {
    // Written by hand rather than through a serde_json map, which would sort the keys.
    format!(
        "{{\"time\":{},\"folder\":{},\"verb\":{},\"output_tokens\":{output_tokens},\"baseline_tokens\":{baseline_tokens},\"session\":{},\"files\":{}}}",
        Value::from(time),
        Value::from(folder),
        Value::from(verb),
        Value::from(session),
        Value::from(files.to_vec()),
    )
}
