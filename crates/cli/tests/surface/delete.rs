// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const ROOT: &str = "inside/root.py::root";
const MID: &str = "inside/mid.py::mid";
const SHARED_MID: &str = "inside/root.py::mid";
const MID_SOURCE: &str = "def mid():\n    pass\n";
const LEAF: &str = "outside/leaf.py::leaf";

pub(super) fn setup(s: &Scratch, command: &mut std::process::Command) {
    setup_row(s, command, "off");
}

fn prefix(row: &str, name: &str) -> (&'static str, usize) {
    match (row, name) {
        ("run" | "run_shared", "root") => ("@deco\n", 2),
        ("parted" | "dry_parted", "mid") => ("@deco\n\n", 3),
        _ => ("", 1),
    }
}

pub(super) fn setup_answers(s: &Scratch, command: &mut std::process::Command, root: &str, orphaned: Value) -> std::path::PathBuf {
    let answers = s.repo.join("answers");
    fs::create_dir_all(&answers).unwrap();
    s.fake_ting(command, r#"{"parses":true}"#);
    command.env("TING_DIR", &answers);
    command.env("TING_REACHABLE", json!({"id":root,"reached":false,"by":[],"from_outside":false,"files":[],"completeness":{"complete":true}}).to_string());
    command.env("TING_ORPHANED_BY", json!({"ids":[root],"orphaned":orphaned,"files":[],"completeness":{"complete":true}}).to_string());
    answers
}

fn setup_row(s: &Scratch, command: &mut std::process::Command, row: &str) {
    fs::create_dir_all(s.repo.join("outside")).unwrap();
    let (id, file, mid) = match row {
        "dry" => (SHARED_MID, "inside/root.py", 3),
        "run_shared" => (SHARED_MID, "inside/root.py", 4),
        _ => (MID, "inside/mid.py", prefix(row, "mid").1),
    };
    fs::create_dir_all(s.repo.join("inside")).unwrap();
    let answers = setup_answers(s, command, ROOT, json!([
        {"id":id,"name":"mid","kind":"function","file":file,"start_line":mid,"end_line":mid+1},
        {"id":LEAF,"name":"leaf","kind":"function","file":"outside/leaf.py","start_line":1,"end_line":2}]));
    command.env("TING_CHANGED", s.repo.join("changed.log"));
    for (file, name, id) in [("inside/root.py", "root", ROOT), ("inside/mid.py", "mid", MID), ("outside/leaf.py", "leaf", LEAF)] {
        let source = format!("def {name}():\n    pass\n");
        let (before, start) = prefix(row, name);
        let mut content = format!("{before}{source}");
        let end_byte = before.len() + source.trim_end_matches('\n').len();
        if id == ROOT && matches!(row, "dry" | "run_shared") {
            let start_byte = content.len();
            content.push_str(MID_SOURCE);
            let symbol = json!({"id":SHARED_MID,"name":"mid","kind":"function","file":file,
                "start_line":mid,"end_line":mid+1,"start_byte":start_byte,"end_byte":content.trim_end_matches('\n').len(),
                "hash":files::hash_bytes(content.as_bytes()),"source":MID_SOURCE});
            fs::write(answers.join("symbol-inside_root.py__mid"), symbol.to_string()).unwrap();
        }
        fs::write(s.repo.join(file), &content).unwrap();
        let symbol = json!({"id":id,"name":name,"kind":"function","file":file,"start_line":start,"end_line":start+1,
            "start_byte":before.len(),"end_byte":end_byte,"hash":files::hash_bytes(content.as_bytes()),"source":source});
        fs::write(answers.join(format!("symbol-{}", id.replace(['/', ':'], "_"))), symbol.to_string()).unwrap();
    }
}

#[test]
fn delete_other_language() {
    const ID: &str = "inside/root.js::root";
    const FILE: &str = "inside/root.js";
    const SOURCE: &str = "function root() {}\n";
    for (row, before, code, outcome) in [
        ("doc", "/// doc\n", 0, "written"),
        ("decorator", "@deco\n", 1, "refused"),
        ("hash_attribute", "#[attr]\n", 1, "refused"),
        ("bracket_attribute", "[attr]\n", 1, "refused"),
    ] {
        let s = Scratch::new();
        let mut command = s.command();
        fs::create_dir_all(s.repo.join("inside")).unwrap();
        let answers = setup_answers(&s, &mut command, ID, json!([]));
        command.env("TING_CHANGED", s.repo.join("changed.log"));
        let content = format!("{before}{SOURCE}");
        fs::write(s.repo.join(FILE), &content).unwrap();
        let symbol = json!({"id":ID,"name":"root","kind":"function","file":FILE,"start_line":2,"end_line":2,
            "start_byte":before.len(),"end_byte":content.len(),"hash":files::hash_bytes(content.as_bytes()),"source":SOURCE});
        fs::write(answers.join(format!("symbol-{}", ID.replace(['/', ':'], "_"))), symbol.to_string()).unwrap();
        let out = command.args(["--json", "delete", ID]).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{row}: {out:?}");
        let answer: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert_eq!(answer["outcome"], outcome, "{row}: {answer}");
        let after = fs::read_to_string(s.repo.join(FILE)).expect(row);
        if code == 0 {
            assert_eq!(answer["removed"], json!([ID]), "{row}");
            assert_eq!(after, "/// doc\n", "{row}");
        } else {
            assert!(answer["reason"].as_str().is_some_and(|r| r.contains("inside/root.js:1:")), "{row}: {answer}");
            assert_eq!(after, content, "{row}");
        }
    }
}

fn reached(id: Option<&str>, kind: &str) -> String {
    json!({"id":ROOT,"reached":true,"by":[{"id":id,"file":"caller.py","line":7,"kind":kind}],"from_outside":false,"files":[],"completeness":{"complete":true}}).to_string()
}

fn name_only(command: &mut std::process::Command, id: &str) -> String {
    let status = json!({"complete":false,"reasons":[{"kind":"name-only","detail":"uses.py"}]});
    command.env("TING_REFERENCES", json!({"id":id,"files":[],"completeness":status,
        "places":[{"file":"uses.py","line":3,"col":4,"end_col":8,"kind":"use","verified":false}]}).to_string());
    json!({"id":id,"reached":false,"by":[],"from_outside":false,"files":[],"completeness":status}).to_string()
}

fn stop_at_mid(s: &Scratch, command: &mut std::process::Command, row: &str) -> Option<&'static str> {
    let (reach, expected) = match row {
        "stopped" | "dry_stopped" => (reached(Some("caller.py::caller"), "call"), "caller.py::caller at caller.py:7"),
        "dry_test_only" => (reached(Some("caller.py::test_mid"), "test"), "caller.py::test_mid"),
        "dry_nested" => (reached(Some("inside/root.py::root.inner"), "call"), "inside/root.py::root.inner"),
        "dry_from_outside" => (json!({"id":MID,"reached":true,"by":[],"from_outside":true,"files":[],
            "completeness":{"complete":true}}).to_string(), "outside this repository"),
        "name_only_stopped" | "dry_name_only" => (name_only(command, MID), "a name-only use at uses.py:3"),
        _ => return None,
    };
    fs::write(s.repo.join("answers").join(format!("reachable-{}", MID.replace(['/', ':'], "_"))), reach).unwrap();
    Some(expected)
}

