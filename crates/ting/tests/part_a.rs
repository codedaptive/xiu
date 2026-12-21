// codechi:test zit
use ting::{changed, parse_check, symbol, symbols_in, ParseCheckAnswer, SymbolAnswer, SymbolsInAnswer, TingError};

mod support;
use support::Repo;

fn plain_path(text: &str) -> String {
    let plain = match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(text).to_owned(),
    };
    let mut chars = plain.chars();
    match (chars.next(), chars.next()) {
        (Some(drive), Some(':')) if drive.is_ascii_alphabetic() => {
            format!("{}{}", drive.to_ascii_uppercase(), &plain[1..])
        }
        _ => plain,
    }
}

#[test]
fn part_a_real_ccting() {
    let repo = Repo::with("ting-part-a", &[
        ("src/lib.rs", "pub fn unique_one() { let n = 1; }\npub fn repeated() {}\n"),
        ("src/other.rs", "pub fn repeated() {}\n"),
    ]);
    let cwd = std::env::current_dir().and_then(std::fs::canonicalize).unwrap();
    let absolute_repo = std::fs::canonicalize(&repo.0).unwrap();
    let common = cwd.components().zip(absolute_repo.components())
        .take_while(|(left, right)| left == right).count();
    let mut relative_repo: std::path::PathBuf = cwd.components().skip(common).map(|_| "..").collect();
    relative_repo.extend(absolute_repo.components().skip(common).map(|part| part.as_os_str()));
    let relative_found = support::bounded("ccting symbol unique_one (relative repository)", move || {
        symbol(&relative_repo, "unique_one")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.join("no-such-folder");
    let missing_repo = support::bounded("ccting symbol unique_one (no-such-folder)", move || {
        symbol(&root, "unique_one")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let child = repo.0.join("child");
    std::fs::create_dir(&child).unwrap();
    let root = child.clone();
    let child_symbol = support::bounded("ccting symbol unique_one (child)", move || {
        symbol(&root, "unique_one")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = child.clone();
    let child_changed = support::bounded("ccting changed src/lib.rs (child)", move || {
        changed(&root, &["src/lib.rs"])
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let position = support::bounded("ccting parse-check src/lib.rs (syntax position)", move || {
        parse_check(&root, "src/lib.rs", b"fn f() {\n    let x = ;\n}")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let found = support::bounded("ccting symbol unique_one", move || {
        symbol(&root, "unique_one")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let ambiguous = support::bounded("ccting symbol repeated", move || {
        symbol(&root, "repeated")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let missing_symbol = support::bounded("ccting symbol nope_nothing", move || {
        symbol(&root, "nope_nothing")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let file = support::bounded("ccting symbols-in src/lib.rs", move || {
        symbols_in(&root, "src/lib.rs")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let missing_file = support::bounded("ccting symbols-in src/missing.rs", move || {
        symbols_in(&root, "src/missing.rs")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let parses = support::bounded("ccting parse-check src/lib.rs (fn ok)", move || {
        parse_check(&root, "src/lib.rs", b"fn ok() {}")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    let root = repo.0.clone();
    let errors = support::bounded("ccting parse-check src/lib.rs (fn broken)", move || {
        parse_check(&root, "src/lib.rs", b"fn broken( {")
    })
    .unwrap_or_else(|m| panic!("{m}"));
    std::fs::write(
        repo.0.join("src/lib.rs"),
        "pub fn unique_one() { let n = 2; }\npub fn repeated() {}\n",
    ).unwrap();
    let root = repo.0.clone();
    let notification = support::bounded("ccting changed src/lib.rs", move || {
        changed(&root, &["src/lib.rs"])
    })
    .unwrap_or_else(|m| panic!("{m}"));

    match found.expect("symbol command failed") {
        SymbolAnswer::Found(found) => {
            assert_eq!(found.place.name, "unique_one");
            assert_eq!(found.place.kind, "function");
            assert_eq!(found.place.file, "src/lib.rs");
            assert!(found.place.start_line <= found.place.end_line);
            assert!(found.place.start_byte < found.place.end_byte);
            support::assert_hash(Some(&found.place.hash));
            assert!(found.source.contains("pub fn unique_one() { let n = 1; }"));
        }
        other => panic!("expected found symbol, got {other:?}"),
    }
    match ambiguous.expect("ambiguous symbol command failed") {
        SymbolAnswer::Ambiguous(candidates) => assert_eq!(candidates.len(), 2),
        other => panic!("expected ambiguous symbol, got {other:?}"),
    }
    assert!(matches!(missing_symbol.expect("missing symbol command failed"), SymbolAnswer::NotFound { .. }));
    match file.expect("symbols-in command failed") {
        SymbolsInAnswer::Found(file) => {
            assert_eq!(file.file, "src/lib.rs");
            support::assert_hash(Some(&file.hash));
            for name in ["unique_one", "repeated"] {
                assert!(file.symbols.iter().any(|symbol| symbol.name == name), "missing {name}");
            }
        }
        other => panic!("expected file symbols, got {other:?}"),
    }
    assert!(matches!(missing_file.expect("missing file command failed"), SymbolsInAnswer::NotFound { .. }));
    assert!(matches!(parses.expect("valid parse-check failed"), ParseCheckAnswer::Parses));
    match errors.expect("invalid parse-check failed") {
        ParseCheckAnswer::Errors(errors) => {
            assert!(!errors.is_empty());
            assert!(errors.iter().all(|error| error.line >= 1));
        }
        other => panic!("expected syntax errors, got {other:?}"),
    }
    assert!(notification.expect("changed command failed").accepted.contains(&"src/lib.rs".to_owned()));

    let checks = [
        ("relative repository", std::panic::catch_unwind(|| {
            assert!(matches!(&relative_found, Ok(SymbolAnswer::Found(found))
                if found.place.name == "unique_one" && found.place.file == "src/lib.rs"),
                "relative repository should find unique_one in src/lib.rs: {relative_found:?}");
        })),
        ("missing repository", std::panic::catch_unwind(|| {
            assert!(matches!(&missing_repo, Err(TingError::NotAvailable)),
                "missing repository should be unavailable: {missing_repo:?}");
        })),
        ("child symbol walk-up", std::panic::catch_unwind(|| {
            assert!(matches!(&child_symbol, Err(TingError::OutsideRepo { index })
                if plain_path(index) == plain_path(&absolute_repo.to_string_lossy())),
                "child symbol should refuse the parent index: {child_symbol:?}");
        })),
        ("child changed walk-up", std::panic::catch_unwind(|| {
            assert!(matches!(&child_changed, Err(TingError::OutsideRepo { index })
                if plain_path(index) == plain_path(&absolute_repo.to_string_lossy())),
                "child changed should refuse the parent index: {child_changed:?}");
        })),
        ("syntax position", std::panic::catch_unwind(|| {
            assert!(matches!(&position, Ok(ParseCheckAnswer::Errors(errors))
                if errors.iter().any(|error| error.line == 2 && error.col == 10)),
                "syntax error should be at line 2, column 10: {position:?}");
        })),
    ];
    let failed: Vec<_> = checks.iter().filter(|(_, result)| result.is_err()).map(|(name, _)| *name).collect();
    assert!(failed.is_empty(), "failed checks: {failed:?}; syntax position: {position:?}");
}
