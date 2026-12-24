// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

const SOURCE: &str = "from math import sqrt\n\n@staticmethod\ndef get():\n    return sqrt(4)\n";
const TARGET: &str = "value = 1\n";
const IMPORTER: &str = "from source import get\nresult = get()\n";
const ID: &str = "source.py::get";

fn answer(s: &Scratch, command: &mut Command, kind: &str, key: &str, value: Value) {
    let dir = s.repo.join("ting-answers");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{kind}-{key}")), value.to_string()).unwrap();
    command.env("TING_DIR", dir);
}

fn setup(s: &Scratch, command: &mut Command) {
    for (file, text) in [("source.py", SOURCE), ("target.py", TARGET), ("consumer.py", IMPORTER)] {
        fs::write(s.repo.join(file), text).unwrap();
    }
    s.fake_ting(command, r#"{"parses":true}"#);
    command.env("TING_CALLS", s.repo.join("calls.log"));
    command.env("TING_SYMBOL", json!({"id":ID,"name":"get","kind":"function","file":"source.py",
        "start_line":4,"end_line":5,"start_byte":37,"end_byte":66,"hash":files::hash_bytes(SOURCE.as_bytes()),"source":"def get():\n    return sqrt(4)\n"}).to_string());
    command.env("TING_REFERENCES", json!({"id":ID,"places":[
        {"file":"source.py","line":4,"col":4,"end_col":7,"kind":"definition","verified":true},
        {"file":"consumer.py","line":1,"col":19,"end_col":22,"kind":"import","verified":true}],
        "files":[{"file":"source.py","hash":files::hash_bytes(SOURCE.as_bytes()),"stale":false},
                 {"file":"consumer.py","hash":files::hash_bytes(IMPORTER.as_bytes()),"stale":false}],
        "completeness":{"complete":true,"reasons":[]}}).to_string());
    for (file, text, module) in [("source.py", SOURCE, "source"), ("target.py", TARGET, "target"), ("consumer.py", IMPORTER, "consumer")] {
        answer(s, command, "module-path", &format!("{file}_python"), json!({"file":file,"hash":files::hash_bytes(text.as_bytes()),"language":"python","module_path":module,"crate":null,"parent":null}));
        let imports = match file {
            "source.py" => json!([{"line":1,"text":"from math import sqrt","names":["sqrt"],"from":"math"}]),
            "consumer.py" => json!([{"line":1,"text":"from source import get","names":["get"],"from":"source"}]),
            _ => json!([]),
        };
        answer(s, command, "imports", file, json!({"file":file,"hash":files::hash_bytes(text.as_bytes()),"imports":imports}));
        let symbols = if file == "source.py" {
            json!([{"id":ID,"name":"get","kind":"function","start_line":4,"end_line":5,"start_byte":37,"end_byte":66}])
        } else { json!([]) };
        answer(s, command, "symbols-in", file, json!({"file":file,"hash":files::hash_bytes(text.as_bytes()),"symbols":symbols}));
    }
}

fn move_row(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    match row {
        "imports_missing" => answer(&s, &mut command, "imports", "consumer.py", json!({"file":"consumer.py","not_found":"consumer disappeared"})),
        "module_missing" => answer(&s, &mut command, "module-path", "target.py_python", json!({"file":"target.py","language":"python","not_found":"target module missing"})),
        "module_stale" => answer(&s, &mut command, "module-path", "target.py_python", json!({"file":"target.py","hash":files::hash_bytes(TARGET.as_bytes()),"language":"python","module_path":"target","crate":null,"parent":null,"files":[{"file":"target.py","hash":"old","stale":true}]})),
        "imports_stale" => answer(&s, &mut command, "imports", "consumer.py", json!({"file":"consumer.py","hash":"old","stale":true})),
        "imports_no_hash" => answer(&s, &mut command, "imports", "consumer.py", json!({"file":"consumer.py","hash":null,"imports":[]})),
        "incomplete" => { command.env("TING_REFERENCES", json!({"id":ID,"places":[],"files":[],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"unknown call"}]}}).to_string()); },
        "not_caught_up" => { command.env("TING_REFERENCES", json!({"message":"index catching up","completeness":{"complete":false,"reasons":[]}}).to_string()); },
        "walls" => { command.env("CODETEAM_ZONE_WALLS", "source.py:target.py"); },
        "target_walls" => { command.env("CODETEAM_ZONE_WALLS", "source.py:consumer.py"); },
        "target_declaration" => {
            let target = "def get():\n    pass\n";
            fs::write(s.repo.join("target.py"), target).unwrap();
            answer(&s, &mut command, "module-path", "target.py_python", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"language":"python","module_path":"target","crate":null,"parent":null}));
            answer(&s, &mut command, "imports", "target.py", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"imports":[]}));
            answer(&s, &mut command, "symbols-in", "target.py", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"symbols":[{"id":"target.py::get","name":"get","kind":"function","start_line":1,"end_line":2,"start_byte":0,"end_byte":19}]}));
        }
        "target_import" => {
            let target = "from other import get\n";
            fs::write(s.repo.join("target.py"), target).unwrap();
            answer(&s, &mut command, "module-path", "target.py_python", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"language":"python","module_path":"target","crate":null,"parent":null}));
            answer(&s, &mut command, "symbols-in", "target.py", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"symbols":[]}));
            answer(&s, &mut command, "imports", "target.py", json!({"file":"target.py","hash":files::hash_bytes(target.as_bytes()),"imports":[{"line":1,"text":"from other import get","names":["get"],"from":"other"}]}));
        }
        _ => {}
    }
    if row != "text" { command.arg("--json"); }
    command.args(["move", ID, if row == "same" { "source.py" } else { "target.py" }]);
    if row == "dry" { command.arg("--dry-run"); }
    let out = command.output().unwrap();
    let code = match row { "write" | "dry" | "text" => 0, "module_stale" | "imports_stale" | "imports_no_hash" => 4, "not_caught_up" => 3, _ => 1 };
    assert_eq!(out.status.code(), Some(code), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    if row == "text" { assert!(text.lines().last().unwrap().starts_with("next: "), "{text}"); }
    else {
        let result: Value = serde_json::from_str(&text).unwrap();
        let outcome = match code { 0 if row == "dry" => "planned", 0 => "written", 3 => "unavailable", 4 => "stale", _ => "refused" };
        assert_eq!(result["outcome"], outcome, "{result}");
        let reason = result["reason"].as_str().unwrap_or("");
        match row {
            "same" => assert!(reason.contains("already the symbol's file"), "{result}"),
            "imports_missing" => assert!(reason.contains("consumer disappeared"), "{result}"),
            "module_missing" => assert!(reason.contains("target module missing"), "{result}"),
            "walls" => assert!(reason.contains("consumer.py") && reason.contains("walls"), "{result}"),
            "target_walls" => assert!(reason.contains("target.py") && reason.contains("walls"), "{result}"),
            "write" | "dry" => {
                let paths: Vec<_> = result["files"].as_array().unwrap().iter().map(|v| v["path"].as_str().unwrap()).collect();
                for path in ["source.py", "target.py", "consumer.py"] { assert!(paths.contains(&path), "{result}"); }
                if row == "write" { assert!(result["batch_id"].as_str().is_some()); }
            }
            _ => {}
        }
    }
    let written = row == "write" || row == "text";
    assert_eq!(fs::read_to_string(s.repo.join("source.py")).unwrap(), if written { "from math import sqrt\n\n" } else { SOURCE });
    let target = match row {
        "target_declaration" => "def get():\n    pass\n",
        "target_import" => "from other import get\n",
        _ if written => "from math import sqrt\nvalue = 1\n\n@staticmethod\ndef get():\n    return sqrt(4)\n",
        _ => TARGET,
    };
    assert_eq!(fs::read_to_string(s.repo.join("target.py")).unwrap(), target);
    assert_eq!(fs::read_to_string(s.repo.join("consumer.py")).unwrap(), if written { "from target import get\nresult = get()\n" } else { IMPORTER });
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap();
    let changed: Vec<_> = calls.lines().filter(|line| line.starts_with("changed ")).collect();
    assert_eq!(changed.len(), usize::from(written), "{calls}");
    if written { for path in ["source.py", "target.py", "consumer.py"] { assert!(changed[0].contains(path), "{calls}"); } }
}

