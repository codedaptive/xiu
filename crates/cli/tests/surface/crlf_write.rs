// codechi:test zit
use super::support::Scratch;
use serde_json::Value;
use std::fs;

#[test]
fn write_preserves_existing_crlf_endings() {
    let s = Scratch::new();
    let file = s.repo.join("a.txt");
    fs::write(&file, b"old\r\n").unwrap();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    let out = command.args(["--json", "write", "a.txt", "--content", "new\n"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(fs::read(file).unwrap(), b"new\r\n");
}
