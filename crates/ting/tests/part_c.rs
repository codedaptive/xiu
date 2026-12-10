mod support;

use support::{assert_hash, Repo};
use ting::{imports, inline_check, module_path, InlineCheckLookup, InlineVerdict, Lookup, ModulePathAnswer, RefusalReason};

#[test]
fn module_path_real_ccting() {
    let repo = Repo::new();
    for (file, language, path, crate_name, parent) in [
        ("src/lib.rs", "rust", "crate", Some("fixture"), None),
        ("src/deep/leaf.rs", "rust", "crate::deep::leaf", Some("fixture"), Some("src/deep.rs")),
        ("pkg/mod.py", "python", "pkg.mod", None, None),
    ] {
        let answer = module_path(&repo.0, file, language).unwrap();
        let ModulePathAnswer::Found(found) = answer else { panic!("{file}: {answer:?}") };
        assert_eq!(found.file, file);
        assert_eq!(found.language, language);
        assert_eq!(found.module_path.as_deref(), Some(path));
        assert_eq!(found.crate_name.as_deref(), crate_name);
        assert_eq!(found.parent.as_deref(), parent);
        assert_hash(found.hash.as_deref());
    }
    match module_path(&repo.0, "nope.rs", "rust").unwrap() {
        ModulePathAnswer::NotFound { file, hash, language, .. } => {
            assert_eq!(file, "nope.rs");
            assert_eq!(language, "rust");
            assert_eq!(hash, None);
        }
        other => panic!("expected not found: {other:?}"),
    }
    assert!(matches!(module_path(&repo.0, "pkg/mod.py", "go").unwrap(), ModulePathAnswer::Unsupported { .. }));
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
        let answer = imports(&repo.0, file).unwrap();
        assert_eq!(answer.file, file);
        assert_hash(answer.hash.as_deref());
        assert!(!answer.stale);
        assert!(answer.not_indexed.is_none());
        assert_eq!(answer.imports.len(), expected.len(), "{file}");
        for (actual, (line, text, names, from)) in answer.imports.iter().zip(expected) {
            assert_eq!((actual.line, actual.text.as_str(), actual.from.as_deref()), (line, text, from), "{file}:{line}");
            assert_eq!(actual.names, names, "{file}:{line}");
        }
    }
    let answer = imports(&repo.0, "Cargo.toml").unwrap();
    assert_eq!(answer.file, "Cargo.toml");
    assert_hash(answer.hash.as_deref());
    assert!(answer.not_indexed.is_some());
    assert!(answer.imports.is_empty());
}

#[test]
fn inline_check_real_ccting() {
    let repo = Repo::new();
    for (id, expected) in [
        ("src/lib.rs::plus_one", InlineVerdict::Inlinable { body: "x + 1".into(), params: vec![ting::InlineParam { name: "x".into(), text: "x: i32".into() }] }),
        ("pkg/mod.py::Box::method", InlineVerdict::Inlinable { body: "1".into(), params: vec![ting::InlineParam { name: "self".into(), text: "self".into() }] }),
        ("src/lib.rs::two", InlineVerdict::Refused { reason: RefusalReason::Defer }),
        ("pkg/mod.py::gen", InlineVerdict::Refused { reason: RefusalReason::Defer }),
        ("src/lib.rs::spawner", InlineVerdict::Refused { reason: RefusalReason::Spawn }),
        ("src/lib.rs::early", InlineVerdict::Refused { reason: RefusalReason::MultiReturn }),
        ("src/lib.rs::effect_target", InlineVerdict::Refused { reason: RefusalReason::SideEffectArg }),
        ("src/lib.rs::sequence", InlineVerdict::Refused { reason: RefusalReason::NotSingleStatement }),
    ] {
        let answer = inline_check(&repo.0, id).unwrap();
        let InlineCheckLookup::Checked(Lookup::Answered(answer)) = answer else { panic!("{id}: {answer:?}") };
        assert_eq!(answer.id, id);
        assert_eq!(answer.verdict, expected, "{id}");
        let file = id.split("::").next().unwrap();
        let entry = answer.files.iter().find(|entry| entry.file == file).unwrap();
        assert_hash(entry.hash.as_deref());
        assert!(!entry.stale);
        if id == "src/lib.rs::plus_one" || id == "src/lib.rs::effect_target" {
            assert!(answer.call_sites.iter().any(|site| site.file == "src/lib.rs" && site.line == 11 && site.verified && site.side_effects == (id == "src/lib.rs::effect_target")), "{id}: {:?}", answer.call_sites);
        }
    }
    match inline_check(&repo.0, "src/lib.rs::Thing").unwrap() {
        InlineCheckLookup::Unsupported { id, .. } => assert_eq!(id, "src/lib.rs::Thing"),
        other => panic!("expected unsupported: {other:?}"),
    }
    assert!(matches!(inline_check(&repo.0, "nope_nothing").unwrap(), InlineCheckLookup::Checked(Lookup::NotFound { .. })));
}