macro_rules! move_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { move_row($row); })* }; }
move_rows! {
    move_python_existing => "write", move_dry_run => "dry", move_text => "text", move_same_file => "same",
    move_target_declaration => "target_declaration", move_target_import => "target_import",
    move_imports_missing => "imports_missing", move_module_missing => "module_missing",
    move_module_stale => "module_stale", move_imports_stale => "imports_stale", move_imports_no_hash => "imports_no_hash",
    move_incomplete => "incomplete", move_not_caught_up => "not_caught_up", move_importer_walls => "walls", move_target_walls => "target_walls",
}

#[test]
fn move_outside_path_before_resolution() {
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    let out = command.args(["--json", "move", ID, "../outside.rs"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(result["reason"].as_str().unwrap().contains("`../outside.rs` leads out"), "{result}");
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap_or_default();
    assert!(!calls.lines().any(|line| line.starts_with("symbol ") || line.starts_with("module-path ")), "{calls}");
}

#[test]
fn move_mcp() {
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    let mut child = command.arg("--repo").arg(&s.repo).args(["serve", "--mcp"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}})).unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap();
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"xiu_move","arguments":{"symbol":ID,"target_path":"target.py"}}})).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let replies: Vec<Value> = std::str::from_utf8(&output.stdout).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let answer = &replies.iter().find(|reply| reply["id"] == 2).unwrap()["result"]["structuredContent"];
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(fs::read_to_string(s.repo.join("consumer.py")).unwrap(), "from target import get\nresult = get()\n");
}

