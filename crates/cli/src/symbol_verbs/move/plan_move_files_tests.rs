// codechi:test zut
use super::move_ting_answers_tests::{answers, refs, source};
use super::plan_move_files::MOVE_REFUSAL;
use super::{plan_move_files, MoveAnswers, MoveFiles};
use crate::answer::{Outcome, RefusalKind};
use files::{Disk, Eol, MemoryDisk};
use refactor::{MoveOutcome, MoveRefusal, MoveRefusalKind, TsPolicy};
use std::path::Path;
use ting::{FileModulePath, PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace};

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
    let writes = plan_move_files(&files, &answers(&symbol), &refs(), &|_| None).unwrap();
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
        let error = plan_move_files(&files, &a, &refs(), &|_| None).unwrap_err();
        assert_eq!((error.outcome, error.kind), (outcome, kind), "{language}");
        assert!(error.reason.unwrap().starts_with("b.rs:"), "{language}");
    }
}

#[test]
fn ts_policy_advice_follows_typed_policy() {
    for (policy, reason, key) in [
        (Some(TsPolicy::Alias), "a.ts: line 2: re-export disabled", Some("ts_allow_aliases")),
        (Some(TsPolicy::ReExport), "a.ts: type import disabled", Some("ts_allow_reexports")),
        (Some(TsPolicy::TypeImport), "a.ts: line 2: alias disabled", Some("ts_allow_type_imports")),
        (None, "a.ts: line 2: alias disabled", None),
    ] {
        let answer = MOVE_REFUSAL(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy, reason: reason.into(),
        });
        let expected = key.map_or(reason.to_string(), |key| {
            format!("{reason}; set {key} = true in ~/.config/ccxiu/config.toml")
        });
        assert_eq!(
            (answer.outcome, answer.kind, answer.reason),
            (Outcome::Refused, Some(RefusalKind::ImportRefused), Some(expected)),
            "{policy:?}",
        );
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
    let plan = || plan_move_files(&files, &a, &references, &|_| Some("/home".into()));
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
