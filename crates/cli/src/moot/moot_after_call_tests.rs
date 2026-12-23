// codechi:test zut
use super::{moot_after_call, MootRunner};
use crate::{Answer, Outcome, Verb};
use files::{Disk, MemoryDisk};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Default)]
struct Recorder(RefCell<Vec<PathBuf>>);

impl MootRunner for Recorder {
    fn locate(&self, _: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
        Some("mootx01".into())
    }

    fn run(&self, program: &Path, _: &[String], _: Instant) -> bool {
        self.0.borrow_mut().push(program.into());
        true
    }
}

#[test]
fn records_each_day_once() {
    let disk = MemoryDisk::new();
    let runner = Recorder::default();
    let env = |key: &str| match key {
        "HOME" => Some("/home".into()),
        "CCXIU_MOOT" => Some("1".into()),
        _ => None,
    };
    let answer = Answer {
        verb: Verb::Write, outcome: Outcome::Written, files: vec![], batch_id: None,
        reason: None, candidates: vec![], unverified: vec![], chain: vec![], removed: vec![],
        recovered: vec![], kept: vec![], next: String::new(), tokens_saved: 0, repeated: false,
        kind: None, ting_told: true, parse_checked: true,
    };
    let marker = Path::new("/home/.local/state/ccxiu/moot-days");
    disk.create_dir_all(marker.parent().unwrap()).unwrap();
    disk.append(&marker.with_file_name("savings.jsonl"), br#"{"time":"1970-01-01T12:00:00Z","folder":"/repo","verb":"write","baseline_tokens":8,"output_tokens":2}"#).unwrap();
    for (now, expected) in [
        (86_400, "1970-01-01 816fc349d3faebf8\n"),
        (86_401, "1970-01-01 816fc349d3faebf8\n"),
        (172_800, "1970-01-01 816fc349d3faebf8\n1970-01-02 816fc349d3faebf8\n"),
    ] {
        moot_after_call(&disk, &answer, 0, Path::new("/repo"), &env, now, &runner);
        assert_eq!(disk.read(marker).unwrap(), expected.as_bytes(), "{now}");
        assert_eq!(*runner.0.borrow(), [PathBuf::from("mootx01")], "{now}");
    }
}
