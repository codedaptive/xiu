// codechi:test zut
use super::{race_disk::RaceDisk, run_edit_file};
use crate::args::Verb;
use edits::EditFileRequest;
use ting::FakeTing;

#[test]
fn run_edit_file_read_errors() {
    RaceDisk::check_reads(Verb::EditFile, |disk, repo, path| {
        let request = EditFileRequest {
            path: path.into(),
            old_string: "old".into(),
            new_string: "new".into(),
            replace_all: false,
            base_hash: None,
            dry_run: true,
        };
        run_edit_file(disk, &request, repo, None, &FakeTing::default())
    });
}
