// codechi:test zit
use crate::available_with::available_with;
use crate::probe_exit::ProbeExit;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

// One row: case, what the lookup finds, how the probe exits, the answer, and the probes expected to run.
type Row<'a> = (&'a str, Option<PathBuf>, ProbeExit, bool, &'a [&'a [&'a str]]);

#[test]
fn available_with_rows() {
    let found = || Some(PathBuf::from("ccting"));
    let rows: [Row<'_>; 4] = [
        ("not found", None, ProbeExit::Zero, false, &[]),
        ("found, exit 0", found(), ProbeExit::Zero, true, &[&["--version"]]),
        ("found, other exit", found(), ProbeExit::Other, false, &[&["--version"]]),
        ("found, unknown command", found(), ProbeExit::UnknownCommand, false, &[&["--version"]]),
    ];
    for (case, located, exit, expected, expected_calls) in rows {
        let calls = RefCell::new(Vec::<Vec<String>>::new());
        let run = |_: &Path, args: &[&str]| {
            calls.borrow_mut().push(args.iter().map(|arg| arg.to_string()).collect());
            exit
        };
        assert_eq!(available_with(|| located, run), expected, "{case}");
        assert_eq!(calls.into_inner(), expected_calls, "{case}: probes run");
    }
}
