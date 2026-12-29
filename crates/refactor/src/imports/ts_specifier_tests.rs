use super::ts_specifier;
use crate::MoveInput;
use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, ImportLine, SymbolPlace};

pub(super) fn source() -> SymbolPlace {
    SymbolPlace {
        file: "src/old.ts".into(), name: "f".into(), kind: "function".into(), id: "src/old.ts::f".into(),
        hash: "old".into(), start_line: 1, end_line: 1, start_byte: 0, end_byte: 22,
    }
}

fn c1(file: &str, module: &str) -> FileModulePath {
    FileModulePath {
        file: file.into(), language: "typescript".into(), hash: Some("old".into()),
        module_path: Some(module.into()), ..Default::default()
    }
}

pub(super) fn input<'a>(
    source: &'a SymbolPlace, target: &'a str, path: &str, imports: Vec<ImportLine>,
) -> MoveInput<'a> {
    let modules = [source.file.as_str(), target, path].into_iter().map(|file| {
        (file.into(), c1(file, file.rsplit_once('.').unwrap().0))
    }).collect();
    let text = imports.iter().map(|i| i.text.as_str()).collect::<Vec<_>>().join("\n");
    MoveInput {
        source, target, language: "typescript", importers: BTreeSet::from([path.into()]), modules,
        imports: BTreeMap::from([(path.into(), imports)]), symbols: BTreeMap::new(),
        contents: BTreeMap::from([(path.into(), text)]), separators: BTreeMap::new(),
        folder_has_init: false, siblings_have_init: false, init_path: String::new(),
    }
}

#[test]
fn ts_specifier_rows() {
    let source = source();
    for (mode, target, path, other, expected) in [
        ("node16", "src/new.ts", "src/a.ts", "", "./new.js"),
        ("node18", "new/index.tsx", "src/ui/a.tsx", "./folder", "../../new/index.js"),
        ("node20", "src/new/index.mts", "src/a.ts", "./folder", "./new/index.mjs"),
        ("nodenext", "src/new.cts", "a.ts", "./file.ts", "./src/new.cjs"),
        ("", "src/new.ts", "src/a.ts", "", "./new"),
        ("", "src/new.ts", "src/a.ts", "pkg/sub.js", "./new"),
        ("", "src/new.tsx", "src/a.ts", "./file.js", "./new.js"),
        ("", "src/new.ts", "src/a.ts", "./file.jsx", "./new.js"),
        ("", "src/new.ts", "src/a.ts", "./file.mjs", "./new.js"),
        ("", "src/new.ts", "src/a.ts", "./file.cjs", "./new.js"),
        ("", "src/new.ts", "src/a.ts", "./file.tsx", "./new.ts"),
        ("", "src/new.ts", "src/a.ts", "./file.mts", "./new.ts"),
        ("", "src/new.ts", "src/a.ts", "./file.cts", "./new.ts"),
        ("classic", "src/new.mts", "src/a.ts", "./file.js", "./new.mjs"),
        ("classic", "src/new.tsx", "src/a.ts", "./file.ts", "./new.tsx"),
        ("classic", "src/new/index.ts", "src/a.ts", "./folder", "./new/index"),
        ("bundler", "src/new/index.ts", "src/a.ts", "./folder", "./new"),
        ("node10", "src/new/index.ts", "src/ui/a.ts", "../folder", "../new"),
        ("node10", "src/new/index.ts", "src/a.ts", "./file", "./new/index"),
        ("bundler", "src/new/index.ts", "src/a.ts", "./unknown", "./new/index"),
        ("bundler", "src/new/index.ts", "src/a.ts", "./folder/index", "./new/index"),
        ("bundler", "src/new/index.ts", "src/a.ts", "../folder", "./new/index"),
        ("", "src.ts", "src/a.ts", "", "../src"),
    ] {
        let imports = if other.is_empty() { vec![] } else { vec![ImportLine {
            line: 1, text: format!("import '{other}';"), names: vec![], from: Some(other.into()),
        }] };
        let mut facts = input(&source, target, path, imports);
        for (file, module) in [("src/file.ts", "src/file"), ("src/folder/index.ts", "src/folder/index")] {
            facts.modules.insert(file.into(), c1(file, module));
        }
        assert_eq!(ts_specifier(&facts, path, mode, &BTreeSet::new()), Ok(expected.into()),
            "{mode} {target} {path} {other}");
    }
    for (case, mode, target, from, moved, expected) in [
        ("json only", "", "src/new.ts", &["./data.json"][..], false, "./new"),
        ("json ignored beside emitted", "", "src/new.ts", &["./data.json", "./other.js"][..], false, "./new.js"),
        ("emitted family", "", "src/new.cts", &["./a.js", "./b.mjs", "./c.jsx", "./d.cjs"][..], false, "./new.cjs"),
        ("source family", "", "src/new.mts", &["./a.ts", "./b.tsx", "./c.mts", "./d.cts"][..], false, "./new.mts"),
        ("rewritten omitted excluded", "", "src/new.ts", &["./old", "./other.js"][..], true, "./new.js"),
        ("rewritten emitted excluded", "", "src/new.ts", &["./old.js", "./other.ts"][..], true, "./new.ts"),
        ("node bypasses mixed", "node16", "src/new/index.mts", &["./a.js", "./b.ts", "./c"][..], false, "./new/index.mjs"),
        ("folder bypasses mixed", "bundler", "src/new/index.ts", &["./folder", "./a.js", "./b.ts"][..], false, "./new"),
    ] {
        let path = "src/a.ts";
        let imports = (1u32..).zip(from).map(|(line, from)| ImportLine {
            line, text: format!("import '{from}';"), names: vec![], from: Some((*from).into()),
        }).collect();
        let mut facts = input(&source, target, path, imports);
        facts.modules.insert("src/folder/index.ts".into(), c1("src/folder/index.ts", "src/folder/index"));
        let moved = if moved { BTreeSet::from([1]) } else { BTreeSet::new() };
        assert_eq!(ts_specifier(&facts, path, mode, &moved), Ok(expected.into()), "{case}");
    }
}

#[test]
fn ts_specifier_refuses_an_ambiguous_old_folder() {
    let source = source();
    let path = "src/a.ts";
    let imports = vec![ImportLine {
        line: 1, text: "import { f } from './old';".into(), names: vec!["f".into()], from: Some("./old".into()),
    }];
    let mut facts = input(&source, "src/new.ts", path, imports);
    facts.modules.insert("src/old/index.ts".into(), c1("src/old/index.ts", "src/old/index"));
    assert!(ts_specifier(&facts, path, "bundler", &BTreeSet::from([1])).is_err());
}

#[test]
fn ts_specifier_checks_the_original_against_c1() {
    let source = source();
    for (from, ok) in [
        ("../old", true), ("./../old.ts", true), ("../old.js", true), ("../old.mjs", false),
        ("./old", false), ("old", false), ("@alias/old", false), ("../../../src/old", false),
    ] {
        let path = "src/ui/a.ts";
        let imports = vec![ImportLine {
            line: 1, text: format!("import {{ f }} from '{from}';"), names: vec!["f".into()], from: Some(from.into()),
        }];
        let facts = input(&source, "src/new.ts", path, imports);
        let result = ts_specifier(&facts, path, "", &BTreeSet::from([1]));
        if ok { assert_eq!(result, Ok("../new".into()), "{from}"); }
        else { assert!(result.is_err(), "{from}"); }
    }
}
