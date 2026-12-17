// codechi:test zit
use crate::answers_with::answers_with;
use crate::part::Part;
use std::cell::Cell;
use std::path::PathBuf;

// One row: case, part, what the lookup finds, what `ccting --help` gives, the answer, and how often help ran.
type Row<'a> = (&'a str, Part, Option<PathBuf>, Option<&'a str>, bool, u32);

const LISTS_ALL: &str = "Commands:
  symbol [options] <symbol>                One symbol's place
  symbols-in [options] <file>              Every symbol of one file
  changed [options] <paths...>             Re-read changed files
  parse-check [options] <path>             Check whether the text on stdin
  references [options] <symbol>            Every place where one symbol's name
  reachable [options] <symbol>             Who reaches one symbol
  orphaned-by [options] <symbols...>       Which further symbols deleting a set
";

const NO_CHANGED: &str = "Commands:
  symbol [options] <symbol>                One symbol's place
  symbols-in [options] <file>              Every symbol of one file
  parse-check [options] <path>             Check whether the text on stdin
";

#[test]
fn answers_with_rows() {
    let found = || Some(PathBuf::from("ccting"));
    let rows: [Row<'_>; 6] = [
        ("A not found", Part::A, None, Some(LISTS_ALL), false, 0),
        ("A help not exit 0", Part::A, found(), None, false, 1),
        ("A all listed", Part::A, found(), Some(LISTS_ALL), true, 1),
        ("A changed missing", Part::A, found(), Some(NO_CHANGED), false, 1),
        ("B all listed", Part::B, found(), Some(LISTS_ALL), true, 1),
        ("C none listed", Part::C, found(), Some(LISTS_ALL), false, 1),
    ];
    for (case, part, located, listing, expected, expected_runs) in rows {
        let runs = Cell::new(0);
        let help = |_: &std::path::Path| {
            runs.set(runs.get() + 1);
            listing.map(str::to_string)
        };
        assert_eq!(answers_with(part, || located, help), expected, "{case}");
        assert_eq!(runs.get(), expected_runs, "{case}: help runs");
    }
}
