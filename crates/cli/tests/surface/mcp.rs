// codechi:test zit
#[cfg(unix)]
use super::edit::{found, BEFORE, NEW, OLD};
use super::support::Scratch;
use serde_json::{json, Value};
use std::io::Write;
use std::process::Stdio;

#[cfg(unix)]
#[test]
fn tools_call_edit() {
    let scratch = Scratch::new();
    std::fs::write(scratch.repo.join("lib.rs"), BEFORE).unwrap();
    let mut command = scratch.command();
    scratch.fake_ting(&mut command, r#"{"parses":true}"#);
    let mut child = command.env("TING_SYMBOL", found())
        .arg("--repo").arg(&scratch.repo).args(["serve", "--mcp"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0", "id":1, "method":"initialize", "params":{"protocolVersion":"2025-06-18", "capabilities":{}, "clientInfo":{"name":"test", "version":"1"}}})).unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0", "method":"notifications/initialized"})).unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0", "id":2, "method":"tools/call", "params":{"name":"xiu_edit", "arguments":{"symbol":"lib.rs::f", "old_source":OLD, "new_source":NEW}}})).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let replies: Vec<serde_json::Value> = std::str::from_utf8(&output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    let answer = &replies.iter().find(|reply| reply["id"] == 2).unwrap()["result"]["structuredContent"];
    assert_eq!(answer["outcome"], "written");
    assert_eq!(answer["files"][0]["path"], "lib.rs");
    assert_eq!(std::fs::read(scratch.repo.join("lib.rs")).unwrap(), b"// before\npub fn f() { 1; }\n\npub fn g() {}\n");
}

#[cfg(unix)]
fn tools_call_refactor(rename: bool) {
    let scratch = Scratch::new();
    let mut command = scratch.command();
    let (name, args, file, expected) = if rename {
        super::rename::setup(&scratch, &mut command);
        ("xiu_rename", serde_json::json!({"symbol":super::rename::ID,"new_name":"Fetch"}), "inside/def.py", "def Fetch():\n    pass\n")
    } else {
        super::delete::setup(&scratch, &mut command);
        ("xiu_delete", serde_json::json!({"symbol":"inside/root.py::root"}), "inside/root.py", "")
    };
    let mut child = command.arg("--repo").arg(&scratch.repo).args(["serve", "--mcp"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}})).unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap();
    writeln!(input, "{}", serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}})).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let replies: Vec<serde_json::Value> = std::str::from_utf8(&output.stdout).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let answer = &replies.iter().find(|reply| reply["id"] == 2).unwrap()["result"]["structuredContent"];
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(std::fs::read_to_string(scratch.repo.join(file)).unwrap(), expected);
}

#[cfg(unix)]
#[test]
fn tools_call_rename() { tools_call_refactor(true); }

#[cfg(unix)]
#[test]
fn tools_call_delete() { tools_call_refactor(false); }

