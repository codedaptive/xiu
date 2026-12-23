// codechi:test zut
use super::{file_moot_memories, MootRunner};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Recorder(RefCell<Vec<(PathBuf, Vec<String>, Instant)>>);

impl MootRunner for Recorder {
    fn locate(&self, _: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
        None
    }

    fn run(&self, program: &Path, args: &[String], deadline: Instant) -> bool {
        self.0.borrow_mut().push((program.into(), args.to_vec(), deadline));
        false
    }
}

#[test]
fn failures_continue_until_shared_deadline() {
    let start = Instant::now();
    let deadline = start + Duration::from_secs(5);
    for (second, expected) in [(start, vec!["summary", "event"]), (deadline, vec!["summary"])] {
        let runner = Recorder(RefCell::new(vec![]));
        let time = Cell::new(start);
        file_moot_memories(&["summary".into(), "event".into()], "abc", Path::new("tool"),
            &runner, deadline, &|| time.replace(second));
        let calls = runner.0.into_inner();
        assert_eq!(calls.len(), expected.len());
        for ((program, args, limit), content) in calls.into_iter().zip(expected) {
            assert_eq!(program, Path::new("tool"));
            assert_eq!(limit, deadline);
            assert_eq!(args[4], content);
            assert_eq!(args[6], "ccxiu abc");
        }
    }
}
