// codechi:test zit
use super::move_input_tests::{input, refs, source};
use crate::{plan_move, MoveOutcome, MoveRefusal, MoveWrite};
use ting::{ImportLine, PlaceKind, ReferencePlace};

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

#[test]
fn plan_move_path_use_rows() {
    let rows = [
        ("source path", "fn g() { crate::a::f(); }\npub fn f() {}\n", None,
            "fn g() { crate::b::f(); }\n", None),
        ("import and path", "fn g() {}\npub fn f() {}\n",
            Some("use crate::a::f;\ncrate::a::f();\n"), "fn g() {}\n",
            Some("use crate::b::f;\ncrate::b::f();\n")),
        ("path only", "fn g() {}\npub fn f() {}\n",
            Some("\ncrate::a::f();\n"), "fn g() {}\n",
            Some("\ncrate::b::f();\n")),
    ];
    for (name, old, other, expected_source, expected_other) in rows {
        let symbol = source();
        let mut facts = input(&symbol);
        facts.modules.get_mut("b.rs").unwrap().hash = Some("existing".into());
        facts.contents.insert("a.rs".into(), old.into());
        facts.contents.insert("b.rs".into(), String::new());
        let mut answer = refs();
        let place = |file: &str, line, col, kind| ReferencePlace {
            file: file.into(), line, col, end_col: col + 1, kind, verified: true,
        };
        if let Some(text) = other {
            let mut module = facts.modules["a.rs"].clone();
            module.file = "c.rs".into();
            module.module_path = Some("crate::c".into());
            facts.modules.insert("c.rs".into(), module);
            facts.importers.insert("c.rs".into());
            facts.contents.insert("c.rs".into(), text.into());
            let imports = if name == "import and path" {
                answer.places.push(place("c.rs", 1, 14, PlaceKind::Import));
                vec![ImportLine { line: 1, text: "use crate::a::f;".into(),
                    names: vec!["f".into()], from: Some("crate::a".into()) }]
            } else { vec![] };
            facts.imports.insert("c.rs".into(), imports);
            answer.places.push(place("c.rs", 2, 10, PlaceKind::Use));
        } else {
            answer.places.push(place("a.rs", 1, 19, PlaceKind::Use));
        }
        let mut expected = vec![
            MoveWrite { path: "a.rs".into(), text: expected_source.into() },
            MoveWrite { path: "b.rs".into(), text: "pub fn f() {}\n".into() },
        ];
        if let Some(text) = expected_other {
            expected.push(MoveWrite { path: "c.rs".into(), text: text.into() });
        }
        assert_eq!(plan_move(&facts, &answer), Ok(expected), "{name}");
    }
}
