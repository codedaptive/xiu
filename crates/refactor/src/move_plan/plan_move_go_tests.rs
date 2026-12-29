use super::move_input_tests::{placed, refs, source};
use crate::{plan_move, MoveInput, MoveOutcome, MoveRefusal, MoveWrite};
use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, ImportLine, ReferencesAnswer, SymbolPlace};

#[test]
fn plan_move_go_rows() {
    let old = ("old/f.go", Some("example.com/m/old"), "package old\nfunc F() {}\n");
    let new = ("util/other.go", Some("example.com/m/util"), "package helpers\n");
    let import = ImportLine {
        line: 2, text: "import dep \"example.com/m/old\"".into(),
        names: vec!["dep".into()], from: Some("example.com/m/old".into()),
    };
    let client = ("client/use.go", Some("example.com/m/client"),
        "package client\nimport dep \"example.com/m/old\"\nfunc Call() { dep.F() }\n");
    let main = ("cmd/main.go", None, "package main\nimport dep \"example.com/m/old\"\nfunc main() { dep.F() }\n");
    let external = ("old/f_test.go", None, "package old_test\nfunc F() {}\n");
    let outside = ("loose.go", None, "package loose\n");
    for (from, to, caller, expected) in [
        (old, new, Some(client), Ok(vec![
            MoveWrite { path: "client/use.go".into(),
                text: "package client\nimport dep \"example.com/m/util\"\nfunc Call() { dep.F() }\n".into() },
            MoveWrite { path: "old/f.go".into(), text: "package old\n".into() },
            MoveWrite { path: "util/other.go".into(), text: "package helpers\n\nfunc F() {}\n".into() },
        ])),
        (old, new, Some(main), Err("cmd/main.go: no module path")),
        (external, new, None, Err("old/f_test.go: no module path")),
        (old, outside, None, Err("loose.go: no module path")),
    ] {
        check_existing_move("go", "F", from, to, caller.map(|file| (file, import.clone())), expected);
    }
}

type File<'a> = (&'a str, Option<&'a str>, &'a str);

pub(super) fn check_existing_move(
    language: &str, name: &str, from: File<'_>, to: File<'_>, caller: Option<(File<'_>, ImportLine)>,
    expected: Result<Vec<MoveWrite>, &str>,
) {
    let mut symbol = SymbolPlace {
        id: format!("{}::{name}", from.0), file: from.0.into(), name: name.into(), ..source()
    };
    placed(&mut symbol, from.2);
    let mut facts = MoveInput {
        source: &symbol, target: to.0, language, importers: BTreeSet::new(), modules: BTreeMap::new(),
        imports: BTreeMap::new(), symbols: BTreeMap::from([(symbol.file.clone(), vec![])]),
        contents: BTreeMap::new(), separators: BTreeMap::new(),
        folder_has_init: false, siblings_have_init: false, init_path: String::new(),
    };
    for (file, path, text) in [from, to].into_iter().chain(caller.as_ref().map(|(file, _)| *file)) {
        facts.modules.insert(file.into(), FileModulePath {
            file: file.into(), hash: Some("old".into()), language: language.into(),
            module_path: path.map(String::from), crate_name: None, parent: None, files: None,
        });
        facts.contents.insert(file.into(), text.into());
        facts.imports.insert(file.into(), vec![]);
    }
    if let Some(((file, _, _), import)) = caller {
        facts.importers.insert(file.into());
        facts.imports.insert(file.into(), vec![import]);
    }
    let before = facts.contents.clone();
    let answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
    assert_eq!(plan_move(&facts, &answer), expected.map_err(|reason| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, reason: reason.into(),
    }), "{} -> {}", from.0, to.0);
    assert_eq!(facts.contents, before, "{} -> {}", from.0, to.0);
}
