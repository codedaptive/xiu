use crate::answer::{Answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::exit::exit_code_for;
use files::{Disk, MemoryDisk};
use std::path::Path;

pub(super) fn check_refused_read(verb: Verb, run: impl Fn(&dyn Disk, &Path, &str) -> Answer) {
    let repo = Path::new("/repo");
    let path = "note.txt";
    let target = repo.join(path);
    let disk = MemoryDisk::new();
    disk.create_dir(repo).unwrap();
    disk.write_new(&target, b"old").unwrap();
    disk.other_at_read(&target);
    let answer = run(&disk, repo, path);
    assert_eq!(answer.verb, verb);
    assert_eq!(answer.outcome, Outcome::Refused);
    assert_eq!(answer.kind, Some(RefusalKind::PathRefused));
    assert_eq!(exit_code_for(answer.outcome).number(), 1);
    assert!(answer.reason.as_deref().is_some_and(|reason| reason.contains(path)));
}