fn check_stop(answer: &Value, expected: &str) {
    assert_eq!(answer["removed"], json!([ROOT]));
    let reason = answer["reason"].as_str().unwrap();
    assert!(reason.starts_with(&format!("the cascade stopped at {MID}")));
    assert!(reason.contains(expected), "{reason}");
}

fn delete_row(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    setup_row(&s, &mut command, row);
    let stop = stop_at_mid(&s, &mut command, row);
    let kept = (row == "kept").then(|| {
        command.env("CODETEAM_ZONE_WALLS", "inside:outside");
        super::rename::pending_overlap(&s, "inside/mid.py")
    });
    match row {
        "call" => { command.env("TING_REACHABLE", reached(Some("caller.py::caller"), "call")); }
        "tests" | "allow_tests" => { command.env("TING_REACHABLE", reached(Some("caller.py::test_root"), "test")); }
        "file_use" => { command.env("TING_REACHABLE", reached(None, "reference")); }
        "incomplete" => { command.env("TING_REACHABLE", json!({"id":ROOT,"reached":false,"by":[],"from_outside":false,"files":[],"completeness":{"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic calls"}]}}).to_string()); }
        "name_only" => {
            let reach = name_only(&mut command, ROOT);
            command.env("TING_REACHABLE", reach);
        }
        "walls" => { command.env("CODETEAM_ZONE_WALLS", "inside"); }
        _ => {}
    }
    command.args(["--json", "delete", ROOT]);
    if row == "preview" { command.args(["--cascade", "preview"]); }
    let full_cascade = matches!(row, "apply" | "run_shared");
    if full_cascade || matches!(row, "walls" | "kept" | "parted") || stop.is_some() { command.args(["--cascade", "apply"]); }
    if row == "allow_tests" || row == "file_use" { command.arg("--allow-test-callers"); }
    let out = command.output().unwrap();
    let success = full_cascade || matches!(row, "off" | "run" | "allow_tests") || stop.is_some();
    let written = success || row == "parted";
    let code = if success || row == "preview" { 0 } else { 1 };
    assert_eq!(out.status.code(), Some(code), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], if code == 1 { "refused" } else if row == "preview" { "planned" } else { "written" });
    match row {
        "parted" => check_parted(&answer),
        "run_shared" => assert_eq!(answer["removed"], json!([ROOT, SHARED_MID, LEAF])),
        "off" | "run" | "allow_tests" => assert_eq!(answer["removed"], json!([ROOT])),
        "preview" => assert_eq!(answer["chain"], json!([ROOT, MID, LEAF])),
        "apply" => assert_eq!(answer["removed"], json!([ROOT, MID, LEAF])),
        "name_only" => {
            assert!(answer.get("removed").is_none(), "{row}: {answer}");
            assert!(answer["reason"].as_str().unwrap().contains("a name-only use at uses.py:3"));
        }
        "call" => assert!(answer["reason"].as_str().unwrap().contains("caller.py::caller at caller.py:7")),
        "tests" => assert!(answer["reason"].as_str().unwrap().contains("caller.py::test_root")),
        "file_use" => assert!(answer["reason"].as_str().unwrap().contains("caller.py:7")),
        "kept" => {
            let reason = answer["reason"].as_str().unwrap();
            assert!(reason.contains(&kept.unwrap()) && reason.contains("inside/mid.py"), "{answer}");
            assert_eq!(answer["kept"][0]["paths"], json!(["held.txt"]));
        }
        "walls" => {
            let reason = answer["reason"].as_str().unwrap();
            assert!(reason.contains("outside/leaf.py") && reason.contains("walls"), "{reason}");
        },
        "incomplete" => { let reason = answer["reason"].as_str().unwrap(); assert!(reason.contains("dynamic") && reason.contains("dynamic calls")); }
        _ => {}
    }
    if let Some(expected) = stop { check_stop(&answer, expected); }
    if matches!(row, "name_only" | "name_only_stopped") {
        assert_eq!(answer["unverified"], json!([{"file":"uses.py","line":3,"column":4}]));
    }
    for (file, name, removed) in [("inside/root.py", "root", written), ("inside/mid.py", "mid", row == "apply"), ("outside/leaf.py", "leaf", full_cascade)] {
        assert_eq!(fs::read_to_string(s.repo.join(file)).unwrap(), if removed { String::new() } else { format!("{}def {name}():\n    pass\n", prefix(row, name).0) });
    }
    if written {
        let calls = fs::read_to_string(s.repo.join("changed.log")).unwrap();
        let lines: Vec<_> = calls.lines().collect();
        let paths = match row {
            "apply" => vec!["inside/root.py", "inside/mid.py", "outside/leaf.py"],
            "run_shared" => vec!["inside/root.py", "inside/root.py", "outside/leaf.py"],
            _ => vec!["inside/root.py"],
        };
        assert_eq!(lines.len(), paths.len());
        for (line, path) in lines.iter().zip(paths) { assert!(line.contains(path), "{line}"); }
    }
}

