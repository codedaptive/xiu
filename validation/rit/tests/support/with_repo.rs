use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_REPO: AtomicU64 = AtomicU64::new(0);

pub fn with_repo(source: &[u8], check: impl FnOnce(&Path)) {
    assert!(std::env::var_os("XIU_RIT_CCTING_CHILD").is_some(), "repository needs an isolated RIT child");
    let state = std::path::PathBuf::from(std::env::var_os("CCTING_STATE_DIR").expect("private Ting state"));
    super::check_scratch::check_scratch(&state, &state).expect("plain private Ting scratch");
    let repo = state.join(format!("repo-{}", NEXT_REPO.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir(&repo).expect("create a new throwaway repository");
    std::fs::create_dir(repo.join("src")).unwrap();
    std::fs::write(repo.join("Cargo.toml"),
        "[package]\nname = \"crlf_fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    std::fs::write(repo.join("src/lib.rs"), source).unwrap();
    for (program, args) in [("git", ["init", "-q"]), ("ccting", ["init", "-y"])] {
        let output = Command::new(program).args(args).arg(&repo).output()
            .unwrap_or_else(|error| panic!("could not run {program}: {error}"));
        assert!(output.status.success(), "{program} init failed: {output:?}");
    }
    check(&repo);
}
