// codechi:test zut
use crate::probe_args::probe_args;

#[test]
fn probe_args_rows() {
    let rows: [(bool, &[&str]); 2] = [(false, &["--version"]), (true, &["--help"])];
    for (for_part, expected) in rows {
        assert_eq!(probe_args(for_part), expected, "for_part {for_part}");
    }
}
