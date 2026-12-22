// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

pub(super) const DEF: &str = "def Get():\n    pass\n";
pub(super) const USES: &str = "Get()\ndef test_Get():\n    Get()\nGet()\n";
pub(super) const ID: &str = "inside/def.py::Get";

pub(super) fn setup(s: &Scratch, command: &mut std::process::Command) {
    fs::create_dir_all(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/def.py"), DEF).unwrap();
    fs::write(s.repo.join("uses.py"), USES).unwrap();
    s.fake_ting(command, r#"{"parses":true}"#);
    command.env("TING_CALLS", s.repo.join("calls.log"));
    command.env("TING_SYMBOL", json!({"id":ID,"name":"Get","kind":"function","file":"inside/def.py",
        "start_line":1,"end_line":2,"start_byte":0,"end_byte":19,"hash":files::hash_bytes(DEF.as_bytes()),"source":DEF}).to_string());
    command.env("TING_REFERENCES", references(json!({"complete":true,"reasons":[]})).to_string());
}

fn references(completeness: Value) -> Value {
    json!({"id":ID,"places":[
        {"file":"inside/def.py","line":1,"col":4,"end_col":7,"kind":"definition","verified":true},
        {"file":"uses.py","line":1,"col":0,"end_col":3,"kind":"use","verified":true},
        {"file":"uses.py","line":2,"col":4,"end_col":12,"kind":"test-name","verified":false},
        {"file":"uses.py","line":3,"col":4,"end_col":7,"kind":"use","verified":true},
        {"file":"uses.py","line":4,"col":0,"end_col":3,"kind":"use","verified":false}],
        "files":[{"file":"inside/def.py","hash":files::hash_bytes(DEF.as_bytes()),"stale":false},
                 {"file":"uses.py","hash":files::hash_bytes(USES.as_bytes()),"stale":false}],
        "completeness":completeness})
}

pub(super) fn pending_overlap(s: &Scratch, target: &str) -> String {
    let id = "1".repeat(64);
    let path = s.repo.join(format!(".xiu/batches/{id}.json"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let writes = ["held.txt", target].map(|file| json!({
        "op":"write", "path":file, "destination":null, "old_content":"6f6c640a",
        "old_hash":files::hash_bytes(b"old\n"), "new_hash":files::hash_bytes(b"new\n")
    }));
    fs::write(path, json!({"batch_id":id,"state":"pending","files":writes}).to_string()).unwrap();
    id
}

fn rename_row(row: &str) {
    use std::os::unix::fs::PermissionsExt;
    let s = Scratch::new();
    let mut command = s.command();
    setup(&s, &mut command);
    let kept = (row == "kept").then(|| {
        command.env("CODETEAM_ZONE_WALLS", "inside:uses.py");
        pending_overlap(&s, "inside/def.py")
    });
    match row {
        "name_only" | "name_only_plus" => {
            let mut reasons = vec![json!({"kind":"name-only","detail":"uses.py:4"})];
            if row == "name_only_plus" { reasons.push(json!({"kind":"dynamic","detail":"dyn call"})); }
            command.env("TING_REFERENCES", references(json!({"complete":false,"reasons":reasons})).to_string());
        }
        "incomplete" => { command.env("TING_REFERENCES", json!({"id":ID,"places":[],"files":[],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"unknown call"}]}}).to_string()); }
        "not_found" => { command.env("TING_REFERENCES", r#"{"not_found":"no references for target"}"#); }
        "stale" => { command.env("TING_REFERENCES", json!({"id":ID,"places":[],"files":[{"file":"uses.py","hash":files::hash_bytes(USES.as_bytes()),"stale":true}],"completeness":{"complete":true}}).to_string()); }
        "hash" => { fs::write(s.repo.join("uses.py"), format!("{USES}# changed\n")).unwrap(); }
        "walls" => { command.env("CODETEAM_ZONE_WALLS", "inside"); fs::set_permissions(s.repo.join("uses.py"), fs::Permissions::from_mode(0o000)).unwrap(); assert!(fs::read(s.repo.join("uses.py")).is_err()); }
        "ambiguous" => { command.env("TING_SYMBOL", json!({"candidates":[{"id":ID,"name":"Get","kind":"function","file":"inside/def.py","start_line":1,"end_line":2,"start_byte":0,"end_byte":19,"hash":"unused"},{"id":"other.py::Get","name":"Get","kind":"function","file":"other.py","start_line":5,"end_line":6,"start_byte":0,"end_byte":19,"hash":"unused"}]}).to_string()); }
        _ => {}
    }
    if row != "text" { command.arg("--json"); }
    command.args(["rename", ID, "Fetch"]);
    if row == "dry" { command.arg("--dry-run"); }
    let out = command.output().unwrap();
    if row == "walls" { fs::set_permissions(s.repo.join("uses.py"), fs::Permissions::from_mode(0o644)).unwrap(); }
    let written = matches!(row, "write" | "name_only" | "text");
    let code = match row { _ if written || row == "dry" => 0, "stale" | "hash" => 4, _ => 1 };
    assert_eq!(out.status.code(), Some(code), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    if row == "text" {
        assert!(text.contains("unverified: uses.py:4:0"), "{text}");
        assert!(text.lines().last().unwrap().starts_with("next: "), "{text}");
    } else {
        let answer: Value = serde_json::from_str(&text).unwrap();

        let outcome = match row { _ if written => "written", "dry" => "planned", "stale" | "hash" => "stale", _ => "refused" };
        assert_eq!(answer["outcome"], outcome, "{answer}");
        match row {
            "name_only_plus" => assert!(answer["reason"].as_str().unwrap().contains("dynamic")),
            "write" | "name_only" | "dry" => { assert_eq!(answer["unverified"], json!([{"file":"uses.py","line":4,"column":0}])); assert_eq!(answer["files"].as_array().unwrap().len(), 2); }
            "incomplete" => { let reason = answer["reason"].as_str().unwrap(); assert!(reason.contains("unresolved") && reason.contains("unknown call")); }
            "not_found" => assert!(answer["reason"].as_str().unwrap().contains("no references for target")),
            "stale" => assert!(answer["reason"].as_str().unwrap().contains("uses.py")),
            "kept" => {
                let reason = answer["reason"].as_str().unwrap();
                assert!(reason.contains(&kept.unwrap()) && reason.contains("inside/def.py"), "{answer}");
                assert_eq!(answer["kept"][0]["paths"], json!(["held.txt"]));
            }
            "walls" => {
                let reason = answer["reason"].as_str().unwrap();
                assert!(reason.contains("uses.py") && reason.contains("walls"), "{reason}");
            },
            "ambiguous" => { assert_eq!(answer["candidates"][0]["start_line"], 1); assert_eq!(answer["candidates"][1]["id"], "other.py::Get"); assert_eq!(answer["candidates"][1]["start_line"], 5); }
            _ => {}
        }
    }
    let calls = fs::read_to_string(s.repo.join("calls.log")).unwrap();
    if row != "ambiguous" { assert!(calls.lines().any(|line| line.starts_with("references ")), "{calls}"); }
    let changed: Vec<_> = calls.lines().filter(|line| line.starts_with("changed ")).collect();
    assert_eq!(changed.len(), usize::from(written), "{calls}");
    if written { assert!(changed[0].contains("inside/def.py") && changed[0].contains("uses.py")); }
    assert_eq!(fs::read_to_string(s.repo.join("inside/def.py")).unwrap(), if written { "def Fetch():\n    pass\n" } else { DEF });
    let before_uses = if row == "hash" { format!("{USES}# changed\n") } else { USES.to_string() };
    assert_eq!(fs::read_to_string(s.repo.join("uses.py")).unwrap(), if written { "Fetch()\ndef test_Fetch():\n    Fetch()\nGet()\n" } else { &before_uses });
}

macro_rules! rename_rows { ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { rename_row($row); })* }; }
rename_rows! {
    rename_name_only => "name_only", rename_name_only_plus => "name_only_plus",
    rename_write => "write", rename_text => "text", rename_dry_run => "dry",
    rename_incomplete => "incomplete", rename_not_found => "not_found", rename_stale => "stale",
    rename_hash => "hash", rename_walls => "walls", rename_kept => "kept", rename_ambiguous => "ambiguous",
}
