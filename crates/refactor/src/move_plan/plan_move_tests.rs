// codechi:test zit
use super::move_input_tests::{input, placed, refs, source};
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
                policy: None, reason: "a.rs:1: an attribute, decorator or doc line parted from the symbol".into(),
            }),
        ),
        (
            "name not in range", "fn g() {}\npub fn f() {}\n", None, "\n", "\n", "zz", 2,
            Err(MoveRefusal {
                outcome: MoveOutcome::Refused, kind: None, policy: None, reason: "a.rs: `zz` is not on lines 2 to 2".into(),
            }),
        ),
        (
            "outside file", "fn g() {}\npub fn f() {}\n", None, "\n", "\n", "f", 9,
            Err(MoveRefusal {
                outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.rs: lines 9 to 9 are outside the file of 2 lines".into(),
            }),
        ),
    ];
    for (name, old, target, source_eol, target_eol, symbol_name, line, expected) in rows {
        let mut symbol = source();
        symbol.name = symbol_name.into();
        symbol.start_line = line;
        symbol.end_line = line;
        placed(&mut symbol, old);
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
            None, Ok(("fn g() { crate::b::f(); }\n", "pub fn f() {}\n", None))),
        ("import and path", "fn g() {}\npub fn f() {}\n",
            Some("use crate::a::f;\ncrate::a::f();\n"), None,
            Ok(("fn g() {}\n", "pub fn f() {}\n", Some("use crate::b::f;\ncrate::b::f();\n")))),
        ("path only", "fn g() {}\npub fn f() {}\n",
            Some("\ncrate::a::f();\n"), None,
            Ok(("fn g() {}\n", "pub fn f() {}\n", Some("\ncrate::b::f();\n")))),
        ("moved recursive", "fn g() {}\npub fn f() { crate::a::f(); }\n", None, None,
            Ok(("fn g() {}\n", "pub fn f() { crate::b::f(); }\n", None))),
        ("moved import", "fn g() {}\npub fn f() {\n    use crate::a::f;\n}\n", None, None,
            Ok(("fn g() {}\n", "pub fn f() {\n    use crate::b::f;\n}\n", None))),
        ("moved relative import", "fn g() {}\npub fn f() {\n    use super::a::x;\n    x(); }\n", None, None,
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.rs:3: relative import".into() })),
        ("moved relative import of the moved symbol",
            "fn g() {}\npub fn f() {\n    use super::a::f;\n}\n", None, None,
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.rs:3: relative import".into() })),
        ("moved text names a source item like the target module",
            "fn b() {}\npub fn f() { crate::a::f(); }\n", None, Some("b"),
            Ok(("fn b() {}\n", "pub fn f() { crate::b::f(); }\n", None))),
        ("moved text names a source item like the source module",
            "fn a() {}\npub fn f() { crate::a::f(); }\n", None, Some("a"),
            Ok(("fn a() {}\n", "pub fn f() { crate::b::f(); }\n", None))),
        ("moved text uses a source item named like the source module",
            "fn a() {}\npub fn f() { crate::a::f(); a(); }\n", None, Some("a"),
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.rs:1: moved text uses a".into() })),
        ("moved body naming the source module through a use", "use crate::a as m;\npub fn f() { m::f(); }\n", None,
            None, Ok(("use crate::a as m;\n", "pub fn f() { crate::b::f(); }\n", None))),
    ];
    for (name, old, other, item, expected) in rows {
        let mut symbol = source();
        if name == "moved import" || name.starts_with("moved relative import") { symbol.end_line = 4; }
        placed(&mut symbol, old);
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
        } else if name == "moved relative import" {
            facts.imports.insert("a.rs".into(), vec![ImportLine {
                line: 3, text: "    use super::a::x;".into(), names: vec!["x".into()], from: Some("super::a".into()),
            }]);
        } else if matches!(name, "moved import" | "moved relative import of the moved symbol") {
            let module = if name == "moved import" { "crate::a" } else { "super::a" };
            facts.imports.insert("a.rs".into(), vec![ImportLine {
                line: 3, text: format!("    use {module}::f;"), names: vec!["f".into()], from: Some(module.into()),
            }]);
            answer.places.push(place("a.rs", 3, 18, PlaceKind::Import));
        } else if name == "moved recursive" || item.is_some() {
            if let Some(item) = item {
                facts.symbols.get_mut("a.rs").unwrap().push(ting::FileSymbol {
                    id: format!("a.rs::{item}"), name: item.into(), kind: "function".into(),
                    start_line: 1, end_line: 1, start_byte: 0, end_byte: 9,
                });
            }
            answer.places.push(place("a.rs", 2, 23, PlaceKind::Use));
        } else if name == "moved body naming the source module through a use" {
            facts.imports.insert("a.rs".into(), vec![ImportLine {
                line: 1, text: "use crate::a as m;".into(), names: vec!["a as m".into()], from: Some("crate".into()),
            }]);
            answer.places.push(place("a.rs", 2, 16, PlaceKind::Use));
        } else {
            answer.places.push(place("a.rs", 1, 19, PlaceKind::Use));
        }
        let expected = expected.map(|(source, target, other)| {
            let mut writes = vec![
                MoveWrite { path: "a.rs".into(), text: source.into() },
                MoveWrite { path: "b.rs".into(), text: target.into() },
            ];
            if let Some(text) = other {
                writes.push(MoveWrite { path: "c.rs".into(), text: text.into() });
            }
            writes
        });
        assert_eq!(plan_move(&facts, &answer), expected, "{name}");
    }
}
