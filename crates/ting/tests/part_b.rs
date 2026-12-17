// codechi:test zit
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use ting::{orphaned_by, reachable, references, FileHash, Lookup, PlaceKind, ReachKind};

#[path = "support/remove_repo.rs"]
mod remove_repo;
#[path = "support/scratch_state.rs"]
mod scratch_state;
use scratch_state::ScratchState;

struct Repo(
    PathBuf,
    #[expect(dead_code, reason = "holds the private server through repository cleanup")] ScratchState,
);

impl Repo {
    fn new() -> Self {
        let state = ScratchState::new();
        let path = std::env::temp_dir().join(format!(
            "ting-part-b-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        let repo = Self(path, state);
        std::fs::create_dir(repo.0.join("src")).unwrap();
        std::fs::write(
            repo.0.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ).unwrap();
        std::fs::write(
            repo.0.join("src/lib.rs"),
            concat!(
                "pub mod other;\n",
                "fn leaf() {}\n",
                "pub fn caller() { leaf(); }\n",
                "fn helper() {}\n",
                "pub fn invokes_helper() {\n",
                "    helper();\n",
                "}\n",
                "#[cfg(test)]\n",
                "mod tests {\n",
                "    #[test]\n",
                "    fn helper_works() {\n",
                "        super::helper();\n",
                "    }\n",
                "}\n",
                "pub fn duplicate() {}\n",
            ),
        ).unwrap();
        std::fs::write(repo.0.join("src/other.rs"), "pub fn duplicate() {}\n").unwrap();
        for (program, args) in [("git", vec!["init", "-q"]), ("ccting", vec!["init", "-y"])] {
            let output = Command::new(program).args(args).arg(&repo.0).output()
                .unwrap_or_else(|e| panic!("could not run {program}; it must be on PATH: {e}"));
            assert!(output.status.success(), "{program} init failed: {}", String::from_utf8_lossy(&output.stderr));
        }
        repo
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        remove_repo::remove_repo(&self.0);
    }
}

fn assert_file_hash(files: &[FileHash], file: &str) {
    let entry = files.iter().find(|entry| entry.file == file).expect("missing file hash");
    assert!(!entry.stale, "file unexpectedly stale: {file}");
    let hash = entry.hash.as_deref().expect("missing disk hash");
    assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "invalid hash: {hash}");
}

#[test]
fn references_real_ccting() {
    let repo = Repo::new();
    let answer = references(&repo.0, "src/lib.rs::helper").expect("references failed");
    let Lookup::Answered(answer) = answer else { panic!("expected references answer: {answer:?}") };
    assert_eq!(answer.id, "src/lib.rs::helper");
    for (line, kind) in [(4, PlaceKind::Definition), (6, PlaceKind::Use)] {
        assert!(answer.places.iter().any(|p| p.file == "src/lib.rs" && p.line == line && p.kind == kind && p.verified), "missing verified {kind:?} on line {line}: {:?}", answer.places);
    }
    assert!(answer.places.iter().any(|p| p.file == "src/lib.rs" && p.line == 11 && p.kind == PlaceKind::TestName), "missing test-name: {:?}", answer.places);
    assert_file_hash(&answer.files, "src/lib.rs");
    assert!(matches!(references(&repo.0, "nope_nothing").expect("not-found references failed"), Lookup::NotFound { .. }));
}

#[test]
fn reachable_real_ccting() {
    let repo = Repo::new();
    let answer = reachable(&repo.0, "src/lib.rs::helper").expect("reachable failed");
    let Lookup::Answered(answer) = answer else { panic!("expected reachable answer: {answer:?}") };
    assert_eq!(answer.id, "src/lib.rs::helper");
    assert!(answer.reached);
    assert!(!answer.from_outside);
    for (id, line, kind) in [("src/lib.rs::invokes_helper", 6, ReachKind::Call), ("src/lib.rs::helper_works", 12, ReachKind::Test)] {
        assert!(answer.by.iter().any(|p| p.id.as_deref() == Some(id) && p.file == "src/lib.rs" && p.line == line && p.kind == kind), "missing {kind:?} from {id}: {:?}", answer.by);
    }
    assert_file_hash(&answer.files, "src/lib.rs");
    match reachable(&repo.0, "duplicate").expect("ambiguous reachable failed") {
        Lookup::Ambiguous(candidates) => {
            assert_eq!(candidates.len(), 2);
            for file in ["src/lib.rs", "src/other.rs"] {
                assert!(candidates.iter().any(|candidate| candidate.file == file && candidate.name == "duplicate"), "missing candidate in {file}: {candidates:?}");
            }
        }
        other => panic!("expected ambiguous candidates: {other:?}"),
    }
}

#[test]
fn orphaned_by_real_ccting() {
    let repo = Repo::new();
    let answer = orphaned_by(&repo.0, &["src/lib.rs::caller"]).expect("orphaned-by failed");
    let Lookup::Answered(answer) = answer else { panic!("expected orphaned-by answer: {answer:?}") };
    assert_eq!(answer.ids, ["src/lib.rs::caller"]);
    assert!(answer.orphaned.iter().any(|orphan| orphan.id == "src/lib.rs::leaf" && orphan.name == "leaf" && orphan.kind == "function" && orphan.file == "src/lib.rs" && orphan.start_line == 2 && orphan.end_line == 2), "missing orphaned leaf: {:?}", answer.orphaned);
    assert_file_hash(&answer.files, "src/lib.rs");
}
