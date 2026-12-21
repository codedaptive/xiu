// codechi:test zit
use ting::{orphaned_by, reachable, references, FileHash, Lookup, PlaceKind, ReachKind};

mod support;
use support::Repo;

fn repo() -> Repo {
    Repo::with("ting-part-b", &[
        ("Cargo.toml", "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", concat!(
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
        )),
        ("src/other.rs", "pub fn duplicate() {}\n"),
    ])
}

fn assert_file_hash(files: &[FileHash], file: &str) {
    let entry = files.iter().find(|entry| entry.file == file).expect("missing file hash");
    assert!(!entry.stale, "file unexpectedly stale: {file}");
    support::assert_hash(entry.hash.as_deref());
}

#[test]
fn references_real_ccting() {
    support::in_worker(references_body);
}

fn references_body() {
    let repo = repo();
    let root = repo.0.clone();
    let answer = support::bounded("ccting references src/lib.rs::helper", move || {
        references(&root, "src/lib.rs::helper")
    }).expect("references failed");
    let Lookup::Answered(answer) = answer else { panic!("expected references answer: {answer:?}") };
    assert_eq!(answer.id, "src/lib.rs::helper");
    for (line, kind) in [(4, PlaceKind::Definition), (6, PlaceKind::Use)] {
        assert!(answer.places.iter().any(|p| p.file == "src/lib.rs" && p.line == line && p.kind == kind && p.verified), "missing verified {kind:?} on line {line}: {:?}", answer.places);
    }
    assert!(answer.places.iter().any(|p| p.file == "src/lib.rs" && p.line == 11 && p.kind == PlaceKind::TestName), "missing test-name: {:?}", answer.places);
    assert_file_hash(&answer.files, "src/lib.rs");
    let root = repo.0.clone();
    let result = support::bounded("ccting references nope_nothing", move || {
        references(&root, "nope_nothing")
    });
    assert!(matches!(result.expect("not-found references failed"), Lookup::NotFound { .. }));
}

#[test]
fn reachable_real_ccting() {
    support::in_worker(reachable_body);
}

fn reachable_body() {
    let repo = repo();
    let root = repo.0.clone();
    let answer = support::bounded("ccting reachable src/lib.rs::helper", move || {
        reachable(&root, "src/lib.rs::helper")
    }).expect("reachable failed");
    let Lookup::Answered(answer) = answer else { panic!("expected reachable answer: {answer:?}") };
    assert_eq!(answer.id, "src/lib.rs::helper");
    assert!(answer.reached);
    assert!(!answer.from_outside);
    for (id, line, kind) in [("src/lib.rs::invokes_helper", 6, ReachKind::Call), ("src/lib.rs::helper_works", 12, ReachKind::Test)] {
        assert!(answer.by.iter().any(|p| p.id.as_deref() == Some(id) && p.file == "src/lib.rs" && p.line == line && p.kind == kind), "missing {kind:?} from {id}: {:?}", answer.by);
    }
    assert_file_hash(&answer.files, "src/lib.rs");
    let root = repo.0.clone();
    let result = support::bounded("ccting reachable duplicate", move || {
        reachable(&root, "duplicate")
    });
    match result.expect("ambiguous reachable failed") {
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
    support::in_worker(orphaned_by_body);
}

fn orphaned_by_body() {
    let repo = repo();
    let root = repo.0.clone();
    let answer = support::bounded("ccting orphaned-by src/lib.rs::caller", move || {
        orphaned_by(&root, &["src/lib.rs::caller"])
    }).expect("orphaned-by failed");
    let Lookup::Answered(answer) = answer else { panic!("expected orphaned-by answer: {answer:?}") };
    assert_eq!(answer.ids, ["src/lib.rs::caller"]);
    assert!(answer.orphaned.iter().any(|orphan| orphan.id == "src/lib.rs::leaf" && orphan.name == "leaf" && orphan.kind == "function" && orphan.file == "src/lib.rs" && orphan.start_line == 2 && orphan.end_line == 2), "missing orphaned leaf: {:?}", answer.orphaned);
    assert_file_hash(&answer.files, "src/lib.rs");
}
