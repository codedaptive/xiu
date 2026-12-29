// codechi:test zit
use super::{move_completeness, move_ting_answers, plan_move_files, read_move_files};
use crate::answer::{Outcome, RefusalKind};
use crate::args::Verb;
use crate::batch_verbs::WriteScope;
use crate::exit::exit_code_for;
use crate::symbol_verbs::{symbol_canonical, write_symbol_batch};
use files::{Disk, EntryKind, MemoryDisk};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ting::{Completeness, FakeTing, FileHash, FileImports, FileModulePath, FileSymbol, FileSymbols, ImportLine,
    ImportsAnswer, ModulePathAnswer, ParseCheckAnswer, PlaceKind, ReferencePlace, ReferencesAnswer,
    SymbolPlace, SymbolsInAnswer};

const TARGET: &str = "lib/f.go";

struct Row {
    importer: &'static str,
    client: &'static str,
    module: &'static str,
    package: &'static str,
    import: Option<(&'static str, Option<&'static str>)>,
    use_line: u32,
    use_col: u32,
    refusal: &'static str,
}

#[test]
fn move_go_bare_insertion_refusal_leaves_the_batch_unwritten() {
    check(Row {
        importer: "util/use.go",
        client: "package helpers\nfunc Call() { F() }\n",
        module: "example.com/m/util",
        package: "helpers",
        import: None,
        use_line: 2,
        use_col: 14,
        refusal: "a bare, stale or mismatched use of the moved name",
    });
}

#[test]
fn move_go_dot_import_refusal_leaves_the_batch_unwritten() {
    check(Row {
        importer: "client/use.go",
        client: "package client\nimport . \"example.com/m/util\"\nfunc Call() { F() }\n",
        module: "example.com/m/client",
        package: "client",
        import: Some(("import . \"example.com/m/util\"", Some("."))),
        use_line: 3,
        use_col: 14,
        refusal: "a dot import whose bare uses cannot be checked",
    });
}

#[test]
fn move_go_writer_parse_refusal_leaves_the_batch_unwritten() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    let source_path = "util/a.go";
    let target_path = "util/z.go";
    let source_text = "package helpers\nfunc F() {}\n";
    let target_text = "package helpers\n";
    let entries = [(source_path, source_text), (target_path, target_text)];
    for (path, text) in entries {
        let path = root.join(path);
        disk.create_dir_all(path.parent().unwrap()).unwrap();
        disk.write_new(&path, text.as_bytes()).unwrap();
    }
    let before = snapshot(&disk, root);
    let source = SymbolPlace {
        id: "util/a.go::F".into(), name: "F".into(), kind: "function".into(),
        file: source_path.into(), start_line: 2, end_line: 2, start_byte: 16, end_byte: 27,
        hash: files::hash_bytes(source_text.as_bytes()),
    };
    let refs = ReferencesAnswer {
        id: source.id.clone(), places: vec![ReferencePlace {
            file: source_path.into(), line: 2, col: 5, end_col: 6,
            kind: PlaceKind::Definition, verified: true,
        }],
        files: entries.iter().map(|(path, text)| FileHash {
            file: (*path).into(), hash: Some(files::hash_bytes(text.as_bytes())), stale: false,
        }).collect(),
        completeness: Completeness { complete: true, reasons: vec![] },
    };
    let mut ting = FakeTing::default();
    for (path, text) in entries {
        let hash = files::hash_bytes(text.as_bytes());
        ting.module_paths.insert((path.into(), "go".into()), Ok(ModulePathAnswer::Found(FileModulePath {
            file: path.into(), hash: Some(hash.clone()), language: "go".into(),
            module_path: Some("example.com/m/util".into()), package_name: Some("helpers".into()),
            ..Default::default()
        })));
        ting.imports.insert(path.into(), Ok(ImportsAnswer::Found(FileImports {
            file: path.into(), hash: Some(hash.clone()), imports: vec![], not_indexed: None, files: None,
        })));
        let symbols = if path == source_path {
            vec![FileSymbol {
                id: source.id.clone(), name: source.name.clone(), kind: source.kind.clone(),
                start_line: source.start_line, end_line: source.end_line,
                start_byte: source.start_byte, end_byte: source.end_byte,
            }]
        } else { vec![] };
        ting.symbols_in.insert(path.into(), Ok(SymbolsInAnswer::Found(FileSymbols {
            file: path.into(), hash, symbols,
        })));
    }
    move_completeness(&refs).unwrap();
    let answers = move_ting_answers(root, &ting, &source, target_path, "go", &refs).unwrap();
    let files = read_move_files(&disk, root, None, &[], &answers, &refs).unwrap();
    let writes = plan_move_files(&files, &answers, &refs, &|_| None, &ting).unwrap();
    assert_eq!(writes.iter().map(|write| (write.0.as_str(), write.3.as_slice())).collect::<Vec<_>>(),
        vec![(source_path, b"package helpers\n".as_slice()),
             (target_path, b"package helpers\n\nfunc F() {}\n".as_slice())]);
    assert_ne!(writes[0].3, writes[1].3);
    ting.parse_checks.insert(writes[1].3.clone(), Ok(ParseCheckAnswer::Errors(vec![])));
    let canonical = symbol_canonical(Verb::Move, &source.id, &Default::default());
    let scope = WriteScope { disk: &disk, repo: root, walls: None, stop: None };
    let answer = write_symbol_batch(Verb::Move, &canonical, writes, false, scope, &ting).unwrap_err();
    assert_eq!(answer.outcome, Outcome::Refused, "{answer:?}");
    assert_eq!(exit_code_for(answer.outcome).number(), 1);
    assert_eq!(answer.kind, Some(RefusalKind::ParseError));
    assert_eq!(answer.reason.as_deref(), Some("util/z.go would not parse"));
    assert_eq!(*ting.parse_check_paths.borrow(), vec![source_path, target_path]);
    assert_eq!(snapshot(&disk, root), before);
}