#[test]
fn tools_list_and_call() {
    let scratch = Scratch::new();
    std::fs::write(scratch.repo.join("a.txt"), "old\n").unwrap();
    let mut child = scratch.command()
        .arg("--repo").arg(&scratch.repo).args(["serve", "--mcp"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    write!(input, concat!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{{}},\"clientInfo\":{{\"name\":\"test\",\"version\":\"1\"}}}}}}\n",
        "{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}}\n",
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}}\n",
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"xiu_rename\",\"arguments\":{{\"symbol\":\"lib.rs::f\",\"new_name\":\"g\"}}}}}}\n",
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"xiu_edit_file\",\"arguments\":{{\"path\":\"a.txt\",\"old_string\":\"old\",\"new_string\":\"new\"}}}}}}\n",
        "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{{\"name\":\"xiu_stats\",\"arguments\":{{\"since\":\"1d\"}}}}}}\n"
    )).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = std::str::from_utf8(&output.stdout).unwrap();
    let replies: Vec<_> = text.lines().map(|line| serde_json::from_str::<Value>(line).expect("JSON-RPC reply")).collect();
    assert_eq!(replies.len(), 5, "{text}");
    for (reply, id) in replies.iter().zip([1, 2, 3, 4, 5]) {
        assert_eq!(reply.get("id").expect("id in reply"), &json!(id));
    }
    let tools = replies[1].get("result").expect("result in list reply")
        .get("tools").expect("tools in list result").as_array().expect("tools array");
    let names: Vec<_> = tools.iter().map(|tool| tool.get("name").expect("name in tool").as_str().expect("string name")).collect();
    assert_eq!(names, ["xiu_edit", "xiu_edit_file", "xiu_write", "xiu_rename", "xiu_move", "xiu_inline", "xiu_delete", "xiu_batch", "xiu_undo", "xiu_stats"]);
    for (name, params) in [
        ("xiu_edit", &["symbol", "old_source", "new_source", "base_hash"][..]),
        ("xiu_edit_file", &["path", "old_string", "new_string", "replace_all", "base_hash"][..]),
        ("xiu_write", &["path", "content", "base_hash"][..]),
        ("xiu_rename", &["symbol", "new_name"][..]),
        ("xiu_move", &["symbol", "target_path"][..]),
        ("xiu_inline", &["symbol", "delete"][..]),
        ("xiu_delete", &["symbol", "cascade", "allow_test_callers"][..]),
        ("xiu_stats", &["since"][..]),
    ] {
        let tool = tools.iter().find(|tool| tool.get("name").expect("name in tool") == name).unwrap();
        let schema = tool.get("inputSchema").expect("inputSchema in tool");
        assert_eq!(schema.get("type").expect("type in schema"), &json!("object"));
        let properties = schema.get("properties").expect("properties in schema").as_object().expect("properties object");
        assert_eq!(properties.len(), params.len() + 1, "{name}: {properties:?}");
        for param in params {
            let kind = match *param {
                "delete" | "allow_test_callers" | "replace_all" => json!("boolean"),
                _ => json!("string"),
            };
            let property = properties.get(*param).expect("parameter in properties");
            assert_eq!(property.get("type").expect("type in parameter"), &kind, "{name}: {param}");
        }
        let dry_run = properties.get("dry_run").expect("dry_run in properties");
        assert_eq!(dry_run.get("type").expect("type in dry_run"), &json!("boolean"));
    }
    let result = replies[2].get("result").expect("result in rename reply");
    assert_eq!(result.get("isError").expect("isError in rename result"), &json!(true));
    let rename = result.get("structuredContent").expect("structuredContent in rename result");
    assert_eq!(rename.get("outcome").expect("outcome in rename"), &json!("unavailable"));
    let answer = replies[3].get("result").expect("result in edit reply")
        .get("structuredContent").expect("structuredContent in edit result");
    assert_eq!(answer.get("outcome").expect("outcome in edit"), &json!("written"));
    let files = answer.get("files").expect("files in edit").as_array().expect("files array");
    assert_eq!(files[0].get("new_hash").expect("new_hash in file"), &json!("7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"));
    assert_eq!(std::fs::read(scratch.repo.join("a.txt")).unwrap(), b"new\n");
    let stats = replies[4].get("result").expect("result in stats reply")
        .get("structuredContent").expect("structuredContent in stats result");
    assert!(stats.get("since").expect("since in stats").as_str().expect("string since").ends_with('Z'));
    let total = stats.get("total").expect("total in stats");
    assert_eq!(total.get("calls").expect("calls in total"), &json!(2));
    assert_eq!(total.get("tokens_saved").expect("tokens_saved in total"), &json!(0));
    let repos = stats.get("repos").expect("repos in stats").as_array().expect("repos array");
    assert_eq!(repos.len(), 1);
    assert_eq!(repos[0].get("repo").expect("repo in repo stats"), &json!(scratch.repo.to_string_lossy()));
    assert_eq!(repos[0].get("calls").expect("calls in repo stats"), &json!(2));
    assert_eq!(repos[0].get("tokens_saved").expect("tokens_saved in repo stats"), &json!(0));
    assert_eq!(
        stats.get("estimate").expect("estimate in stats"),
        &json!("characters / 4 of each changed file the agent did not have to read (at most 8 files a call, each once per named session), less the answer's own size")
    );
}
