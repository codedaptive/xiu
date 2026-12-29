// codechi:test zut
use super::move_input_tests::{refs, source};
use super::plan_move_swift_tests::swift_input;
use super::swift_import_changes;
use crate::ImportEdit;
use std::collections::BTreeMap;
use ting::{PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace};

#[test]
fn swift_import_changes_counts_only_uses_remaining_after_the_cut() {
    let symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
    let facts = swift_input(&symbol, &[
        ("Work.swift", "Core", "\npublic func f() { f() }\nfunc g() { f() }\n"),
        ("Tools.swift", "Utilities", ""),
    ]);
    for (line, col, verified, expected) in [
        (2, 18, true, BTreeMap::new()),
        (3, 11, false, BTreeMap::new()),
        (3, 11, true, BTreeMap::from([("Work.swift".into(), vec![
            ImportEdit::InsertAfter { line: 0, text: "import Utilities".into() },
        ])])),
    ] {
        let answer = ReferencesAnswer {
            id: symbol.id.clone(), places: vec![ReferencePlace {
                file: symbol.file.clone(), line, col, end_col: col + 1, kind: PlaceKind::Use, verified,
            }], ..refs()
        };
        assert_eq!(swift_import_changes(&facts, &answer, 2..=2), Ok(expected), "{line} {verified}");
    }
}
