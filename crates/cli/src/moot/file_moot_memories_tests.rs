// codechi:test zut
use super::{file_moot_memories, MootRunner};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Recorder(Vec<(PathBuf, Vec<String>, Instant)>);

impl MootRunner for Recorder {
    fn run(&mut self, program: &Path, args: &[String], deadline: Instant) -> bool {
        self.0.push((program.into(), args.to_vec(), deadline));
        false
    }
}

#[test]
fn failures_continue_until_shared_deadline() {
    let start = Instant::now();
    let deadline = start + Duration::from_secs(5);
    for (second, expected) in [(start, vec!["summary", "event"]), (deadline, vec!["summary"])] {
        let mut runner = Recorder(vec![]);
        let time = Cell::new(start);
        file_moot_memories(&["summary".into(), "event".into()], "abc", Path::new("tool"),
            &mut runner, deadline, &|| time.replace(second));
        assert_eq!(runner.0.len(), expected.len());
        for ((program, args, limit), content) in runner.0.into_iter().zip(expected) {
            assert_eq!(program, Path::new("tool"));
            assert_eq!(limit, deadline);
            assert_eq!(args[4], content);
            assert_eq!(args[6], "ccxiu abc");
        }
    }
}
