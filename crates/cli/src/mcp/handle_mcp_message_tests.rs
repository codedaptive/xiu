// codechi:test zut
use super::handle_mcp_message;
use crate::args::{UsageError, Verb, VerbCall};
use serde_json::{json, Value};

/// A command's structured answer, which carries `ok`.
fn answered(outcome: &str, ok: bool) -> Value {
    json!({"verb": "rename", "ok": ok, "outcome": outcome, "files": [], "next": "n", "tokens_saved": 0})
}

fn error(id: Value, code: i64, message: &str) -> Option<Value> {
    Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
}

fn result(id: Value, result: Value) -> Option<Value> {
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// A tool result, with the content's text given as the JSON it must parse to.
fn tool_result(structured: Value, is_error: bool) -> Value {
    json!({"content": [{"type": "text", "text": structured}], "structuredContent": structured, "isError": is_error})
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
    let rows: Vec<(String, Result<Value, UsageError>, Option<Value>)> = vec![
        ("not json".into(), Ok(answered("written", true)), error(Value::Null, -32700, "the message is not JSON")),
        (r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.into(), Ok(answered("written", true)), None),
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#.into(),
            Ok(answered("written", true)),
            result(json!(1), json!({"protocolVersion": "2024-11-05", "capabilities": {"tools": {}},
                "serverInfo": {"name": "ccxiu", "version": env!("CARGO_PKG_VERSION")}})),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"a","method":"initialize"}"#.into(),
            Ok(answered("written", true)),
            result(json!("a"), json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}},
                "serverInfo": {"name": "ccxiu", "version": env!("CARGO_PKG_VERSION")}})),
        ),
        (r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#.into(), Ok(answered("written", true)), result(json!(2), json!({}))),
        (r#"{"jsonrpc":"2.0","id":3,"method":"nope"}"#.into(), Ok(answered("written", true)), error(json!(3), -32601, "unknown method `nope`")),
        (
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"xiu_nope","arguments":{}}}"#.into(),
            Ok(answered("written", true)),
            error(json!(4), -32602, "unknown tool `xiu_nope`"),
        ),
        (
            call(r#"{"symbol":"a.rs::f","new_name":"g"}"#),
            Ok(answered("written", true)),
            result(json!(7), tool_result(answered("written", true), false)),
        ),
        (
            call(r#"{"symbol":"a.rs::f","new_name":"g"}"#),
            Ok(answered("unavailable", false)),
            result(json!(7), tool_result(answered("unavailable", false), true)),
        ),
        // A structured answer without `ok`, as `xiu_stats` gives, is not an error.
        (
            call(r#"{"symbol":"a.rs::f","new_name":"g"}"#),
            Ok(json!({"total": {"calls": 0}})),
            result(json!(7), tool_result(json!({"total": {"calls": 0}}), false)),
        ),
        (call(r#"{"symbol":"a.rs::f"}"#), Ok(answered("written", true)), error(json!(7), -32602, "`rename` needs the argument `new_name`")),
        (call("[]"), Ok(answered("written", true)), error(json!(7), -32602, "`arguments` must be an object")),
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
        Ok(answered("planned", true))
    };
    handle_mcp_message(line, &mut run);
    let args = json!({"symbol": "a.rs::f", "new_name": "g"}).as_object().cloned().expect("object");
    assert_eq!(calls, vec![VerbCall { verb: Verb::Rename, dry_run: true, args }]);
}
