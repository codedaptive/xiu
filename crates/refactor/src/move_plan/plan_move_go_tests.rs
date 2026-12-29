// codechi:test zit
use super::move_input_tests::{placed, refs, source};
use crate::{plan_move, MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite};
use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, ImportLine, PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace};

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
            module_path: path.map(String::from), ..Default::default()
        });
        facts.contents.insert(file.into(), text.into());
        facts.imports.insert(file.into(), vec![]);
    }
    if let Some(((file, _, _), import)) = caller {
        facts.importers.insert(file.into());
        facts.imports.insert(file.into(), vec![import]);
    }
    let answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
    assert_eq!(plan_move(&facts, &answer), expected.map_err(|reason| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason: reason.into(),
    }), "{} -> {}", from.0, to.0);
}

#[test]
fn plan_move_go_package_names_and_remaining_uses() {
    for (case, old_path, new_path, old_name, new_name, import_text, alias, body, expected) in [
        ("equal names, unlike tails", "example.com/m/util", "example.com/m/lib", Some("helpers"), Some("helpers"),
            "import \"example.com/m/util\" // keep", None, "func Call() { helpers.F() }",
            Some("package client\nimport \"example.com/m/lib\" // keep\nfunc Call() { helpers.F() }\n")),
        ("different names, matching tails", "example.com/a/shared", "example.com/b/shared", Some("alpha"), Some("beta"),
            "import \"example.com/a/shared\"", None, "func Call() { alpha.F() }", None),
        ("unknown old name", "example.com/m/util", "example.com/m/lib", None, Some("helpers"),
            "import \"example.com/m/util\"", None, "func Call() { helpers.F() }", None),
        ("unknown destination name", "example.com/m/util", "example.com/m/lib", Some("helpers"), None,
            "import \"example.com/m/util\"", None, "func Call() { helpers.F() }", None),
        ("empty old name", "example.com/m/util", "example.com/m/lib", Some(""), Some("helpers"),
            "import \"example.com/m/util\"", None, "func Call() { helpers.F() }", None),
        ("empty destination name", "example.com/m/util", "example.com/m/lib", Some("helpers"), Some(""),
            "import \"example.com/m/util\"", None, "func Call() { helpers.F() }", None),
        ("explicit alias", "example.com/m/util", "example.com/m/lib", None, None,
            "import dep \"example.com/m/util\" // keep", Some("dep"), "func Call() { dep.F() }",
            Some("package client\nimport dep \"example.com/m/lib\" // keep\nfunc Call() { dep.F() }\n")),
        ("remaining old use", "example.com/m/util", "example.com/m/lib", Some("helpers"), Some("helpers"),
            "import dep \"example.com/m/util\"", Some("dep"), "func Call() { dep.F(); dep.Keep() }", None),
    ] {
        let old = if case == "different names, matching tails" {
            "package alpha\nfunc F() {}\n"
        } else { "package helpers\nfunc F() {}\n" };
        let target = if case == "different names, matching tails" { "package beta\n" } else { "package helpers\n" };
        let mut symbol = SymbolPlace { id: "util/f.go::F".into(), file: "util/f.go".into(), name: "F".into(), ..source() };
        placed(&mut symbol, old);
        let client = format!("package client\n{import_text}\n{body}\n");
        let mut facts = go_facts(&symbol, old, target, &client, old_path, new_path);
        facts.modules.get_mut("util/f.go").unwrap().package_name = old_name.map(String::from);
        facts.modules.get_mut("lib/f.go").unwrap().package_name = new_name.map(String::from);
        facts.importers.insert("client/use.go".into());
        facts.imports.insert("client/use.go".into(), vec![ImportLine {
            line: 2, text: import_text.into(), names: alias.into_iter().map(String::from).collect(),
            from: Some(old_path.into()),
        }]);
        let answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
        match expected {
            Some(text) => assert_eq!(plan_move(&facts, &answer), Ok(vec![
                MoveWrite { path: "client/use.go".into(), text: text.into() },
                MoveWrite { path: "lib/f.go".into(), text: "package helpers\n\nfunc F() {}\n".into() },
                MoveWrite { path: "util/f.go".into(), text: "package helpers\n".into() },
            ]), "{case}"),
            None => {
                let error = plan_move(&facts, &answer).expect_err(case);
                assert_eq!(error.outcome, MoveOutcome::Refused, "{case}");
                assert_eq!(error.kind, Some(MoveRefusalKind::ImportRefused), "{case}");
                assert!(error.reason.starts_with("client/use.go:"), "{case}: {error:?}");
                let reason = error.reason.to_lowercase();
                assert!(if case == "remaining old use" { reason.contains("another use of the old package") }
                    else { reason.contains("equal known package names") }, "{case}: {error:?}");
            }
        }
    }
}

