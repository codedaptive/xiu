// codechi:test zut
use super::move_input_tests::{input, refs, source};
use super::plan_path_uses::plan_path_uses;
use super::path_use_edits::PathUseEdits;
use crate::{ImportEdit, MoveOutcome, MoveRefusal};
use std::collections::{BTreeMap, BTreeSet};
use ting::{ImportLine, PlaceKind, ReferencePlace};

#[test]
fn plan_path_uses_rows() {
    let rows = [
        ("same crate and generic", "let x = crate::a::f::<u8>(1); // k", Some("let x = crate::b::f::<u8>(1); // k"), "normal"),
        ("other crate", "lib::a::f()", Some("lib::b::f()"), "app"),
        ("module use", "a::f()", Some("crate::b::f()"), "module"),
        ("relative module use", "a::f()", None, "a path the writer does not read"),
        ("two on one line", "crate::a::f(crate::a::f(1))", Some("crate::b::f(crate::b::f(1))"), "two"),
        ("moved range", "crate::a::f()", None, "moved"),
        ("moved self", "self::f()", None, "a path the writer does not read"),
        ("moved super", "super::f()", None, "a path the writer does not read"),
        ("moved Self", "Self::f()", None, "a path the writer does not read"),
        ("cross crate moved", "crate::a::f()", None, "moved"),
        ("moved bare", "f()", None, "moved"),
        ("moved import", "use crate::a::f;", Some("use crate::b::f;"), "moved"),
        ("moved group import", "use crate::a::{f, g};", None, "a use group in the moved text"),
        ("use on import line", "use crate::a::f;", None, "covered"),
        ("path and bare", "crate::a::f(); f()", Some("crate::b::f(); f()"), "bare"),
        ("path and import", "crate::a::f()", Some("crate::b::f()"), "import"),
        ("other module", "crate::z::f()", None, "a path to another module"),
        ("self", "self::f()", None, "a path the writer does not read"),
        ("super", "super::f()", None, "a path the writer does not read"),
        ("leading", "::a::f()", None, "a path the writer does not read"),
        ("qualified", "<T as Tr>::f()", None, "a path the writer does not read"),
        ("space after", "crate::a:: f()", None, "a path the writer does not read"),
        ("space before", "crate::a ::f()", None, "a path the writer does not read"),
        ("comment", "crate::a::/* c */f()", None, "a path the writer does not read"),
        ("python", "m.f()", None, "cannot rewrite a qualified use"),
        ("use self::a", "a::f()", None, "a path the writer does not read"),
        ("use ::a", "a::f()", None, "a path the writer does not read"),
        ("mod a", "a::f()", None, "a path the writer does not read"),
    ];
    for (name, line, replacement, mode) in rows {
        let symbol = source();
        let mut facts = input(&symbol);
        let in_moved = name.starts_with("moved ") || name == "cross crate moved";
        let moved_import = matches!(name, "moved import" | "moved group import");
        let file = if in_moved { "a.rs" } else { "c.rs" };
        facts.contents.insert("a.rs".into(), "fn g() {}\npub fn f() {}\n".into());
        if !in_moved {
            let mut module = facts.modules["a.rs"].clone();
            module.file = file.into();
            module.module_path = Some("crate::c".into());
            if mode == "app" { module.crate_name = Some("app".into()); }
            facts.modules.insert(file.into(), module);
        }
        if name == "cross crate moved" { facts.modules.get_mut("b.rs").unwrap().crate_name = Some("app".into()); }
        if mode == "cannot rewrite a qualified use" { facts.language = "python"; }
        let import = if mode == "module" || name == "relative module use" || name == "use self::a" || name == "use ::a" {
            let from = match name { "relative module use" => "super", "use self::a" => "self", "use ::a" => "", _ => "crate" };
            let names = if name == "use ::a" { vec!["::a".into()] } else { vec!["a".into()] };
            Some(ImportLine { line: 1, text: format!("use {from}::a;"), names, from: Some(from.into()) })
        } else if mode == "covered" || moved_import {
            Some(ImportLine { line: 2, text: line.into(), names: vec!["f".into()], from: Some("crate::a".into()) })
        } else if mode == "import" {
            Some(ImportLine { line: 1, text: "use crate::a::f;".into(), names: vec!["f".into()], from: Some("crate::a".into()) })
        } else { None };
        let first = import.as_ref().filter(|i| i.line == 1).map_or("", |i| i.text.as_str());
        facts.contents.insert(file.into(), format!("{first}\n{line}\n"));
        facts.imports.insert(file.into(), import.into_iter().collect());
        let mut answer = refs();
        let place = |line, col, kind| ReferencePlace { file: file.into(), line, col, end_col: col + 1, kind, verified: true };
        let last = u32::try_from(line.rfind('f').unwrap()).unwrap();
        answer.places.push(place(2, last, if moved_import { PlaceKind::Import } else { PlaceKind::Use }));
        if mode == "two" || mode == "bare" { answer.places.push(place(2, 10, PlaceKind::Use)); }
        if mode == "import" { answer.places.push(place(1, 14, PlaceKind::Import)); }
        let expected = if mode.starts_with("a ") || mode == "cannot rewrite a qualified use" {
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None, policy: None, reason: format!("{file}:2: {mode}") })
        } else {
            let outside = replacement.filter(|_| !in_moved);
            let edits = outside.map_or_else(BTreeMap::new, |text| BTreeMap::from([
                (file.into(), vec![ImportEdit::Replace { line: 2, text: text.into() }])
            ]));
            let path_only = if outside.is_some() && mode != "bare" && mode != "import" {
                BTreeSet::from([file.into()])
            } else { BTreeSet::new() };
            let (moved, blanked) = match name {
                "moved range" | "cross crate moved" => ("crate::b::f()", "          f()"),
                "moved bare" => ("f()", "f()"),
                "moved import" => (replacement.unwrap(), "use           f;"),
                _ => ("pub fn f() {}", "pub fn f() {}"),
            };
            Ok(PathUseEdits { edits, path_only, moved: vec![moved.into()], blanked: vec![blanked.into()] })
        };
        assert_eq!(plan_path_uses(&facts, &answer, 2..=2), expected, "{name}");
    }
}
