// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

const ID: &str = "definition.rs::plus_one";
const OTHER: &str = "pub fn other() -> i32 { plus_one(4) }\n";
const DEFINITION: &str = "pub fn plus_one(x: i32) -> i32 { x + 1 }\n";
const CALLS: &str = "pub fn run() -> i32 { plus_one(2 + 3) }\npub fn other() -> i32 { plus_one(4) }\n";
const INLINED: &str = "pub fn run() -> i32 { ((2 + 3) + 1) }\npub fn other() -> i32 { (4 + 1) }\n";
const PARTIAL: &str = "pub fn run() -> i32 { ((2 + 3) + 1) }\npub fn other() -> i32 { plus_one(4) }\n";

fn setup(s: &Scratch, command: &mut Command) -> Value {
    fs::write(s.repo.join("definition.rs"), DEFINITION).unwrap();
    fs::write(s.repo.join("caller.rs"), CALLS).unwrap();
    s.fake_ting(command, r#"{"parses":true}"#);
    command.env("TING_CALLS", s.repo.join("calls.log"));
    command.env("TING_CHANGED", s.repo.join("changed.log"));
    command.env("TING_SYMBOL", json!({"id":ID,"name":"plus_one","kind":"function","file":"definition.rs",
        "start_line":1,"end_line":1,"start_byte":0,"end_byte":DEFINITION.trim_end().len(),
        "hash":files::hash_bytes(DEFINITION.as_bytes()),"source":DEFINITION.trim_end()}).to_string());
    json!({"id":ID,"inlinable":true,"body":"x + 1","params":[{"name":"x","text":"x: i32"}],
        "call_sites":[
            {"file":"caller.rs","line":1,"col":22,"end_col":30,"verified":true,"side_effects":false},
            {"file":"caller.rs","line":2,"col":24,"end_col":32,"verified":true,"side_effects":false}],
        "files":[{"file":"definition.rs","hash":files::hash_bytes(DEFINITION.as_bytes()),"stale":false},
                 {"file":"caller.rs","hash":files::hash_bytes(CALLS.as_bytes()),"stale":false}],
        "completeness":{"complete":true,"reasons":[]}})
}

fn inline_row(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    let mut answer = setup(&s, &mut command);
    match row {
        "language" => { command.env("TING_SYMBOL", json!({"id":"definition.go::plus_one","name":"plus_one","kind":"function","file":"definition.go","start_line":1,"end_line":1,"start_byte":0,"end_byte":1,"hash":files::hash_bytes(DEFINITION.as_bytes()),"source":"x"}).to_string()); }
        "unsupported_language" => answer = json!({"unsupported":"not supported for go yet"}),
        "unsupported_symbol" => answer = json!({"id":ID,"unsupported":"not a function"}),
        "refused" => { answer["inlinable"] = json!(false); answer["reason"] = json!("defer"); }
        "side_effects" => answer["call_sites"][0]["side_effects"] = json!(true),
        "stale" => answer = json!({"id":ID,"stale":true,"hash":files::hash_bytes(DEFINITION.as_bytes())}),
        "file_stale" => answer["files"][1]["stale"] = json!(true),
        "definition_stale" => answer["files"][0]["hash"] = json!(files::hash_bytes(b"old")),
        "definition_place_hash_stale" => { command.env("TING_SYMBOL", json!({"id":ID,"name":"plus_one","kind":"function","file":"definition.rs","start_line":1,"end_line":1,"start_byte":0,"end_byte":DEFINITION.trim_end().len(),"hash":files::hash_bytes(b"old"),"source":DEFINITION.trim_end()}).to_string()); }
        "hash" => answer["files"][1]["hash"] = json!(files::hash_bytes(b"old")),
        "not_caught_up" => answer = json!({"message":"index catching up","completeness":{"complete":false,"reasons":[]}}),
        "not_found" => answer = json!({"candidates":[],"not_found":"symbol disappeared"}),
        "ambiguous" => answer = json!({"candidates":[{"id":ID,"name":"plus_one","kind":"function","file":"definition.rs","start_line":1,"end_line":1,"start_byte":0,"end_byte":40,"hash":files::hash_bytes(DEFINITION.as_bytes())},{"id":"other.rs::plus_one","name":"plus_one","kind":"function","file":"other.rs","start_line":1,"end_line":1,"start_byte":0,"end_byte":40,"hash":files::hash_bytes(DEFINITION.as_bytes())}]}),
        "incomplete" => answer["completeness"] = json!({"complete":false,"reasons":[{"kind":"unresolved","detail":"unknown call"}]}),
        "unverified" | "delete_unverified" | "unverified_outside_walls" => {
            if row == "unverified_outside_walls" {
                let first = "pub fn run() -> i32 { plus_one(2 + 3) }\n";
                fs::write(s.repo.join("caller.rs"), first).unwrap();
                fs::write(s.repo.join("other.rs"), OTHER).unwrap();
                answer["files"][1]["hash"] = json!(files::hash_bytes(first.as_bytes()));
                answer["files"].as_array_mut().unwrap().push(json!({
                    "file":"other.rs","hash":files::hash_bytes(OTHER.as_bytes()),"stale":false
                }));
                answer["call_sites"][1]["file"] = json!("other.rs");
                answer["call_sites"][1]["line"] = json!(1);
                command.env("CODETEAM_ZONE_WALLS", "definition.rs:caller.rs");
            }
            answer["call_sites"][1]["verified"] = json!(false);
            answer["completeness"] = json!({"complete":false,"reasons":[{"kind":"name-only","detail":"name only"}]});
        }
        "walls" => { command.env("CODETEAM_ZONE_WALLS", "definition.rs"); }
        _ => {}
    }
    command.env("TING_INLINE_CHECK", answer.to_string());
    command.args(["--json", "inline", ID]);
    if row == "delete" || row == "delete_unverified" { command.arg("--delete"); }
    if row == "dry" { command.arg("--dry-run"); }
    let out = command.output().unwrap();
    let code = match row {
        "success" | "delete" | "dry" | "unverified" | "unverified_outside_walls" => 0,
        "language" | "unsupported_language" | "not_caught_up" => 3,
        "stale" | "file_stale" | "definition_stale" | "definition_place_hash_stale" | "hash" => 4,
        _ => 1,
    };
    assert_eq!(out.status.code(), Some(code), "{row}: {} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    let outcome = match code { 0 if row == "dry" => "planned", 0 => "written", 3 => "unavailable", 4 => "stale", _ => "refused" };
    assert_eq!(result["outcome"], outcome, "{row}: {result}");
    let reason = result["reason"].as_str().unwrap_or("");
    for token in match row {
        "language" | "unsupported_language" => & ["not supported for go yet"][..],
        "unsupported_symbol" => &["not a function"], "refused" => &["defer"],
        "side_effects" => &["caller.rs line 1 has side effects"], "not_found" => &["symbol disappeared"],
        "incomplete" => &["unresolved"], "walls" => &["caller.rs", "walls"],
        "definition_place_hash_stale" => &["definition.rs: stale hash"], _ => &[],
    } { assert!(reason.contains(token), "{row}: {result}"); }
    if row == "ambiguous" {
        let candidates = result["candidates"].to_string();
        assert!(candidates.contains(ID) && candidates.contains("other.rs::plus_one"), "{result}");
    }
    if row == "unverified" || row == "delete_unverified" {
        assert_eq!(result["unverified"], json!([{"file":"caller.rs","line":2,"column":24}]));
    }
    let expected_caller = match row {
        "success" | "delete" => INLINED,
        "unverified" => PARTIAL,
        "unverified_outside_walls" => {
            assert_eq!(result["unverified"], json!([{"file":"other.rs","line":1,"column":24}]));
            assert_eq!(fs::read_to_string(s.repo.join("other.rs")).unwrap(), OTHER);
            "pub fn run() -> i32 { ((2 + 3) + 1) }\n"
        }
        _ => CALLS,
    };
    assert_eq!(fs::read_to_string(s.repo.join("caller.rs")).unwrap(), expected_caller, "{row}");
    assert_eq!(fs::read_to_string(s.repo.join("definition.rs")).unwrap(), if row == "delete" { "" } else { DEFINITION }, "{row}");
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap_or_default();
    if row == "language" { assert!(!calls.contains("inline-check"), "{calls}"); }
    if matches!(row, "success" | "delete" | "unverified" | "unverified_outside_walls") {
        let changed = fs::read_to_string(s.repo.join("changed.log")).unwrap();
        assert!(changed.contains("caller.rs"), "{changed}");
        if row == "delete" { assert!(changed.contains("definition.rs"), "{changed}"); }
    } else { assert!(!s.repo.join("changed.log").exists(), "{row}"); }
}

macro_rules! inline_rows {
    ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { inline_row($row); })* };
}
inline_rows! {
    inline_success => "success", inline_delete => "delete", inline_dry => "dry",
    inline_language => "language", inline_unsupported_language => "unsupported_language",
    inline_unsupported_symbol => "unsupported_symbol", inline_refused => "refused",
    inline_side_effects => "side_effects", inline_stale => "stale", inline_file_stale => "file_stale",
    inline_definition_stale => "definition_stale", inline_definition_place_hash_stale => "definition_place_hash_stale",
    inline_hash => "hash", inline_not_caught_up => "not_caught_up", inline_not_found => "not_found", inline_ambiguous => "ambiguous",
    inline_incomplete => "incomplete", inline_unverified => "unverified",
    inline_unverified_outside_walls => "unverified_outside_walls",
    inline_delete_unverified => "delete_unverified", inline_walls => "walls",
}

#[test]
fn inline_mcp() {
    let s = Scratch::new();
    let mut command = s.command();
    let answer = setup(&s, &mut command);
    let mut child = command.env("TING_INLINE_CHECK", answer.to_string()).arg("--repo").arg(&s.repo)
        .args(["serve", "--mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}})).unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"xiu_inline","arguments":{"symbol":ID}}})).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let replies: Vec<Value> = std::str::from_utf8(&output.stdout).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let result = &replies.iter().find(|reply| reply["id"] == 2).unwrap()["result"]["structuredContent"];
    assert_eq!(result["outcome"], "written", "{result}");
    assert_eq!(fs::read_to_string(s.repo.join("caller.rs")).unwrap(), INLINED);
}