fn go_facts<'a>(
    symbol: &'a SymbolPlace, old: &str, target: &str, client: &str, old_path: &str, new_path: &str,
) -> MoveInput<'a> {
    let files = [
        ("util/f.go", old_path, old), ("lib/f.go", new_path, target),
        ("client/use.go", old_path, client),
    ];
    MoveInput {
        source: symbol, target: "lib/f.go", language: "go", importers: BTreeSet::new(),
        modules: files.iter().map(|(file, path, _)| ((*file).into(), FileModulePath {
            file: (*file).into(), language: "go".into(), hash: Some("old".into()),
            module_path: Some((*path).into()), package_name: Some("helpers".into()), ..Default::default()
        })).collect(),
        imports: files.iter().map(|(file, _, _)| ((*file).into(), vec![])).collect(),
        symbols: BTreeMap::from([(symbol.file.clone(), vec![])]),
        contents: files.iter().map(|(file, _, text)| ((*file).into(), (*text).into())).collect(),
        separators: BTreeMap::new(), folder_has_init: false, siblings_have_init: false, init_path: String::new(),
    }
}

#[test]
fn plan_move_go_obsolete_import_requires_equivalent_safe_binding() {
    let old = "package helpers\nfunc F() {}\n";
    let mut symbol = SymbolPlace { id: "util/f.go::F".into(), file: "util/f.go".into(), name: "F".into(), ..source() };
    placed(&mut symbol, old);
    for (case, old_line, new_line, old_alias, new_alias, body, expected) in [
        ("equivalent unaliased", "import \"example.com/m/util\"", "import \"example.com/m/lib\"",
            None::<&str>, None::<&str>, "func Call() { helpers.F() }",
            Ok("package client\nimport \"example.com/m/lib\"\nfunc Call() { helpers.F() }\n")),
        ("shared line", "import \"example.com/m/util\"; var X = 1", "import \"example.com/m/lib\"",
            None, None, "func Call() { helpers.F() }", Err("an import line shared with other code")),
        ("old binding remains in use", "import \"example.com/m/util\"", "import \"example.com/m/lib\"",
            None, None, "func Call() { helpers.F(); helpers.Keep() }",
            Err("an import with another use of the old package")),
    ] {
        let client = format!("package client\n{old_line}\n{new_line}\n{body}\n");
        let mut facts = go_facts(&symbol, old, "package helpers\n", &client, "example.com/m/util", "example.com/m/lib");
        facts.importers.insert("client/use.go".into());
        facts.imports.insert("client/use.go".into(), vec![
            ImportLine { line: 2, text: old_line.into(), names: old_alias.into_iter().map(String::from).collect(),
                from: Some("example.com/m/util".into()) },
            ImportLine { line: 3, text: new_line.into(), names: new_alias.into_iter().map(String::from).collect(),
                from: Some("example.com/m/lib".into()) },
        ]);
        let answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
        match expected {
            Ok(text) => assert_eq!(plan_move(&facts, &answer), Ok(vec![
                MoveWrite { path: "client/use.go".into(), text: text.into() },
                MoveWrite { path: "lib/f.go".into(), text: "package helpers\n\nfunc F() {}\n".into() },
                MoveWrite { path: "util/f.go".into(), text: "package helpers\n".into() },
            ]), "{case}"),
            Err(reason) => {
                let error = plan_move(&facts, &answer).expect_err(case);
                assert_eq!(error.outcome, MoveOutcome::Refused, "{case}");
                assert_eq!(error.kind, Some(MoveRefusalKind::ImportRefused), "{case}");
                let located = error.reason.strip_prefix("client/use.go: ").expect(case);
                let detail = located.strip_prefix("line 2: ").expect(case);
                assert_eq!(detail, format!("{reason} cannot be rewritten safely; nothing was changed"), "{case}");
            }
        }
    }
}