mod move_followup {
use super::*;

fn move_python_more(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    let source = match row {
        "dependency" => "def helper():\n    return 1\n\ndef get():\n    return helper()\n",
        "relative" => "from .math import sqrt\n\ndef get():\n    return sqrt(4)\n",
        _ => SOURCE,
    };
    let consumer = if row == "path" { "import source\nresult = source.get()\n" } else { IMPORTER };
    fs::write(s.repo.join("source.py"), source).unwrap();
    fs::write(s.repo.join("consumer.py"), consumer).unwrap();
    let start = source.find("def get()").unwrap();
    let start_line = source[..start].bytes().filter(|b| *b == b'\n').count() + 1;
    let source_hash = files::hash_bytes(source.as_bytes());
    let consumer_hash = files::hash_bytes(consumer.as_bytes());
    let symbol = json!({"id":ID,"name":"get","kind":"function","start_line":start_line,"end_line":start_line+1,"start_byte":start,"end_byte":source.trim_end_matches('\n').len()});
    let mut found = symbol.clone();
    found["file"] = json!("source.py"); found["hash"] = json!(source_hash); found["source"] = json!(&source[start..]);
    command.env("TING_SYMBOL", found.to_string());
    let mut symbols = vec![symbol];
    if row == "dependency" { symbols.push(json!({"id":"source.py::helper","name":"helper","kind":"function","start_line":1,"end_line":2,"start_byte":0,"end_byte":26})); }
    answer(&s, &mut command, "symbols-in", "source.py", json!({"file":"source.py","hash":source_hash,"symbols":symbols}));
    answer(&s, &mut command, "module-path", "source.py_python", json!({"file":"source.py","hash":source_hash,"language":"python","module_path":"source","crate":null,"parent":null}));
    let imports = match row {
        "dependency" => json!([]),
        "relative" => json!([{"line":1,"text":"from .math import sqrt","names":["sqrt"],"from":".math"}]),
        _ => json!([{"line":1,"text":"from math import sqrt","names":["sqrt"],"from":"math"}]),
    };
    answer(&s, &mut command, "imports", "source.py", json!({"file":"source.py","hash":source_hash,"imports":imports}));
    answer(&s, &mut command, "module-path", "consumer.py_python", json!({"file":"consumer.py","hash":consumer_hash,"language":"python","module_path":"consumer","crate":null,"parent":null}));
    let consumer_imports = if row == "path" { json!([{"line":1,"text":"import source","names":["source"],"from":null}]) } else { json!([{"line":1,"text":"from source import get","names":["get"],"from":"source"}]) };
    answer(&s, &mut command, "imports", "consumer.py", json!({"file":"consumer.py","hash":consumer_hash,"imports":consumer_imports}));
    let mut places = vec![json!({"file":"source.py","line":start_line,"col":4,"end_col":7,"kind":"definition","verified":true}),
        if row == "path" { json!({"file":"consumer.py","line":2,"col":16,"end_col":19,"kind":"use","verified":true}) }
        else { json!({"file":"consumer.py","line":1,"col":19,"end_col":22,"kind":"import","verified":true}) }];
    let mut refs_files = vec![json!({"file":"source.py","hash":source_hash,"stale":false}), json!({"file":"consumer.py","hash":consumer_hash,"stale":false})];
    let completeness = if row == "name_only" {
        fs::write(s.repo.join("unverified.py"), "get()\n").unwrap();
        places.push(json!({"file":"unverified.py","line":1,"col":0,"end_col":3,"kind":"use","verified":false}));
        refs_files.push(json!({"file":"unverified.py","hash":files::hash_bytes(b"get()\n"),"stale":false}));
        json!({"complete":false,"reasons":[{"kind":"name-only","detail":"one name-only edge"}]})
    } else { json!({"complete":true,"reasons":[]}) };
    command.env("TING_REFERENCES", json!({"id":ID,"places":places,"files":refs_files,"completeness":completeness}).to_string());
    let target = if row == "new_package" {
        fs::create_dir_all(s.repo.join("pkg")).unwrap(); fs::create_dir_all(s.repo.join("sibling")).unwrap();
        fs::write(s.repo.join("sibling/__init__.py"), "").unwrap();
        answer(&s, &mut command, "module-path", "pkg_target.py_python", json!({"file":"pkg/target.py","hash":null,"language":"python","module_path":"pkg.target","crate":null,"parent":null}));
        "pkg/target.py"
    } else { "target.py" };
    if row == "ambiguous" { command.env("TING_SYMBOL", json!({"candidates":[{"id":ID,"name":"get","kind":"function","file":"source.py","start_line":4,"end_line":5,"start_byte":37,"end_byte":66,"hash":source_hash},{"id":"other.py::get","name":"get","kind":"function","file":"other.py","start_line":1,"end_line":2,"start_byte":0,"end_byte":19,"hash":"other"}]}).to_string()); }
    let out = command.args(["--json", "move", ID, target]).output().unwrap();
    let success = row == "new_package" || row == "name_only";
    assert_eq!(out.status.code(), Some(if success { 0 } else { 1 }), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["outcome"], if success { "written" } else { "refused" }, "{result}");
    if row == "name_only" {
        assert_eq!(result["unverified"], json!([{"file":"unverified.py","line":1,"column":0}]));
        assert_eq!(fs::read_to_string(s.repo.join("unverified.py")).unwrap(), "get()\n");
        assert_eq!(fs::read_to_string(s.repo.join("source.py")).unwrap(), "from math import sqrt\n\n");
        assert_eq!(fs::read_to_string(s.repo.join("consumer.py")).unwrap(), "from target import get\nresult = get()\n");
        assert_eq!(fs::read_to_string(s.repo.join("target.py")).unwrap(), "from math import sqrt\nvalue = 1\n\n@staticmethod\ndef get():\n    return sqrt(4)\n");
    }
    if row == "path" { let reason = result["reason"].as_str().unwrap(); assert!(reason.contains("consumer.py:2") && reason.contains("qualified use"), "{result}"); }
    if row == "dependency" || row == "relative" {
        let reason = result["reason"].as_str().unwrap();
        let token = if row == "dependency" { "moved text uses helper" } else { "relative import" };
        assert!(reason.contains("source.py") && reason.contains(token), "{result}");
    }
    if row == "ambiguous" { assert_eq!(result["candidates"][0]["id"], ID); assert_eq!(result["candidates"][1]["id"], "other.py::get"); }
    if row == "new_package" {
        assert_eq!(fs::read_to_string(s.repo.join(target)).unwrap(), "from math import sqrt\n\n@staticmethod\ndef get():\n    return sqrt(4)\n");
        assert_eq!(fs::read(s.repo.join("pkg/__init__.py")).unwrap(), b"");
        assert_eq!(fs::read_to_string(s.repo.join("consumer.py")).unwrap(), "from pkg.target import get\nresult = get()\n");
    }
    if !success {
        assert_eq!(fs::read_to_string(s.repo.join("source.py")).unwrap(), source);
        assert_eq!(fs::read_to_string(s.repo.join("consumer.py")).unwrap(), consumer);
        assert_eq!(fs::read_to_string(s.repo.join("target.py")).unwrap(), TARGET);
    }
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap();
    let changed: Vec<_> = calls.lines().filter(|line| line.starts_with("changed ")).collect();
    assert_eq!(changed.len(), usize::from(success), "{calls}");
    if row == "new_package" { for path in ["source.py", "consumer.py", "pkg/target.py", "pkg/__init__.py"] { assert!(changed[0].contains(path), "{calls}"); } }
}

macro_rules! move_more_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { move_python_more($row); })* }; }
move_more_rows! {
    move_verified_path => "path", move_source_dependency => "dependency", move_relative_header => "relative",
    move_name_only => "name_only", move_python_new_package => "new_package", move_ambiguous => "ambiguous",
}

