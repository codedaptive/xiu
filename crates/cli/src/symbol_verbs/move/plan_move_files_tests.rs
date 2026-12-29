// codechi:test zut
use super::move_ting_answers_tests::{answers, refs, source};
use super::{move_ting_answers, plan_move_files, MoveAnswers, MoveFiles};
use crate::answer::{Outcome, RefusalKind};
use files::{Disk, Eol, MemoryDisk};
use std::path::Path;
use ting::{FakeTing, FileImports, FileModulePath, FileSymbol, FileSymbols, ImportsAnswer, Lookup,
    ModulePathAnswer, PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace, SymbolsInAnswer};

fn move_files(disk: &dyn Disk) -> MoveFiles<'_> {
    MoveFiles {
        disk,
        repo: Path::new("/"),
        walls: None,
        contents: Default::default(),
        folder_has_init: false,
        siblings_have_init: false,
        init_path: String::new(),
    }
}

#[test]
fn move_write_metadata() {
    let symbol = source();
    let disk = MemoryDisk::new();
    let mut files = move_files(&disk);
    let old = "/// é\r\npub fn f() {}\r\n";
    files.contents.insert("a.rs".into(), old.into());
    files.contents.insert("lib.rs".into(), "mod a;\n".into());
    let writes = plan_move_files(&files, &answers(&symbol), &refs(), &|_| None, &FakeTing::default()).unwrap();
    assert_eq!(writes.len(), 3);
    for (path, original, chars, text, changed, ending) in [
        ("a.rs", Some(old), 22, "", None, Eol::Crlf),
        ("b.rs", None, 0, old, Some((1, 2)), Eol::Crlf),
        ("lib.rs", Some("mod a;\n"), 7, "mod a;\nmod b;\n", Some((2, 2)), Eol::Lf),
    ] {
        let write = writes.iter().find(|w| w.0 == path).unwrap();
        assert_eq!(write.1, original.map(|s| files::hash_bytes(s.as_bytes())), "{path}");
        assert_eq!(write.2, chars, "{path}");
        assert_eq!(write.3, text.as_bytes(), "{path}");
        assert_eq!(write.4.0, changed, "{path}");
        assert_eq!(write.5, ending, "{path}");
    }
}

#[test]
fn move_refusal_mapping() {
    let mut symbol = source();
    (symbol.start_byte, symbol.end_byte) = (1, 14);
    let mut a = answers(&symbol);
    a.modules.get_mut("b.rs").unwrap().parent = None;
    let disk = MemoryDisk::new();
    let mut files = move_files(&disk);
    files.contents.insert("a.rs".into(), "\npub fn f() {}\n".into());
    for (language, outcome, kind) in [
        ("rust", Outcome::Refused, Some(RefusalKind::TargetRefused)),
        ("go", Outcome::Unavailable, None),
    ] {
        a.language = language;
        let error = plan_move_files(&files, &a, &refs(), &|_| None, &FakeTing::default()).unwrap_err();
        assert_eq!((error.outcome, error.kind), (outcome, kind), "{language}");
        assert!(error.reason.unwrap().starts_with("b.rs:"), "{language}");
    }
}

