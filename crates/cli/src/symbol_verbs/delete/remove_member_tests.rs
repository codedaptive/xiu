// codechi:test zut
use super::{remove_member, TingReachAnswers};
use crate::answer::Outcome;
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use files::{Disk, MemoryDisk};
use std::path::Path;
use ting::{FakeTing, FileHash, Orphan};

#[test]
fn remove_member_refuses_unknown_or_stale_members() {
    for (id, exists, hash, member_name, end_line, outcome, reason) in [
        ("unknown", true, "wrong", "member", 2, Outcome::Refused, "unknown cascade member: unknown"),
        ("member", false, "wrong", "member", 2, Outcome::Stale, "item.py: stale hash"),
        ("member", true, "wrong", "member", 2, Outcome::Stale, "item.py: stale hash"),
        ("member", true, "c0532409e6ee32c4345af58ba65b54b184afa54b389e22f15d26a14defc19ff3", "member", 9, Outcome::Refused, "item.py: lines 1 to 9 are outside the file of 2 lines"),
        ("member", true, "c0532409e6ee32c4345af58ba65b54b184afa54b389e22f15d26a14defc19ff3", "other", 2, Outcome::Refused, "item.py: `other` is not on lines 1 to 2"),
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir_all(repo).unwrap();
        if exists {
            disk.write_new(&repo.join("item.py"), b"def member():\n    pass\n").unwrap();
        }
        let ting = FakeTing::default();
        let answers = TingReachAnswers {
            repo, ting: &ting,
            members: vec![Orphan {
                id: "member".into(), name: member_name.into(), kind: "function".into(),
                file: "item.py".into(), start_line: 1, end_line,
            }].into(),
            files: vec![FileHash { file: "item.py".into(), hash: Some(hash.into()), stale: false }].into(),
            unverified: Default::default(), problem: Default::default(),
        };
        let call = VerbCall { verb: Verb::Delete, dry_run: false, args: Default::default() };
        let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
        let answer = remove_member(&answers, id, &call, None, scope, &ting).unwrap_err();
        assert_eq!(answer.outcome, outcome, "{id} exists={exists} name={member_name} end={end_line}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{id} exists={exists} name={member_name} end={end_line}");
        assert!(answer.files.is_empty(), "{id} exists={exists} name={member_name} end={end_line}");
    }
}