fn check(row: Row) {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    let old = "package helpers\nfunc F() {}\n";
    let entries = [("util/f.go", old, "example.com/m/util", "helpers"),
        (TARGET, "package helpers\n", "example.com/m/lib", "helpers"),
        (row.importer, row.client, row.module, row.package)];
    for (path, text, _, _) in entries {
        let path = root.join(path);
        disk.create_dir_all(path.parent().unwrap()).unwrap();
        disk.write_new(&path, text.as_bytes()).unwrap();
    }
    let before = snapshot(&disk, root);
    let source = SymbolPlace { id: "util/f.go::F".into(), name: "F".into(), kind: "function".into(),
        file: "util/f.go".into(), start_line: 2, end_line: 2, start_byte: 16, end_byte: 27,
        hash: files::hash_bytes(old.as_bytes()) };
    let place = ReferencePlace {
        file: row.importer.into(),
        line: row.use_line,
        col: row.use_col,
        end_col: row.use_col + 1,
        kind: PlaceKind::Use,
        verified: true,
    };
    let line = row.client.lines().nth(usize::try_from(place.line - 1).unwrap()).unwrap();
    let start = usize::try_from(place.col).unwrap();
    let end = usize::try_from(place.end_col).unwrap();
    assert_eq!(line.get(start..end), Some("F"));
    let refs = ReferencesAnswer { id: source.id.clone(),
        places: vec![place],
        files: entries.iter().map(|(path, text, _, _)| FileHash { file: (*path).into(),
            hash: Some(files::hash_bytes(text.as_bytes())), stale: false }).collect(),
        completeness: Completeness { complete: true, reasons: vec![] } };
    let mut ting = FakeTing::default();
    for (path, text, module, package) in entries {
        let hash = files::hash_bytes(text.as_bytes());
        ting.module_paths.insert((path.into(), "go".into()), Ok(ModulePathAnswer::Found(FileModulePath {
            file: path.into(), hash: Some(hash.clone()), language: "go".into(),
            module_path: Some(module.into()), package_name: Some(package.into()), ..Default::default()
        })));
        let imports = row.import.filter(|_| path == row.importer).into_iter()
            .map(|(text, alias)| ImportLine {
                line: 2,
                text: text.into(),
                names: alias.into_iter().map(String::from).collect(),
                from: Some("example.com/m/util".into()),
            })
            .collect();
        ting.imports.insert(path.into(), Ok(ImportsAnswer::Found(FileImports {
            file: path.into(), hash: Some(hash.clone()), imports, not_indexed: None, files: None,
        })));
        if path != row.importer {
            ting.symbols_in.insert(path.into(), Ok(SymbolsInAnswer::Found(FileSymbols {
                file: path.into(), hash, symbols: vec![],
            })));
        }
    }
    move_completeness(&refs).unwrap();
    let answers = move_ting_answers(root, &ting, &source, TARGET, "go", &refs).unwrap();
    let files = read_move_files(&disk, root, None, &[], &answers, &refs).unwrap();
    let answer = plan_move_files(&files, &answers, &refs, &|_| None, &ting).unwrap_err();
    assert_eq!(answer.outcome, Outcome::Refused, "{answer:?}");
    assert_eq!(exit_code_for(answer.outcome).number(), 1);
    assert_eq!(answer.kind, Some(RefusalKind::ImportRefused));
    let message = answer.reason.as_deref().unwrap();
    assert!(message.starts_with(&format!("{}:", row.importer)) && message.contains(row.refusal), "{message}");
    assert_eq!(snapshot(&disk, root), before);
}

fn snapshot(disk: &MemoryDisk, root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut pending = vec![root.to_path_buf()];
    let mut result = BTreeMap::new();
    while let Some(dir) = pending.pop() {
        for name in disk.read_dir(&dir).unwrap() {
            let path = dir.join(name);
            match disk.symlink_metadata(&path).unwrap().kind {
                EntryKind::Dir => {
                    result.insert(path.clone(), None);
                    pending.push(path);
                }
                EntryKind::File => {
                    result.insert(path.clone(), Some(disk.read(&path).unwrap()));
                }
                kind => panic!("unexpected entry {path:?}: {kind:?}"),
            }
        }
    }
    result
}
