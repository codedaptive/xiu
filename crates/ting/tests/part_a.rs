// codechi:test zit
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use ting::{changed, parse_check, symbol, symbols_in, ParseCheckAnswer, SymbolAnswer, SymbolsInAnswer, TingError};

#[path = "support/remove_repo.rs"]
mod remove_repo;
#[path = "support/scratch_state.rs"]
mod scratch_state;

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
    let state = scratch_state::ScratchState::new();
    let repo = std::env::temp_dir().join(format!(
        "ting-part-a-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&repo).unwrap();
    let results = (|| -> Result<_, String> {
        std::fs::create_dir(repo.join("src")).map_err(|e| e.to_string())?;
        std::fs::write(
            repo.join("src/lib.rs"),
            "pub fn unique_one() { let n = 1; }\npub fn repeated() {}\n",
        ).map_err(|e| e.to_string())?;
        std::fs::write(repo.join("src/other.rs"), "pub fn repeated() {}\n")
            .map_err(|e| e.to_string())?;
        let git = Command::new("git").arg("init").arg("-q").arg(&repo)
            .output().map_err(|e| format!("could not run git: {e}"))?;
        if !git.status.success() {
            return Err(format!("git init failed: {}", String::from_utf8_lossy(&git.stderr)));
        }
        let init = Command::new("ccting").arg("init").arg("-y").arg(&repo)
            .output().map_err(|e| format!("ccting must be on PATH: {e}"))?;
        if !init.status.success() {
            return Err(format!("ccting init failed: {}", String::from_utf8_lossy(&init.stderr)));
        }
        let cwd = std::env::current_dir().and_then(std::fs::canonicalize).map_err(|e| e.to_string())?;
        let absolute_repo = std::fs::canonicalize(&repo).map_err(|e| e.to_string())?;
        let common = cwd.components().zip(absolute_repo.components())
            .take_while(|(left, right)| left == right).count();
        let mut relative_repo: std::path::PathBuf = cwd.components().skip(common).map(|_| "..").collect();
        relative_repo.extend(absolute_repo.components().skip(common).map(|part| part.as_os_str()));
        let relative_found = symbol(&relative_repo, "unique_one");
        let missing_repo = symbol(&repo.join("no-such-folder"), "unique_one");
        let child = repo.join("child");
        std::fs::create_dir(&child).map_err(|e| e.to_string())?;
        let child_symbol = symbol(&child, "unique_one");
        let child_changed = changed(&child, &["src/lib.rs"]);
        let position = parse_check(&repo, "src/lib.rs", b"fn f() {\n    let x = ;\n}");
        let found = symbol(&repo, "unique_one");
        let ambiguous = symbol(&repo, "repeated");
        let missing_symbol = symbol(&repo, "nope_nothing");
        let file = symbols_in(&repo, "src/lib.rs");
        let missing_file = symbols_in(&repo, "src/missing.rs");
        let parses = parse_check(&repo, "src/lib.rs", b"fn ok() {}");
        let errors = parse_check(&repo, "src/lib.rs", b"fn broken( {");
        std::fs::write(
            repo.join("src/lib.rs"),
            "pub fn unique_one() { let n = 2; }\npub fn repeated() {}\n",
        ).map_err(|e| e.to_string())?;
        let notification = changed(&repo, &["src/lib.rs"]);
        Ok(((found, ambiguous, missing_symbol, file, missing_file, parses, errors, notification),
            (relative_found, missing_repo, position),
            (child_symbol, child_changed, absolute_repo)))
    })();
    remove_repo::remove_repo(&repo);
    drop(state);
    let ((found, ambiguous, missing_symbol, file, missing_file, parses, errors, notification),
        (relative_found, missing_repo, position),
        (child_symbol, child_changed, absolute_repo)) =
        results.expect("failed to set up temporary ccting repository");
    let is_hash = |hash: &str| {
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };

    match found.expect("symbol command failed") {
        SymbolAnswer::Found(found) => {
            assert_eq!(found.place.name, "unique_one");
            assert_eq!(found.place.kind, "function");
            assert_eq!(found.place.file, "src/lib.rs");
            assert!(found.place.start_line <= found.place.end_line);
            assert!(found.place.start_byte < found.place.end_byte);
            assert!(is_hash(&found.place.hash));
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
            assert!(is_hash(&file.hash));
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
