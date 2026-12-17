// codechi:test zut
use crate::lists_part::lists_part;

const PART_A: &[&str] = &["symbol", "symbols-in", "parse-check", "changed"];

const LISTS_A: &str = "Commands:
  symbol [options] <symbol>                One symbol's place
  symbols-in [options] <file>              Every symbol of one file with its
                                           lines and byte spans
  changed [options] <paths...>             Re-read changed files
  parse-check [options] <path>             Check whether the text on stdin
";

const MISSING_CHANGED: &str = "Commands:
  symbol [options] <symbol>                One symbol's place
  symbols-in [options] <file>              Every symbol of one file
  parse-check [options] <path>             Check whether the text on stdin
                                           parses as the given file (changed)
";

#[test]
fn lists_part_rows() {
    let rows: [(&str, Option<&str>, &[&str], bool); 4] = [
        ("help did not exit 0", None, PART_A, false),
        ("lists all of A", Some(LISTS_A), PART_A, true),
        ("changed missing", Some(MISSING_CHANGED), PART_A, false),
        ("no commands", Some(LISTS_A), &[], false),
    ];
    for (case, help, commands, expected) in rows {
        assert_eq!(lists_part(help, commands), expected, "{case}");
    }
}