fn check_parted(answer: &Value) {
    assert_eq!(answer["removed"], json!([ROOT]));
    assert!(answer["reason"].as_str().unwrap().contains("inside/mid.py:1:"), "{answer}");
}

fn delete_dry_row(row: &str) {
    const ROOT_SOURCE: &str = "def root():\n    pass\n";
    let s = Scratch::new();
    let mut command = s.command();
    setup_row(&s, &mut command, row);
    let stop = stop_at_mid(&s, &mut command, row);
    let answers = s.repo.join("answers");
    let root_content = if row == "dry" { format!("{ROOT_SOURCE}{MID_SOURCE}") } else { ROOT_SOURCE.to_string() };
    if row == "dry" {
        fs::write(answers.join(format!("reachable-{}", SHARED_MID.replace(['/', ':'], "_"))), reached(Some(ROOT), "call")).unwrap();
    }
    if row == "dry_walls" { command.env("CODETEAM_ZONE_WALLS", "inside"); }
    let kept = (row == "dry_kept").then(|| {
        command.env("CODETEAM_ZONE_WALLS", "inside:outside");
        super::rename::pending_overlap(&s, "inside/mid.py")
    });
    if row == "dry_stale" {
        command.env("TING_ORPHANED_BY", json!({"ids":[ROOT],"orphaned":[
            {"id":MID,"name":"mid","kind":"function","file":"inside/mid.py","start_line":1,"end_line":2},
            {"id":LEAF,"name":"leaf","kind":"function","file":"outside/leaf.py","start_line":1,"end_line":2}],
            "files":[{"file":"inside/mid.py","hash":files::hash_bytes(MID_SOURCE.as_bytes()),"stale":true}],
            "completeness":{"complete":true}}).to_string());
    }
    if row == "dry_parse" {
        command.env("TING_ANSWER", json!({"parses":false,"errors":[{"line":1,"col":0,"message":"syntax error"}]}).to_string());
    }
    let batch_record = kept.as_ref().map(|id| s.repo.join(format!(".xiu/batches/{id}.json")));
    let record_before = batch_record.as_ref().map(|path| fs::read(path).unwrap());
    let out = command.args(["--json", "delete", ROOT, "--cascade", "apply", "--dry-run"]).output().unwrap();
    let mid_content = format!("{}{MID_SOURCE}", prefix(row, "mid").0);
    for (file, content) in [("inside/root.py", root_content.as_str()), ("inside/mid.py", mid_content.as_str()), ("outside/leaf.py", "def leaf():\n    pass\n")] {
        assert_eq!(fs::read_to_string(s.repo.join(file)).unwrap(), content);
    }
    assert!(!s.repo.join("changed.log").exists());
    let batches = s.repo.join(".xiu/batches");
    if let Some(path) = batch_record {
        assert_eq!(fs::read(path).unwrap(), record_before.unwrap());
        assert_eq!(fs::read_dir(batches).unwrap().count(), 1);
    } else {
        assert!(!batches.exists() || fs::read_dir(batches).unwrap().next().is_none());
    }
    let (code, outcome) = match row {
        "dry_stale" => (4, "stale"),
        _ if row == "dry" || stop.is_some() => (0, "planned"),
        _ => (1, "refused"),
    };
    assert_eq!(out.status.code(), Some(code), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], outcome);
    if let Some(expected) = stop {
        check_stop(&answer, expected);
        if row == "dry_name_only" {
            assert_eq!(answer["unverified"], json!([{"file":"uses.py","line":3,"column":4}]));
        }
        return;
    }
    match row {
        "dry" => {
            assert_eq!(answer["chain"], json!([ROOT, SHARED_MID, LEAF]));
            assert_eq!(answer["removed"], json!([ROOT, SHARED_MID, LEAF]));
            assert_eq!(answer["files"].as_array().unwrap().len(), 3);
            assert_eq!(answer["files"][0]["path"], "inside/root.py");
            assert_eq!(answer["files"][0]["old_hash"], files::hash_bytes(root_content.as_bytes()));
            assert_eq!(answer["files"][1]["path"], "inside/root.py");
            assert_eq!(answer["files"][1]["old_hash"], files::hash_bytes(MID_SOURCE.as_bytes()));
            assert_eq!(answer["files"][1]["new_hash"], files::hash_bytes(b""));
            assert_eq!(answer["files"][2]["path"], "outside/leaf.py");
            assert!(answer["batch_id"].as_str().is_some_and(|id| !id.is_empty()));
            assert!(!answer["next"].as_str().unwrap().contains("ting catch-up"));
            fs::remove_file(answers.join(format!("reachable-{}", SHARED_MID.replace(['/', ':'], "_")))).unwrap();
            let mut real = s.command();
            real.envs(command.get_envs().filter_map(|(key, value)| value.map(|value| (key, value))));
            let real = real.args(["--json", "delete", ROOT, "--cascade", "apply"]).output().unwrap();
            assert_eq!(real.status.code(), Some(0), "{} {}", String::from_utf8_lossy(&real.stdout), String::from_utf8_lossy(&real.stderr));
            let real: Value = serde_json::from_slice(&real.stdout).unwrap();
            assert_eq!(real["outcome"], "written");
            for field in ["chain", "removed", "files", "batch_id", "reason"] {
                assert_eq!(answer[field], real[field], "{field}");
            }
        }
        "dry_walls" => {
            assert_eq!(answer["files"], json!([]));
            assert!(answer.get("removed").is_none(), "{row}: {answer}");
            let reason = answer["reason"].as_str().unwrap();
            assert!(reason.contains("outside/leaf.py") && reason.contains("walls"), "{reason}");
        }
        "dry_kept" => {
            assert_eq!(answer["files"], json!([]));
            assert!(answer.get("removed").is_none(), "{row}: {answer}");
            let reason = answer["reason"].as_str().unwrap();
            assert!(reason.contains(&kept.unwrap()) && reason.contains("inside/mid.py"), "{answer}");
            assert_eq!(answer["kept"][0]["paths"], json!(["held.txt"]));
        }
        "dry_stale" => {
            assert_eq!(answer["removed"], json!([ROOT]));
            assert!(answer["reason"].as_str().unwrap().contains("inside/mid.py"));
        }
        "dry_parted" => check_parted(&answer),
        "dry_parse" => assert!(answer["reason"].as_str().unwrap().contains("would not parse")),
        _ => unreachable!(),
    }
}