#[test]
fn tsx_type_import_insertion_refusal() {
    let disk = MemoryDisk::new();
    let config = Path::new("/home/.config/ccxiu/config.toml");
    disk.create_dir_all(config.parent().unwrap()).unwrap();
    disk.write_new(config, b"ts_allow_type_imports = false").unwrap();
    let mut files = move_files(&disk);
    files.contents.insert("a.tsx".into(), "export interface X {}\nlet x: X;\n".into());
    files.contents.insert("b.tsx".into(), String::new());
    let symbol = SymbolPlace {
        id: "a.tsx::X".into(), name: "X".into(), kind: "interface".into(), file: "a.tsx".into(),
        start_line: 1, end_line: 1, start_byte: 0, end_byte: 21, hash: "old".into(),
    };
    let a = MoveAnswers {
        source: &symbol, target: "b.tsx", language: "tsx", importers: ["a.tsx".into()].into(),
        modules: [("a.tsx", "a"), ("b.tsx", "b")].map(|(file, name)| (file.into(), FileModulePath {
            file: file.into(), hash: Some("old".into()), language: "tsx".into(),
            module_path: Some(name.into()), ..Default::default()
        })).into(),
        imports: [("a.tsx".into(), vec![]), ("b.tsx".into(), vec![])].into(),
        symbols: [("a.tsx".into(), vec![]), ("b.tsx".into(), vec![])].into(),
    };
    let references = ReferencesAnswer {
        id: symbol.id.clone(),
        places: vec![ReferencePlace {
            file: "a.tsx".into(), line: 2, col: 7, end_col: 8, kind: PlaceKind::Use, verified: true,
        }],
        ..refs()
    };
    let plan = || plan_move_files(&files, &a, &references, &|_| Some("/home".into()), &FakeTing::default());
    let error = plan().unwrap_err();
    assert_eq!((error.outcome, error.kind), (Outcome::Refused, Some(RefusalKind::ImportRefused)));
    let reason = error.reason.unwrap();
    assert!(reason.starts_with("a.tsx: type import disabled"), "{reason}");
    assert!(reason.contains("ts_allow_type_imports = true"), "{reason}");
    assert!(reason.contains("~/.config/ccxiu/config.toml"), "{reason}");

    disk.write_new(Path::new("/tsconfig.json"), br#"{"extends":"./missing: type import disabled"}"#).unwrap();
    let unrelated = plan().unwrap_err().reason.unwrap();
    assert!(unrelated.contains("missing: type import disabled"), "{unrelated}");
    assert!(!unrelated.contains("ts_allow_"), "{unrelated}");
}

#[test]
fn plan_move_files_swift_dependency_evidence() {
    for (name, in_target, evidence, allowed) in [
        ("source verified", false, "verified", true),
        ("target verified", true, "verified", true),
        ("external unresolved", false, "external", false),
        ("source missing", false, "missing", false),
        ("target missing", true, "missing", false),
        ("source unverified use", false, "unverified use", false),
        ("target unverified use", true, "unverified use", false),
        ("source unverified definition", false, "unverified definition", false),
        ("target unverified definition", true, "unverified definition", false),
        ("declaration alone", false, "declaration", true),
    ] {
        for access in ["private", "fileprivate"] {
            let private = format!("struct A {{ {access} var secret: Int }}\n");
            let distinct = "struct B { var secret: Int }\n";
            let declaration = evidence == "declaration";
            let moved = if declaration {
                "public func f(_ b: B) -> Int { 1 }\n"
            } else {
                "public func f(_ b: B) -> Int { b.secret }\n"
            };
            let external = evidence == "external";
            let in_source = !in_target && !external;
            let prefix = format!("{private}{}", if in_source { distinct } else { "" });
            let old = format!("{prefix}{moved}");
            let target = if in_target { distinct } else { "" };
            let line = if in_source { 3 } else { 2 };
            let symbol = SymbolPlace {
                id: "Work.swift::f".into(), name: "f".into(), kind: "function".into(),
                file: "Work.swift".into(), start_line: line, end_line: line,
                start_byte: u64::try_from(prefix.len()).unwrap(),
                end_byte: u64::try_from(old.len() - 1).unwrap(), hash: "old".into(),
            };
            let disk = MemoryDisk::new();
            disk.write_new(Path::new("/Work.swift"), old.as_bytes()).unwrap();
            disk.write_new(Path::new("/Tools.swift"), target.as_bytes()).unwrap();
            let mut files = move_files(&disk);
            files.contents.insert("Work.swift".into(), old.clone());
            files.contents.insert("Tools.swift".into(), target.into());
            let private_symbol = FileSymbol {
                id: "Work.swift::A::secret".into(), name: "secret".into(), kind: "property".into(),
                start_line: 1, end_line: 1,
                start_byte: u64::try_from(private.find("secret").unwrap()).unwrap(),
                end_byte: u64::try_from(private.find("secret").unwrap() + 6).unwrap(),
            };
            let distinct_file = match (in_source, in_target) {
                (true, _) => "Work.swift",
                (_, true) => "Tools.swift",
                _ => "Other.swift",
            };
            let distinct_line = if in_source { 2 } else { 1 };
            let distinct_id = format!("{distinct_file}::B::secret");
            let distinct_start = if in_source { private.len() + 15 } else { 15 };
            let distinct_symbol = FileSymbol {
                id: distinct_id.clone(), name: "secret".into(), kind: "property".into(),
                start_line: distinct_line, end_line: distinct_line,
                start_byte: u64::try_from(distinct_start).unwrap(),
                end_byte: u64::try_from(distinct_start + 6).unwrap(),
            };
            let mut ting = FakeTing::default();
            for file in ["Work.swift", "Tools.swift"] {
                ting.module_paths.insert((file.into(), "swift".into()), Ok(ModulePathAnswer::Found(FileModulePath {
                    file: file.into(), hash: Some("old".into()), language: "swift".into(),
                    module_path: Some("Core".into()), ..Default::default()
                })));
                ting.imports.insert(file.into(), Ok(ImportsAnswer::Found(FileImports {
                    file: file.into(), hash: Some("old".into()), imports: vec![], not_indexed: None, files: None,
                })));
                let mut symbols = Vec::new();
                if file == "Work.swift" { symbols.push(private_symbol.clone()); }
                if file == distinct_file { symbols.push(distinct_symbol.clone()); }
                ting.symbols_in.insert(file.into(), Ok(SymbolsInAnswer::Found(FileSymbols {
                    file: file.into(), hash: "old".into(), symbols,
                })));
            }
            if external {
                disk.write_new(Path::new("/Other.swift"), distinct.as_bytes()).unwrap();
                let candidates = [
                    ("Work.swift", &private_symbol, symbol.hash.clone()),
                    (distinct_file, &distinct_symbol, files::hash_bytes(distinct.as_bytes())),
                ].into_iter().map(|(file, member, hash)| SymbolPlace {
                    id: member.id.clone(), name: member.name.clone(), kind: member.kind.clone(),
                    file: file.into(), start_line: member.start_line, end_line: member.end_line,
                    start_byte: member.start_byte, end_byte: member.end_byte, hash,
                }).collect();
                ting.symbols.insert("secret".into(), Ok(ting::SymbolAnswer::Ambiguous(candidates)));
            }
            let mut private_refs = refs();
            private_refs.id = private_symbol.id;
            private_refs.places.push(ReferencePlace {
                file: "Work.swift".into(), line: 1,
                col: u32::try_from(private.find("secret").unwrap()).unwrap(),
                end_col: u32::try_from(private.find("secret").unwrap() + 6).unwrap(),
                kind: PlaceKind::Definition, verified: true,
            });
            ting.references.insert(private_refs.id.clone(), Ok(Lookup::Answered(private_refs)));
            let mut dependency_refs = refs();
            dependency_refs.id = distinct_id.clone();
            dependency_refs.places.push(ReferencePlace {
                file: distinct_file.into(), line: distinct_line, col: 15, end_col: 21,
                kind: PlaceKind::Definition, verified: evidence != "unverified definition",
            });
            if !matches!(evidence, "missing" | "declaration") {
                dependency_refs.places.push(ReferencePlace {
                    file: "Work.swift".into(), line, col: 33, end_col: 39,
                    kind: PlaceKind::Use, verified: evidence != "unverified use",
                });
            }
            ting.references.insert(distinct_id, Ok(Lookup::Answered(dependency_refs)));
            let moved_refs = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
            let answers = move_ting_answers(Path::new("/"), &ting, &symbol, "Tools.swift", "swift", &moved_refs).unwrap();
            let result = plan_move_files(&files, &answers, &moved_refs, &|_| None, &ting);
            if allowed {
                let writes = result.unwrap_or_else(|error| panic!("{name}, {access}: {error:?}"));
                assert_eq!(writes.len(), 2, "{name}, {access}");
                assert_eq!(writes.iter().find(|w| w.0 == "Work.swift").unwrap().3, prefix.as_bytes(), "{name}, {access}");
                let expected = if in_target { format!("{target}\n{moved}") } else { moved.into() };
                assert_eq!(writes.iter().find(|w| w.0 == "Tools.swift").unwrap().3, expected.as_bytes(), "{name}, {access}");
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.outcome, Outcome::Refused, "{name}, {access}");
                assert_eq!(crate::exit::exit_code_for(error.outcome).number(), 1, "{name}, {access}");
                let reason = error.reason.unwrap();
                assert!(reason.contains("secret") && reason.contains("Tools.swift"), "{name}, {access}: {reason}");
            }
            assert_eq!(disk.read(Path::new("/Work.swift")).unwrap(), old.as_bytes(), "{name}, {access}");
            assert_eq!(disk.read(Path::new("/Tools.swift")).unwrap(), target.as_bytes(), "{name}, {access}");
            if external {
                assert_eq!(disk.read(Path::new("/Other.swift")).unwrap(), distinct.as_bytes(), "{name}, {access}");
            }
        }
    }
}
