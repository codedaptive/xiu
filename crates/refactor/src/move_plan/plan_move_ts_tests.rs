use super::move_input_tests::{placed, refs};
use crate::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, TsOptions, TsPolicy, plan_move_ts};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use ting::{
    FakeTing, FileHash, FileImports, FileModulePath, ImportLine, ImportsAnswer, ModulePathAnswer,
    PlaceKind, ReferencePlace, SymbolPlace, Ting,
};

#[test]
fn plan_move_ts_import_refusals() {
    let mut source = SymbolPlace {
        id: "old.ts::X".into(), name: "X".into(), kind: "interface".into(), file: "old.ts".into(),
        start_line: 1, end_line: 1, start_byte: 0, end_byte: 0, hash: "old".into(),
    };
    let declaration = "export interface X {}\n";
    placed(&mut source, declaration);
    let combined = "export type { X as Z } from './old';";
    for (text, binding, allow_reexports, allow_aliases, policy, reason) in [
        (combined, Some("type X as Z"), false, false, Some(TsPolicy::ReExport), "view.ts: line 2: re-export disabled"),
        (combined, Some("type X as Z"), true, false, Some(TsPolicy::Alias), "view.ts: line 2: alias disabled"),
        (combined, Some("type X as Z"), true, true, Some(TsPolicy::TypeImport), "view.ts: line 2: type import disabled"),
        ("import X from './old';", Some("X"), false, false, None, "view.ts: line 2: expected named bindings"),
        ("type Y = X;", None, false, false, Some(TsPolicy::TypeImport), "old.ts: type import disabled"),
    ] {
        let files = [("old.ts", "old"), ("new.ts", "new"), ("view.ts", "view")];
        let mut facts = MoveInput {
            source: &source, target: "new.ts", language: "typescript", importers: BTreeSet::new(),
            modules: files.map(|(file, module)| (file.into(), FileModulePath {
                file: file.into(), hash: Some("old".into()), language: "typescript".into(),
                module_path: Some(module.into()), ..Default::default()
            })).into(),
            imports: files.map(|(file, _)| (file.into(), vec![])).into(),
            symbols: files.map(|(file, _)| (file.into(), vec![])).into(),
            separators: files.map(|(file, _)| (file.into(), "\n".into())).into(),
            contents: BTreeMap::from([("old.ts".into(), declaration.into()), ("new.ts".into(), String::new())]),
            folder_has_init: false, siblings_have_init: false, init_path: String::new(),
        };
        let (file, kind) = if let Some(name) = binding {
            facts.contents.insert("view.ts".into(), format!("\n{text}\n"));
            facts.imports.insert("view.ts".into(), vec![ImportLine {
                line: 2, text: text.into(), names: vec![name.into()], from: Some("./old".into()),
            }]);
            ("view.ts", PlaceKind::Import)
        } else {
            facts.contents.insert("old.ts".into(), format!("{declaration}{text}\n"));
            ("old.ts", PlaceKind::Use)
        };
        facts.importers.insert(file.into());
        let mut answer = refs();
        answer.id.clone_from(&source.id);
        let col = u32::try_from(text.find('X').unwrap()).unwrap();
        answer.places.push(ReferencePlace { file: file.into(), line: 2, col, end_col: col + 1, kind, verified: true });
        let options = TsOptions { allow_reexports, allow_aliases, allow_type_imports: false, ..Default::default() };
        assert_eq!(plan_move_ts(&facts, &answer, &options), Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused), policy, reason: reason.into(),
        }), "{text}: {reason}");
    }
}