fn delete_member_text_row(dry: bool) {
    let s = Scratch::new();
    let mut command = s.command();
    fs::create_dir_all(s.repo.join("inside")).unwrap();
    let content = "def root():\n    pass\ndef mid():\n    pass\ndef mid():\n    fail\n";
    let root = "def root():\n    pass\n";
    let second = "def mid():\n    pass\n";
    let answers = setup_answers(&s, &mut command, ROOT, json!([
        {"id":SHARED_MID,"name":"mid","kind":"function","file":"inside/root.py","start_line":3,"end_line":4}
    ]));
    fs::write(s.repo.join("inside/root.py"), content).unwrap();
    let hash = files::hash_bytes(content.as_bytes());
    let root_symbol = json!({"id":ROOT,"name":"root","kind":"function","file":"inside/root.py",
        "start_line":1,"end_line":2,"start_byte":0,"end_byte":root.trim_end().len(),"hash":hash,"source":root});
    let start = root.len() + second.len();
    let line = 5;
    let mid_symbol = json!({"id":SHARED_MID,"name":"mid","kind":"function","file":"inside/root.py",
        "start_line":line,"end_line":line+1,"start_byte":start,"end_byte":start+second.trim_end().len(),
        "hash":hash,"source":second});
    fs::write(answers.join("symbol-inside_root.py__root"), root_symbol.to_string()).unwrap();
    fs::write(answers.join("symbol-inside_root.py__mid"), mid_symbol.to_string()).unwrap();
    command.args(["--json", "delete", ROOT, "--cascade", "apply"]);
    if dry { command.arg("--dry-run"); }
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "stale");
    assert_eq!(answer["reason"], "inside/root.py: stale hash");
    let expected = if dry { content } else { &content[root.len()..] };
    assert_eq!(fs::read_to_string(s.repo.join("inside/root.py")).unwrap(), expected);
}

