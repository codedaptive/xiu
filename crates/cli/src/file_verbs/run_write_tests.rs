// codechi:test zut
use super::{race_disk::RaceDisk, run_write};
use crate::args::Verb;
use edits::{BaseHash, WriteRequest};
use ting::FakeTing;

#[test]
fn run_write_read_errors() {
    RaceDisk::check_reads(Verb::Write, |disk, repo, path| {
        let request = WriteRequest {
            path: path.into(),
            content: "new".into(),
            base_hash: Some(BaseHash::Hash("abc123".into())),
            dry_run: true,
        };
        run_write(disk, &request, repo, None, &FakeTing::default())
    });
}