#[test]
fn plan_move_ts_rows() {
    let rows = [
        ("node16", "typescript", Some("node16"), None, false, false, false, Some("./new/index.js"), Some("../new/index.js")),
        ("node18", "typescript", Some("node18"), None, false, false, false, Some("./new/index.js"), Some("../new/index.js")),
        ("node20 tsx", "tsx", Some("node20"), None, false, false, false, Some("./new/index.js"), Some("../new/index.js")),
        ("nodenext", "typescript", Some("nodenext"), None, false, false, false, Some("./new/index.js"), Some("../new/index.js")),
        ("module fallback", "typescript", None, Some("nodenext"), false, false, false, Some("./new/index.js"), Some("../new/index.js")),
        ("moduleResolution wins", "typescript", Some("classic"), Some("nodenext"), false, false, false, Some("./new/index"), Some("../new/index")),
        ("node10 folder evidence", "typescript", Some("node10"), None, true, false, false, Some("./new"), Some("../new")),
        ("bundler folder evidence", "typescript", Some("bundler"), None, true, false, false, Some("./new"), Some("../new")),
        ("node10 no folder evidence", "typescript", Some("node10"), None, false, false, false, Some("./new/index"), Some("../new/index")),
        ("classic keeps index", "typescript", Some("classic"), None, true, false, false, Some("./new/index"), Some("../new/index")),
        ("no config keeps index", "typescript", None, None, true, false, false, Some("./new/index"), Some("../new/index")),
        ("same mode different styles", "typescript", Some("classic"), None, false, false, false, Some("./new/index.js"), Some("../new/index.ts")),
        ("mixed styles refused", "typescript", Some("classic"), None, false, false, false, None, Some("src/deep/consumer.ts")),
        ("inherited", "typescript", None, None, false, true, false, Some("./new/index.js"), Some("../new/index.js")),
        ("different importers", "typescript", Some("node16"), None, false, false, true, Some("./new/index.js"), Some("../new/index")),
        ("package extends", "typescript", None, None, false, true, true, None, None),
        ("unreadable config", "typescript", None, None, false, false, true, None, None),
        ("missing C1", "typescript", None, None, false, false, false, None, Some("src/deep/consumer.ts")),
        ("missing C2", "typescript", None, None, false, false, false, None, Some("src/consumer.ts")),
        ("missing symbols", "typescript", None, None, false, false, false, None, Some("src/old.ts")),
        ("absent target", "typescript", None, None, false, false, false, None, Some("src/new/index.ts")),
    ];
    for (name, language, mode, module, folder, inherit, different, first, second) in rows {
        let (old, target) = match language {
            "tsx" => ("src/old.tsx", "src/new/index.tsx"),
            _ => ("src/old.ts", "src/new/index.ts"),
        };
        let source_text = "export function f() {}\n";
        let mut source = SymbolPlace {
            id: format!("{old}::f"), name: "f".into(), kind: "function".into(), file: old.into(),
            start_line: 1, end_line: 1, start_byte: 0, end_byte: 0, hash: "old".into(),
        };
        placed(&mut source, source_text);
        let other = if folder { "./folder" } else if name == "same mode different styles" { "./other.js" } else { "./other" };
        let importer = format!("import {{ f }} from './old';\nimport '{other}';\nf();\n");
        let deep_other = if folder { "../folder" } else if name == "same mode different styles" { "../other.ts" }
            else if name == "mixed styles refused" { "../other.js" } else { "../other" };
        let extra = if name == "mixed styles refused" { "import '../extra';\n" } else { "" };
        let deep = format!("import {{ f }} from '../old';\nimport '{deep_other}';\n{extra}f();\n");
        let files = [(old, "src/old", source_text), (target, "src/new/index", "export const value = 1;\n"),
            ("src/consumer.ts", "src/consumer", importer.as_str()), ("src/deep/consumer.ts", "src/deep/consumer", deep.as_str())];
        let mut ting = FakeTing::default();
        let mut modules = BTreeMap::new();
        let evidence = folder.then_some(("src/folder/index.ts", "src/folder/index", ""));
        for (file, module_path, _) in files.into_iter().chain(evidence) {
            ting.module_paths.insert((file.into(), language.into()), Ok(ModulePathAnswer::Found(FileModulePath {
                file: file.into(), hash: Some("old".into()), language: language.into(), module_path: Some(module_path.into()),
                ..Default::default()
            })));
            let ModulePathAnswer::Found(answer) = ting.module_path(Path::new("."), file, language).unwrap() else { panic!("{name}: missing C1") };
            modules.insert(file.into(), answer);
        }
        let mut imports = BTreeMap::new();
        for (file, _, _) in files {
            let lines = match file {
                "src/consumer.ts" => vec![
                    ImportLine { line: 1, text: "import { f } from './old';".into(), names: vec!["f".into()], from: Some("./old".into()) },
                    ImportLine { line: 2, text: format!("import '{other}';"), names: vec![], from: Some(other.into()) },
                ],
                "src/deep/consumer.ts" => vec![
                    ImportLine { line: 1, text: "import { f } from '../old';".into(), names: vec!["f".into()], from: Some("../old".into()) },
                    ImportLine { line: 2, text: format!("import '{deep_other}';"), names: vec![], from: Some(deep_other.into()) },
                ],
                _ => vec![],
            };
            let mut lines = lines;
            if file == "src/deep/consumer.ts" && !extra.is_empty() {
                lines.push(ImportLine { line: 3, text: "import '../extra';".into(), names: vec![], from: Some("../extra".into()) });
            }
            ting.imports.insert(file.into(), Ok(ImportsAnswer::Found(FileImports {
                file: file.into(), hash: Some("old".into()), imports: lines, not_indexed: None, files: None,
            })));
            let ImportsAnswer::Found(c2) = ting.imports(Path::new("."), file).unwrap() else { panic!("{name}: missing C2") };
            imports.insert(file.into(), c2.imports);
        }
        let mut facts = MoveInput {
            source: &source, target, language, importers: BTreeSet::from(["src/consumer.ts".into(), "src/deep/consumer.ts".into()]),
            modules, imports, symbols: BTreeMap::from([(source.file.clone(), vec![]), (target.into(), vec![])]),
            contents: files.into_iter().map(|(path, _, text)| (path.into(), text.into())).collect(),
            separators: files.into_iter().map(|(path, _, _)| (path.into(), "\n".into())).collect(),
            folder_has_init: false, siblings_have_init: false, init_path: String::new(),
        };
        let mut answer = refs();
        answer.id.clone_from(&source.id);
        let place = |file: &str, line, col, kind| ReferencePlace {
            file: file.into(), line, col, end_col: col + 1, kind, verified: true,
        };
        answer.places.push(place(&source.file, 1, 16, PlaceKind::Definition));
        for file in &facts.importers {
            answer.places.push(place(file, 1, 9, PlaceKind::Import));
            let line = if file == "src/deep/consumer.ts" && !extra.is_empty() { 4 } else { 3 };
            answer.places.push(place(file, line, 0, PlaceKind::Use));
        }
        answer.files = std::iter::once(&source.file).chain(&facts.importers).map(|file| FileHash {
            file: file.clone(), hash: Some("old".into()), stale: false,
        }).collect();
        match name {
            "missing C1" => { facts.modules.remove("src/deep/consumer.ts"); }
            "missing C2" => { facts.imports.remove("src/consumer.ts"); }
            "missing symbols" => { facts.symbols.remove(&source.file); }
            "absent target" => facts.modules.get_mut(target).unwrap().hash = None,
            _ => {}
        }
        let read_config = |path: &str| {
            if name == "no config keeps index" { return Ok(None); }
            if name == "unreadable config" && path == "src/tsconfig.json" { return Err(String::from("unreadable")); }
            if path == "src/deep/tsconfig.json" && different && first.is_some() {
                return Ok(Some((None, Some("classic".into()), None)));
            }
            if path == "src/tsconfig.json" {
                let extends = if name == "package extends" { Some("shared-config".into()) }
                    else if inherit { Some("../base.json".into()) } else { None };
                return Ok(Some((extends, mode.map(String::from), module.map(String::from))));
            }
            if path == "base.json" && inherit { return Ok(Some((None, Some("node16".into()), None))); }
            Ok(None)
        };
        let result = plan_move_ts(&facts, &answer, &TsOptions {
            read_config: &read_config,
            allow_aliases: true,
            allow_reexports: true,
            allow_type_imports: true,
        });
        match (first, second) {
            (Some(first), Some(second)) => {
                let writes = result.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                let text = |path: &str| writes.iter().find(|write| write.path == path).unwrap_or_else(|| panic!("{name}: {path}")).text.as_str();
                assert_eq!(text(old), "", "{name}");
                assert_eq!(text(target), "export const value = 1;\n\nexport function f() {}\n", "{name}");
                assert_eq!(text("src/consumer.ts"), format!("import {{ f }} from '{first}';\nimport '{other}';\nf();\n"), "{name}");
                assert_eq!(text("src/deep/consumer.ts"), format!("import {{ f }} from '{second}';\nimport '{deep_other}';\nf();\n"), "{name}");
            }
            (_, path) => {
                let error = result.unwrap_err();
                assert_eq!(error.outcome, MoveOutcome::Refused, "{name}");
                assert_eq!(error.policy, None, "{name}");
                if name == "mixed styles refused" {
                    assert_eq!(error.reason, "src/deep/consumer.ts: ambiguous relative import extensions", "{name}");
                } else {
                    assert!(error.reason.contains(path.unwrap_or("src/tsconfig.json")), "{name}: {error:?}");
                }
            }
        }
    }
}
