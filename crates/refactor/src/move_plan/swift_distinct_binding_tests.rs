use super::move_input_tests::{input, refs, source};
use super::swift_distinct_binding::swift_distinct_binding;
use ting::{PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace};

#[test]
fn swift_distinct_binding_requires_one_verified_link_at_the_exact_use() {
    let symbol = SymbolPlace { file: "Work.swift".into(), id: "Work.swift::f".into(), ..source() };
    let mut facts = input(&symbol);
    facts.language = "swift";
    facts.contents.insert(symbol.file.clone(), concat!(
        "struct A { private var 𐐀x: Int }; struct B { var 𐐀x: Int }\r\n",
        "func f(_ b: B) { b.𐐀x; b.𐐀x }\r\n",
    ).into());
    let text = &facts.contents[&symbol.file];
    let name = text.matches("𐐀x").next().unwrap();
    let used = text.rmatches("𐐀x").next().unwrap();
    let site = ReferencePlace {
        file: symbol.file.clone(), line: 2, col: 26, end_col: 29, kind: PlaceKind::Use, verified: true,
    };
    let other = ReferencePlace { line: 1, col: 50, end_col: 53, kind: PlaceKind::Definition, ..site.clone() };
    let candidate = ReferencePlace { col: 23, end_col: 26, ..other.clone() };
    let answer = |id: &str, places| ReferencesAnswer { id: id.into(), places, ..refs() };
    let id = "Work.swift::B::𐐀x";
    let binding = |place| answer(id, vec![other.clone(), place]);
    let exact = binding(site.clone());
    let same = answer("Work.swift::A::𐐀x", vec![candidate.clone(), site.clone()]);
    let remote = ReferencePlace { file: "Lib.swift".into(), col: 4, end_col: 7, ..other.clone() };
    for (case, evidence, expected) in [
        ("same-line distinct definition", vec![exact.clone()], true),
        ("another file", vec![answer("Lib.swift::𐐀x", vec![remote, site.clone()])], true),
        ("no evidence", vec![], false),
        ("same declaration", vec![same.clone()], false),
        ("conflicting answers", vec![exact.clone(), same], false),
        ("moved id", vec![answer(&symbol.id, exact.places.clone())], false),
        ("no definition", vec![answer(id, vec![site.clone()])], false),
        ("two definitions", vec![answer(id, vec![candidate, other.clone(), site.clone()])], false),
        ("unverified definition", vec![answer(id, vec![
            ReferencePlace { verified: false, ..other.clone() }, site.clone(),
        ])], false),
        ("name only", vec![binding(ReferencePlace { verified: false, ..site.clone() })], false),
        ("import", vec![binding(ReferencePlace { kind: PlaceKind::Import, ..site.clone() })], false),
        ("file", vec![binding(ReferencePlace { file: "Lib.swift".into(), ..site.clone() })], false),
        ("line", vec![binding(ReferencePlace { line: 1, ..site.clone() })], false),
        ("first use", vec![binding(ReferencePlace { col: 19, end_col: 22, ..site.clone() })], false),
        ("start", vec![binding(ReferencePlace { col: 25, ..site.clone() })], false),
        ("end", vec![binding(ReferencePlace { end_col: 28, ..site })], false),
    ] {
        assert_eq!(swift_distinct_binding(&facts, &evidence, used, name), expected, "{case}");
    }
}