#[test]
fn delete_member_text_stale() { delete_member_text_row(false); }

#[test]
fn delete_member_text_dry_stale() { delete_member_text_row(true); }

macro_rules! delete_dry_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { delete_dry_row($row); })* }; }
delete_dry_rows! {
    delete_dry_parted => "dry_parted",
    delete_dry_test_only => "dry_test_only", delete_dry_from_outside => "dry_from_outside",
    delete_dry_nested => "dry_nested", delete_dry_name_only => "dry_name_only",
    delete_dry => "dry", delete_dry_stopped => "dry_stopped", delete_dry_walls => "dry_walls",
    delete_dry_kept => "dry_kept", delete_dry_stale => "dry_stale", delete_dry_parse => "dry_parse",
}

macro_rules! delete_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { delete_row($row); })* }; }
delete_rows! {
    delete_run => "run", delete_run_shared => "run_shared", delete_parted => "parted",
    delete_name_only => "name_only", delete_name_only_stopped => "name_only_stopped",
    delete_off => "off", delete_call => "call", delete_test_callers => "tests", delete_allow_test_callers => "allow_tests",
    delete_file_use => "file_use", delete_preview => "preview", delete_apply => "apply", delete_stopped => "stopped",
    delete_walls => "walls", delete_kept => "kept", delete_incomplete => "incomplete",
}
