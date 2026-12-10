use crate::answers_with::answers_with;
use crate::part::Part;
use crate::probe_exit::ProbeExit;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

// One row: case, part, what the lookup finds, how each command exits, the answer, and the probes expected to run.
type Row<'a> = (&'a str, Part, Option<PathBuf>, &'a dyn Fn(&str) -> ProbeExit, bool, &'a [&'a [&'a str]]);

const A_PROBES: &[&[&str]] = &[
    &["symbol", "--help"],
    &["symbols-in", "--help"],
    &["parse-check", "--help"],
    &["changed", "--help"],
];

#[test]
fn answers_with_rows() {
    let found = || Some(PathBuf::from("ccting"));
    let all_zero = |_: &str| ProbeExit::Zero;
    let changed_unknown = |command: &str| match command {
        "changed" => ProbeExit::UnknownCommand,
        _ => ProbeExit::Zero,
    };
    let imports_other = |command: &str| match command {
        "imports" => ProbeExit::Other,
        _ => ProbeExit::Zero,
    };
    let c_probes: &[&[&str]] = &[&["module-path", "--help"], &["imports", "--help"], &["inline-check", "--help"]];
    let rows: [Row<'_>; 7] = [
        ("A not found", Part::A, None, &all_zero, false, &[]),
        ("B not found", Part::B, None, &all_zero, false, &[]),
        ("C not found", Part::C, None, &all_zero, false, &[]),
        (
            "B all zero",
            Part::B,
            found(),
            &all_zero,
            true,
            &[&["references", "--help"], &["reachable", "--help"], &["orphaned-by", "--help"]],
        ),
        ("A all zero", Part::A, found(), &all_zero, true, A_PROBES),
        ("A changed unknown", Part::A, found(), &changed_unknown, false, A_PROBES),
        ("C imports other", Part::C, found(), &imports_other, false, c_probes),
    ];
    for (case, part, located, rule, expected, expected_calls) in rows {
        let calls = RefCell::new(Vec::<Vec<String>>::new());
        let run = |_: &Path, args: &[&str]| {
            calls.borrow_mut().push(args.iter().map(|arg| arg.to_string()).collect());
            rule(args[0])
        };
        assert_eq!(answers_with(part, || located, run), expected, "{case}");
        assert_eq!(calls.into_inner(), expected_calls, "{case}: probes run");
    }
}
