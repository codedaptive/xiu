use super::race::Race;
use crate::answer::{Answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::exit::exit_code_for;
use files::{Disk, MemoryDisk};
use std::path::{Path, PathBuf};

pub(super) struct RaceDisk {
    pub(super) inner: MemoryDisk,
    pub(super) target: PathBuf,
    pub(super) race: Race,
}

impl RaceDisk {
    pub(super) fn check_reads(verb: Verb, run: impl Fn(&dyn Disk, &Path, &str) -> Answer) {
        let repo = Path::new("/repo");
        let path = "note.txt";
        let rows = [
            ("refused read", Race::OtherEntry, Outcome::Refused, Some(RefusalKind::PathRefused), 1),
            ("disk read error", Race::ReadError, Outcome::Failed, None, 5),
        ];
        for (row, race, outcome, kind, exit) in rows {
            let disk = Self { inner: MemoryDisk::new(), target: repo.join(path), race };
            disk.create_dir(repo).unwrap();
            disk.write_new(&disk.target, b"old").unwrap();
            let answer = run(&disk, repo, path);
            assert_eq!(answer.verb, verb, "{row}");
            assert_eq!(answer.outcome, outcome, "{row}");
            assert_eq!(answer.kind, kind, "{row}");
            assert_eq!(exit_code_for(answer.outcome).number(), exit, "{row}");
            assert!(answer.reason.as_deref().is_some_and(|reason| reason.contains(path)), "{row}");
        }
    }
}
