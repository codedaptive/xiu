// codechi:test zit
use super::serve_mcp;
use crate::args::{UsageError, VerbCall};
use serde_json::{json, Value};
use std::io::Cursor;

#[test]
fn serve_mcp_writes_one_response_line_per_request() {
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n",
        "\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "   \n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"nope\"}",
    );
    let mut output = Vec::new();
    let mut run = |_: VerbCall| -> Result<Value, UsageError> { Ok(json!({"ok": true})) };
    let mut responses = 0;
    serve_mcp(&mut Cursor::new(input), &mut output, &mut run, &mut || responses += 1).expect("served");
    assert_eq!(responses, 2);
    let text = String::from_utf8(output).expect("UTF-8");
    assert!(text.ends_with('\n'), "{text}");
    let lines: Vec<Value> = text.lines().map(|line| serde_json::from_str(line).expect("JSON")).collect();
    assert_eq!(
        lines,
        vec![
            json!({"jsonrpc": "2.0", "id": 1, "result": {}}),
            json!({"jsonrpc": "2.0", "id": 2, "error": {"code": -32601, "message": "unknown method `nope`"}}),
        ]
    );
}
