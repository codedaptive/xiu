use super::handle_mcp_message;
use crate::answer::{Answer, Outcome};
use crate::args::{UsageError, Verb, VerbCall};
use serde_json::{json, Value};

fn answer(outcome: Outcome) -> Answer {
    Answer {
        verb: Verb::Rename,
        outcome,
        files: Vec::new(),
        batch_id: None,
        reason: None,
        candidates: Vec::new(),
        recovered: None,
        next: "n".to_string(),
        tokens_saved: 0,
    }
}

fn error(id: Value, code: i64, message: &str) -> Option<Value> {
    Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
}

fn result(id: Value, result: Value) -> Option<Value> {
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// A tool result, with the content's text given as the JSON it must parse to.
fn tool_result(outcome: &str, ok: bool) -> Value {
    let structured = json!({"verb": "rename", "ok": ok, "outcome": outcome, "files": [], "next": "n", "tokens_saved": 0});
    json!({"content": [{"type": "text", "text": structured}], "structuredContent": structured, "isError": !ok})
}

/// The response line as JSON, with a tool result's text parsed, since key order in the text is not part of it.
fn parsed(line: &str) -> Value {
    let mut response: Value = serde_json::from_str(line).expect("JSON");
    if let Some(text) = response.pointer_mut("/result/content/0/text") {
        *text = serde_json::from_str(text.as_str().expect("a string")).expect("the text is JSON");
    }
    response
}

#[test]
fn handle_mcp_message_answers_each_method() {
    let call = |args: &str| {
        format!(r#"{{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{{"name":"xiu_rename","arguments":{args}}}}}"#)
    };
    let rows: Vec<(String, Result<Answer, UsageError>, Option<Value>)> = vec![
        ("not json".into(), Ok(answer(Outcome::Written)), error(Value::Null, -32700, "the message is not JSON")),
        (r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.into(), Ok(answer(Outcome::Written)), None),
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#.into(),
            Ok(answer(Outcome::Written)),
            result(json!(1), json!({"protocolVersion": "2024-11-05", "capabilities": {"tools": {}},
                "serverInfo": {"name": "ccxiu", "version": env!("CARGO_PKG_VERSION")}})),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"a","method":"initialize"}"#.into(),
            Ok(answer(Outcome::Written)),
            result(json!("a"), json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}},
                "serverInfo": {"name": "ccxiu", "version": env!("CARGO_PKG_VERSION")}})),
        ),
        (r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#.into(), Ok(answer(Outcome::Written)), result(json!(2), json!({}))),
        (r#"{"jsonrpc":"2.0","id":3,"method":"nope"}"#.into(), Ok(answer(Outcome::Written)), error(json!(3), -32601, "unknown method `nope`")),
        (
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"xiu_write","arguments":{}}}"#.into(),
            Ok(answer(Outcome::Written)),
            error(json!(4), -32602, "unknown tool `xiu_write`"),
        ),
        (call(r#"{"symbol":"a.rs::f","new_name":"g"}"#), Ok(answer(Outcome::Written)), result(json!(7), tool_result("written", true))),
        (call(r#"{"symbol":"a.rs::f","new_name":"g"}"#), Ok(answer(Outcome::Unavailable)), result(json!(7), tool_result("unavailable", false))),
        (call(r#"{"symbol":"a.rs::f"}"#), Ok(answer(Outcome::Written)), error(json!(7), -32602, "`rename` needs the argument `new_name`")),
        (call("[]"), Ok(answer(Outcome::Written)), error(json!(7), -32602, "`arguments` must be an object")),
        (
            call(r#"{"symbol":"a.rs::f","new_name":"g"}"#),
            Err(UsageError { message: "no".to_string() }),
            error(json!(7), -32602, "no"),
        ),
    ];
    for (line, ran, expected) in rows {
        let mut run = |_: VerbCall| ran.clone();
        let response = handle_mcp_message(&line, &mut run).map(|text| parsed(&text));
        assert_eq!(response, expected, "{line}");
    }
}

#[test]
fn handle_mcp_message_runs_the_checked_call() {
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"xiu_rename","arguments":{"symbol":"a.rs::f","new_name":"g","dry_run":true}}}"#;
    let mut calls = Vec::new();
    let mut run = |call: VerbCall| {
        calls.push(call);
        Ok(answer(Outcome::Planned))
    };
    handle_mcp_message(line, &mut run);
    let args = json!({"symbol": "a.rs::f", "new_name": "g"}).as_object().cloned().expect("object");
    assert_eq!(calls, vec![VerbCall { verb: Verb::Rename, dry_run: true, args }]);
}
