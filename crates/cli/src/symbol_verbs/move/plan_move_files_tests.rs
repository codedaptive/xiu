// codechi:test zut
use super::move_ting_answers_tests::{answers, refs, source};
use super::{plan_move_files, MoveFiles};
use crate::answer::{Outcome, RefusalKind};
use files::Eol;

#[test]
fn move_write_metadata() {
    let symbol = source();
    let mut files = MoveFiles::default();
    let old = "/// é\r\npub fn f() {}\r\n";
    files.contents.insert("a.rs".into(), old.into());
    files.contents.insert("lib.rs".into(), "mod a;\n".into());
    let writes = plan_move_files(&files, &answers(&symbol), &refs()).unwrap();
    assert_eq!(writes.len(), 3);
    for (path, original, chars, text, changed, ending) in [
        ("a.rs", Some(old), 22, "", None, Eol::Crlf),
        ("b.rs", None, 0, old, Some((1, 2)), Eol::Crlf),
        ("lib.rs", Some("mod a;\n"), 7, "mod a;\nmod b;\n", Some((2, 2)), Eol::Lf),
    ] {
        let write = writes.iter().find(|w| w.0 == path).unwrap();
        assert_eq!(write.1, original.map(|s| files::hash_bytes(s.as_bytes())), "{path}");
        assert_eq!(write.2, chars, "{path}");
        assert_eq!(write.3, text.as_bytes(), "{path}");
        assert_eq!(write.4.0, changed, "{path}");
        assert_eq!(write.5, ending, "{path}");
    }
}

#[test]
fn move_refusal_mapping() {
    let mut symbol = source();
    (symbol.start_byte, symbol.end_byte) = (1, 14);
    let mut a = answers(&symbol);
    a.modules.get_mut("b.rs").unwrap().parent = None;
    let mut files = MoveFiles::default();
    files.contents.insert("a.rs".into(), "\npub fn f() {}\n".into());
    for (language, outcome, kind) in [
        ("rust", Outcome::Refused, Some(RefusalKind::TargetRefused)),
        ("go", Outcome::Unavailable, None),
    ] {
        a.language = language;
        let error = plan_move_files(&files, &a, &refs()).unwrap_err();
        assert_eq!((error.outcome, error.kind), (outcome, kind), "{language}");
        assert!(error.reason.unwrap().starts_with("b.rs:"), "{language}");
    }
}
