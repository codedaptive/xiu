// codechi:test zit
use super::{move_completeness, move_ting_answers, plan_move_files, read_move_files};
use crate::answer::{Answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::batch_verbs::WriteScope;
use crate::exit::exit_code_for;
use crate::symbol_verbs::{symbol_canonical, write_symbol_batch};
use files::{Disk, EntryKind, MemoryDisk};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ting::{Completeness, FakeTing, FileHash, FileImports, FileModulePath, FileSymbols, ImportLine,
    ImportsAnswer, ModulePathAnswer, PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace,
    SymbolsInAnswer};

const TARGET: &str = "lib/f.go";

struct Row {
    importer: &'static str,
    client: &'static str,
    module: &'static str,
    package: &'static str,
    dot_import: Option<&'static str>,
    use_line: u32,
    refusal: &'static str,
}

#[test]
fn move_go_bare_insertion_refusal_leaves_the_batch_unwritten() {
    check(Row {
        importer: "util/use.go",
        client: "package helpers\nfunc Call() { F() }\n",
        module: "example.com/m/util",
        package: "helpers",
        dot_import: None,
        use_line: 2,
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
        dot_import: Some("import . \"example.com/m/util\""),
        use_line: 3,
        refusal: "a dot import whose bare uses cannot be checked",
    });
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
        col: 14,
        end_col: 15,
        kind: PlaceKind::Use,
        verified: true,
    };
    let line = row.client.lines().nth(usize::try_from(place.line - 1).unwrap()).unwrap();
    let start = usize::try_from(place.col).unwrap();
    let end = usize::try_from(place.end_col).unwrap();
    assert_eq!(line.get(start - 1..end + 2), Some(" F()"));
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
        let imports = row.dot_import.filter(|_| path == row.importer).into_iter()
            .map(|text| ImportLine {
                line: 2,
                text: text.into(),
                names: vec![".".into()],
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
    let run = || -> Result<Answer, Box<Answer>> {
        move_completeness(&refs)?;
        let answers = move_ting_answers(root, &ting, &source, TARGET, "go", &refs)?;
        let files = read_move_files(&disk, root, None, &[], &answers, &refs)?;
        let writes = plan_move_files(&files, &answers, &refs, &|_| None, &ting)?;
        let canonical = symbol_canonical(Verb::Move, &source.id, &Default::default());
        let scope = WriteScope { disk: &disk, repo: root, walls: None, stop: None };
        write_symbol_batch(Verb::Move, &canonical, writes, false, scope, &ting)
    };
    let answer = run().unwrap_or_else(|answer| *answer);
    assert_eq!(answer.outcome, Outcome::Refused, "{answer:?}");
    assert_eq!(exit_code_for(answer.outcome).number(), 1);
    assert_eq!(answer.kind, Some(RefusalKind::ImportRefused));
    let message = answer.reason.as_deref().unwrap();
    assert!(
        message.starts_with(&format!("{}:", row.importer)) && message.contains(row.refusal),
        "{message}"
    );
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
