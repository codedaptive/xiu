// codechi:test zit
mod support;

use support::{assert_hash, Repo};
use ting::{imports, inline_check, module_path, ImportsAnswer, InlineCheckLookup, InlineVerdict, Lookup, ModulePathAnswer, RefusalReason};

#[test]
fn module_path_real_ccting() {
    let repo = Repo::new();
    for (file, language, path, crate_name, parent) in [
        ("src/lib.rs", "rust", "crate", Some("fixture"), None),
        ("src/deep/leaf.rs", "rust", "crate::deep::leaf", Some("fixture"), Some("src/deep.rs")),
        ("pkg/mod.py", "python", "pkg.mod", None, None),
    ] {
        let root = repo.0.clone();
        let answer = support::bounded(&format!("ccting module-path {file} {language}"), move || {
            module_path(&root, file, language)
        })
        .unwrap_or_else(|m| panic!("{m}")).unwrap();
        let ModulePathAnswer::Found(found) = answer else { panic!("{file}: {answer:?}") };
        assert_eq!(found.file, file);
        assert_eq!(found.language, language);
        assert_eq!(found.module_path.as_deref(), Some(path));
        assert_eq!(found.crate_name.as_deref(), crate_name);
        assert_eq!(found.parent.as_deref(), parent);
        assert_hash(found.hash.as_deref());
    }
    let root = repo.0.clone();
    let result = support::bounded("ccting module-path nope.rs rust", move || {
        module_path(&root, "nope.rs", "rust")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    match result.unwrap() {
        ModulePathAnswer::NotFound { file, hash, language, .. } => {
            assert_eq!(file, "nope.rs");
            assert_eq!(language, "rust");
            assert_eq!(hash, None);
        }
        other => panic!("expected not found: {other:?}"),
    }
    let root = repo.0.clone();
    let result = support::bounded("ccting module-path pkg/mod.py go", move || {
        module_path(&root, "pkg/mod.py", "go")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    assert!(matches!(result.unwrap(), ModulePathAnswer::Unsupported { .. }));
}

#[test]
fn imports_real_ccting() {
    let repo = Repo::new();
    for (file, expected) in [
        ("src/lib.rs", vec![
            (1, "use std::collections::{HashMap, hash_map::Entry as E};", vec!["HashMap", "hash_map::Entry as E"], Some("std::collections")),
            (2, "use regex;", vec!["regex"], Some("")),
        ]),
        ("pkg/mod.py", vec![
            (1, "import os.path, sys as system", vec!["os.path", "sys as system"], None),
            (2, "from . import x", vec!["x"], Some(".")),
            (3, "from os import (\n    path,\n    sep,\n)", vec!["path", "sep"], Some("os")),
        ]),
    ] {
        let root = repo.0.clone();
        let answer = support::bounded(&format!("ccting imports {file}"), move || {
            imports(&root, file)
        })
        .unwrap_or_else(|m| panic!("{m}")).unwrap();
        let ImportsAnswer::Found(answer) = answer else { panic!("{file}: {answer:?}") };
        assert_eq!(answer.file, file);
        assert_hash(answer.hash.as_deref());
        assert!(answer.not_indexed.is_none());
        assert_eq!(answer.imports.len(), expected.len(), "{file}");
        for (actual, (line, text, names, from)) in answer.imports.iter().zip(expected) {
            assert_eq!((actual.line, actual.text.as_str(), actual.from.as_deref()), (line, text, from), "{file}:{line}");
            assert_eq!(actual.names, names, "{file}:{line}");
        }
    }
    let root = repo.0.clone();
    let answer = support::bounded("ccting imports Cargo.toml", move || {
        imports(&root, "Cargo.toml")
    })
    .unwrap_or_else(|m| panic!("{m}")).unwrap();
    let ImportsAnswer::Found(answer) = answer else { panic!("Cargo.toml: {answer:?}") };
    assert_eq!(answer.file, "Cargo.toml");
    assert_hash(answer.hash.as_deref());
    assert!(answer.not_indexed.is_some());
    assert!(answer.imports.is_empty());
    let root = repo.0.clone();
    let result = support::bounded("ccting imports main.go", move || {
        imports(&root, "main.go")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    assert!(matches!(result.unwrap(), ImportsAnswer::Unsupported { .. }));
}

#[test]
fn inline_check_real_ccting() {
    let repo = Repo::new();
    for (id, file, expected) in [
        ("src/lib.rs::plus_one", "src/lib.rs", InlineVerdict::Inlinable { body: "x + 1".into(), params: vec![ting::InlineParam { name: Some("x".into()), text: "x: i32".into() }] }),
        ("pkg/mod.py::Box::method", "pkg/mod.py", InlineVerdict::Inlinable { body: "1".into(), params: vec![ting::InlineParam { name: Some("self".into()), text: "self".into() }] }),
        ("src/lib.rs::two", "src/lib.rs", InlineVerdict::Refused { reason: RefusalReason::Defer }),
        ("pkg/mod.py::gen", "pkg/mod.py", InlineVerdict::Refused { reason: RefusalReason::Defer }),
        ("pkg/mod.py::global_use", "pkg/mod.py", InlineVerdict::Refused { reason: RefusalReason::Captures }),
        ("src/lib.rs::spawner", "src/lib.rs", InlineVerdict::Refused { reason: RefusalReason::Spawn }),
        ("src/lib.rs::early", "src/lib.rs", InlineVerdict::Refused { reason: RefusalReason::MultiReturn }),
        ("src/lib.rs::effect_target", "src/lib.rs", InlineVerdict::Refused { reason: RefusalReason::SideEffectArg }),
        ("src/lib.rs::sequence", "src/lib.rs", InlineVerdict::Refused { reason: RefusalReason::NotSingleStatement }),
    ] {
        let root = repo.0.clone();
        let answer = support::bounded(&format!("ccting inline-check {id}"), move || {
            inline_check(&root, id)
        })
        .unwrap_or_else(|m| panic!("{m}")).unwrap();
        let InlineCheckLookup::Checked(Lookup::Answered(answer)) = answer else { panic!("{id}: {answer:?}") };
        assert_eq!(answer.id, id);
        assert_eq!(answer.verdict, expected, "{id}");
        let entry = answer.files.iter().find(|entry| entry.file == file).unwrap();
        assert_hash(entry.hash.as_deref());
        assert!(!entry.stale);
        if id == "src/lib.rs::plus_one" || id == "src/lib.rs::effect_target" {
            assert!(answer.call_sites.iter().any(|site| site.file == "src/lib.rs" && site.line == 11 && site.verified && site.side_effects == (id == "src/lib.rs::effect_target")), "{id}: {:?}", answer.call_sites);
        }
    }
    for (symbol, expected_id) in [("src/lib.rs::Thing", Some("src/lib.rs::Thing")), ("main.go::Hello", None)] {
        let root = repo.0.clone();
        let result = support::bounded(&format!("ccting inline-check {symbol}"), move || {
            inline_check(&root, symbol)
        })
        .unwrap_or_else(|m| panic!("{m}"));
        match result.unwrap() {
            InlineCheckLookup::Unsupported { id, .. } => assert_eq!(id.as_deref(), expected_id, "{symbol}"),
            other => panic!("{symbol}: expected unsupported: {other:?}"),
        }
    }
    let root = repo.0.clone();
    let result = support::bounded("ccting inline-check nope_nothing", move || {
        inline_check(&root, "nope_nothing")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    assert!(matches!(result.unwrap(), InlineCheckLookup::Checked(Lookup::NotFound { .. })));
}