#[test]
fn plan_move_go_bare_refusal_existing_destination_and_dot_import() {
    let old = "package helpers\nfunc F() {}\n";
    let mut symbol = SymbolPlace { id: "util/f.go::F".into(), file: "util/f.go".into(), name: "F".into(), ..source() };
    placed(&mut symbol, old);
    let target = "package helpers\nfunc Call() { F() }\n";
    let mut facts = go_facts(&symbol, old, target, "package helpers\n", "example.com/m/util", "example.com/m/lib");
    facts.importers.insert("lib/f.go".into());
    let mut answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
    answer.places.push(ReferencePlace {
        file: "lib/f.go".into(), line: 2, col: 14, end_col: 15, kind: PlaceKind::Use, verified: true,
    });
    assert_eq!(plan_move(&facts, &answer), Ok(vec![
        MoveWrite { path: "lib/f.go".into(), text: "package helpers\nfunc Call() { F() }\n\nfunc F() {}\n".into() },
        MoveWrite { path: "util/f.go".into(), text: "package helpers\n".into() },
    ]));

    let mut failures = Vec::new();
    for (case, import_text, import_path, alias, reason) in [
        ("bare use with destination already imported", "import \"example.com/m/lib\"",
            "example.com/m/lib", None, "bare"),
        ("dot import with bare use", "import . \"example.com/m/util\"",
            "example.com/m/util", Some("."), "dot"),
    ] {
        let client = format!("package helpers\n{import_text}\nfunc Call() {{ F() }}\n");
        let mut facts = go_facts(&symbol, old, "package helpers\n", &client, "example.com/m/util", "example.com/m/lib");
        facts.importers.insert("client/use.go".into());
        facts.imports.insert("client/use.go".into(), vec![ImportLine {
            line: 2, text: import_text.into(), names: alias.into_iter().map(String::from).collect(),
            from: Some(import_path.into()),
        }]);
        let mut answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
        answer.places.push(ReferencePlace {
            file: "client/use.go".into(), line: 3, col: 14, end_col: 15, kind: PlaceKind::Use, verified: true,
        });
        let result = plan_move(&facts, &answer);
        let valid = match &result {
            Err(error) => {
                let message = error.reason.to_lowercase();
                error.outcome == MoveOutcome::Refused
                    && error.kind == Some(MoveRefusalKind::ImportRefused)
                    && message.starts_with("client/use.go:")
                    && message.contains(reason)
            }
            Ok(_) => false,
        };
        if !valid { failures.push(format!("{case}: {result:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn plan_move_go_bare_refusal_insertion_requires_remaining_verified_use() {
    let old = "package helpers\nfunc F() { F() }\n";
    let mut symbol = SymbolPlace { id: "util/f.go::F".into(), file: "util/f.go".into(), name: "F".into(), ..source() };
    placed(&mut symbol, old);
    for (case, file, line, col, verified, inserted) in [
        ("remaining verified use", "client/use.go", 2, 14, true, true),
        ("name-only use and unrelated import", "client/use.go", 3, 14, false, false),
    ] {
        let client = if !verified {
            "package helpers\nimport \"example.com/m/unrelated\"\nfunc Call() { F() }\n"
        } else { "package helpers\nfunc Call() { F() }\n" };
        let mut facts = go_facts(&symbol, old, "package helpers\n", client, "example.com/m/util", "example.com/m/lib");
        if !verified {
            facts.imports.insert("client/use.go".into(), vec![ImportLine {
                line: 2, text: "import \"example.com/m/unrelated\"".into(), names: vec![],
                from: Some("example.com/m/unrelated".into()),
            }]);
        }
        facts.importers.insert("client/use.go".into());
        let mut answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
        answer.places.push(ReferencePlace { file: file.into(), line, col, end_col: col + 1, kind: PlaceKind::Use, verified });
        let error = plan_move(&facts, &answer).expect_err(case);
        assert_eq!(error.outcome, MoveOutcome::Refused, "{case}");
        assert_eq!(error.kind, Some(MoveRefusalKind::ImportRefused), "{case}");
        let reason = error.reason.to_lowercase();
        assert!(reason.starts_with("client/use.go:") && if inserted {
            reason.contains("bare")
        } else {
            reason.contains("verified use")
        }, "{case}: {error:?}");
    }
    let mut facts = go_facts(&symbol, old, "package helpers\n", "package helpers\n",
        "example.com/m/util", "example.com/m/lib");
    facts.importers.insert("util/f.go".into());
    let mut answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
    answer.places.push(ReferencePlace {
        file: "util/f.go".into(), line: 2, col: 11, end_col: 12, kind: PlaceKind::Use, verified: true,
    });
    assert_eq!(plan_move(&facts, &answer), Ok(vec![
        MoveWrite { path: "lib/f.go".into(), text: "package helpers\n\nfunc F() { F() }\n".into() },
        MoveWrite { path: "util/f.go".into(), text: "package helpers\n".into() },
    ]), "recursive use moves with source");
}
