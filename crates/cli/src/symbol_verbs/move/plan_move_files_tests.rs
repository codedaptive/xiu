// codechi:test zut
use super::move_ting_answers_tests::{answers, refs, source};
use super::{plan_move_files, MoveFiles};

#[test]
fn move_bytes_follow_destination_endings() {
    let symbol = source();
    let mut a = answers(&symbol);
    for (old, target, remaining, expected) in [
        ("/// doc\r\npub fn f() {}\r\n", None, "", "/// doc\r\npub fn f() {}\r\n"),
        ("fn g() {}\npub fn f() {}\n", Some("//! docs\r\nfn h() {}"), "fn g() {}\n",
            "//! docs\r\nfn h() {}\r\n\r\npub fn f() {}\r\n"),
        ("#[inline]\r\npub fn f() {}\r\nfn g() {}", Some(""), "fn g() {}", "#[inline]\npub fn f() {}\n"),
    ] {
        let mut files = MoveFiles::default();
        files.contents.insert("a.rs".into(), old.into());
        a.modules.get_mut("b.rs").unwrap().hash = target.map(|_| "existing".into());
        if let Some(text) = target {
            files.contents.insert("b.rs".into(), text.into());
        } else {
            files.contents.insert("lib.rs".into(), "mod a;\n".into());
        }
        let writes = plan_move_files(&files, &a, &refs()).unwrap();
        let bytes = |file: &str| writes.iter().find(|w| w.0 == file).unwrap().3.as_slice();
        assert_eq!(bytes("a.rs"), remaining.as_bytes(), "{old:?}");
        assert_eq!(bytes("b.rs"), expected.as_bytes(), "{target:?}");
        if target.is_none() { assert_eq!(bytes("lib.rs"), b"mod a;\nmod b;\n"); }
    }
}

#[test]
fn move_refuses_a_parted_run() {
    let mut symbol = source();
    symbol.start_line = 3;
    symbol.end_line = 3;
    let mut files = MoveFiles::default();
    files.contents.insert("a.rs".into(), "#[inline]\n\npub fn f() {}\n".into());
    files.contents.insert("lib.rs".into(), "mod a;\n".into());
    let error = plan_move_files(&files, &answers(&symbol), &refs()).unwrap_err();
    assert_eq!(error.outcome, crate::answer::Outcome::Refused);
    assert!(error.reason.unwrap().contains("a.rs:1:"));
}
