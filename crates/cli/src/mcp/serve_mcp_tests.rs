use super::serve_mcp;
use crate::answer::{Answer, Outcome};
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
    let mut run = |call: VerbCall| -> Result<Answer, UsageError> {
        Ok(Answer {
            verb: call.verb,
            outcome: Outcome::Written,
            files: Vec::new(),
            batch_id: None,
            reason: None,
            candidates: Vec::new(),
            recovered: None,
            next: String::new(),
            tokens_saved: 0,
        })
    };
    serve_mcp(&mut Cursor::new(input), &mut output, &mut run).expect("served");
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
