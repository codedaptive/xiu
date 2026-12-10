use super::mcp_tools;
use crate::args::{check_verb_args, UsageError, Verb, VerbCall};
use serde_json::{json, Map, Value};

const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Answers one JSON-RPC 2.0 message line from an MCP client. Returns the response line, or None for a
/// notification (a message without an id), which gets no response. `run` answers a checked tool call with the
/// result's `structuredContent`.
pub fn handle_mcp_message(
    line: &str,
    run: &mut dyn FnMut(VerbCall) -> Result<Value, UsageError>,
) -> Option<String> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(response(Value::Null, Err((PARSE_ERROR, "the message is not JSON".to_string()))));
    };
    let id = message.get("id")?.clone();
    let params = message.get("params").unwrap_or(&Value::Null);
    let outcome = match message.get("method").and_then(Value::as_str).unwrap_or_default() {
        "initialize" => Ok(initialize(params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": mcp_tools()})),
        "tools/call" => call_tool(params, run),
        method => Err((METHOD_NOT_FOUND, format!("unknown method `{method}`"))),
    };
    Some(response(id, outcome))
}

fn initialize(params: &Value) -> Value {
    let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18");
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "ccxiu", "version": env!("CARGO_PKG_VERSION")},
    })
}

/// Runs a `tools/call`: a built command's tool name, its arguments checked as the command line's are. The result is
/// an error exactly when the structured answer's `ok` is `false`: a command's Answer carries `ok`, while the `stats`
/// answer has none and is never an error.
fn call_tool(
    params: &Value,
    run: &mut dyn FnMut(VerbCall) -> Result<Value, UsageError>,
) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
    let verb = Verb::from_mcp_name(name)
        .filter(|verb| verb.is_built())
        .ok_or_else(|| (INVALID_PARAMS, format!("unknown tool `{name}`")))?;
    let arguments = match params.get("arguments") {
        None => Map::new(),
        Some(Value::Object(arguments)) => arguments.clone(),
        Some(_) => return Err((INVALID_PARAMS, "`arguments` must be an object".to_string())),
    };
    let invalid = |error: UsageError| (INVALID_PARAMS, error.message);
    let structured = run(check_verb_args(verb, arguments).map_err(invalid)?).map_err(invalid)?;
    Ok(json!({
        "content": [{"type": "text", "text": structured.to_string()}],
        "isError": structured.get("ok") == Some(&Value::Bool(false)),
        "structuredContent": structured,
    }))
}

fn response(id: Value, outcome: Result<Value, (i64, String)>) -> String {
    match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message)) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}),
    }
    .to_string()
}
