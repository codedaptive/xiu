// codechi:test zut
use super::check_move_places::check_move_places;
use super::move_input_tests::{input, placed, refs, source};
use super::move_outcome::MoveOutcome;
use super::MoveInput;
use super::move_refusal::MoveRefusal;
use std::collections::HashSet;
use ting::{FileSymbol, PlaceKind, ReferencePlace, SymbolPlace};

fn same_module(symbol: &SymbolPlace, text: String) -> MoveInput<'_> {
    let mut facts = input(symbol);
    facts.target = "New.swift";
    facts.language = "swift";
    for file in [symbol.file.as_str(), facts.target] {
        facts.modules.insert(file.into(), ting::FileModulePath {
            file: file.into(), language: "swift".into(), module_path: Some("Core".into()),
            ..Default::default()
        });
    }
    facts.contents.insert(symbol.file.clone(), text);
    facts.symbols.insert(symbol.file.clone(), vec![]);
    facts
}

#[test]
fn check_move_places_swift_source_evidence() {
    let private = "private func secret() -> Int { 1 }";
    let call = "func f() -> Int { secret() }";
    for (before, moved, after, indexed, blocked) in [
        (private, call, "", true, true),
        (private, "func f() -> Int { Core.secret() }", "", true, true),
        ("", call, "fileprivate func secret() -> Int { 1 }", false, true),
        ("@MainActor\nprivate /* note */ let secret = 2", "func f() -> Int { secret }", "", false, true),
        ("fileprivate struct secret {}", "func f() -> secret { secret() }", "", false, true),
        ("struct Box {\nprivate let secret = 1", "func f() -> Int { self.secret }", "}", false, true),
        ("struct Box { fileprivate static let secret = 1 }", "func f() -> Int { Box.secret }", "", false, true),
        ("struct Box { private let secret = 1 }", call, "", false, false),
        ("/* private func secret() {} */", call, "", false, false),
        (private, "func f() {}", "", true, false),
        (private, "func f() { /* nested /* secret() */ */ } // secret()", "", true, false),
        (private, "func f() { print(\"secret()\") }", "", true, false),
        (private, r#"func f() { print("value: \(secret())") }"#, "", true, true),
        (private, r#"func f() { print("value: \\(secret())") }"#, "", true, false),
        (private, "func f() { print(\"\"\"\nsecret()\n\"\"\") }", "", true, false),
        (private, "func f() { other.secret() }", "", true, false),
        (private, "func f() { let secret = 1\nprint(secret) }", "", true, false),
        ("", "struct F { private var secret = 1; func f() -> Int { secret } }", "", false, false),
        ("", "struct F { func f() { secret() } }", "private extension F { func secret() {} }", false, true),
        ("func secret() -> Int { 1 }", call, "", true, true),
    ] {
        let text = format!("{before}\n{moved}\n{after}\n");
        let mut symbol = source();
        symbol.file = "Old.swift".into();
        if moved.starts_with("struct F") {
            symbol.name = "F".into();
            symbol.kind = "struct".into();
        }
        symbol.id = format!("Old.swift::{}", symbol.name);
        symbol.start_line = u32::try_from(before.matches('\n').count() + 2).unwrap();
        symbol.end_line = symbol.start_line + u32::try_from(moved.matches('\n').count()).unwrap();
        placed(&mut symbol, &text);
        let mut facts = same_module(&symbol, text);
        facts.contents.insert(facts.target.into(), private.into());
        let item = FileSymbol {
            id: "Old.swift::secret".into(), name: "secret".into(), kind: "function".into(),
            start_line: 1, end_line: 1, start_byte: 0, end_byte: u64::try_from(before.len()).unwrap(),
        };
        facts.symbols.insert(symbol.file.clone(), indexed.then_some(item).into_iter().collect());
        let result = check_move_places(&facts, &refs(), &moved.lines().collect::<Vec<_>>(),
            usize::try_from(symbol.start_line).unwrap(), &HashSet::from(["secret"]), &[]);
        if blocked {
            let error = result.unwrap_err();
            assert_eq!(error.outcome, MoveOutcome::Refused);
            assert!(error.reason.contains("secret") && error.reason.contains("New.swift"), "{}", error.reason);
        } else {
            assert_eq!(result, Ok(()), "{before} {moved}");
        }
    }
}

#[test]
fn check_move_places_swift_verified_top_level_range_dependency() {
    for moved in ["func f() { print(1...secret) }", "func f() { print(1..<secret) }"] {
        let text = format!("private let secret = 4\n{moved}\n");
        let mut symbol = SymbolPlace { file: "Old.swift".into(), id: "Old.swift::f".into(), ..source() };
        placed(&mut symbol, &text);
        let mut facts = same_module(&symbol, text);
        facts.symbols.insert(symbol.file.clone(), vec![FileSymbol {
            id: "Old.swift::secret".into(), name: "secret".into(), kind: "variable".into(),
            start_line: 1, end_line: 1, start_byte: 0, end_byte: 22,
        }]);
        let mut dependency = refs();
        dependency.id = "Old.swift::secret".into();
        dependency.places = vec![
            ReferencePlace {
                file: symbol.file.clone(), line: 1, col: 12, end_col: 18,
                kind: PlaceKind::Definition, verified: true,
            },
            ReferencePlace {
                file: symbol.file.clone(), line: 2, col: 21, end_col: 27,
                kind: PlaceKind::Use, verified: true,
            },
        ];
        let error = check_move_places(&facts, &refs(), &[moved], 2, &HashSet::new(), &[dependency])
            .unwrap_err();
        assert_eq!(error.outcome, MoveOutcome::Refused, "{moved}");
        for token in ["Old.swift:1", "secret", "New.swift"] {
            assert!(error.reason.contains(token), "{moved}: {error:?}");
        }
    }
}

#[test]
fn check_move_places_swift_checks_each_use_against_each_private_member() {
    let moved = "func f(_ b: B) -> Int { b.secret + b.secret }";
    let both: &[u32] = &[26, 37];
    for (access, other, definition, columns, blocked_at) in [
        ("private", "", 15, both, None),
        ("fileprivate", "", 15, both, None),
        ("private", "", 15, &[26], Some("Old.swift:1")),
        ("fileprivate", "", 15, &[37], Some("Old.swift:1")),
        ("private", "fileprivate ", 27, both, Some("Old.swift:3")),
    ] {
        let text = format!("struct A {{ {access} var secret: Int }}\n{moved}\nstruct B {{ {other}var secret: Int }}\n");
        let mut symbol = SymbolPlace { file: "Old.swift".into(), id: "Old.swift::f".into(), ..source() };
        placed(&mut symbol, &text);
        let facts = same_module(&symbol, text);
        let mut source_answer = refs();
        source_answer.id.clone_from(&symbol.id);
        let mut dependency = refs();
        dependency.id = "Old.swift::B::secret".into();
        dependency.places.push(ReferencePlace {
            file: symbol.file.clone(), line: 3, col: definition, end_col: definition + 6,
            kind: PlaceKind::Definition, verified: true,
        });
        for &col in columns {
            dependency.places.push(ReferencePlace {
                file: symbol.file.clone(), line: 2, col, end_col: col + 6, kind: PlaceKind::Use, verified: true,
            });
        }
        let result = check_move_places(&facts, &source_answer, &[moved], 2, &HashSet::new(), &[dependency]);
        if let Some(place) = blocked_at {
            let error = result.unwrap_err();
            assert_eq!(error.outcome, MoveOutcome::Refused);
            for token in [place, "secret", "New.swift"] {
                assert!(error.reason.contains(token), "{access} {columns:?}: {error:?}");
            }
        } else {
            assert_eq!(result, Ok(()), "{access} {columns:?}");
        }
    }
}

#[test]
fn check_move_places_visibility_rows() {
    let mut symbol = source();
    symbol.start_line = 3;
    symbol.end_line = 3;
    let a = input(&symbol);
    let mut references = refs();
    references.places.push(ReferencePlace {
        file: "c.rs".into(), line: 1, col: 8, end_col: 9, kind: PlaceKind::Import, verified: true,
    });
    let rows = [
        ("crate visibility", "pub(crate) fn f() {}", true),
        ("public", "pub fn f() {}", true),
        ("private", "fn f() {}", false),
        ("attributed public", "#[inline] pub fn f() {}", true),
        ("multiple attributes", "#[inline] #[cfg(feature = \"x\")] pub(crate) fn f() {}", true),
        ("attributed private", "#[inline] fn f() {}", false),
        ("comment after attribute", "#[inline] /* x */ pub fn f() {}", true),
        ("block comment before pub", "/* x */ pub fn f() {}", true),
        ("comment inside the visibility", "pub(/* c */crate) fn f() {}", true),
        ("unclosed block comment", "/* x pub fn f() {}", false),
        ("code then unclosed block comment", "pub fn f() {} /* open", true),
    ];
    for (name, code, visible) in rows {
        let moved = ["/// doc", "#[cfg(test)]", code];
        let expected = if visible { Ok(()) } else { Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: None, policy: None, reason: "c.rs:1: move would hide f".into(),
        }) };
        assert_eq!(check_move_places(&a, &references, &moved, 1, &HashSet::new(), &[]),
            expected, "{name}");
    }
    let mut span = source();
    span.start_line = 3;
    span.end_line = 5;
    let facts = input(&span);
    let moved = ["fn f() {", "    f();", "}"];
    for (name, line, expected) in [
        ("private recursive call", 4, Ok(())),
        ("private outside call", 7, Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: None, policy: None, reason: "a.rs:7: move would hide f".into(),
        })),
    ] {
        let mut answer = refs();
        answer.places.push(ReferencePlace {
            file: "a.rs".into(), line, col: 4, end_col: 5, kind: PlaceKind::Use, verified: true,
        });
        assert_eq!(check_move_places(&facts, &answer, &moved, 3, &HashSet::new(), &[]), expected, "{name}");
    }
}
