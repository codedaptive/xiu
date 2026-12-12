use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const ROOT: &str = "inside/root.py::root";
const MID: &str = "inside/mid.py::mid";
const LEAF: &str = "outside/leaf.py::leaf";

pub(super) fn setup(s: &Scratch, command: &mut std::process::Command) {
    fs::create_dir_all(s.repo.join("inside")).unwrap();
    fs::create_dir_all(s.repo.join("outside")).unwrap();
    let answers = s.repo.join("answers");
    fs::create_dir_all(&answers).unwrap();
    for (file, name, id) in [("inside/root.py", "root", ROOT), ("inside/mid.py", "mid", MID), ("outside/leaf.py", "leaf", LEAF)] {
        let source = format!("def {name}():\n    pass\n");
        fs::write(s.repo.join(file), &source).unwrap();
        let symbol = json!({"id":id,"name":name,"kind":"function","file":file,"start_line":1,"end_line":2,"start_byte":0,"end_byte":source.len(),"hash":files::hash_bytes(source.as_bytes()),"source":source});
        fs::write(answers.join(format!("symbol-{}", id.replace(['/', ':'], "_"))), symbol.to_string()).unwrap();
    }
    s.fake_ting(command, r#"{"parses":true}"#);
    command.env("TING_DIR", &answers).env("TING_CHANGED", s.repo.join("changed.log"));
    command.env("TING_REACHABLE", json!({"id":ROOT,"reached":false,"by":[],"from_outside":false,"files":[],"completeness":{"complete":true}}).to_string());
    command.env("TING_ORPHANED_BY", json!({"ids":[ROOT],"orphaned":[
        {"id":MID,"name":"mid","kind":"function","file":"inside/mid.py","start_line":1,"end_line":2},
        {"id":LEAF,"name":"leaf","kind":"function","file":"outside/leaf.py","start_line":1,"end_line":2}],
        "files":[],"completeness":{"complete":true}}).to_string());
}

fn reached(id: Option<&str>, kind: &str) -> String {
    json!({"id":ROOT,"reached":true,"by":[{"id":id,"file":"caller.py","line":7,"kind":kind}],"from_outside":false,"files":[],"completeness":{"complete":true}}).to_string()
}

fn delete_row(row: &str) {
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    let kept = (row == "kept").then(|| {
        command.env("CODETEAM_ZONE_WALLS", "inside:outside");
        super::rename::pending_overlap(&s, "inside/mid.py")
    });
    match row {
        "call" => { command.env("TING_REACHABLE", reached(Some("caller.py::caller"), "call")); }
        "tests" | "allow_tests" => { command.env("TING_REACHABLE", reached(Some("caller.py::test_root"), "test")); }
        "file_use" => { command.env("TING_REACHABLE", reached(None, "reference")); }
        "incomplete" => { command.env("TING_REACHABLE", json!({"id":ROOT,"reached":false,"by":[],"from_outside":false,"files":[],"completeness":{"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic calls"}]}}).to_string()); }
        "stopped" => { fs::write(s.repo.join("answers").join(format!("reachable-{}", MID.replace(['/', ':'], "_"))), reached(Some("caller.py::caller"), "call")).unwrap(); }
        "walls" => { command.env("CODETEAM_ZONE_WALLS", "inside"); }
        _ => {}
    }
    command.args(["--json", "delete", ROOT]);
    if row == "preview" { command.args(["--cascade", "preview"]); }
    if matches!(row, "apply" | "stopped" | "walls" | "kept") { command.args(["--cascade", "apply"]); }
    if row == "allow_tests" || row == "file_use" { command.arg("--allow-test-callers"); }
    let out = command.output().unwrap();
    let code = if ["off", "preview", "apply", "allow_tests", "stopped"].contains(&row) { 0 } else { 1 };
    assert_eq!(out.status.code(), Some(code), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], if code == 1 { "refused" } else if row == "preview" { "planned" } else { "written" });
    match row {
        "off" | "allow_tests" => assert_eq!(answer["removed"], json!([ROOT])),
        "preview" => assert_eq!(answer["chain"], json!([ROOT, MID, LEAF])),
        "apply" => assert_eq!(answer["removed"], json!([ROOT, MID, LEAF])),
        "stopped" => { assert_eq!(answer["removed"], json!([ROOT])); let reason = answer["reason"].as_str().unwrap(); assert!(reason.starts_with(&format!("the cascade stopped at {MID}"))); assert!(reason.contains("caller.py::caller at caller.py:7")); }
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
    for (file, name, removed) in [("inside/root.py", "root", ["off", "apply", "stopped", "allow_tests"].contains(&row)), ("inside/mid.py", "mid", row == "apply"), ("outside/leaf.py", "leaf", row == "apply")] {
        assert_eq!(fs::read_to_string(s.repo.join(file)).unwrap(), if removed { String::new() } else { format!("def {name}():\n    pass\n") });
    }
    if ["off", "apply", "stopped", "allow_tests"].contains(&row) {
        let calls = fs::read_to_string(s.repo.join("changed.log")).unwrap();
        let lines: Vec<_> = calls.lines().collect();
        let paths = if row == "apply" { vec!["inside/root.py", "inside/mid.py", "outside/leaf.py"] } else { vec!["inside/root.py"] };
        assert_eq!(lines.len(), paths.len());
        for (line, path) in lines.iter().zip(paths) { assert!(line.contains(path), "{line}"); }
    }
}

macro_rules! delete_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { delete_row($row); })* }; }
delete_rows! {
    delete_off => "off", delete_call => "call", delete_test_callers => "tests", delete_allow_test_callers => "allow_tests",
    delete_file_use => "file_use", delete_preview => "preview", delete_apply => "apply", delete_stopped => "stopped",
    delete_walls => "walls", delete_kept => "kept", delete_incomplete => "incomplete",
}