fn move_rust_row(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_CALLS", s.repo.join("calls.log"));
    fs::create_dir_all(s.repo.join("src")).unwrap();
    let source = match row {
        "comment" => "use std::cmp::max;\n\n#[a] /* c */ pub fn f() -> i32 { max(1, 2) }\n",
        "private" => "use std::cmp::max;\n\nfn get() -> i32 { max(1, 2) }\n",
        "relative" => "use super::helper;\n\npub fn get() -> i32 { helper() }\n",
        _ => "use std::cmp::max;\n\npub fn get() -> i32 { max(1, 2) }\n",
    };
    let parent = if row == "clash" { "pub mod source;\npub mod consumer;\nmod target;\n" } else { "pub mod source;\npub mod consumer;\n" };
    let name = if row == "comment" { "f" } else { "get" };
    let importer = if row == "comment" { "use crate::source::f;\n\npub fn value() -> i32 { f() }\n" }
        else if row == "glob" { "use crate::source::*;\n\npub fn value() -> i32 { get() }\n" } else { "use crate::source::get;\n\npub fn value() -> i32 { get() }\n" };
    for (file, text) in [("src/source.rs", source), ("src/lib.rs", parent), ("src/consumer.rs", importer)] { fs::write(s.repo.join(file), text).unwrap(); }
    let id = if row == "comment" { "src/source.rs::f" } else { "src/source.rs::get" };
    let col = source.lines().nth(2).unwrap().find(&format!("{name}()")).unwrap();
    let start = source.find(if row == "private" { "fn get" } else { "pub fn " }).unwrap();
    let source_hash = files::hash_bytes(source.as_bytes());
    let importer_hash = files::hash_bytes(importer.as_bytes());
    command.env("TING_SYMBOL", json!({"id":id,"name":name,"kind":"function","file":"src/source.rs","start_line":3,"end_line":3,"start_byte":start,"end_byte":source.trim_end_matches('\n').len(),"hash":source_hash,"source":&source[start..]}).to_string());
    command.env("TING_REFERENCES", json!({"id":id,"places":[{"file":"src/source.rs","line":3,"col":col,"end_col":col + name.len(),"kind":"definition","verified":true},
        {"file":"src/consumer.rs","line":3,"col":24,"end_col":24 + name.len(),"kind":"use","verified":true}],"files":[{"file":"src/source.rs","hash":source_hash,"stale":false},{"file":"src/consumer.rs","hash":importer_hash,"stale":false}],"completeness":{"complete":true,"reasons":[]}}).to_string());
    for (file, hash, module, parent_path) in [
        ("src/source.rs", Some(source_hash.as_str()), "crate::source", Some("src/lib.rs")),
        ("src/consumer.rs", Some(importer_hash.as_str()), "crate::consumer", Some("src/lib.rs")),
        ("src/target.rs", None, "crate::target", Some("src/lib.rs")),
    ] {
        answer(&s, &mut command, "module-path", &format!("{}_rust", file.replace('/', "_")), json!({"file":file,"hash":hash,"language":"rust","module_path":module,"crate":"sample","parent":parent_path}));
    }
    answer(&s, &mut command, "symbols-in", "src_source.rs", json!({"file":"src/source.rs","hash":source_hash,"symbols":[{"id":id,"name":name,"kind":"function","start_line":3,"end_line":3,"start_byte":start,"end_byte":source.trim_end_matches('\n').len()}]}));
    let source_import = if row == "relative" { json!({"line":1,"text":"use super::helper;","names":["helper"],"from":"super"}) } else { json!({"line":1,"text":"use std::cmp::max;","names":["max"],"from":"std::cmp"}) };
    answer(&s, &mut command, "imports", "src_source.rs", json!({"file":"src/source.rs","hash":source_hash,"imports":[source_import]}));
    let import_line = importer.lines().next().unwrap();
    answer(&s, &mut command, "imports", "src_consumer.rs", json!({"file":"src/consumer.rs","hash":importer_hash,"imports":[{"line":1,"text":import_line,"names":if row == "glob" { vec!["*"] } else { vec![name] },"from":"crate::source"}]}));
    if row == "group" {
        let target = "use std::cmp::{max, min};\n";
        let hash = files::hash_bytes(target.as_bytes());
        fs::write(s.repo.join("src/target.rs"), target).unwrap();
        answer(&s, &mut command, "module-path", "src_target.rs_rust", json!({"file":"src/target.rs","hash":hash,
            "language":"rust","module_path":"crate::target","crate":"sample","parent":"src/lib.rs"}));
        answer(&s, &mut command, "imports", "src_target.rs", json!({"file":"src/target.rs","hash":hash,
            "imports":[{"line":1,"text":"use std::cmp::{max, min};","names":["max","min"],"from":"std::cmp"}]}));
        answer(&s, &mut command, "symbols-in", "src_target.rs", json!({"file":"src/target.rs","hash":hash,"symbols":[]}));
    }
    let out = command.args(["--json", "move", id, "src/target.rs"]).output().unwrap();
    let written = matches!(row, "new" | "group" | "comment");
    assert_eq!(out.status.code(), Some(if written { 0 } else { 1 }), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["outcome"], if written { "written" } else { "refused" }, "{result}");
    if row == "glob" { let reason = result["reason"].as_str().unwrap(); assert!(reason.contains("src/consumer.rs") && reason.contains("line 1: a glob import cannot be rewritten safely; nothing was changed"), "{result}"); }
    if row == "clash" { let reason = result["reason"].as_str().unwrap(); assert!(reason.contains("src/lib.rs") && reason.contains("line 3: the parent module already declares mod target; nothing was changed"), "{result}"); }
    if row == "private" {
        let reason = result["reason"].as_str().unwrap();
        assert!(reason.contains("src/consumer.rs") && reason.contains("move would hide get"), "{result}");
    }
    if row == "relative" { let reason = result["reason"].as_str().unwrap(); assert!(reason.contains("src/source.rs:1") && reason.contains("relative import"), "{result}"); }
    if written {
        let target = fs::read_to_string(s.repo.join("src/target.rs")).unwrap();
        if row == "group" {
            assert_eq!(target, "use std::cmp::{max, min};\n\npub fn get() -> i32 { max(1, 2) }\n");
            assert_eq!(fs::read_to_string(s.repo.join("src/lib.rs")).unwrap(), parent);
        } else {
            assert_eq!(target, if row == "comment" { "use std::cmp::max;\n\n#[a] /* c */ pub fn f() -> i32 { max(1, 2) }\n" } else { "use std::cmp::max;\n\npub fn get() -> i32 { max(1, 2) }\n" });
            assert_eq!(fs::read_to_string(s.repo.join("src/lib.rs")).unwrap(), "pub mod source;\npub mod consumer;\npub(crate) mod target;\n");
        }
        assert_eq!(fs::read_to_string(s.repo.join("src/consumer.rs")).unwrap(), format!("use crate::target::{name};\n\npub fn value() -> i32 {{ {name}() }}\n"));
        assert_eq!(fs::read_to_string(s.repo.join("src/source.rs")).unwrap(), "use std::cmp::max;\n\n");
        assert!(result["batch_id"].as_str().is_some());
    } else {
        assert!(!s.repo.join("src/target.rs").exists());
        for (file, text) in [("src/source.rs", source), ("src/lib.rs", parent), ("src/consumer.rs", importer)] { assert_eq!(fs::read_to_string(s.repo.join(file)).unwrap(), text); }
    }
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap();
    let changed: Vec<_> = calls.lines().filter(|line| line.starts_with("changed ")).collect();
    assert_eq!(changed.len(), usize::from(written), "{calls}");
    if written {
        for path in ["src/source.rs", "src/consumer.rs", "src/target.rs"] { assert!(changed[0].contains(path), "{calls}"); }
        assert_eq!(changed[0].contains("src/lib.rs"), matches!(row, "new" | "comment"), "{calls}");
    }
}

