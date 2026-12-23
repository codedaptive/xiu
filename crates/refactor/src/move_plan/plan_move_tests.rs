// codechi:test zit
use super::move_input_tests::{input, refs, source};
use crate::{plan_move, MoveOutcome, MoveRefusal, MoveWrite};

#[test]
fn plan_move_rows() {
    let rows = [
        (
            "new target inherits source endings", "/// doc\r\npub fn f() {}\r\n", None, "\r\n", "\n", "f", 2,
            Ok(vec![
                MoveWrite { path: "a.rs".into(), text: "".into() },
                MoveWrite { path: "b.rs".into(), text: "/// doc\r\npub fn f() {}\r\n".into() },
                MoveWrite { path: "lib.rs".into(), text: "mod a;\nmod b;\n".into() },
            ]),
        ),
        (
            "existing target uses its crlf endings", "fn g() {}\npub fn f() {}\n",
            Some("//! docs\r\nfn h() {}"), "\n", "\r\n", "f", 2,
            Ok(vec![
                MoveWrite { path: "a.rs".into(), text: "fn g() {}\n".into() },
                MoveWrite { path: "b.rs".into(), text: "//! docs\r\nfn h() {}\r\n\r\npub fn f() {}\r\n".into() },
            ]),
        ),
        (
            "empty target uses lf endings", "#[inline]\r\npub fn f() {}\r\nfn g() {}",
            Some(""), "\r\n", "\n", "f", 2,
            Ok(vec![
                MoveWrite { path: "a.rs".into(), text: "fn g() {}".into() },
                MoveWrite { path: "b.rs".into(), text: "#[inline]\npub fn f() {}\n".into() },
            ]),
        ),
        (
            "parted run", "#[inline]\n\npub fn f() {}\n", None, "\n", "\n", "f", 3,
            Err(MoveRefusal {
                outcome: MoveOutcome::Refused, kind: None,
                reason: "a.rs:1: an attribute, decorator or doc line parted from the symbol".into(),
            }),
        ),
        (
            "name not in range", "fn g() {}\npub fn f() {}\n", None, "\n", "\n", "zz", 2,
            Err(MoveRefusal {
                outcome: MoveOutcome::Refused, kind: None, reason: "a.rs: `zz` is not on lines 2 to 2".into(),
            }),
        ),
        (
            "outside file", "fn g() {}\npub fn f() {}\n", None, "\n", "\n", "f", 9,
            Err(MoveRefusal {
                outcome: MoveOutcome::Refused, kind: None,
                reason: "a.rs: lines 9 to 9 are outside the file of 2 lines".into(),
            }),
        ),
    ];
    for (name, old, target, source_eol, target_eol, symbol_name, line, expected) in rows {
        let mut symbol = source();
        symbol.name = symbol_name.into();
        symbol.start_line = line;
        symbol.end_line = line;
        let mut facts = input(&symbol);
        facts.contents.insert("a.rs".into(), old.into());
        facts.separators.insert("a.rs".into(), source_eol.into());
        facts.modules.get_mut("b.rs").unwrap().hash = target.map(|_| "existing".into());
        if let Some(text) = target {
            facts.contents.insert("b.rs".into(), text.into());
            facts.separators.insert("b.rs".into(), target_eol.into());
        } else {
            facts.contents.insert("lib.rs".into(), "mod a;\n".into());
            facts.separators.insert("lib.rs".into(), "\n".into());
        }
        assert_eq!(plan_move(&facts, &refs()), expected, "{name}");
    }
}
