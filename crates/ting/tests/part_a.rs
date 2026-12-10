use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use ting::{changed, parse_check, symbol, symbols_in, ParseCheckAnswer, SymbolAnswer, SymbolsInAnswer};

#[test]
fn part_a_real_ccting() {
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
        Ok((found, ambiguous, missing_symbol, file, missing_file, parses, errors, notification))
    })();
    let cleanup = std::fs::remove_dir_all(&repo);
    assert!(cleanup.is_ok(), "failed to remove temporary repository: {cleanup:?}");
    let (found, ambiguous, missing_symbol, file, missing_file, parses, errors, notification) =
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
}