macro_rules! move_rust_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { move_rust_row($row); })* }; }
move_rust_rows! { move_rust_comment_before_start => "comment", move_existing_group_import => "group", move_rust_new_target => "new", move_rust_private => "private", move_rust_relative_header => "relative", move_import_refusal_glob => "glob", move_target_refusal_mod_clash => "clash" }

#[test]
fn move_go_unsupported() {
    let s = Scratch::new();
    let mut command = s.command();
    let source = "package sample\nfunc Get() int { return 1 }\n";
    fs::write(s.repo.join("source.go"), source).unwrap();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_CALLS", s.repo.join("calls.log"));
    command.env("TING_SYMBOL", json!({"id":"source.go::Get","name":"Get","kind":"function","file":"source.go","start_line":2,"end_line":2,"start_byte":15,"end_byte":source.trim_end_matches('\n').len(),"hash":files::hash_bytes(source.as_bytes()),"source":"func Get() int { return 1 }\n"}).to_string());
    command.env("TING_REFERENCES", json!({"id":"source.go::Get","places":[{"file":"source.go","line":2,"col":5,"end_col":8,"kind":"definition","verified":true}],"files":[{"file":"source.go","hash":files::hash_bytes(source.as_bytes()),"stale":false}],"completeness":{"complete":true,"reasons":[]}}).to_string());
    command.env("TING_MODULE_PATH", r#"{"unsupported":"not supported for go yet"}"#);
    let out = command.args(["--json", "move", "source.go::Get", "target.go"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["outcome"], "unavailable");
    assert!(result["reason"].as_str().unwrap().contains("not supported for go yet"), "{result}");
    assert_eq!(fs::read_to_string(s.repo.join("source.go")).unwrap(), source);
    assert!(!s.repo.join("target.go").exists());
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap();
    assert!(!calls.lines().any(|line| line.starts_with("changed ")), "{calls}");
}
}
