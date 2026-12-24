// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const ROOT: &str = "lib.rs::root";
const MID: &str = "mid.rs::middle";
const LEAF: &str = "leaf.rs::leaf";
const MIDDLE: &str = "pub fn middle() { crate::leaf::leaf(); }\n";
const LAST: &str = "pub fn leaf() {}\n";

pub(super) fn delete(s: &Scratch, prefix: &str, reached: bool, apply: bool, code: i32) -> Value {
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    let answers = s.repo.join("answers");
    fs::create_dir(&answers).unwrap();
    command.env("TING_DIR", &answers);
    let mut orphaned = Vec::new();
    for (file, name, id, before, source, after) in [
        ("lib.rs", "root", ROOT, prefix, "fn root() { mid::middle(); }\n", "fn keep() {}\n"),
        ("mid.rs", "middle", MID, "", MIDDLE, "pub fn spare() {}\n"),
        ("leaf.rs", "leaf", LEAF, "", LAST, "\n"),
    ] {
        let content = format!("{before}{source}{after}");
        fs::write(s.repo.join(file), &content).unwrap();
        let line = before.lines().count() + 1;
        let key = id.replace(':', "_");
        let symbol = json!({"id":id,"file":file,"name":name,"kind":"function","start_line":line,"end_line":line,
            "start_byte":before.len(),"end_byte":before.len()+source.trim_end_matches('\n').len(),"source":source,"hash":files::hash_bytes(content.as_bytes())});
        fs::write(answers.join(format!("symbol-{key}")), symbol.to_string()).unwrap();
        let caller = reached && id == ROOT;
        let by = if caller { json!([{"id":"caller.rs::caller","file":"caller.rs","line":7,"kind":"call"}]) } else { json!([]) };
        let reach = json!({"id":id,"reached":caller,"by":by,"from_outside":false,"files":[],"completeness":{"complete":true}});
        fs::write(answers.join(format!("reachable-{key}")), reach.to_string()).unwrap();
        if id != ROOT {
            orphaned.push(json!({"id":id,"file":file,"name":name,"kind":"function","start_line":1,"end_line":1}));
        }
    }
    command.env("TING_ORPHANED_BY", json!({"ids":[ROOT],"orphaned":orphaned,"files":[],"completeness":{"complete":true}}).to_string());
    command.args(["--json", "delete", ROOT]);
    if apply { command.args(["--cascade", "apply"]); }
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], if code == 0 { "written" } else { "refused" }, "{answer}");
    if !apply {
        assert_eq!(fs::read_to_string(s.repo.join("mid.rs")).unwrap(), "pub fn middle() { crate::leaf::leaf(); }\npub fn spare() {}\n");
        assert_eq!(fs::read_to_string(s.repo.join("leaf.rs")).unwrap(), "pub fn leaf() {}\n\n");
    }
    answer
}

#[test]
fn gap_rust_delete_off() {
    let s = Scratch::new();
    let answer = delete(&s, "mod mid;\nmod leaf;\n", false, false, 0);
    assert_eq!(answer["removed"], json!([ROOT]));
    assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), b"mod mid;\nmod leaf;\nfn keep() {}\n");
}

#[test]
fn gap_rust_delete_reached() {
    let s = Scratch::new();
    let answer = delete(&s, "", true, false, 1);
    assert!(answer["reason"].as_str().unwrap().contains("it is still reached by caller.rs::caller at caller.rs:7"), "{answer}");
    assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), b"fn root() { mid::middle(); }\nfn keep() {}\n");
}

#[test]
fn gap_rust_delete_cascade() {
    let s = Scratch::new();
    let answer = delete(&s, "mod mid;\nmod leaf;\n", false, true, 0);
    assert_eq!(answer["removed"], json!([ROOT, MID, LEAF]));
    assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), b"mod mid;\nmod leaf;\nfn keep() {}\n");
    assert_eq!(fs::read(s.repo.join("mid.rs")).unwrap(), b"pub fn spare() {}\n");
    assert_eq!(fs::read(s.repo.join("leaf.rs")).unwrap(), b"\n");
}
